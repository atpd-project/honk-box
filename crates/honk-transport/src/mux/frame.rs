use std::collections::HashMap;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use bytes::{BufMut, Bytes, BytesMut};
use futures_util::task::AtomicWaker;
use honk_adapter::AsyncReadWrite;
use parking_lot::Mutex;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::sync::{Notify, mpsc};

const MAX_DATA_CHUNK: usize = 32 * 1024;
const MUX_KEEPALIVE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(30);
/// Data all streams of one session may have waiting for the carrier.
const MAX_QUEUED: usize = 1024 * 1024;
const YAMUX_INITIAL_WINDOW: u32 = 256 * 1024;
const YAMUX_WINDOW_REFRESH: u32 = YAMUX_INITIAL_WINDOW / 2;

const SMUX_VERSION: u8 = 1;
const SMUX_CMD_SYN: u8 = 0;
const SMUX_CMD_FIN: u8 = 1;
const SMUX_CMD_PSH: u8 = 2;
const SMUX_CMD_NOP: u8 = 3;

const YAMUX_VERSION: u8 = 0;
const YAMUX_TYPE_DATA: u8 = 0;
const YAMUX_TYPE_WINDOW_UPDATE: u8 = 1;
const YAMUX_TYPE_PING: u8 = 2;
const YAMUX_TYPE_GOAWAY: u8 = 3;

const YAMUX_FLAG_SYN: u16 = 1;
const YAMUX_FLAG_ACK: u16 = 2;
const YAMUX_FLAG_FIN: u16 = 4;
const YAMUX_FLAG_RST: u16 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum FrameProto {
    Smux,
    Yamux,
}

enum OutboundCmd {
    OpenStream { sid: u32 },
    Data { sid: u32, data: Bytes },
    WindowUpdate { sid: u32, delta: u32 },
    PingAck { opaque: u32 },
    Keepalive { opaque: u32 },
    Close { sid: u32, reset: bool },
}

impl OutboundCmd {
    fn data_len(&self) -> usize {
        match self {
            Self::Data { data, .. } => data.len(),
            _ => 0,
        }
    }
}

struct StreamState {
    rx_tx: Mutex<Option<mpsc::Sender<io::Result<Bytes>>>>,
    send_window: AtomicU32,
    window_notify: Arc<Notify>,
    write_waker: AtomicWaker,
    peer_reset: AtomicBool,
}

pub(super) struct FrameMuxCore {
    proto: FrameProto,
    next_sid: AtomicU32,
    streams: Mutex<HashMap<u32, Arc<StreamState>>>,
    writer_tx: mpsc::UnboundedSender<OutboundCmd>,
    queued: AtomicUsize,
    /// The peer takes no new streams; the open ones continue.
    draining: AtomicBool,
    closed: AtomicBool,
    failure: super::CarrierFailure,
    driver: Mutex<Vec<tokio::task::AbortHandle>>,
    on_drain: Box<dyn Fn() + Send + Sync>,
    on_close: Box<dyn Fn() + Send + Sync>,
}

impl std::fmt::Debug for FrameMuxCore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameMuxCore")
            .field("proto", &self.proto)
            .finish_non_exhaustive()
    }
}

impl Drop for FrameMuxCore {
    fn drop(&mut self) {
        for handle in self.driver.get_mut().drain(..) {
            handle.abort();
        }
    }
}

