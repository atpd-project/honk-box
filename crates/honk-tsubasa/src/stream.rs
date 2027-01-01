//! Multiplexed reliable TCP stream (`TsubasaStream`) implementing
//! `tokio::io::AsyncRead` and `tokio::io::AsyncWrite` with `MAXDATA` flow control,
//! `FIN` half-close, and `RESET` error propagation.

use std::collections::BTreeMap;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use bytes::Bytes;
use parking_lot::Mutex;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::{Notify, mpsc};

use crate::conn_window::ConnSendWindow;
use crate::mux::MuxCommand;

/// Internal shared state for a single TCP stream inside [`crate::StreamMux`].
pub(crate) struct StreamState {
    pub recv_buf: BTreeMap<u64, Bytes>,
    pub recv_next_offset: u64,
    pub recv_fin_offset: Option<u64>,
    pub recv_consumed: u64,
    /// Highest offset received, including gaps.
    pub recv_high: u64,
    /// The connection window got everything back up to `recv_high`; reads give nothing more.
    pub credit_released: bool,
    pub recv_window_sent: u64,
    pub recv_window_size: u64,
    pub send_next_offset: u64,
    pub send_max_data: u64,
    pub send_fin_sent: bool,
    pub reset_code: Option<u8>,
    pub closed: bool,
    pub read_waker: Option<Waker>,
    pub write_waker: Option<Waker>,
}

impl StreamState {
    pub(crate) fn new(stream_window: u64) -> Self {
        Self {
            recv_buf: BTreeMap::new(),
            recv_next_offset: 0,
            recv_fin_offset: None,
            recv_consumed: 0,
            recv_high: 0,
            credit_released: false,
            recv_window_sent: stream_window,
            recv_window_size: stream_window,
            send_next_offset: 0,
            send_max_data: stream_window,
            send_fin_sent: false,
            reset_code: None,
            closed: false,
            read_waker: None,
            write_waker: None,
        }
    }

    /// Insert an incoming `STREAM` frame segment (idempotent on duplicate offsets). Returns the
    /// bytes to give back to the connection window because nobody will read them.
    pub(crate) fn push_incoming(&mut self, offset: u64, data: Vec<u8>, fin: bool) -> u64 {
        let end = offset.saturating_add(data.len() as u64);
        let new = end.saturating_sub(self.recv_high);
        self.recv_high += new;
        if fin {
            self.recv_fin_offset = Some(match self.recv_fin_offset {
                Some(prev) => prev.min(end),
                None => end,
            });
        }
        if self.credit_released {
            return new;
        }
        if !data.is_empty() && end > self.recv_next_offset {
            let mut slice = Bytes::from(data);
            let mut start = offset;
            if start < self.recv_next_offset {
                let trim = (self.recv_next_offset - start) as usize;
                slice = slice.slice(trim..);
                start = self.recv_next_offset;
            }
            // Keep the longest segment if an identical offset already exists.
            match self.recv_buf.get(&start) {
                Some(existing) if existing.len() >= slice.len() => {}
                _ => {
                    self.recv_buf.insert(start, slice);
                }
            }
        }
        if let Some(w) = self.read_waker.take() {
            w.wake();
        }
        0
    }

    /// Nothing more is expected from the peer: all its data has been read, or nobody wants it.
    pub(crate) fn is_received(&self) -> bool {
        self.recv_fin_offset
            .is_some_and(|fin| self.credit_released || self.recv_next_offset >= fin)
    }

    /// Stop charging this stream to the connection window; returns the unread bytes.
    pub(crate) fn release_credit(&mut self) -> u64 {
        if std::mem::replace(&mut self.credit_released, true) {
            return 0;
        }
        self.recv_high - self.recv_consumed
    }

    pub(crate) fn on_max_data(&mut self, max: u64) {
        if max > self.send_max_data {
            self.send_max_data = max;
            if let Some(w) = self.write_waker.take() {
                w.wake();
            }
        }
    }

    pub(crate) fn on_reset(&mut self, code: u8) {
        if self.reset_code.is_none() {
            self.reset_code = Some(code);
        }
        self.closed = true;
        if let Some(w) = self.read_waker.take() {
            w.wake();
        }
        if let Some(w) = self.write_waker.take() {
            w.wake();
        }
    }

    pub(crate) fn on_mux_closed(&mut self) {
        self.closed = true;
        if let Some(w) = self.read_waker.take() {
            w.wake();
        }
        if let Some(w) = self.write_waker.take() {
            w.wake();
        }
    }
}

/// Multiplexed reliable TCP stream over a Tsubasa v2 session.
pub struct TsubasaStream {
    pub(crate) id: u64,
    pub(crate) state: Arc<Mutex<StreamState>>,
    pub(crate) conn_window: Arc<ConnSendWindow>,
    pub(crate) cmd_tx: mpsc::UnboundedSender<MuxCommand>,
    pub(crate) wake: Arc<Notify>,
    pub(crate) chunk: Arc<AtomicUsize>,
}

impl std::fmt::Debug for TsubasaStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TsubasaStream")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl TsubasaStream {
    /// Stream identifier within its [`crate::StreamMux`].
    #[inline]
    pub fn stream_id(&self) -> u64 {
        self.id
    }

    /// Immediately reset the stream with a Tsubasa error code (e.g.
    /// [`crate::RESET_DIAL_FAILED`], [`crate::RESET_NOT_GIVEN`],
    /// [`crate::RESET_NO_ADDRESS`]).
    pub fn reset(&self, code: u8) {
        let mut st = self.state.lock();
        if st.reset_code.is_none() {
            st.reset_code = Some(code);
            st.closed = true;
            let _ = self.cmd_tx.send(MuxCommand::Consumed {
                id: self.id,
                bytes: st.release_credit(),
                stream_max: None,
            });
            let _ = self.cmd_tx.send(MuxCommand::Reset { id: self.id, code });
            self.wake.notify_one();
            if let Some(w) = st.read_waker.take() {
                w.wake();
            }
            if let Some(w) = st.write_waker.take() {
                w.wake();
            }
        }
    }
}

