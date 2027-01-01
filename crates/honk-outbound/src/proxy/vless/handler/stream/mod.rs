//! Lazy VLESS response-header stripping and XTLS Vision framing.

mod direct_io;
mod header;
mod splice;
#[cfg(test)]
mod tests;
mod vision;

use std::io;

use tokio::io::AsyncWriteExt;

use crate::proxy::AsyncReadWrite;

pub(super) use direct_io::DirectIo;
pub(super) use header::ResponseHeaderStrip;
pub use splice::VisionSplice;
pub(super) use vision::VisionStream;
use vision::vision_request;
#[cfg(test)]
pub(super) use vision::{VISION_COMMAND_DIRECT, VISION_COMMAND_END};

/// Wraps `inner` for VLESS request/response framing. When `defer_header` is
/// true, plain streams defer the request header until the first write so header
/// and first payload share one outer record (and flush it on
/// read/flush/shutdown for server-first peers). UDP/UoT/mux streams and Vision
/// flows send the request eagerly.
pub(super) async fn start<S>(
    mut inner: S,
    header: &[u8],
    vision: Option<[u8; 16]>,
    defer_header: bool,
) -> io::Result<Box<dyn AsyncReadWrite>>
where
    S: AsyncReadWrite + DirectIo + 'static,
{
    let Some(uuid) = vision else {
        if defer_header {
            return Ok(Box::new(ResponseHeaderStrip::with_request_header(
                inner,
                header.to_vec(),
            )));
        }
        inner.write_all(header).await?;
        inner.flush().await?;
        return Ok(Box::new(ResponseHeaderStrip::new(inner)));
    };
    inner.write_all(&vision_request(header, uuid)).await?;
    inner.flush().await?;
    Ok(Box::new(VisionStream::new(
        ResponseHeaderStrip::new(inner),
        uuid,
    )))
}

/// Completes a plain-TCP VLESS request wrapped in [`honk_transport::stream::DeferredPlainTcp`]
/// so relay code can unwrap the underlying `TcpStream` once the response header
/// has been stripped.
pub(super) async fn start_plain_tcp(
    mut inner: honk_transport::transport_quality::tcp::ObservedTcp,
    header: &[u8],
    permit: Option<tokio::sync::OwnedSemaphorePermit>,
    defer_header: bool,
) -> io::Result<Box<dyn AsyncReadWrite>> {
    match permit {
        Some(permit) => {
            let mut inner = crate::proxy::RuntimeOwnedIo::new(inner, permit);
            let strip = if defer_header {
                ResponseHeaderStrip::with_request_header(inner, header.to_vec())
            } else {
                inner.write_all(header).await?;
                inner.flush().await?;
                ResponseHeaderStrip::new(inner)
            };
            Ok(Box::new(honk_transport::stream::DeferredPlainTcp::new(
                strip,
            )))
        }
        None => {
            let strip = if defer_header {
                ResponseHeaderStrip::with_request_header(inner, header.to_vec())
            } else {
                inner.write_all(header).await?;
                inner.flush().await?;
                ResponseHeaderStrip::new(inner)
            };
            Ok(Box::new(honk_transport::stream::DeferredPlainTcp::new(
                strip,
            )))
        }
    }
}