impl FrameMuxCore {
    pub(super) fn spawn(
        proto: FrameProto,
        carrier: Box<dyn AsyncReadWrite>,
        failure: super::CarrierFailure,
        on_drain: impl Fn() + Send + Sync + 'static,
        on_close: impl Fn() + Send + Sync + 'static,
    ) -> Arc<Self> {
        let (writer_tx, writer_rx) = mpsc::unbounded_channel();
        let core = Arc::new(Self {
            proto,
            next_sid: AtomicU32::new(1),
            streams: Mutex::new(HashMap::new()),
            writer_tx,
            queued: AtomicUsize::new(0),
            draining: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            failure,
            driver: Mutex::new(Vec::new()),
            on_drain: Box::new(on_drain),
            on_close: Box::new(on_close),
        });
        let (rd, wr) = tokio::io::split(carrier);
        let core_r = Arc::clone(&core);
        let core_w = Arc::clone(&core);
        let r_handle = crate::tasks::spawn_owned(async move {
            core_r.read_loop(rd).await;
        });
        let w_handle = crate::tasks::spawn_owned(async move {
            core_w.write_loop(wr, writer_rx).await;
        });
        let mut handles = core.driver.lock();
        handles.extend(r_handle);
        handles.extend(w_handle);
        drop(handles);
        core
    }

    pub(super) fn abort_tasks(&self) {
        self.closed.store(true, Ordering::Release);
        for handle in self.driver.lock().drain(..) {
            handle.abort();
        }
        let mut streams = self.streams.lock();
        for (_, stream) in streams.drain() {
            stream.peer_reset.store(true, Ordering::Release);
            stream.window_notify.notify_waiters();
            stream.write_waker.wake();
        }
    }

