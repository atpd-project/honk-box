//! XTLS Vision bidirectional framing state machine.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use bytes::{Buf, BufMut, BytesMut};
use honk_proto_vless::vision_tls::{InnerTls, Terminal};
use rand::{Rng as _, RngExt as _};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use super::DirectIo;

/// XTLS Vision framing in both directions.
///
/// Each direction switches independently: a downstream Direct command
/// changes only reads, and this side's own End or Direct frame changes only
/// writes. Bytes already accepted through Vision and the outer codec always
/// leave before the switched path carries anything.
#[derive(Debug)]
pub(in crate::proxy::vless::handler) struct VisionStream<S> {
    pub(super) inner: S,
    uuid: [u8; 16],
    inbox: BytesMut,
    pub(super) state: VisionState,
    inner_eof: bool,
    tls: InnerTls,
    pub(super) write: WriteState,
    /// Accepted uplink frame bytes the outer codec has not taken yet.
    outbox: BytesMut,
    /// Deferred read error saved when a batched `Raw` read already delivered bytes.
    pending_error: Option<io::Error>,
}

#[derive(Debug)]
pub(super) enum VisionState {
    Detect,
    Framed {
        content_remaining: usize,
        padding_remaining: usize,
        command: u8,
    },
    Raw,
    Direct,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WriteState {
    Padding,
    /// The terminal frame is queued; the switch happens once it has left.
    Draining {
        direct: bool,
    },
    Outer,
    Direct,
}

pub(in crate::proxy::vless::handler) const VISION_COMMAND_END: u8 = Terminal::End as u8;
pub(in crate::proxy::vless::handler) const VISION_COMMAND_DIRECT: u8 = Terminal::Direct as u8;
/// UUID, command and both length fields, as Xray budgets its 8 KiB buffer.
const FRAME_OVERHEAD: usize = 21;
const FRAME_LIMIT: usize = 8192;

/// The VLESS request followed by Vision's first frame.
///
/// Xray's client sends an empty long-padded frame when no payload is ready,
/// so the request length never appears on its own.
pub(super) fn vision_request(header: &[u8], uuid: [u8; 16]) -> BytesMut {
    // An empty long-padded frame is at most 5 + 1399 bytes.
    let mut request = BytesMut::with_capacity(header.len() + uuid.len() + 1404);
    request.extend_from_slice(header);
    request.extend_from_slice(&uuid);
    encode_frame(&mut request, Terminal::Continue, &[], true);
    request
}

/// Appends one Vision frame with Xray's default `testseed` padding.
pub(super) fn encode_frame(
    out: &mut BytesMut,
    terminal: Terminal,
    content: &[u8],
    long_padding: bool,
) {
    let mut rng = rand::rng();
    let padding = if long_padding && content.len() < 900 {
        rng.random_range(0..500) + 900 - content.len()
    } else {
        rng.random_range(0..256)
    }
    .min(FRAME_LIMIT - FRAME_OVERHEAD - content.len());
    out.reserve(5 + content.len() + padding);
    out.put_u8(terminal as u8);
    out.put_u16(content.len() as u16);
    out.put_u16(padding as u16);
    out.put_slice(content);
    if padding > 0 {
        let pad_start = out.len();
        out.resize(pad_start + padding, 0);
        rng.fill_bytes(&mut out[pad_start..]);
    }
}

impl<S> VisionStream<S> {
    /// Wraps a stream for Vision framing. [`start`] writes the request and
    /// first Vision frame, including the UUID prefix, before calling this.
    pub(in crate::proxy::vless::handler) fn new(inner: S, uuid: [u8; 16]) -> Self {
        Self {
            inner,
            uuid,
            inbox: BytesMut::new(),
            state: VisionState::Detect,
            inner_eof: false,
            tls: InnerTls::default(),
            write: WriteState::Padding,
            outbox: BytesMut::new(),
            pending_error: None,
        }
    }
}

impl<S: DirectIo> VisionStream<S> {
    /// Both directions are Direct and nothing waits in Vision or the codec,
    /// so the raw socket alone carries the rest of the connection.
    pub(super) fn raw_ready(&self) -> bool {
        self.write == WriteState::Direct
            && matches!(self.state, VisionState::Direct)
            && self.inbox.is_empty()
            && !self.inner_eof
            && !self.inner.has_buffered_input()
    }
}

impl<S: AsyncWrite + DirectIo + Unpin> VisionStream<S> {
    /// Hands queued frame bytes to the outer codec, then completes a pending
    /// End or Direct switch.
    fn poll_drain(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        while !self.outbox.is_empty() {
            let written = ready!(Pin::new(&mut self.inner).poll_write(cx, &self.outbox))?;
            if written == 0 {
                return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
            }
            self.outbox.advance(written);
        }
        let WriteState::Draining { direct } = self.write else {
            return Poll::Ready(Ok(()));
        };
        if direct {
            // The peer switches its reader after this frame: every outer
            // byte must precede the first raw one.
            ready!(Pin::new(&mut self.inner).poll_flush(cx))?;
            self.inner.seal_outer_write()?;
            self.write = WriteState::Direct;
        } else {
            self.write = WriteState::Outer;
        }
        self.outbox = BytesMut::new();
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncWrite + DirectIo + Unpin> AsyncWrite for VisionStream<S> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        match this.write {
            WriteState::Outer => return Pin::new(&mut this.inner).poll_write(cx, buf),
            WriteState::Direct => return Pin::new(&mut this.inner).poll_direct_write(cx, buf),
            WriteState::Padding | WriteState::Draining { .. } => {}
        }
        ready!(this.poll_drain(cx))?;
        match this.write {
            WriteState::Outer => Pin::new(&mut this.inner).poll_write(cx, buf),
            WriteState::Direct => Pin::new(&mut this.inner).poll_direct_write(cx, buf),
            WriteState::Padding | WriteState::Draining { .. } if buf.is_empty() => {
                Poll::Ready(Ok(0))
            }
            WriteState::Padding | WriteState::Draining { .. } => {
                let frame = this.tls.plan_uplink(buf, S::DIRECT_WRITE);
                encode_frame(
                    &mut this.outbox,
                    frame.terminal,
                    &buf[..frame.take],
                    frame.long_padding,
                );
                if frame.terminal != Terminal::Continue {
                    this.write = WriteState::Draining {
                        direct: frame.terminal == Terminal::Direct,
                    };
                }
                // The frame is accepted either way; a Pending drain resumes
                // on the next write or flush.
                if let Poll::Ready(Err(error)) = this.poll_drain(cx) {
                    return Poll::Ready(Err(error));
                }
                Poll::Ready(Ok(frame.take))
            }
        }
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if this.write == WriteState::Outer {
            return Pin::new(&mut this.inner).poll_write_vectored(cx, bufs);
        }
        let first = bufs
            .iter()
            .find(|b| !b.is_empty())
            .map_or(&[][..], |b| &**b);
        Pin::new(this).poll_write(cx, first)
    }

