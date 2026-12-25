use std::io::{self, IoSlice, IoSliceMut};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker, ready};

use crate::compat::sync::lock;
use crate::compat::{Attached, DirectIo, OwnedTcp};
use futures_util::task::AtomicWaker;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

use crate::attach::{Handle, PendingAttachment, Socket};
use crate::buffer::{ByteQueue, ChunkPool, SpareChunks};
use crate::direct_tx::{DirectTx, try_direct_send};
use crate::seq::Seq;

const DIRECT_SLICES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ConnId {
    pub index: u32,
    pub generation: u32,
}

/// Connections whose application side did something the engine has to act on.
#[derive(Default)]
pub(crate) struct Notifier {
    dirty: Mutex<Vec<ConnId>>,
    pending: AtomicBool,
    waker: AtomicWaker,
}

impl Notifier {
    pub fn push(&self, id: ConnId) {
        {
            let mut dirty = lock(&self.dirty);
            dirty.push(id);
            self.pending.store(true, Ordering::Release);
        }
        self.waker.wake();
    }

    pub fn register(&self, waker: &Waker) {
        self.waker.register(waker);
    }

    pub fn take(&self, out: &mut Vec<ConnId>) {
        let mut dirty = lock(&self.dirty);
        std::mem::swap(&mut *dirty, out);
        self.pending.store(false, Ordering::Release);
    }

    pub fn has_pending(&self) -> bool {
        self.pending.load(Ordering::Acquire)
    }
}

#[derive(Default)]
pub(crate) struct SharedState {
    /// Bytes from `snd_una` on: sent and unacknowledged, then not yet sent.
    pub send: ByteQueue,
    pub send_cap: usize,
    /// Leading bytes of `send` that have gone out at least once.
    pub transmitted: usize,
    /// Sequence number corresponding to byte offset 0 of `send`.
    pub send_base: u32,
    /// Set by caller-side direct TX when it advances `transmitted` ahead of `Tcb::snd_nxt`.
    pub direct_pending: bool,
    /// The acknowledgement number those segments carry.
    pub direct_ack: Seq,
    /// First byte the device refused after direct TX had already counted it in `transmitted`.
    pub direct_refused: Option<Seq>,
    pub write_closed: bool,
    /// In-order bytes the application has not read.
    pub recv: ByteQueue,
    /// In-order bytes already read by the application or written to an attached socket.
    pub recv_consumed: u64,
    pub window_update_at: u64,
    pub recv_eof: bool,
    pub error: Option<io::ErrorKind>,
    pub dropped: bool,
    pub established: bool,
    pub fin_acked: bool,
    /// A socket handed over by the application, waiting for the engine to take it.
    pub attach: Option<Box<PendingAttachment>>,
    pub passthrough: Option<Arc<Socket>>,
    pub passed: u64,
    read_waker: Option<Waker>,
    write_waker: Option<Waker>,
}

/// Bytes taken ahead of what the connection sends: with caller-side `DirectTx`
/// draining steady-state writes immediately, keeping this at 512 KiB bounds
/// per-stream buffered download memory and ring-drain tail latency.
pub(crate) const UNSENT_LIMIT: usize = 512 * 1024;

impl SharedState {
    pub fn window_update_due(&self) -> bool {
        self.recv_consumed >= self.window_update_at
    }

    pub fn send_room(&self) -> usize {
        let unsent = self.send.len().saturating_sub(self.transmitted);
        self.send_cap
            .saturating_sub(self.send.len())
            .min(UNSENT_LIMIT.saturating_sub(unsent))
    }

    pub fn read_recv(&mut self, pool: &ChunkPool, out: &mut [u8]) -> usize {
        let n = self.recv.read(pool, out);
        self.recv_consumed += n as u64;
        n
    }

    pub fn consume_recv(&mut self, pool: &ChunkPool, n: usize) {
        let n = n.min(self.recv.len());
        self.recv.consume(pool, n);
        self.recv_consumed += n as u64;
    }

