//! Shared protocol error types and packet-send helpers.

use std::future::Future;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;

pub use honk_adapter::{FrameInterrupted, PacketRejection, TunnelUnsupported};

mod dial;
pub use dial::*;

/// A proxy's explicit failure to open the requested target, not its carrier.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct TargetFailure(#[source] pub anyhow::Error);

/// A failure of the shared proxy carrier or its protocol, not one target.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct NodeFailure(#[source] pub anyhow::Error);

/// Walk one step down an error chain, unwrapping `io::Error::get_ref()`,
/// `Arc<io::Error>`, and `h2::Error::get_io()` which `Error::source()` skips.
pub fn next_cause<'a>(
    error: &'a (dyn std::error::Error + 'static),
) -> Option<&'a (dyn std::error::Error + 'static)> {
    if let Some(io_err) = error.downcast_ref::<io::Error>()
        && let Some(source) = io_err.get_ref()
    {
        return Some(source);
    }
    if let Some(arc_io) = error.downcast_ref::<Arc<io::Error>>() {
        return Some(arc_io.as_ref());
    }
    // h2::Error::source() skips its underlying I/O error; inspect get_io() directly.
    if let Some(h2_err) = error.downcast_ref::<h2::Error>()
        && let Some(source) = h2_err.get_io()
    {
        return Some(source);
    }
    error.source()
}

/// Find the first cause of type `T` along an error chain.
pub fn find_cause<'a, T: std::error::Error + 'static>(
    mut error: &'a (dyn std::error::Error + 'static),
) -> Option<&'a T> {
    loop {
        if let Some(cause) = error.downcast_ref::<T>() {
            return Some(cause);
        }
        error = next_cause(error)?;
    }
}

/// Recover local refusal details without losing them through error wrappers.
pub fn packet_rejection(error: &anyhow::Error) -> Option<PacketRejection> {
    find_cause::<PacketRejection>(error.as_ref()).copied()
}

/// Recover a typed packet rejection retained inside an I/O error chain.
pub fn io_packet_rejection(error: &io::Error) -> Option<PacketRejection> {
    find_cause::<PacketRejection>(error).copied()
}

/// Whether an error contains a terminal, health-neutral local refusal.
pub fn is_packet_rejection(error: &anyhow::Error) -> bool {
    packet_rejection(error).is_some()
}

#[cfg(unix)]
const EMSGSIZE_OS_CODE: i32 = libc::EMSGSIZE;
#[cfg(windows)]
const EMSGSIZE_OS_CODE: i32 = 10040; // WSAEMSGSIZE

#[cfg(unix)]
const ENOBUFS_OS_CODE: i32 = libc::ENOBUFS;
#[cfg(windows)]
const ENOBUFS_OS_CODE: i32 = 10055; // WSAENOBUFS

/// Coarse classification for packet-send failures shared with the control plane.
///
/// Congestion is deliberately separate from a dead tunnel: dropping one UDP
/// packet under backpressure must not demote an otherwise live outbound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketErrorClass {
    Congestion,
    Rejected,
    ConnectionDead,
    Other,
}

/// Classify an error returned by a [`honk_adapter::PacketTransport`] operation.
pub fn packet_error_class(error: &io::Error) -> PacketErrorClass {
    if io_packet_rejection(error).is_some() {
        return PacketErrorClass::Rejected;
    }
    if matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    ) || error.raw_os_error() == Some(ENOBUFS_OS_CODE)
    {
        return PacketErrorClass::Congestion;
    }

    if let Some(quic_error) = find_cause::<quinn::SendDatagramError>(error) {
        return match quic_error {
            quinn::SendDatagramError::ConnectionLost(_) => PacketErrorClass::ConnectionDead,
            quinn::SendDatagramError::TooLarge => PacketErrorClass::Congestion,
            quinn::SendDatagramError::UnsupportedByPeer | quinn::SendDatagramError::Disabled => {
                PacketErrorClass::Other
            }
        };
    }

    if matches!(
        error.kind(),
        io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::BrokenPipe
            | io::ErrorKind::UnexpectedEof
            | io::ErrorKind::NotConnected
            | io::ErrorKind::ConnectionRefused
            | io::ErrorKind::NetworkUnreachable
            | io::ErrorKind::HostUnreachable
            | io::ErrorKind::AddrNotAvailable
    ) {
        PacketErrorClass::ConnectionDead
    } else {
        PacketErrorClass::Other
    }
}

