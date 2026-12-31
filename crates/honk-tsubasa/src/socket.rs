//! Injectable async UDP socket factory for Tsubasa v2 clients.
//!
//! Allows callers (such as `honk-outbound`) to supply platform-marked sockets
//! (e.g. `SO_MARK` / `bypass_mark()`) without coupling `honk-tsubasa` to any
//! gateway or outbound crate.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use async_trait::async_trait;
use socket2::SockRef;
use tokio::net::UdpSocket;

const UDP_SOCKET_BUF_SIZE: usize = 4 * 1024 * 1024;

/// Tune UDP socket receive and send buffers to 4 MiB for high-BDP WAN links.
pub fn tune_udp_socket(sock: &UdpSocket) {
    let sock_ref = SockRef::from(sock);
    let _ = sock_ref.set_recv_buffer_size(UDP_SOCKET_BUF_SIZE);
    let _ = sock_ref.set_send_buffer_size(UDP_SOCKET_BUF_SIZE);
}

/// Factory creating bound async UDP sockets for Tsubasa client sessions.
#[async_trait]
pub trait UdpSocketFactory: Send + Sync {
    /// Bind a local UDP socket at `bind_addr` intended to communicate with `peer`.
    async fn bind_udp(&self, bind_addr: SocketAddr, peer: SocketAddr)
    -> io::Result<Arc<UdpSocket>>;
}

/// Default [`UdpSocketFactory`] using standard [`tokio::net::UdpSocket::bind`].
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultUdpSocketFactory;

#[async_trait]
impl UdpSocketFactory for DefaultUdpSocketFactory {
    async fn bind_udp(
        &self,
        bind_addr: SocketAddr,
        _peer: SocketAddr,
    ) -> io::Result<Arc<UdpSocket>> {
        let sock = UdpSocket::bind(bind_addr).await?;
        tune_udp_socket(&sock);
        Ok(Arc::new(sock))
    }
}