    pub(super) fn open_stream(
        self: &Arc<Self>,
    ) -> io::Result<(
        FrameSendHalf,
        mpsc::Receiver<io::Result<Bytes>>,
        FrameRecvCredit,
    )> {
        if self.closed.load(Ordering::Acquire) || self.draining.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "mux session closed",
            ));
        }
        let next = |sid: u32| sid.checked_add(2);
        let Ok(sid) = self
            .next_sid
            .try_update(Ordering::AcqRel, Ordering::Acquire, next)
        else {
            self.drain();
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "mux session has no stream identifiers left",
            ));
        };
        let (tx, rx) = mpsc::channel(64);
        let window_notify = Arc::new(Notify::new());
        let state = Arc::new(StreamState {
            rx_tx: Mutex::new(Some(tx)),
            send_window: AtomicU32::new(YAMUX_INITIAL_WINDOW),
            window_notify: Arc::clone(&window_notify),
            write_waker: AtomicWaker::new(),
            peer_reset: AtomicBool::new(false),
        });
        self.streams.lock().insert(sid, Arc::clone(&state));
        if self
            .writer_tx
            .send(OutboundCmd::OpenStream { sid })
            .is_err()
        {
            self.streams.lock().remove(&sid);
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "mux writer closed",
            ));
        }
        let send = FrameSendHalf {
            core: Arc::clone(self),
            sid,
            state,
            closed: false,
        };
        let credit = FrameRecvCredit {
            core: Arc::clone(self),
            sid,
            consumed: 0,
        };
        Ok((send, rx, credit))
    }

    fn drain(&self) {
        self.draining.store(true, Ordering::Release);
        (self.on_drain)();
    }

    fn queue_data(&self, sid: u32, data: Bytes) -> io::Result<()> {
        self.queued.fetch_add(data.len(), Ordering::AcqRel);
        self.writer_tx
            .send(OutboundCmd::Data { sid, data })
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "mux writer closed"))
    }

    fn queue_full(&self) -> bool {
        self.queued.load(Ordering::Acquire) >= MAX_QUEUED
    }

    /// Senders stop at `MAX_QUEUED` and resume at half of it, so they do not wake for every batch.
    fn data_written(&self, bytes: usize) {
        let before = self.queued.fetch_sub(bytes, Ordering::AcqRel);
        if before >= MAX_QUEUED / 2 && before - bytes < MAX_QUEUED / 2 {
            for stream in self.streams.lock().values() {
                stream.window_notify.notify_waiters();
                stream.write_waker.wake();
            }
        }
    }

    fn fail_carrier(&self, error: io::Error) {
        if self.closed.load(Ordering::Acquire) {
            return;
        }
        // Set before `closed`, so a sender that sees the end also finds its cause.
        let shared = self.failure.get_or_init(|| {
            crate::SharedError::fanout(crate::error::NodeFailure(error.into()).into())
        });
        if self.closed.swap(true, Ordering::AcqRel) {
            return;
        }
        let mut streams = self.streams.lock();
        for (_, stream) in streams.drain() {
            stream.peer_reset.store(true, Ordering::Release);
            stream.window_notify.notify_waiters();
            stream.write_waker.wake();
            if let Some(tx) = stream.rx_tx.lock().take() {
                let _ = tx.try_send(Err(io::Error::new(
                    io::ErrorKind::ConnectionReset,
                    shared.clone(),
                )));
            }
        }
        drop(streams);
        (self.on_close)();
    }

    async fn write_loop(
        self: Arc<Self>,
        mut wr: tokio::io::WriteHalf<Box<dyn AsyncReadWrite>>,
        mut rx: mpsc::UnboundedReceiver<OutboundCmd>,
    ) {
        let mut keepalive_seq: u32 = 1;
        loop {
            let cmd = match tokio::time::timeout(MUX_KEEPALIVE_INTERVAL, rx.recv()).await {
                Ok(Some(cmd)) => cmd,
                Ok(None) => break,
                Err(_) => {
                    let opaque = keepalive_seq;
                    keepalive_seq = keepalive_seq.wrapping_add(1);
                    OutboundCmd::Keepalive { opaque }
                }
            };
            let mut batch = BytesMut::with_capacity(256);
            let mut data = cmd.data_len();
            self.encode_cmd(&mut batch, cmd);
            while batch.len() < MAX_DATA_CHUNK
                && let Ok(next) = rx.try_recv()
            {
                data += next.data_len();
                self.encode_cmd(&mut batch, next);
            }
            if let Err(error) = wr.write_all(&batch).await {
                self.fail_carrier(error);
                return;
            }
            if let Err(error) = wr.flush().await {
                self.fail_carrier(error);
                return;
            }
            if data > 0 {
                self.data_written(data);
            }
        }
    }

    fn encode_cmd(&self, out: &mut BytesMut, cmd: OutboundCmd) {
        match (self.proto, cmd) {
            (FrameProto::Smux, OutboundCmd::OpenStream { sid }) => {
                push_smux_header(out, SMUX_CMD_SYN, 0, sid);
            }
            (FrameProto::Smux, OutboundCmd::Data { sid, data }) => {
                push_smux_header(out, SMUX_CMD_PSH, data.len() as u16, sid);
                out.extend_from_slice(&data);
            }
            (FrameProto::Smux, OutboundCmd::Close { sid, .. }) => {
                push_smux_header(out, SMUX_CMD_FIN, 0, sid);
            }
            (FrameProto::Smux, OutboundCmd::Keepalive { .. }) => {
                push_smux_header(out, SMUX_CMD_NOP, 0, 0);
            }
            (FrameProto::Smux, OutboundCmd::WindowUpdate { .. } | OutboundCmd::PingAck { .. }) => {}
            (FrameProto::Yamux, OutboundCmd::OpenStream { sid }) => {
                push_yamux_header(out, YAMUX_TYPE_WINDOW_UPDATE, YAMUX_FLAG_SYN, sid, 0);
            }
            (FrameProto::Yamux, OutboundCmd::Data { sid, data }) => {
                push_yamux_header(out, YAMUX_TYPE_DATA, 0, sid, data.len() as u32);
                out.extend_from_slice(&data);
            }
            (FrameProto::Yamux, OutboundCmd::WindowUpdate { sid, delta }) => {
                push_yamux_header(out, YAMUX_TYPE_WINDOW_UPDATE, 0, sid, delta);
            }
            (FrameProto::Yamux, OutboundCmd::PingAck { opaque }) => {
                push_yamux_header(out, YAMUX_TYPE_PING, YAMUX_FLAG_ACK, 0, opaque);
            }
            (FrameProto::Yamux, OutboundCmd::Keepalive { opaque }) => {
                push_yamux_header(out, YAMUX_TYPE_PING, YAMUX_FLAG_SYN, 0, opaque);
            }
            (FrameProto::Yamux, OutboundCmd::Close { sid, reset }) => {
                let flag = if reset {
                    YAMUX_FLAG_RST
                } else {
                    YAMUX_FLAG_FIN
                };
                push_yamux_header(out, YAMUX_TYPE_WINDOW_UPDATE, flag, sid, 0);
            }
        }
    }

    async fn read_loop(self: Arc<Self>, rd: tokio::io::ReadHalf<Box<dyn AsyncReadWrite>>) {
        // Buffer the split read half so 8/12-byte mux headers avoid per-frame BiLock churn.
        let mut rd = tokio::io::BufReader::with_capacity(64 * 1024, rd);
        let res = match self.proto {
            FrameProto::Smux => self.read_smux_loop(&mut rd).await,
            FrameProto::Yamux => self.read_yamux_loop(&mut rd).await,
        };
        if let Err(error) = res {
            self.fail_carrier(error);
        } else {
            self.closed.store(true, Ordering::Release);
            let mut streams = self.streams.lock();
            for (_, stream) in streams.drain() {
                stream.rx_tx.lock().take();
                stream.window_notify.notify_waiters();
                stream.write_waker.wake();
            }
            drop(streams);
            (self.on_close)();
        }
    }

    async fn read_smux_loop<R: AsyncRead + Unpin>(&self, rd: &mut R) -> io::Result<()> {
        let mut hdr = [0u8; 8];
        loop {
            match rd.read_exact(&mut hdr).await {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(e) => return Err(e),
            }
            if hdr[0] != SMUX_VERSION {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unsupported smux version {}", hdr[0]),
                ));
            }
            let cmd = hdr[1];
            let len = u16::from_le_bytes([hdr[2], hdr[3]]) as usize;
            let sid = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
            let mut payload = vec![0u8; len];
            if len > 0 {
                rd.read_exact(&mut payload).await?;
            }
            match cmd {
                SMUX_CMD_NOP => {}
                SMUX_CMD_SYN => {}
                SMUX_CMD_PSH => {
                    if !payload.is_empty() {
                        let tx = self
                            .streams
                            .lock()
                            .get(&sid)
                            .and_then(|s| s.rx_tx.lock().clone());
                        if let Some(tx) = tx {
                            let _ = tx.send(Ok(Bytes::from(payload))).await;
                        }
                    }
                }
                SMUX_CMD_FIN => {
                    if let Some(stream) = self.streams.lock().get(&sid).map(Arc::clone) {
                        stream.rx_tx.lock().take();
                        stream.window_notify.notify_waiters();
                        stream.write_waker.wake();
                    }
                }
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("unknown smux cmd {cmd}"),
                    ));
                }
            }
        }
    }

    async fn read_yamux_loop<R: AsyncRead + Unpin>(&self, rd: &mut R) -> io::Result<()> {
        let mut hdr = [0u8; 12];
        loop {
            if self.draining.load(Ordering::Acquire) && self.streams.lock().is_empty() {
                return Ok(());
            }
            match rd.read_exact(&mut hdr).await {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(e) => return Err(e),
            }
            if hdr[0] != YAMUX_VERSION {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unsupported yamux version {}", hdr[0]),
                ));
            }
            let frame_type = hdr[1];
            let flags = u16::from_be_bytes([hdr[2], hdr[3]]);
            let sid = u32::from_be_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
            let length = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);

            let payload = if frame_type == YAMUX_TYPE_DATA && length > 0 {
                let len = length as usize;
                if len > YAMUX_INITIAL_WINDOW as usize {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "yamux frame exceeds max window",
                    ));
                }
                let mut buf = vec![0u8; len];
                rd.read_exact(&mut buf).await?;
                Some(Bytes::from(buf))
            } else {
                None
            };

            match frame_type {
                YAMUX_TYPE_PING => {
                    if flags & YAMUX_FLAG_SYN != 0 {
                        let _ = self.writer_tx.send(OutboundCmd::PingAck { opaque: length });
                    }
                }
                YAMUX_TYPE_GOAWAY => {
                    if length != 0 {
                        return Err(io::Error::new(
                            io::ErrorKind::ConnectionReset,
                            format!("yamux GOAWAY error code {length}"),
                        ));
                    }
                    self.drain();
                }
                YAMUX_TYPE_DATA => {
                    let tx = self
                        .streams
                        .lock()
                        .get(&sid)
                        .and_then(|s| s.rx_tx.lock().clone());
                    if let Some(data) = payload
                        && !data.is_empty()
                        && let Some(tx) = tx
                    {
                        let _ = tx.send(Ok(data)).await;
                    }
                }
                YAMUX_TYPE_WINDOW_UPDATE => {
                    if length > 0
                        && let Some(stream) = self.streams.lock().get(&sid).map(Arc::clone)
                    {
                        let grow = |window: u32| Some(window.saturating_add(length));
                        let _ = stream.send_window.try_update(
                            Ordering::AcqRel,
                            Ordering::Acquire,
                            grow,
                        );
                        stream.window_notify.notify_waiters();
                        stream.write_waker.wake();
                    }
                }
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("unknown yamux frame type {frame_type}"),
                    ));
                }
            }

            if flags & YAMUX_FLAG_RST != 0 {
                if let Some(stream) = self.streams.lock().remove(&sid) {
                    stream.peer_reset.store(true, Ordering::Release);
                    stream.window_notify.notify_waiters();
                    stream.write_waker.wake();
                    if let Some(tx) = stream.rx_tx.lock().take() {
                        let _ = tx.try_send(Err(io::Error::new(
                            io::ErrorKind::ConnectionReset,
                            "yamux stream reset by peer",
                        )));
                    }
                }
            } else if flags & YAMUX_FLAG_FIN != 0
                && let Some(stream) = self.streams.lock().get(&sid).map(Arc::clone)
            {
                stream.rx_tx.lock().take();
                stream.window_notify.notify_waiters();
                stream.write_waker.wake();
            }
        }
    }
}

