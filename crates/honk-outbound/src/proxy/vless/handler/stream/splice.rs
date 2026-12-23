//! Vision splice handle lending the raw TCP socket once both directions are Direct.

use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};

use honk_transport::transport_quality::RawObserver;
use honk_transport::transport_quality::tcp::ObservedTcp;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

use crate::proxy::ProxyStream;

use super::header::ResponseHeaderStrip;
use super::vision::VisionStream;
#[cfg(test)]
use super::vision::{VisionState, WriteState};

type VisionTls = VisionStream<ResponseHeaderStrip<honk_transport::tls::TlsStream<ObservedTcp>>>;
type VisionFastTls =
    VisionStream<ResponseHeaderStrip<honk_transport::tls::FastTlsStream<ObservedTcp>>>;

#[derive(Debug)]
enum VisionSpliceStream {
    Tls(Box<VisionTls>),
    FastTls(Box<VisionFastTls>),
}

impl VisionSpliceStream {
    fn raw_ready(&self) -> bool {
        match self {
            Self::Tls(s) => s.raw_ready(),
            Self::FastTls(s) => s.raw_ready(),
        }
    }

    fn raw_parts(&mut self) -> Option<(&TcpStream, RawObserver<'_>)> {
        if !self.raw_ready() {
            return None;
        }
        Some(match self {
            Self::Tls(s) => s.inner.inner.get_mut().raw_parts(),
            Self::FastTls(s) => s.inner.inner.get_mut().raw_parts(),
        })
    }
}

/// An unencrypted Vision TLS/REALITY carrier whose TCP socket a relay may
/// borrow once both directions are Direct.
///
/// The whole Vision and TLS stack stays owned here while the socket is lent,
/// so a relay that cannot splice resumes through the same stream.
#[derive(Debug)]
pub struct VisionSplice {
    stream: VisionSpliceStream,
    ready: Arc<AtomicBool>,
}

impl VisionSplice {
    pub(in crate::proxy) fn is_vision_splice_stream(stream: &dyn std::any::Any) -> bool {
        stream.is::<VisionTls>() || stream.is::<VisionFastTls>()
    }

    /// Returns the carrier as a [`VisionSplice`] when it is an unencrypted
    /// Vision TLS/REALITY stream owned by nothing else.
    pub fn from_proxy_stream(proxy: ProxyStream) -> Result<Self, ProxyStream> {
        // Vtable dispatch required — see `into_tcp_stream`.
        let stream = if (*proxy.stream).as_any().is::<VisionTls>() {
            VisionSpliceStream::Tls(
                proxy
                    .stream
                    .into_any()
                    .downcast::<VisionTls>()
                    .expect("VisionTls carrier type checked above"),
            )
        } else if (*proxy.stream).as_any().is::<VisionFastTls>() {
            VisionSpliceStream::FastTls(
                proxy
                    .stream
                    .into_any()
                    .downcast::<VisionFastTls>()
                    .expect("VisionFastTls carrier type checked above"),
            )
        } else {
            return Err(proxy);
        };
        Ok(Self {
            stream,
            ready: Arc::default(),
        })
    }

    /// Set after every I/O call that leaves [`Self::raw_parts`] available.
    pub fn ready_signal(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.ready)
    }

    /// Lends the raw socket and its pressure sampler while nothing is
    /// buffered above it in either direction. Vision must not be polled
    /// until the borrow ends.
    pub fn raw_parts(&mut self) -> Option<(&TcpStream, RawObserver<'_>)> {
        self.stream.raw_parts()
    }

    /// Which directions have switched to Direct: `(uplink, downlink)`.
    #[cfg(test)]
    pub(in crate::proxy::vless) fn direct_state(&self) -> (bool, bool) {
        match &self.stream {
            VisionSpliceStream::Tls(s) => (
                s.write == WriteState::Direct,
                matches!(s.state, VisionState::Direct),
            ),
            VisionSpliceStream::FastTls(s) => (
                s.write == WriteState::Direct,
                matches!(s.state, VisionState::Direct),
            ),
        }
    }

    fn publish<T>(&self, poll: Poll<T>) -> Poll<T> {
        self.ready.store(self.stream.raw_ready(), Ordering::Relaxed);
        poll
    }
}

impl AsyncRead for VisionSplice {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let poll = match &mut self.stream {
            VisionSpliceStream::Tls(s) => Pin::new(&mut **s).poll_read(cx, buf),
            VisionSpliceStream::FastTls(s) => Pin::new(&mut **s).poll_read(cx, buf),
        };
        self.publish(poll)
    }
}

impl AsyncWrite for VisionSplice {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let poll = match &mut self.stream {
            VisionSpliceStream::Tls(s) => Pin::new(&mut **s).poll_write(cx, buf),
            VisionSpliceStream::FastTls(s) => Pin::new(&mut **s).poll_write(cx, buf),
        };
        self.publish(poll)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let poll = match &mut self.stream {
            VisionSpliceStream::Tls(s) => Pin::new(&mut **s).poll_flush(cx),
            VisionSpliceStream::FastTls(s) => Pin::new(&mut **s).poll_flush(cx),
        };
        self.publish(poll)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let poll = match &mut self.stream {
            VisionSpliceStream::Tls(s) => Pin::new(&mut **s).poll_shutdown(cx),
            VisionSpliceStream::FastTls(s) => Pin::new(&mut **s).poll_shutdown(cx),
        };
        self.publish(poll)
    }
}