    pub fn record_passed(&mut self, n: usize) {
        self.passed += n as u64;
        self.recv_consumed += n as u64;
    }

    pub fn wake_reader(&mut self) -> Option<Waker> {
        self.read_waker.take()
    }

    pub fn wake_writer(&mut self) -> Option<Waker> {
        self.write_waker.take()
    }

    pub fn fail(&mut self, kind: io::ErrorKind) -> [Option<Waker>; 2] {
        if self.error.is_none() {
            self.error = Some(kind);
        }
        [self.read_waker.take(), self.write_waker.take()]
    }
}

pub(crate) struct Shared {
    state: Mutex<SharedState>,
    queued: AtomicBool,
    pub id: ConnId,
    notifier: Arc<Notifier>,
    pub pool: Arc<ChunkPool>,
    pub direct_tx: Option<DirectTx>,
}

impl Shared {
    pub fn new(
        id: ConnId,
        notifier: Arc<Notifier>,
        pool: Arc<ChunkPool>,
        send_cap: usize,
        send_base: u32,
        direct_tx: Option<DirectTx>,
    ) -> Self {
        Shared {
            state: Mutex::new(SharedState {
                send_cap,
                send_base,
                ..SharedState::default()
            }),
            queued: AtomicBool::new(false),
            id,
            notifier,
            pool,
            direct_tx,
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, SharedState> {
        lock(&self.state)
    }

    pub fn try_lock(&self) -> Option<MutexGuard<'_, SharedState>> {
        match self.state.try_lock() {
            Ok(guard) => Some(guard),
            Err(std::sync::TryLockError::Poisoned(err)) => Some(err.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => None,
        }
    }

    pub(crate) fn notify(&self) {
        if !self.queued.swap(true, Ordering::AcqRel) {
            self.notifier.push(self.id);
        }
    }

    /// Called by the engine when it takes the connection off the dirty list.
    pub fn clear_queued(&self) {
        self.queued.store(false, Ordering::Release);
    }
}

/// Marks the connection dropped when the last holder of the application's end goes away.
struct Closing(Arc<Shared>);

impl Drop for Closing {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        state.dropped = true;
        state.write_closed = true;
        state.read_waker = None;
        state.write_waker = None;
        drop(state);
        self.0.notify();
    }
}

/// The application's end of a TCP connection terminated by the stack.
pub struct NetStream {
    closing: Closing,
    local: SocketAddr,
    remote: SocketAddr,
}

impl NetStream {
    #[cfg(any(test, feature = "fuzzing"))]
    pub(crate) fn conn_id(&self) -> ConnId {
        self.closing.0.id
    }

    pub(crate) fn new(shared: Arc<Shared>, local: SocketAddr, remote: SocketAddr) -> Self {
        NetStream {
            closing: Closing(shared),
            local,
            remote,
        }
    }

    fn shared(&self) -> &Arc<Shared> {
        &self.closing.0
    }

    /// Ready once the handshake of a connection from `TcpStack::connect` completes, or with
    /// the error that ended it first.
    pub fn poll_established(&self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let mut state = self.shared().lock();
        if let Some(kind) = state.error {
            return Poll::Ready(Err(io::Error::from(kind)));
        }
        if state.established {
            return Poll::Ready(Ok(()));
        }
        if state.recv_eof {
            return Poll::Ready(Err(io::Error::from(io::ErrorKind::ConnectionRefused)));
        }
        state.write_waker = Some(cx.waker().clone());
        Poll::Pending
    }