fn push_smux_header(out: &mut BytesMut, cmd: u8, len: u16, sid: u32) {
    out.put_u8(SMUX_VERSION);
    out.put_u8(cmd);
    out.put_u16_le(len);
    out.put_u32_le(sid);
}

fn push_yamux_header(out: &mut BytesMut, frame_type: u8, flags: u16, sid: u32, length: u32) {
    out.put_u8(YAMUX_VERSION);
    out.put_u8(frame_type);
    out.put_u16(flags);
    out.put_u32(sid);
    out.put_u32(length);
}

pub(super) struct FrameRecvCredit {
    core: Arc<FrameMuxCore>,
    sid: u32,
    consumed: u32,
}

impl FrameRecvCredit {
    pub(super) fn release(&mut self, bytes: usize) {
        if self.core.proto != FrameProto::Yamux {
            return;
        }
        self.consumed = self.consumed.saturating_add(bytes as u32);
        if self.consumed >= YAMUX_WINDOW_REFRESH {
            let delta = self.consumed;
            self.consumed = 0;
            let _ = self.core.writer_tx.send(OutboundCmd::WindowUpdate {
                sid: self.sid,
                delta,
            });
        }
    }
}

pub(super) struct FrameSendHalf {
    core: Arc<FrameMuxCore>,
    sid: u32,
    state: Arc<StreamState>,
    closed: bool,
}