impl AsyncRead for TsubasaStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }

        let mut st = self.state.lock();

        // Drain any contiguous buffered bytes at `recv_next_offset`.
        let mut total_read = 0usize;
        while buf.remaining() > 0 {
            // Discard any stale chunks strictly behind `recv_next_offset`.
            while let Some(&first_off) = st.recv_buf.keys().next() {
                if first_off < st.recv_next_offset {
                    let mut chunk = st.recv_buf.remove(&first_off).expect("present");
                    let end = first_off + chunk.len() as u64;
                    if end > st.recv_next_offset {
                        let skip = (st.recv_next_offset - first_off) as usize;
                        chunk = chunk.slice(skip..);
                        let new_off = st.recv_next_offset;
                        match st.recv_buf.get(&new_off) {
                            Some(existing) if existing.len() >= chunk.len() => {}
                            _ => {
                                st.recv_buf.insert(new_off, chunk);
                            }
                        }
                    }
                } else {
                    break;
                }
            }

            let next_off = st.recv_next_offset;
            let Some(mut chunk) = st.recv_buf.remove(&next_off) else {
                break;
            };
            let take = chunk.len().min(buf.remaining());
            buf.put_slice(&chunk[..take]);
            st.recv_next_offset += take as u64;
            st.recv_consumed += take as u64;
            total_read += take;
            if take < chunk.len() {
                chunk = chunk.slice(take..);
                let new_off = st.recv_next_offset;
                st.recv_buf.insert(new_off, chunk);
            }
        }

        if total_read > 0 && st.credit_released {
            return Poll::Ready(Ok(()));
        }
        if total_read > 0 {
            // Update stream and connection receive flow-control windows.
            let new_stream_max = st.recv_consumed + st.recv_window_size;
            let threshold = (st.recv_window_size / 4).clamp(1, 64 * 1024);
            let stream_credit = if new_stream_max.saturating_sub(st.recv_window_sent) >= threshold {
                st.recv_window_sent = new_stream_max;
                Some(new_stream_max)
            } else {
                None
            };
            let _ = self.cmd_tx.send(MuxCommand::Consumed {
                id: self.id,
                bytes: total_read as u64,
                stream_max: stream_credit,
            });
            self.wake.notify_one();
            return Poll::Ready(Ok(()));
        }

        // A RESET after the FIN only stops our sending: what we received is complete.
        if let Some(fin_off) = st.recv_fin_offset
            && st.recv_next_offset >= fin_off
        {
            return Poll::Ready(Ok(())); // EOF
        }

        if let Some(code) = st.reset_code {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::ConnectionReset,
                format!("tsubasa stream reset by peer (code {code})"),
            )));
        }

        if st.closed {
            return Poll::Ready(Ok(()));
        }

        st.read_waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl AsyncWrite for TsubasaStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }

        let mut st = self.state.lock();
        if let Some(code) = st.reset_code {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::ConnectionReset,
                format!("tsubasa stream reset (code {code})"),
            )));
        }
        if st.closed || st.send_fin_sent {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "tsubasa stream closed for writing",
            )));
        }

        let stream_avail = st.send_max_data.saturating_sub(st.send_next_offset);
        if stream_avail == 0 {
            st.write_waker = Some(cx.waker().clone());
            return Poll::Pending;
        }

        let want = buf
            .len()
            .min(self.chunk.load(Ordering::Relaxed))
            .min(usize::try_from(stream_avail).unwrap_or(usize::MAX));

        let granted = self.conn_window.try_reserve(want as u64, cx.waker());
        if granted == 0 {
            st.write_waker = Some(cx.waker().clone()); // for a RESET
            return Poll::Pending;
        }

        let n = granted as usize;
        let offset = st.send_next_offset;
        st.send_next_offset += granted;
        let payload = Bytes::copy_from_slice(&buf[..n]);

        if self
            .cmd_tx
            .send(MuxCommand::StreamData {
                id: self.id,
                offset,
                data: payload,
                fin: false,
            })
            .is_err()
        {
            st.closed = true;
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "tsubasa mux closed",
            )));
        }
        self.wake.notify_one();

        Poll::Ready(Ok(n))
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let mut st = self.state.lock();
        if !st.send_fin_sent && !st.closed {
            st.send_fin_sent = true;
            let offset = st.send_next_offset;
            let _ = self.cmd_tx.send(MuxCommand::StreamData {
                id: self.id,
                offset,
                data: Bytes::new(),
                fin: true,
            });
            self.wake.notify_one();
        }
        Poll::Ready(Ok(()))
    }
}

impl Drop for TsubasaStream {
    fn drop(&mut self) {
        let mut st = self.state.lock();
        if !st.send_fin_sent && !st.closed && st.reset_code.is_none() {
            st.send_fin_sent = true;
            let offset = st.send_next_offset;
            let _ = self.cmd_tx.send(MuxCommand::StreamData {
                id: self.id,
                offset,
                data: Bytes::new(),
                fin: true,
            });
        }
        st.recv_buf.clear();
        if !st.credit_released {
            let bytes = st.release_credit();
            // A peer stopped by the stream window must move again to learn that nobody reads.
            let stream_max = st
                .recv_fin_offset
                .is_none()
                .then(|| st.recv_high.saturating_add(st.recv_window_size));
            let _ = self.cmd_tx.send(MuxCommand::Consumed {
                id: self.id,
                bytes,
                stream_max,
            });
        }
        self.wake.notify_one();
    }
}