    fn is_write_vectored(&self) -> bool {
        self.write == WriteState::Outer && self.inner.is_write_vectored()
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if !matches!(this.write, WriteState::Outer | WriteState::Direct) {
            ready!(this.poll_drain(cx))?;
        }
        Pin::new(&mut this.inner).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        ready!(this.poll_drain(cx))?;
        match this.write {
            // The outer session no longer owns the uplink: close_notify
            // would reach the target as payload.
            WriteState::Direct => Pin::new(&mut this.inner).poll_direct_shutdown(cx),
            _ => Pin::new(&mut this.inner).poll_shutdown(cx),
        }
    }
}

impl<S: AsyncRead + DirectIo + Unpin> AsyncRead for VisionStream<S> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if matches!(this.state, VisionState::Raw)
            && this.inbox.is_empty()
            && this.pending_error.is_none()
            && !this.tls.needs_downlink()
        {
            let start = buf.filled().len();
            ready!(Pin::new(&mut this.inner).poll_read(cx, buf))?;
            // One TLS read yields one record; drain records already buffered
            // above the socket so the relay writes them in one piece.
            while buf.filled().len() > start
                && buf.remaining() > 0
                && this.inner.has_buffered_input()
            {
                let before = buf.filled().len();
                match Pin::new(&mut this.inner).poll_read(cx, buf) {
                    Poll::Ready(Ok(())) if buf.filled().len() > before => {}
                    Poll::Ready(Err(err)) => {
                        this.pending_error = Some(err);
                        break;
                    }
                    _ => break,
                }
            }
            return Poll::Ready(Ok(()));
        }
        let start = buf.filled().len();
        let poll = Pin::new(&mut *this).poll_unpadded(cx, buf);
        if let Poll::Ready(Ok(())) = poll
            && this.tls.needs_downlink()
        {
            this.tls.observe_downlink(&buf.filled()[start..]);
        }
        poll
    }
}