impl FrameSendHalf {
    pub(super) async fn send_all(&mut self, mut data: Bytes) -> io::Result<()> {
        while !data.is_empty() {
            if self.closed || self.state.peer_reset.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "mux stream closed",
                ));
            }
            if let Some(shared) = self.core.failure.get() {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionReset,
                    shared.clone(),
                ));
            }
            if self.core.closed.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "mux session closed",
                ));
            }
            let max_chunk = if self.core.queue_full() {
                self.wait_until(|half| !half.core.queue_full()).await;
                continue;
            } else if self.core.proto == FrameProto::Yamux {
                loop {
                    let cur = self.state.send_window.load(Ordering::Acquire);
                    if cur > 0 {
                        let take = (data.len() as u32).min(MAX_DATA_CHUNK as u32).min(cur);
                        if self
                            .state
                            .send_window
                            .compare_exchange(cur, cur - take, Ordering::AcqRel, Ordering::Acquire)
                            .is_ok()
                        {
                            break take as usize;
                        }
                    } else {
                        if self.state.peer_reset.load(Ordering::Acquire)
                            || self.core.closed.load(Ordering::Acquire)
                        {
                            return Err(io::Error::new(
                                io::ErrorKind::BrokenPipe,
                                "mux stream closed",
                            ));
                        }
                        self.wait_until(|half| half.state.send_window.load(Ordering::Acquire) > 0)
                            .await;
                    }
                }
            } else {
                data.len().min(MAX_DATA_CHUNK)
            };
            let chunk = data.split_to(max_chunk);
            self.core.queue_data(self.sid, chunk)?;
        }
        Ok(())
    }

    /// Waits for `ready`, or for a wakeup that may mean the stream has ended.
    async fn wait_until(&self, ready: impl Fn(&Self) -> bool) {
        let notified = self.state.window_notify.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if ready(self) || self.ended() {
            return;
        }
        notified.await;
    }

    fn ended(&self) -> bool {
        self.state.peer_reset.load(Ordering::Acquire) || self.core.closed.load(Ordering::Acquire)
    }

    pub(super) fn try_write(
        &mut self,
        cx: &mut std::task::Context<'_>,
        data: &[u8],
    ) -> Option<io::Result<usize>> {
        if self.closed || self.state.peer_reset.load(Ordering::Acquire) {
            return Some(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "mux stream closed",
            )));
        }
        if let Some(shared) = self.core.failure.get() {
            return Some(Err(io::Error::new(
                io::ErrorKind::ConnectionReset,
                shared.clone(),
            )));
        }
        if self.core.closed.load(Ordering::Acquire) {
            return Some(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "mux session closed",
            )));
        }
        if data.is_empty() {
            return Some(Ok(0));
        }
        if self.core.queue_full() {
            self.state.write_waker.register(cx.waker());
            if !self.core.queue_full() || self.ended() {
                cx.waker().wake_by_ref();
            }
            return None;
        }
        let take = if self.core.proto == FrameProto::Yamux {
            let mut available = self.state.send_window.load(Ordering::Acquire);
            if available == 0 {
                self.state.write_waker.register(cx.waker());
                available = self.state.send_window.load(Ordering::Acquire);
                if available == 0 {
                    if self.state.peer_reset.load(Ordering::Acquire)
                        || self.core.closed.load(Ordering::Acquire)
                    {
                        return Some(Err(io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "mux stream closed",
                        )));
                    }
                    return None;
                }
            }
            let want = (data.len() as u32)
                .min(MAX_DATA_CHUNK as u32)
                .min(available);
            if self
                .state
                .send_window
                .compare_exchange(
                    available,
                    available - want,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                )
                .is_err()
            {
                cx.waker().wake_by_ref();
                return None;
            }
            want as usize
        } else {
            data.len().min(MAX_DATA_CHUNK)
        };
        let chunk = Bytes::copy_from_slice(&data[..take]);
        Some(self.core.queue_data(self.sid, chunk).map(|()| take))
    }

    pub(super) fn finish(&mut self) {
        if !self.closed {
            self.closed = true;
            if self.state.rx_tx.lock().is_none() {
                self.core.streams.lock().remove(&self.sid);
            }
            let _ = self.core.writer_tx.send(OutboundCmd::Close {
                sid: self.sid,
                reset: false,
            });
        }
    }
}

