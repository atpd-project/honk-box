//! Direct-I/O adapters used by XTLS Vision once padding terminates.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use honk_transport::transport_quality::tcp::ObservedTcp;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::proxy::AsyncReadWrite;
use crate::proxy::vless::encryption::EncryptedStream;

/// Paths a Vision Direct command selects for one direction.
///
/// Reads return `None` to keep the ordinary outer stream. The concrete TLS
/// impl switches to the raw TCP socket under the TLS session. EncryptedStream
/// bypasses only AEAD and keeps its ordinary boxed outer stream.
pub(in crate::proxy::vless::handler) trait DirectIo {
    /// Without Direct writes the uplink ends padding with End, never Direct.
    const DIRECT_WRITE: bool = false;

    fn poll_direct_read(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        _buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        None
    }

    fn poll_direct_write(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        _buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Poll::Ready(Err(no_direct_writer()))
    }

    fn poll_direct_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Err(no_direct_writer()))
    }

    /// Keeps the outer codec from emitting anything once the uplink is Direct.
    /// An error means the uplink must not send raw bytes.
    fn seal_outer_write(&mut self) -> io::Result<()> {
        Ok(())
    }

    /// The downlink ended padding without Direct, so every later byte is an
    /// outer record and reads may batch. The uplink ending says nothing about
    /// the downlink, which may still go Direct.
    fn on_downlink_outer(&mut self) {}

    /// Bytes buffered above the raw socket: decoded plaintext or read-ahead.
    fn has_buffered_input(&self) -> bool {
        false
    }
}

fn no_direct_writer() -> io::Error {
    io::Error::other("Vision Direct write without a direct writer")
}

impl DirectIo for ObservedTcp {
    fn poll_direct_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        Some(AsyncRead::poll_read(self, cx, buf))
    }
}

impl<S: Send, T: Send> DirectIo for crate::proxy::RuntimeOwnedIo<S, T> {}

// Vision admits only the record-layer variant, which carries raw bytes itself
// once a direction is Direct.
impl DirectIo for honk_transport::tls::FastTlsStream<ObservedTcp> {
    const DIRECT_WRITE: bool = true;

    fn poll_direct_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        self.enable_direct_rx();
        Some(AsyncRead::poll_read(self, cx, buf))
    }

    fn poll_direct_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        AsyncWrite::poll_write(self, cx, buf)
    }

    fn poll_direct_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        AsyncWrite::poll_shutdown(self, cx)
    }

    fn seal_outer_write(&mut self) -> io::Result<()> {
        if self.enable_direct_tx() {
            Ok(())
        } else {
            Err(io::Error::other(
                "outer TLS stream cannot switch to Vision Direct",
            ))
        }
    }

    fn on_downlink_outer(&mut self) {
        self.set_one_record_per_read(false);
    }

    fn has_buffered_input(&self) -> bool {
        honk_transport::tls::FastTlsStream::has_buffered_input(self)
    }
}

impl DirectIo for honk_transport::tls::TlsStream<ObservedTcp> {
    const DIRECT_WRITE: bool = true;

    fn poll_direct_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        // Read-ahead bytes past the last record are raw; ObservedTcp serves them first.
        if self.ssl().pending() > 0 {
            return Some(AsyncRead::poll_read(self, cx, buf));
        }
        Some(Pin::new(&mut **self.get_mut().get_mut()).poll_read(cx, buf))
    }

    fn poll_direct_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut **self.get_mut().get_mut()).poll_write(cx, buf)
    }

    fn poll_direct_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut **self.get_mut().get_mut()).poll_shutdown(cx)
    }

    // Reads may still dispatch a fatal alert or flush a queued KeyUpdate
    // acknowledgement; marking the write half closed makes BoringSSL drop
    // both instead of writing a TLS record into the raw uplink. It sends no
    // close_notify and leaves the read half working.
    fn seal_outer_write(&mut self) -> io::Result<()> {
        use foreign_types::ForeignTypeRef as _;

        let ssl = self.ssl_mut().as_ptr();
        unsafe {
            boring_sys::SSL_set_shutdown(
                ssl,
                boring_sys::SSL_get_shutdown(ssl) | boring_sys::SSL_SENT_SHUTDOWN,
            );
        }
        Ok(())
    }

    fn has_buffered_input(&self) -> bool {
        self.ssl().pending() > 0 || self.get_ref().has_read_ahead()
    }
}

// Do not delegate into the boxed inner transport: Encryption Direct retains it.
impl DirectIo for EncryptedStream {
    const DIRECT_WRITE: bool = true;

    fn poll_direct_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        Some(self.get_mut().poll_direct_read(cx, buf))
    }

    fn poll_direct_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().poll_direct_write(cx, buf)
    }

    fn poll_direct_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        AsyncWrite::poll_shutdown(self, cx)
    }

    fn has_buffered_input(&self) -> bool {
        self.has_buffered_plaintext()
    }
}

impl DirectIo for honk_transport::tls::TlsBatchStream {}

impl DirectIo for Box<dyn AsyncReadWrite> {}