    /// Initiates a write-side FIN and waits until queued send data and the FIN have been
    /// acknowledged by the peer, or the connection fails with an error.
    #[cfg(feature = "sharded")]
    pub(crate) fn poll_shutdown_flushed(&self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let mut state = self.shared().lock();
        if let Some(kind) = state.error {
            return Poll::Ready(Err(io::Error::from(kind)));
        }
        let need_notify = !state.write_closed;
        if need_notify {
            state.write_closed = true;
        }
        if state.fin_acked && state.send.is_empty() {
            drop(state);
            if need_notify {
                self.shared().notify();
            }
            return Poll::Ready(Ok(()));
        }
        state.write_waker = Some(cx.waker().clone());
        drop(state);
        if need_notify {
            self.shared().notify();
        }
        Poll::Pending
    }

    /// The address the stack answers as: the destination the peer connected to.
    pub fn local_addr(&self) -> SocketAddr {
        self.local
    }

    pub fn peer_addr(&self) -> SocketAddr {
        self.remote
    }

    /// A reader and a writer on the same connection. The connection counts as dropped, and
    /// its write side as closed, once both are gone.
    pub fn into_split(self) -> (NetReadHalf, NetWriteHalf) {
        let closing = Arc::new(self.closing);
        (
            NetReadHalf {
                closing: Arc::clone(&closing),
            },
            NetWriteHalf { closing },
        )
    }
}

fn poll_read_from(
    shared: &Shared,
    cx: &mut Context<'_>,
    buf: &mut ReadBuf<'_>,
) -> Poll<io::Result<()>> {
    let mut state = shared.lock();
    if state.recv.is_empty() {
        if let Some(kind) = state.error {
            return Poll::Ready(Err(io::Error::from(kind)));
        }
        if state.recv_eof {
            return Poll::Ready(Ok(()));
        }
        state.read_waker = Some(cx.waker().clone());
        return Poll::Pending;
    }
    let n = state.read_recv(&shared.pool, buf.initialize_unfilled());
    buf.advance(n);
    let notify = state.window_update_due();
    drop(state);
    if notify {
        shared.notify();
    }
    Poll::Ready(Ok(()))
}

/// Sends newly queued bytes on this thread where that is possible, and has the driver do the rest.
fn send_or_notify(shared: &Shared) {
    let sent = shared
        .direct_tx
        .as_ref()
        .is_some_and(|direct| try_direct_send(shared, direct));
    if !sent {
        shared.notify();
    }
}

fn poll_write_to(shared: &Shared, cx: &mut Context<'_>, data: &[u8]) -> Poll<io::Result<usize>> {
    let mut state = shared.lock();
    if let Some(kind) = state.error {
        return Poll::Ready(Err(io::Error::from(kind)));
    }
    if state.write_closed {
        return Poll::Ready(Err(io::Error::from(io::ErrorKind::BrokenPipe)));
    }
    let room = state.send_room();
    if room == 0 {
        state.write_waker = Some(cx.waker().clone());
        return Poll::Pending;
    }
    let n = room.min(data.len());
    if let Some(take) = data.get(..n) {
        state.send.push(&shared.pool, take);
    }
    drop(state);
    send_or_notify(shared);
    Poll::Ready(Ok(n))
}

fn close_write(shared: &Shared) {
    let mut state = shared.lock();
    if !state.write_closed {
        state.write_closed = true;
        drop(state);
        shared.notify();
    }
}

impl AsyncRead for NetStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        poll_read_from(self.shared(), cx, buf)
    }
}

impl AsyncWrite for NetStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        poll_write_to(self.shared(), cx, data)
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        close_write(self.shared());
        Poll::Ready(Ok(()))
    }
}

/// The receiving half of a split [`NetStream`].
pub struct NetReadHalf {
    closing: Arc<Closing>,
}

impl AsyncRead for NetReadHalf {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        poll_read_from(&self.closing.0, cx, buf)
    }
}

/// The sending half of a split [`NetStream`].
pub struct NetWriteHalf {
    closing: Arc<Closing>,
}

impl AsyncWrite for NetWriteHalf {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        poll_write_to(&self.closing.0, cx, data)
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        close_write(&self.closing.0);
        Poll::Ready(Ok(()))
    }
}