impl Drop for FrameSendHalf {
    fn drop(&mut self) {
        if !self.closed {
            self.core.streams.lock().remove(&self.sid);
            let _ = self.core.writer_tx.send(OutboundCmd::Close {
                sid: self.sid,
                reset: true,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::task::{Context, Poll, Waker};
    use std::time::Duration;

    fn session(
        proto: FrameProto,
        buffer: usize,
    ) -> (Arc<FrameMuxCore>, tokio::io::DuplexStream, Arc<AtomicBool>) {
        let (client, server) = tokio::io::duplex(buffer);
        let drained = Arc::new(AtomicBool::new(false));
        let on_drain = Arc::clone(&drained);
        let core = FrameMuxCore::spawn(
            proto,
            Box::new(client),
            Default::default(),
            move || on_drain.store(true, Ordering::Release),
            || {},
        );
        (core, server, drained)
    }

    fn yamux(frame_type: u8, sid: u32, length: u32, payload: &[u8]) -> BytesMut {
        let mut out = BytesMut::new();
        push_yamux_header(&mut out, frame_type, 0, sid, length);
        out.extend_from_slice(payload);
        out
    }

    async fn soon<T>(future: impl Future<Output = T>) -> T {
        tokio::time::timeout(Duration::from_secs(5), future)
            .await
            .expect("within 5 seconds")
    }

    #[tokio::test]
    async fn a_graceful_goaway_keeps_open_streams() {
        let (core, mut server, drained) = session(FrameProto::Yamux, 64 * 1024);
        let (mut send, mut received, _credit) = core.open_stream().unwrap();
        for frame in [
            yamux(YAMUX_TYPE_GOAWAY, 0, 0, b""),
            // A window that would overflow if it were added as is.
            yamux(YAMUX_TYPE_WINDOW_UPDATE, 1, u32::MAX, b""),
            yamux(YAMUX_TYPE_DATA, 1, 4, b"late"),
        ] {
            server.write_all(&frame).await.unwrap();
        }
        assert_eq!(soon(received.recv()).await.unwrap().unwrap(), "late");
        assert_eq!(send.state.send_window.load(Ordering::Acquire), u32::MAX);
        assert!(drained.load(Ordering::Acquire));
        assert!(core.open_stream().is_err());
        soon(send.send_all(Bytes::from_static(b"up")))
            .await
            .unwrap();
        core.abort_tasks();
    }

    #[tokio::test]
    async fn a_carrier_that_does_not_drain_stops_the_senders() {
        let (core, mut server, _) = session(FrameProto::Smux, 1024);
        let (mut send, _received, _credit) = core.open_stream().unwrap();
        let chunk = [0u8; MAX_DATA_CHUNK];
        let mut cx = Context::from_waker(Waker::noop());
        let mut accepted = 0;
        while let Some(result) = send.try_write(&mut cx, &chunk) {
            accepted += result.unwrap();
            assert!(accepted <= MAX_QUEUED + MAX_DATA_CHUNK);
        }

        let reader = tokio::spawn(async move {
            let mut sink = vec![0; 64 * 1024];
            while matches!(server.read(&mut sink).await, Ok(1..)) {}
        });
        soon(std::future::poll_fn(|cx| {
            send.try_write(cx, &chunk)
                .map_or(Poll::Pending, Poll::Ready)
        }))
        .await
        .unwrap();
        soon(send.send_all(vec![0; 2 * MAX_QUEUED].into()))
            .await
            .unwrap();
        core.abort_tasks();
        reader.abort();
    }

    #[tokio::test]
    async fn writes_fail_once_the_peer_closed_the_carrier() {
        let (core, server, _) = session(FrameProto::Smux, 1024);
        let (mut send, mut received, _credit) = core.open_stream().unwrap();
        drop(server);
        while soon(received.recv()).await.is_some() {}
        assert!(
            soon(send.send_all(Bytes::from_static(b"lost")))
                .await
                .is_err()
        );
        let mut cx = Context::from_waker(Waker::noop());
        assert!(matches!(send.try_write(&mut cx, b"lost"), Some(Err(_))));
    }
}