/// A datagram the native UDP send refuses as too large is a local size refusal
/// that must not end a shared association or demote the node.
pub fn send_size_refusal(error: io::Error) -> io::Error {
    if error.raw_os_error() == Some(EMSGSIZE_OS_CODE) {
        PacketRejection::InvalidSize.into()
    } else {
        error
    }
}

/// Wrap a proxy-owned QUIC `ConnectionError` inside an `io::Error` in
/// [`NodeFailure`] if it is not already marked as one.
pub fn quic_carrier_io_error(error: io::Error) -> io::Error {
    if find_cause::<NodeFailure>(&error).is_none()
        && find_cause::<quinn::ConnectionError>(&error).is_some()
    {
        io::Error::new(error.kind(), NodeFailure(error.into()))
    } else {
        error
    }
}

/// A single send owns `admitted`. After the backend takes custody, poll the
/// same future through its acknowledgement even if the selection changes.
pub async fn send_with_admission_check(
    send: impl Future<Output = io::Result<()>>,
    admitted: &AtomicBool,
    current: &(dyn Fn() -> bool + Send + Sync),
) -> io::Result<()> {
    let mut send = std::pin::pin!(send);
    std::future::poll_fn(|cx| {
        if !admitted.load(Ordering::Acquire) && !current() {
            return Poll::Ready(Err(PacketRejection::Cancelled.into()));
        }
        send.as_mut().poll(cx)
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::pin::Pin;
    use std::task::Context;

    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

    use super::*;

    struct RejectingIo(PacketRejection);

    impl AsyncRead for RejectingIo {
        fn poll_read(
            self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            _buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            Poll::Ready(Err(self.0.into()))
        }
    }

    impl AsyncWrite for RejectingIo {
        fn poll_write(
            self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            _buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            Poll::Ready(Err(self.0.into()))
        }

        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Err(self.0.into()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Err(self.0.into()))
        }
    }

    #[tokio::test]
    async fn packet_rejection_unwraps_h2_io_error() {
        let Err(h2_err) = h2::client::handshake(RejectingIo(PacketRejection::Cancelled)).await
        else {
            panic!("rejecting I/O must fail h2 handshake");
        };
        assert!(h2_err.is_io(), "expected h2 I/O error, got {h2_err}");
        let err = anyhow::Error::new(h2_err).context("DoH handshake");
        assert_eq!(packet_rejection(&err), Some(PacketRejection::Cancelled));
        assert!(is_packet_rejection(&err));
    }

    #[test]
    fn packet_error_class_distinguishes_rejection_congestion_and_dead() {
        assert_eq!(
            packet_error_class(&PacketRejection::InvalidSize.into()),
            PacketErrorClass::Rejected
        );
        assert_eq!(
            packet_error_class(&io::Error::from(io::ErrorKind::WouldBlock)),
            PacketErrorClass::Congestion
        );
        assert_eq!(
            packet_error_class(&io::Error::from_raw_os_error(ENOBUFS_OS_CODE)),
            PacketErrorClass::Congestion
        );
        assert_eq!(
            packet_error_class(&io::Error::from(io::ErrorKind::BrokenPipe)),
            PacketErrorClass::ConnectionDead
        );
        assert_eq!(
            packet_error_class(&io::Error::other("opaque")),
            PacketErrorClass::Other
        );
    }
}
