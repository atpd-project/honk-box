//! Keeps honk's own sockets off its auto-routed TUN where no socket mark does (Windows).
//!
//! A socket whose route is the TUN would come back in as a new flow, be routed direct again and
//! loop. Windows sends a socket bound to an interface's address out of that interface, so such a
//! socket is bound to the address the host's own default route uses.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};

/// Documentation ranges, never real destinations. Left out of the TUN's routes, they always
/// follow the host's own default route, also after the network changes.
pub const OFF_TUN_RANGES: [(IpAddr, u8); 2] = [
    (IpAddr::V4(Ipv4Addr::new(192, 0, 2, 0)), 24),
    (
        IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0)),
        32,
    ),
];

static TUN_ADDRS: parking_lot::RwLock<Vec<IpAddr>> = parking_lot::RwLock::new(Vec::new());

/// Registers the addresses of a TUN that takes the default route. Its routes must leave out
/// [`OFF_TUN_RANGES`].
pub fn keep_off_tun(addrs: impl IntoIterator<Item = IpAddr>) {
    register(&mut TUN_ADDRS.write(), addrs);
}

/// A TUN that starts again registers the same addresses again.
fn register(tuns: &mut Vec<IpAddr>, addrs: impl IntoIterator<Item = IpAddr>) {
    for addr in addrs {
        if !tuns.contains(&addr) {
            tuns.push(addr);
        }
    }
}

/// The address a socket to `peer` must bind to stay off the TUN; `None` when its route already
/// does. Fails rather than let the socket loop when the host has no other route.
pub fn source_for(peer: IpAddr) -> io::Result<Option<IpAddr>> {
    let tuns = TUN_ADDRS.read();
    if tuns.is_empty() || peer.to_canonical().is_loopback() {
        return Ok(None);
    }
    pick_source(peer, &tuns, route_source)
}

/// The address a socket with many peers must bind to stay off the TUN; `None` while no TUN
/// takes the default route. It changes with the network.
pub fn off_tun_source(ipv4: bool) -> io::Result<Option<IpAddr>> {
    let tuns = TUN_ADDRS.read();
    if tuns.is_empty() {
        return Ok(None);
    }
    physical_source(ipv4, &tuns, route_source).map(Some)
}

/// The address of the interface the host's own IPv4 default route uses.
#[cfg(windows)]
pub(crate) fn physical_ipv4() -> Option<IpAddr> {
    let source = route_source(OFF_TUN_RANGES[0].0).ok()?;
    (!TUN_ADDRS.read().contains(&source)).then_some(source)
}

/// The local address for a UDP socket that will talk to `peer`.
pub fn udp_bind_addr(peer: SocketAddr) -> io::Result<SocketAddr> {
    let ip = source_for(peer.ip())?.unwrap_or(unspecified(peer.is_ipv4()));
    Ok(SocketAddr::new(ip, 0))
}

/// The address of the host that a packet to `peer` leaves from, out of `interface` if given and
/// never into the TUN.
pub fn egress_source(peer: IpAddr, interface: Option<&str>) -> io::Result<IpAddr> {
    if let Some(name) = interface {
        let opts = super::SocketDialOptions {
            bind_interface: Some(name.to_owned()),
            ..Default::default()
        };
        if let Some(source) = super::configured_source(&opts, peer)? {
            return Ok(source);
        }
    }
    source_for(peer)?.map_or_else(|| route_source(peer), Ok)
}

/// Whether what is sent to `ip` stays on this host.
pub fn is_host_address(ip: IpAddr) -> bool {
    let ip = ip.to_canonical();
    ip.is_loopback() || ip.is_unspecified() || egress_source(ip, None).is_ok_and(|own| own == ip)
}

/// The largest packet the interface that has the address `source` sends.
pub fn egress_mtu(source: IpAddr) -> usize {
    const ETHERNET: usize = 1500;
    #[cfg(windows)]
    if let Some(mtu) = honk_platform::interface::mtu_of(source) {
        return usize::try_from(mtu).unwrap_or(ETHERNET);
    }
    let _ = source;
    ETHERNET
}

fn unspecified(v4: bool) -> IpAddr {
    if v4 {
        Ipv4Addr::UNSPECIFIED.into()
    } else {
        Ipv6Addr::UNSPECIFIED.into()
    }
}

/// The source address the host's routes give `peer`. Connecting a UDP socket sends nothing.
fn route_source(peer: IpAddr) -> io::Result<IpAddr> {
    let socket = UdpSocket::bind((unspecified(peer.is_ipv4()), 0))?;
    socket.connect((peer, 9))?;
    Ok(socket.local_addr()?.ip())
}

fn pick_source(
    peer: IpAddr,
    tuns: &[IpAddr],
    route_source: impl Fn(IpAddr) -> io::Result<IpAddr>,
) -> io::Result<Option<IpAddr>> {
    // An unroutable peer gets its error from the real connect.
    if !route_source(peer).is_ok_and(|source| tuns.contains(&source)) {
        return Ok(None);
    }
    physical_source(peer.is_ipv4(), tuns, route_source).map(Some)
}

fn physical_source(
    ipv4: bool,
    tuns: &[IpAddr],
    route_source: impl Fn(IpAddr) -> io::Result<IpAddr>,
) -> io::Result<IpAddr> {
    let [(v4, _), (v6, _)] = OFF_TUN_RANGES;
    match route_source(if ipv4 { v4 } else { v6 }) {
        Ok(source) if !tuns.contains(&source) => Ok(source),
        _ => Err(io::Error::new(
            io::ErrorKind::NetworkUnreachable,
            "no route outside the TUN",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TUN: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 18, 0, 1));
    const LAN: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 5));
    const PEER: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9));

    fn unreachable() -> io::Error {
        io::ErrorKind::NetworkUnreachable.into()
    }

    #[test]
    fn a_tun_that_starts_again_is_registered_once() {
        let mut tuns = Vec::new();
        register(&mut tuns, [TUN, LAN]);
        register(&mut tuns, [TUN, LAN]);
        assert_eq!(tuns, [TUN, LAN]);
    }

    #[test]
    fn only_a_peer_routed_into_the_tun_gets_the_physical_source() {
        let routed = |ip: IpAddr| Ok(if ip == PEER { TUN } else { LAN });
        assert_eq!(pick_source(PEER, &[TUN], routed).unwrap(), Some(LAN));
        assert_eq!(pick_source(PEER, &[TUN], |_| Ok(LAN)).unwrap(), None);
        let unroutable = pick_source(PEER, &[TUN], |_| Err(unreachable()));
        assert_eq!(unroutable.unwrap(), None);
    }

    #[test]
    fn a_socket_with_many_peers_never_binds_the_tun() {
        assert_eq!(physical_source(true, &[TUN], |_| Ok(LAN)).unwrap(), LAN);
        assert!(physical_source(true, &[TUN], |_| Ok(TUN)).is_err());
        assert!(physical_source(true, &[TUN], |_| Err(unreachable())).is_err());
    }

    #[test]
    fn a_peer_routed_into_the_tun_fails_without_another_route() {
        let offline = |ip: IpAddr| {
            if ip == PEER {
                Ok(TUN)
            } else {
                Err(unreachable())
            }
        };
        for result in [
            pick_source(PEER, &[TUN], offline),
            pick_source(PEER, &[TUN], |_| Ok(TUN)),
        ] {
            assert_eq!(
                result.unwrap_err().kind(),
                io::ErrorKind::NetworkUnreachable
            );
        }
    }
}