impl<S: AsyncRead + DirectIo + Unpin> VisionStream<S> {
    fn poll_unpadded(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        let initial_filled = buf.filled().len();

        loop {
            let needs_inner_read = {
                let this = &mut *self;
                let state = std::mem::replace(&mut this.state, VisionState::Failed);
                match state {
                    VisionState::Detect => {
                        if this.inbox.len() < 21 {
                            if this.inner_eof {
                                this.state = VisionState::Raw;
                                continue;
                            }
                            this.state = VisionState::Detect;
                            true
                        } else if this.inbox[..16] == this.uuid {
                            this.inbox.advance(16);
                            this.state = VisionState::Framed {
                                content_remaining: 0,
                                padding_remaining: 0,
                                command: 0,
                            };
                            continue;
                        } else {
                            this.state = VisionState::Raw;
                            continue;
                        }
                    }
                    VisionState::Framed {
                        mut content_remaining,
                        mut padding_remaining,
                        command,
                    } => {
                        if content_remaining > 0 {
                            let count =
                                content_remaining.min(this.inbox.len()).min(buf.remaining());
                            if count > 0 {
                                buf.put_slice(&this.inbox[..count]);
                                this.inbox.advance(count);
                                content_remaining -= count;
                            }
                            this.state = VisionState::Framed {
                                content_remaining,
                                padding_remaining,
                                command,
                            };
                            if buf.remaining() == 0 {
                                return Poll::Ready(Ok(()));
                            }
                            if content_remaining == 0 {
                                continue;
                            }
                            if this.inner_eof || buf.filled().len() > initial_filled {
                                return Poll::Ready(Ok(()));
                            }
                            true
                        } else if padding_remaining > 0 {
                            let count = padding_remaining.min(this.inbox.len());
                            this.inbox.advance(count);
                            padding_remaining -= count;
                            this.state = VisionState::Framed {
                                content_remaining,
                                padding_remaining,
                                command,
                            };
                            if padding_remaining == 0 {
                                continue;
                            }
                            if this.inner_eof || buf.filled().len() > initial_filled {
                                return Poll::Ready(Ok(()));
                            }
                            true
                        } else {
                            match command {
                                VISION_COMMAND_END => {
                                    this.inner.on_downlink_outer();
                                    this.state = VisionState::Raw;
                                    continue;
                                }
                                VISION_COMMAND_DIRECT => {
                                    this.state = VisionState::Direct;
                                    continue;
                                }
                                0 => {
                                    if this.inbox.len() < 5 {
                                        this.state = VisionState::Framed {
                                            content_remaining,
                                            padding_remaining,
                                            command,
                                        };
                                        if this.inner_eof || buf.filled().len() > initial_filled {
                                            return Poll::Ready(Ok(()));
                                        }
                                        true
                                    } else {
                                        let command = this.inbox[0];
                                        let content_remaining =
                                            u16::from_be_bytes([this.inbox[1], this.inbox[2]])
                                                as usize;
                                        let padding_remaining =
                                            u16::from_be_bytes([this.inbox[3], this.inbox[4]])
                                                as usize;
                                        this.inbox.advance(5);
                                        this.state = VisionState::Framed {
                                            content_remaining,
                                            padding_remaining,
                                            command,
                                        };
                                        continue;
                                    }
                                }
                                _ => {
                                    this.state = VisionState::Failed;
                                    if buf.filled().len() > initial_filled {
                                        return Poll::Ready(Ok(()));
                                    }
                                    continue;
                                }
                            }
                        }
                    }
                    VisionState::Raw => {
                        this.state = VisionState::Raw;
                        if !this.inbox.is_empty() {
                            let count = this.inbox.len().min(buf.remaining());
                            buf.put_slice(&this.inbox[..count]);
                            this.inbox.advance(count);
                            return Poll::Ready(Ok(()));
                        }
                        if buf.filled().len() > initial_filled {
                            return Poll::Ready(Ok(()));
                        }
                        if let Some(err) = this.pending_error.take() {
                            return Poll::Ready(Err(err));
                        }
                        loop {
                            if buf.remaining() == 0 {
                                return Poll::Ready(Ok(()));
                            }
                            let before = buf.filled().len();
                            match Pin::new(&mut this.inner).poll_read(cx, buf) {
                                Poll::Ready(Ok(())) => {
                                    if buf.filled().len() == before {
                                        return Poll::Ready(Ok(()));
                                    }
                                }
                                Poll::Ready(Err(err)) => {
                                    if buf.filled().len() > initial_filled {
                                        this.pending_error = Some(err);
                                        return Poll::Ready(Ok(()));
                                    }
                                    return Poll::Ready(Err(err));
                                }
                                Poll::Pending => {
                                    return if buf.filled().len() > initial_filled {
                                        Poll::Ready(Ok(()))
                                    } else {
                                        Poll::Pending
                                    };
                                }
                            }
                        }
                    }
                    VisionState::Direct => {
                        this.state = VisionState::Direct;
                        if !this.inbox.is_empty() {
                            let count = this.inbox.len().min(buf.remaining());
                            buf.put_slice(&this.inbox[..count]);
                            this.inbox.advance(count);
                            return Poll::Ready(Ok(()));
                        }
                        if buf.filled().len() > initial_filled {
                            return Poll::Ready(Ok(()));
                        }
                        if let Some(poll) = Pin::new(&mut this.inner).poll_direct_read(cx, buf) {
                            return poll;
                        }
                        this.state = VisionState::Raw;
                        continue;
                    }
                    VisionState::Failed => {
                        this.state = VisionState::Failed;
                        if buf.filled().len() > initial_filled {
                            return Poll::Ready(Ok(()));
                        }
                        return Poll::Ready(Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            crate::proxy::NodeFailure(anyhow::anyhow!(
                                "vision: unknown padding command"
                            )),
                        )));
                    }
                }
            };

            debug_assert!(needs_inner_read);
            let this = &mut *self;
            let old_len = this.inbox.len();
            this.inbox.resize(old_len + 8192, 0);
            let (poll, filled) = {
                let mut read_buf = ReadBuf::new(&mut this.inbox[old_len..]);
                let poll = Pin::new(&mut this.inner).poll_read(cx, &mut read_buf);
                (poll, read_buf.filled().len())
            };
            match poll {
                Poll::Pending => {
                    this.inbox.truncate(old_len);
                    return Poll::Pending;
                }
                Poll::Ready(Err(error)) => {
                    this.inbox.truncate(old_len);
                    return Poll::Ready(Err(error));
                }
                Poll::Ready(Ok(())) => {
                    this.inbox.truncate(old_len + filled);
                    if filled == 0 {
                        this.inner_eof = true;
                    }
                }
            }
        }
    }
}