fn check_writable(state: &SharedState) -> io::Result<()> {
    if let Some(kind) = state.error {
        return Err(kind.into());
    }
    if state.write_closed {
        return Err(io::ErrorKind::BrokenPipe.into());
    }
    Ok(())
}

/// Appends what `read` puts into `spare` to the send queue and returns its length. The connection
/// stays unlocked during `read`, so a long socket copy does not hold up the driver, which serves
/// every connection.
fn read_to_send(
    shared: &Shared,
    mut spare: SpareChunks,
    read: impl FnOnce(&mut [IoSliceMut<'_>]) -> io::Result<usize>,
) -> io::Result<usize> {
    let result = spare.fill(read);
    let mut state = shared.lock();
    match result.and_then(|n| check_writable(&state).map(|()| n)) {
        Ok(n) => {
            state.send.append_spare(&shared.pool, spare, n);
            Ok(n)
        }
        Err(err) => {
            drop(state);
            spare.release(&shared.pool);
            Err(err)
        }
    }
}

impl DirectIo for NetStream {
    fn poll_send_to(
        &mut self,
        cx: &mut Context<'_>,
        socket: &TcpStream,
    ) -> Poll<io::Result<usize>> {
        let shared = &self.closing.0;
        let mut state = shared.lock();
        if state.recv.is_empty() {
            if let Some(kind) = state.error {
                return Poll::Ready(Err(io::Error::from(kind)));
            }
            if state.recv_eof {
                return Poll::Ready(Ok(0));
            }
            state.read_waker = Some(cx.waker().clone());
            return Poll::Pending;
        }
        let written = loop {
            ready!(socket.poll_write_ready(cx))?;
            let mut slices = [IoSlice::new(&[]); DIRECT_SLICES];
            let count = state.recv.front_slices(&mut slices);
            match socket.try_write_vectored(slices.get(..count).unwrap_or_default()) {
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => continue,
                result => break result?,
            }
        };
        state.consume_recv(&shared.pool, written);
        let notify = state.window_update_due();
        drop(state);
        if notify {
            shared.notify();
        }
        Poll::Ready(Ok(written))
    }

    fn poll_recv_from(
        &mut self,
        cx: &mut Context<'_>,
        socket: &TcpStream,
    ) -> Poll<io::Result<usize>> {
        let shared = &self.closing.0;
        let read = loop {
            let spare = {
                let mut state = shared.lock();
                check_writable(&state)?;
                let room = state.send_room();
                if room == 0 {
                    state.write_waker = Some(cx.waker().clone());
                    return Poll::Pending;
                }
                ready!(socket.poll_read_ready(cx))?;
                state.send.detach_spare(&shared.pool, room)
            };
            match read_to_send(shared, spare, |slices| socket.try_read_vectored(slices)) {
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => continue,
                result => break result?,
            }
        };
        if read > 0 {
            send_or_notify(shared);
        }
        Poll::Ready(Ok(read))
    }

    fn attach_owned(&mut self, socket: &mut Option<OwnedTcp>) -> Option<Box<dyn Attached>> {
        let shared = self.shared();
        let mut state = shared.lock();
        if state.error.is_some() || state.write_closed || state.attach.is_some() {
            return None;
        }
        let (attachment, link) = PendingAttachment::new(socket.take()?, shared);
        state.attach = Some(Box::new(attachment));
        drop(state);
        shared.notify();
        Some(Box::new(Handle {
            link,
            shared: Arc::clone(shared),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Shared {
        let id = ConnId {
            index: 0,
            generation: 0,
        };
        Shared::new(id, Arc::default(), Arc::default(), 1 << 20, 0, None)
    }

    fn write(slices: &mut [IoSliceMut<'_>], data: &[u8]) -> io::Result<usize> {
        let first = slices.first_mut().unwrap();
        first.get_mut(..data.len()).unwrap().copy_from_slice(data);
        Ok(data.len())
    }

    #[test]
    fn the_driver_can_take_an_ack_while_the_socket_is_read() {
        let shared = shared();
        let spare = {
            let mut state = shared.lock();
            state.send.push(&shared.pool, b"old new");
            state.transmitted = 7;
            state.send.detach_spare(&shared.pool, 1000)
        };
        let read = read_to_send(&shared, spare, |slices| {
            let mut state = shared.try_lock().expect("the socket read holds the lock");
            state.send.consume(&shared.pool, 4);
            state.transmitted = 3;
            write(slices, b" newest")
        })
        .unwrap();
        assert_eq!(read, 7);
        let mut out = [0; 10];
        assert!(shared.lock().send.copy_at(0, &mut out));
        assert_eq!(&out, b"new newest");
    }

    /// Acknowledges everything sent so far each time it has taken `ack_after` segments.
    struct AckingRing {
        shared: std::sync::OnceLock<std::sync::Weak<Shared>>,
        ack_after: usize,
        taken: std::sync::atomic::AtomicUsize,
    }

    impl crate::DirectTxSink for AckingRing {
        fn try_send_tcp_with(
            &self,
            total: usize,
            _: &mut dyn FnMut(&mut [u8]),
        ) -> io::Result<usize> {
            if (self.taken.fetch_add(1, Ordering::Relaxed) + 1).is_multiple_of(self.ack_after) {
                let shared = self.shared.get().unwrap().upgrade().unwrap();
                let mut state = shared.lock();
                let acked = std::mem::take(&mut state.transmitted);
                state.send.consume(&shared.pool, acked);
                state.send_base = state.send_base.wrapping_add(acked as u32);
            }
            Ok(total)
        }
    }

    #[test]
    fn the_driver_runs_when_a_direct_send_starts_or_continues_an_empty_flight() {
        // Nine segments go out as a batch of eight and one more.
        for (in_flight, ack_after, sent) in [(0, 100, false), (100, 100, true), (100, 8, false)] {
            let ring = Arc::new(AckingRing {
                shared: std::sync::OnceLock::new(),
                ack_after,
                taken: Default::default(),
            });
            let sink: Arc<dyn crate::DirectTxSink> = Arc::<AckingRing>::clone(&ring);
            let direct = DirectTx::new(
                sink,
                "10.0.0.1:80".parse().unwrap(),
                "10.0.0.2:5000".parse().unwrap(),
            );
            direct.publish(crate::direct_tx::DirectTxParams {
                ready: true,
                snd_wnd_end: 1 << 20,
                rcv_nxt: 1,
                rcv_wnd: 1000,
                mss: 100,
                ts_ok: false,
                ts_recent: 0,
                ts_val: 0,
            });
            let shared = Arc::new(Shared {
                direct_tx: Some(direct),
                ..shared()
            });
            assert!(ring.shared.set(Arc::downgrade(&shared)).is_ok());
            {
                let mut state = shared.lock();
                state.established = true;
                state.send.push(&shared.pool, &vec![0; in_flight + 900]);
                state.transmitted = in_flight;
            }
            assert_eq!(
                try_direct_send(&shared, shared.direct_tx.as_ref().unwrap()),
                sent,
                "{in_flight} bytes in flight, all acknowledged after {ack_after} segments"
            );
            assert_eq!(ring.taken.load(Ordering::Relaxed), 9);
        }
    }

    #[test]
    fn bytes_read_while_the_connection_failed_are_not_queued() {
        let shared = shared();
        let spare = shared.lock().send.detach_spare(&shared.pool, 1000);
        let result = read_to_send(&shared, spare, |slices| {
            shared.lock().fail(io::ErrorKind::ConnectionReset);
            write(slices, b"late")
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::ConnectionReset);
        assert!(shared.lock().send.is_empty());
        assert_eq!(shared.pool.cached(), 1);
    }
}
