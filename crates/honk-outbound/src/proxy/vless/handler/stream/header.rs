//! Lazy VLESS response-header stripping and plain-TCP unwrap helpers.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use honk_transport::transport_quality::tcp::ObservedTcp;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

use crate::proxy::AsyncReadWrite;

use super::DirectIo;

/// Real servers emit the response prefix with the target's first downstream
/// bytes. Stripping it on the first read avoids deadlocking targets that wait
/// for client data before responding.
#[derive(Debug)]
pub(in crate::proxy::vless::handler) struct ResponseHeaderStrip<S> {
    pub(super) inner: S,
    state: StripState,
    pending_header: Option<Vec<u8>>,
    pending_header_offset: usize,
    pending_header_unflushed: bool,
}

#[derive(Debug)]
enum StripState {
    Header { filled: usize, buf: [u8; 2] },
    Addon { remaining: usize },
    Body,
}

impl<S> ResponseHeaderStrip<S> {
    fn is_handshake_complete(&self) -> bool {
        self.pending_header.is_none()
            && !self.pending_header_unflushed
            && matches!(self.state, StripState::Body)
    }

    pub(in crate::proxy::vless::handler) fn new(inner: S) -> Self {
        Self {
            inner,
            state: StripState::Header {
                filled: 0,
                buf: [0; 2],
            },
            pending_header: None,
            pending_header_offset: 0,
            pending_header_unflushed: false,
        }
    }

    pub(in crate::proxy::vless::handler) fn with_request_header(inner: S, header: Vec<u8>) -> Self {
        let pending_header = (!header.is_empty()).then_some(header);
        Self {
            inner,
            state: StripState::Header {
                filled: 0,
                buf: [0; 2],
            },
            pending_header,
            pending_header_offset: 0,
            pending_header_unflushed: false,
        }
    }
}

impl<S: AsyncWrite + Unpin> ResponseHeaderStrip<S> {
    fn poll_flush_pending_header(
        &mut self,
        cx: &mut Context<'_>,
        flush_inner: bool,
    ) -> Poll<io::Result<()>> {
        if let Some(header) = self.pending_header.as_deref() {
            while self.pending_header_offset < header.len() {
                let slice = &header[self.pending_header_offset..];
                let n = ready!(Pin::new(&mut self.inner).poll_write(cx, slice))?;
                if n == 0 {
                    return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
                }
                self.pending_header_offset += n;
            }
            self.pending_header = None;
            self.pending_header_offset = 0;
            self.pending_header_unflushed = flush_inner;
        }
        if self.pending_header_unflushed {
            ready!(Pin::new(&mut self.inner).poll_flush(cx))?;
            self.pending_header_unflushed = false;
        }
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for ResponseHeaderStrip<S> {
    #[inline]
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        ready!(this.poll_flush_pending_header(cx, true))?;
        let Self { inner, state, .. } = this;
        loop {
            match state {
                StripState::Header { filled, buf: hdr } => {
                    while *filled < 2 {
                        let mut rb = ReadBuf::new(&mut hdr[*filled..]);
                        match Pin::new(&mut *inner).poll_read(cx, &mut rb) {
                            Poll::Pending => return Poll::Pending,
                            Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
                            Poll::Ready(Ok(())) => {
                                if rb.filled().is_empty() {
                                    return Poll::Ready(Ok(()));
                                }
                                *filled += rb.filled().len();
                            }
                        }
                    }
                    let [version, addon_len] = *hdr;
                    if version != 0 {
                        return Poll::Ready(Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            crate::proxy::NodeFailure(anyhow::anyhow!(
                                "VLESS: server rejected request (code 0x{version:02x})"
                            )),
                        )));
                    }
                    *state = if addon_len > 0 {
                        StripState::Addon {
                            remaining: addon_len as usize,
                        }
                    } else {
                        StripState::Body
                    };
                }
                StripState::Addon { remaining } => {
                    let mut scratch = [0u8; 256];
                    let count = (*remaining).min(scratch.len());
                    let mut rb = ReadBuf::new(&mut scratch[..count]);
                    match Pin::new(&mut *inner).poll_read(cx, &mut rb) {
                        Poll::Pending => return Poll::Pending,
                        Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
                        Poll::Ready(Ok(())) => {
                            if rb.filled().is_empty() {
                                return Poll::Ready(Ok(()));
                            }
                            *remaining -= rb.filled().len();
                            if *remaining == 0 {
                                *state = StripState::Body;
                            }
                        }
                    }
                }
                StripState::Body => return Pin::new(&mut *inner).poll_read(cx, buf),
            }
        }
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for ResponseHeaderStrip<S> {
    #[inline]
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = &mut *self;
        if this.pending_header_unflushed {
            ready!(Pin::new(&mut this.inner).poll_flush(cx))?;
            this.pending_header_unflushed = false;
        }
        if !buf.is_empty() {
            while let Some(header) = this.pending_header.as_deref() {
                let rem = &header[this.pending_header_offset..];
                let rem_len = rem.len();
                let take = buf.len().min(16 * 1024 - rem_len.min(16 * 1024));
                let mut combined = Vec::with_capacity(rem_len + take);
                combined.extend_from_slice(rem);
                combined.extend_from_slice(&buf[..take]);
                let n = ready!(Pin::new(&mut this.inner).poll_write(cx, &combined))?;
                if n == 0 {
                    return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
                }
                if n < rem_len {
                    this.pending_header_offset += n;
                    continue;
                }
                this.pending_header = None;
                this.pending_header_offset = 0;
                let payload_written = n - rem_len;
                if payload_written > 0 {
                    return Poll::Ready(Ok(payload_written));
                }
                break;
            }
        }
        Pin::new(&mut this.inner).poll_write(cx, buf)
    }

