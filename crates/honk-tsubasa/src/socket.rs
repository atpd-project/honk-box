//! Injectable async UDP socket factory for Tsubasa v2 clients.
//!
//! Allows callers (such as `honk-outbound`) to supply platform-marked sockets
//! (e.g. `SO_MARK` / `bypass_mark()`) without coupling `honk-tsubasa` to any
//! gateway or outbound crate.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use async_trait::async_trait;
use socket2::SockRef;
use tokio::net::UdpSocket;

use crate::packet_size::FLOOR;

const UDP_SOCKET_BUF_SIZE: usize = 4 * 1024 * 1024;

/// Set 4 MiB buffers for high-BDP WAN links, and send packets whole or not at all (§5.4).
pub fn tune_udp_socket(sock: &UdpSocket) {
    let sock_ref = SockRef::from(sock);
    let _ = sock_ref.set_recv_buffer_size(UDP_SOCKET_BUF_SIZE);
    let _ = sock_ref.set_send_buffer_size(UDP_SOCKET_BUF_SIZE);
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::fd::AsRawFd as _;

        // An IPv6 socket may send IPv4 packets too. On an IPv4 one the second call just fails.
        for (level, option, value) in [
            (
                libc::IPPROTO_IP,
                libc::IP_MTU_DISCOVER,
                libc::IP_PMTUDISC_PROBE,
            ),
            (
                libc::IPPROTO_IPV6,
                libc::IPV6_MTU_DISCOVER,
                libc::IPV6_PMTUDISC_PROBE,
            ),
        ] {
            // SAFETY: the socket is open, and `value` is a `c_int` that outlives the call.
            unsafe {
                libc::setsockopt(
                    sock.as_raw_fd(),
                    level,
                    option,
                    (&raw const value).cast(),
                    size_of::<libc::c_int>() as libc::socklen_t,
                );
            }
        }
    }
}

pub(crate) fn unspecified_for(target: SocketAddr) -> SocketAddr {
    match target.ip() {
        IpAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
        IpAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
    }
}

/// The longest UDP payload that the first link to `peer` takes. `spare` is connected to find it
/// out, so it must not be a socket in use.
pub(crate) async fn first_link_payload(spare: &UdpSocket, peer: SocketAddr) -> Option<usize> {
    spare.connect(peer).await.ok()?;
    let headers = if peer.is_ipv4() { 20 + 8 } else { 40 + 8 };
    Some(link_mtu(spare, peer.is_ipv4())?.saturating_sub(headers)).map(|size| size.max(FLOOR))
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn link_mtu(sock: &UdpSocket, ipv4: bool) -> Option<usize> {
    use std::os::fd::AsRawFd as _;

    let (level, option) = if ipv4 {
        (libc::IPPROTO_IP, libc::IP_MTU)
    } else {
        (libc::IPPROTO_IPV6, libc::IPV6_MTU)
    };
    let mut mtu: libc::c_int = 0;
    let mut len = size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: the socket is open, and `mtu` and `len` are valid for writing a `c_int`.
    let result = unsafe {
        libc::getsockopt(
            sock.as_raw_fd(),
            level,
            option,
            (&raw mut mtu).cast(),
            &raw mut len,
        )
    };
    (result == 0).then(|| usize::try_from(mtu).ok())?
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn link_mtu(_sock: &UdpSocket, _ipv4: bool) -> Option<usize> {
    None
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

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::os::fd::AsRawFd as _;

    use super::*;

    #[tokio::test]
    async fn packets_are_not_fragmented_and_the_first_link_is_known() {
        for (addr, level, option, expected, payload) in [
            (
                "127.0.0.1:0",
                libc::IPPROTO_IP,
                libc::IP_MTU_DISCOVER,
                libc::IP_PMTUDISC_PROBE,
                65535 - 28, // Linux has no longer IPv4 packets.
            ),
            (
                "[::1]:0",
                libc::IPPROTO_IPV6,
                libc::IPV6_MTU_DISCOVER,
                libc::IPV6_PMTUDISC_PROBE,
                65536 - 48,
            ),
        ] {
            let Ok(sock) = UdpSocket::bind(addr).await else {
                continue; // The machine has no IPv6.
            };
            tune_udp_socket(&sock);
            let mut value: libc::c_int = -1;
            let mut len = size_of::<libc::c_int>() as libc::socklen_t;
            // SAFETY: the socket is open, and `value` and `len` are valid for writing.
            let result = unsafe {
                libc::getsockopt(
                    sock.as_raw_fd(),
                    level,
                    option,
                    (&raw mut value).cast(),
                    &raw mut len,
                )
            };
            assert_eq!((result, value), (0, expected), "{addr}");
            let peer = sock.local_addr().unwrap();
            let spare = UdpSocket::bind(unspecified_for(peer)).await.unwrap();
            assert_eq!(first_link_payload(&spare, peer).await, Some(payload));
        }
    }
}
