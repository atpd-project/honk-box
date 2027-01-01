//! Shared protocol error types and packet-send helpers.

use std::future::Future;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;

use honk_adapter::PacketRejection;

/// A proxy's explicit failure to open the requested target, not its carrier.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct TargetFailure(#[source] pub anyhow::Error);

/// A failure of the shared proxy carrier or its protocol, not one target.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct NodeFailure(#[source] pub anyhow::Error);

fn find_packet_rejection(
    mut source: Option<&(dyn std::error::Error + 'static)>,
) -> Option<PacketRejection> {
    while let Some(current) = source {
        if let Some(rejection) = current.downcast_ref::<PacketRejection>() {
            return Some(*rejection);
        }
        if let Some(io_err) = current.downcast_ref::<io::Error>()
            && let Some(inner) = io_err.get_ref()
        {
            source = Some(inner);
            continue;
        }
        if let Some(arc_io) = current.downcast_ref::<std::sync::Arc<io::Error>>() {
            source = Some(arc_io.as_ref());
            continue;
        }
        // h2::Error::source() skips its underlying I/O error; inspect get_io() directly.
        if let Some(h2_err) = current.downcast_ref::<h2::Error>()
            && let Some(inner) = h2_err.get_io()
        {
            source = Some(inner);
            continue;
        }
        source = current.source();
    }
    None
}

/// Recover local refusal details without losing them through error wrappers.
pub fn packet_rejection(error: &anyhow::Error) -> Option<PacketRejection> {
    find_packet_rejection(Some(error.as_ref()))
}

/// Whether an error contains a terminal, health-neutral local refusal.
pub fn is_packet_rejection(error: &anyhow::Error) -> bool {
    packet_rejection(error).is_some()
}

#[cfg(unix)]
const EMSGSIZE_OS_CODE: i32 = libc::EMSGSIZE;
#[cfg(windows)]
const EMSGSIZE_OS_CODE: i32 = 10040; // WSAEMSGSIZE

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
    fn has_cause<T: std::error::Error + 'static>(
        mut error: &(dyn std::error::Error + 'static),
    ) -> bool {
        loop {
            if error.is::<T>() {
                return true;
            }
            if let Some(io_err) = error.downcast_ref::<io::Error>()
                && let Some(source) = io_err.get_ref()
            {
                error = source;
                continue;
            }
            let Some(source) = error.source() else {
                return false;
            };
            error = source;
        }
    }
    if !has_cause::<NodeFailure>(&error) && has_cause::<quinn::ConnectionError>(&error) {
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
}