    #[inline]
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        ready!(this.poll_flush_pending_header(cx, false))?;
        Pin::new(&mut this.inner).poll_flush(cx)
    }

    #[inline]
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        ready!(this.poll_flush_pending_header(cx, false))?;
        Pin::new(&mut this.inner).poll_shutdown(cx)
    }

    #[inline]
    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        if self.pending_header.is_some() || self.pending_header_unflushed {
            let first: &[u8] = bufs
                .iter()
                .find(|slice| !slice.is_empty())
                .map_or(&[], std::ops::Deref::deref);
            return self.poll_write(cx, first);
        }
        Pin::new(&mut self.inner).poll_write_vectored(cx, bufs)
    }

    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.pending_header.is_none()
            && !self.pending_header_unflushed
            && self.inner.is_write_vectored()
    }
}

impl<S: DirectIo + Unpin> DirectIo for ResponseHeaderStrip<S> {
    const DIRECT_WRITE: bool = S::DIRECT_WRITE;

    fn poll_direct_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        Pin::new(&mut self.get_mut().inner).poll_direct_read(cx, buf)
    }

    fn poll_direct_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().inner).poll_direct_write(cx, buf)
    }

    fn poll_direct_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_direct_shutdown(cx)
    }

    fn seal_outer_write(&mut self) -> io::Result<()> {
        self.inner.seal_outer_write()
    }

    fn on_downlink_outer(&mut self) {
        self.inner.on_downlink_outer();
    }

    fn has_buffered_input(&self) -> bool {
        self.inner.has_buffered_input()
    }
}

type PlainVlessTcp = ResponseHeaderStrip<ObservedTcp>;
type PlainVlessOwnedTcp = ResponseHeaderStrip<
    crate::proxy::RuntimeOwnedIo<ObservedTcp, tokio::sync::OwnedSemaphorePermit>,
>;

pub(crate) fn is_plain_vless_tcp(stream: &dyn AsyncReadWrite) -> bool {
    let any = stream.as_any();
    any.is::<PlainVlessTcp>() || any.is::<PlainVlessOwnedTcp>()
}

pub(crate) fn try_unwrap_plain_vless_tcp(
    stream: Box<dyn AsyncReadWrite>,
) -> Result<(TcpStream, Option<crate::proxy::SpliceGuard>), Box<dyn AsyncReadWrite>> {
    if (*stream).as_any().is::<PlainVlessTcp>() {
        let strip = *stream
            .into_any()
            .downcast::<PlainVlessTcp>()
            .expect("checked PlainVlessTcp");
        if !strip.is_handshake_complete() {
            return Err(Box::new(strip));
        }
        let ResponseHeaderStrip {
            inner,
            state,
            pending_header,
            pending_header_offset,
            pending_header_unflushed,
        } = strip;
        return match inner.try_into_tcp() {
            Ok(tcp) => Ok((tcp, None)),
            Err(inner) => Err(Box::new(ResponseHeaderStrip {
                inner: *inner,
                state,
                pending_header,
                pending_header_offset,
                pending_header_unflushed,
            })),
        };
    }
    if (*stream).as_any().is::<PlainVlessOwnedTcp>() {
        let strip = *stream
            .into_any()
            .downcast::<PlainVlessOwnedTcp>()
            .expect("checked PlainVlessOwnedTcp");
        if !strip.is_handshake_complete() {
            return Err(Box::new(strip));
        }
        let ResponseHeaderStrip {
            inner,
            state,
            pending_header,
            pending_header_offset,
            pending_header_unflushed,
        } = strip;
        let (observed, permit) = inner.into_parts();
        return match observed.try_into_tcp() {
            Ok(tcp) => Ok((tcp, Some(Box::new(permit)))),
            Err(observed) => Err(Box::new(ResponseHeaderStrip {
                inner: crate::proxy::RuntimeOwnedIo::new(*observed, permit),
                state,
                pending_header,
                pending_header_offset,
                pending_header_unflushed,
            })),
        };
    }
    Err(stream)
}
