//! Low-level outbound networking helpers.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::net::TcpStream;

/// Shared socket buffer constants (SSOT across `honk-transport`, `honk-inbound`, `honk-core`).
pub const WINDOWS_TCP_RECV_BUF: usize = 512 * 1024;
pub const QUIC_UDP_RECV_BUF: usize = 4 * 1024 * 1024;
pub const QUIC_UDP_SEND_BUF: usize = 8 * 1024 * 1024;
pub const CONTROL_UDP_RECV_BUF: usize = 8 * 1024 * 1024;
pub const DNS_UDP_RECV_BUF: usize = 4 * 1024 * 1024;

/// Low-level socket options shared between [`crate::dialer::OutboundDialer`] and `util`.
#[derive(Clone, Debug, Default)]
pub struct SocketDialOptions {
    pub mark: Option<u32>,
    pub bind_interface: Option<String>,
    pub bind_addr_v4: Option<Ipv4Addr>,
    pub bind_addr_v6: Option<Ipv6Addr>,
    #[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
    pub tcp_fast_open: bool,
    pub tcp_multi_path: bool,
    pub udp_fragment: Option<bool>,
    pub netns: Option<String>,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
mod socket_registration;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use socket_registration::{
    SocketRegistrar, SocketRegistrationGuard, install_socket_registrar, register_socket,
};

mod off_tun;
#[cfg(windows)]
pub(crate) use off_tun::physical_ipv4;
pub use off_tun::{
    OFF_TUN_RANGES, egress_mtu, egress_source, is_host_address, keep_off_tun, off_tun_source,
    source_for, udp_bind_addr,
};

#[cfg(not(target_os = "windows"))]
const EINPROGRESS: i32 = libc::EINPROGRESS;

/// A failed TCP connect to the proxy endpoint, before any proxy handshake.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ProxyConnectFailure(#[source] io::Error);

static BYPASS_MARK: OnceLock<u32> = OnceLock::new();
static BYPASS_MARKS: OnceLock<honk_ebpf_common::BypassMarkTable> = OnceLock::new();

/// Process-wide mark for originated sockets; initialize before startup network I/O.
pub fn init_bypass_mark(mark: u32) -> io::Result<()> {
    if *BYPASS_MARK.get_or_init(|| mark) != mark {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "socket bypass mark is already initialized to a different value",
        ));
    }
    Ok(())
}

/// Extra `mark/mask` bypass rules for coexisting policy-routing stacks.
pub fn init_bypass_marks(table: honk_ebpf_common::BypassMarkTable) -> io::Result<()> {
    if *BYPASS_MARKS.get_or_init(|| table) != table {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "bypass_mark rules are already initialized to a different value",
        ));
    }
    Ok(())
}

/// Effective process mark, retaining the legacy default for standalone users.
pub fn bypass_mark() -> u32 {
    BYPASS_MARK
        .get()
        .copied()
        .unwrap_or(honk_ebpf_common::DAE_BYPASS_MARK)
}

/// Extra `mark/mask` bypass table loaded into the eBPF `BYPASS_MARKS` global.
pub fn bypass_marks() -> honk_ebpf_common::BypassMarkTable {
    BYPASS_MARKS.get().copied().unwrap_or_default()
}

/// Interface honk's own bypass-marked sockets bind to (`SO_BINDTODEVICE`).
/// On Android, netd's VPN uid-range rules capture root sockets and fwmarkd
/// rewrites their mark on connect; only an `oif`-bound socket reaches the
/// per-network rule above them. None leaves sockets unbound.
static WAN_DEVICE: parking_lot::RwLock<Option<String>> = parking_lot::RwLock::new(None);

/// Set or clear the interface for [`set_mark_best_effort`] sockets. Only
/// honk-core's Android startup and interface watcher call this.
pub fn set_wan_device(name: Option<&str>) {
    let mut device = WAN_DEVICE.write();
    if device.as_deref() != name {
        tracing::info!(device = ?name, "outbound sockets bind to the WAN interface");
        *device = name.map(str::to_owned);
    }
}

/// The device for a socket marked `mark` whose peer (or local bind) address
/// is `peer`: only honk's own bypass identity binds, and loopback never does.
/// A `direct(mark: ...)` socket keeps its policy-route lookup.
#[cfg(any(target_os = "linux", target_os = "android", test))]
fn wan_device_for(device: Option<&str>, mark: u32, peer: Option<IpAddr>) -> Option<&str> {
    if mark != bypass_mark() || peer.is_some_and(|ip| ip.to_canonical().is_loopback()) {
        return None;
    }
    device
}

/// Set `SO_MARK` best-effort, then bind to the WAN device (see
/// [`set_wan_device`]). In production honk runs as root (eBPF load requires
/// it) so both apply; unprivileged environments (CI, local tests) get EPERM,
/// where we log once and continue unmarked — the bypass is irrelevant there
/// because no eBPF datapath is loaded. Non-EPERM errors are real failures and
/// propagate, including a bind to a device that has just disappeared.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn set_mark_best_effort(
    socket: &socket2::Socket,
    mark: u32,
    peer: Option<IpAddr>,
) -> io::Result<()> {
    register_socket(socket)?;
    set_mark_result_best_effort(socket.set_mark(mark))?;
    let device = WAN_DEVICE.read();
    match wan_device_for(device.as_deref(), mark, peer) {
        Some(device) => set_mark_result_best_effort(socket.bind_device(Some(device.as_bytes()))),
        None => Ok(()),
    }
}

/// Apply the best-effort `SO_MARK` error contract to an already attempted
/// mark operation. This is also the deterministic injection seam for callers.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn set_mark_result_best_effort(result: io::Result<()>) -> io::Result<()> {
    match result {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| {
                tracing::debug!("SO_MARK denied (unprivileged); continuing without bypass mark");
            });
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Apply TCP keepalive tuning (idle 15s, interval 10s, 3 probes) via
/// socket2's safe API — no raw setsockopt. The first probe must fire well
/// inside a server's idle-kill window (AnyTLS servers drop idle sessions
/// around 30s): with a 60s first probe, warm mux sessions silently became
/// corpses that only a real flow would discover (mihomo #1891).
#[cfg(any(target_os = "linux", target_os = "android"))]
fn apply_tcp_keepalive(socket: &socket2::Socket) -> io::Result<()> {
    let keepalive = socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(15))
        .with_interval(Duration::from_secs(10))
        .with_retries(3);
    socket.set_tcp_keepalive(&keepalive)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn apply_sockopt_int(
    fd: std::os::fd::BorrowedFd<'_>,
    level: libc::c_int,
    name: libc::c_int,
    val: libc::c_int,
    ignore_unsupported: bool,
) -> io::Result<()> {
    use std::os::fd::AsRawFd as _;
    // Safety: `val` is a stack-local `c_int` whose address and size are valid for `setsockopt`.
    let rc = unsafe {
        libc::setsockopt(
            fd.as_raw_fd(),
            level,
            name,
            (&val as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        )
    };
    if rc == 0 {
        return Ok(());
    }
    let err = io::Error::last_os_error();
    if ignore_unsupported
        && matches!(
            err.raw_os_error(),
            Some(libc::ENOPROTOOPT | libc::EOPNOTSUPP)
        )
    {
        return Ok(());
    }
    Err(err)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn bind_socket_interface(
    socket: &socket2::Socket,
    opts: &SocketDialOptions,
    mark: Option<u32>,
    peer: Option<IpAddr>,
) -> io::Result<()> {
    if let Some(iface) = opts.bind_interface.as_deref() {
        if !peer.is_some_and(|ip| ip.to_canonical().is_loopback()) {
            return socket.bind_device(Some(iface.as_bytes()));
        }
        return Ok(());
    }
    // The WAN device is in the namespace honk runs in.
    if let Some(mark) = mark
        && opts.netns.is_none()
    {
        let device = WAN_DEVICE.read();
        if let Some(device) = wan_device_for(device.as_deref(), mark, peer) {
            return set_mark_result_best_effort(socket.bind_device(Some(device.as_bytes())));
        }
    }
    Ok(())
}

/// The local address `opts` sets for a socket to `peer`.
pub(crate) fn configured_source(
    opts: &SocketDialOptions,
    peer: IpAddr,
) -> io::Result<Option<IpAddr>> {
    let address = match peer {
        IpAddr::V4(_) => opts.bind_addr_v4.map(IpAddr::V4),
        IpAddr::V6(_) => opts.bind_addr_v6.map(IpAddr::V6),
    };
    // Windows sends by the interface that has the source address.
    #[cfg(windows)]
    if address.is_none()
        && let Some(name) = opts.bind_interface.as_deref()
        && !peer.to_canonical().is_loopback()
    {
        let found = honk_platform::interface::addresses_of(name);
        return interface_source(found.iter().map(|net| net.addr()), peer.is_ipv4())
            .map(Some)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::AddrNotAvailable,
                    format!("interface '{name}' has no usable address"),
                )
            });
    }
    Ok(address)
}

/// The address of an interface that connections out of it use.
#[cfg(any(windows, test))]
fn interface_source(mut addresses: impl Iterator<Item = IpAddr>, ipv4: bool) -> Option<IpAddr> {
    addresses.find(|address| {
        address.is_ipv4() == ipv4
            && match address {
                IpAddr::V4(v4) => !v4.is_link_local() && !v4.is_loopback(),
                IpAddr::V6(v6) => !v6.is_unicast_link_local() && !v6.is_loopback(),
            }
    })
}

/// Create a nonblocking TCP socket for `addr`, applying mark, interface/source
/// bind, TFO, and optional MPTCP from `opts`.
fn new_tcp_socket_with_options(
    addr: &SocketAddr,
    opts: &SocketDialOptions,
) -> io::Result<socket2::Socket> {
    let domain = if addr.is_ipv4() {
        socket2::Domain::IPV4
    } else {
        socket2::Domain::IPV6
    };
    let create = || {
        if opts.tcp_multi_path {
            #[cfg(target_os = "linux")]
            {
                const IPPROTO_MPTCP: libc::c_int = 262;
                match socket2::Socket::new(
                    domain,
                    socket2::Type::STREAM,
                    Some(socket2::Protocol::from(IPPROTO_MPTCP)),
                ) {
                    Ok(s) => Ok(s),
                    Err(e)
                        if matches!(
                            e.raw_os_error(),
                            Some(libc::EAFNOSUPPORT | libc::EPROTONOSUPPORT | libc::EINVAL)
                        ) =>
                    {
                        socket2::Socket::new(domain, socket2::Type::STREAM, None)
                    }
                    Err(e) => Err(e),
                }
            }
            #[cfg(not(target_os = "linux"))]
            {
                socket2::Socket::new(domain, socket2::Type::STREAM, None)
            }
        } else {
            socket2::Socket::new(domain, socket2::Type::STREAM, None)
        }
    };
    let socket = crate::netns::within(opts.netns.as_deref(), create)?;
    socket.set_nonblocking(true)?;
    socket.set_tcp_nodelay(true)?;
    socket.set_keepalive(true)?;
    #[cfg(target_os = "windows")]
    let _ = socket.set_recv_buffer_size(WINDOWS_TCP_RECV_BUF);
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::fd::AsFd as _;
        if let Some(mark) = opts.mark {
            register_socket(&socket)?;
            set_mark_result_best_effort(socket.set_mark(mark))?;
        } else {
            register_socket(&socket)?;
        }
        bind_socket_interface(&socket, opts, opts.mark, Some(addr.ip()))?;
        if opts.tcp_fast_open {
            const TCP_FASTOPEN_CONNECT: libc::c_int = 30;
            apply_sockopt_int(
                socket.as_fd(),
                libc::IPPROTO_TCP,
                TCP_FASTOPEN_CONNECT,
                1,
                true,
            )?;
        }
        apply_tcp_keepalive(&socket)?;
    }
    let source = match configured_source(opts, addr.ip())? {
        Some(ip) => Some(ip),
        None if opts.netns.is_some() => None,
        None => source_for(addr.ip())?,
    };
    if let Some(ip) = source {
        socket.bind(&SocketAddr::new(ip, 0).into())?;
    }
    Ok(socket)
}

/// Create a TCP stream to `addr`, optionally setting `SO_MARK` before the
/// handshake so the local eBPF datapath treats it as control-plane traffic
/// and does not re-route it.
pub async fn connect_marked_addr(
    addr: SocketAddr,
    mark: Option<u32>,
    connect_timeout: Duration,
) -> io::Result<TcpStream> {
    let opts = SocketDialOptions {
        mark,
        ..Default::default()
    };
    connect_addr_with_options(addr, &opts, connect_timeout, false).await
}

pub async fn connect_addr_with_options(
    addr: SocketAddr,
    opts: &SocketDialOptions,
    connect_timeout: Duration,
    proxy: bool,
) -> io::Result<TcpStream> {
    use crate::flow_observation::{
        ResolutionLocation, TransportAttempt, TransportError, TransportStatus,
    };
    let mut attempt = TransportAttempt::start(Some(addr), ResolutionLocation::Unknown);
    let result = connect_addr_inner(addr, opts, connect_timeout, proxy).await;
    if let Some(attempt) = &mut attempt {
        attempt.finish(
            if result.is_ok() {
                TransportStatus::Succeeded
            } else {
                TransportStatus::Failed
            },
            result.as_ref().err().map(|error| match error.kind() {
                io::ErrorKind::TimedOut => TransportError::Timeout,
                io::ErrorKind::ConnectionRefused => TransportError::ConnectionRefused,
                _ => TransportError::ConnectFailed,
            }),
        );
    }
    result
}

async fn connect_addr_inner(
    addr: SocketAddr,
    opts: &SocketDialOptions,
    connect_timeout: Duration,
    proxy: bool,
) -> io::Result<TcpStream> {
    let socket = new_tcp_socket_with_options(&addr, opts)?;
    let connect_error = |error: io::Error| {
        if proxy
            && matches!(
                error.kind(),
                io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::TimedOut
                    | io::ErrorKind::HostUnreachable
                    | io::ErrorKind::NetworkUnreachable
            )
        {
            io::Error::new(error.kind(), ProxyConnectFailure(error))
        } else {
            error
        }
    };
    #[cfg(target_os = "windows")]
    {
        let tcp_sock = tokio::net::TcpSocket::from_std_stream(socket.into());
        tokio::time::timeout(connect_timeout, tcp_sock.connect(addr))
            .await
            .map_err(|_| connect_error(io::Error::new(io::ErrorKind::TimedOut, "connect timeout")))?
            .map_err(connect_error)
    }
    #[cfg(not(target_os = "windows"))]
    match socket.connect(&addr.into()) {
        Ok(()) => {
            let std_stream: std::net::TcpStream = socket.into();
            TcpStream::from_std(std_stream)
        }
        Err(e)
            if e.kind() == io::ErrorKind::WouldBlock || e.raw_os_error() == Some(EINPROGRESS) =>
        {
            let std_stream: std::net::TcpStream = socket.into();
            let stream = TcpStream::from_std(std_stream)?;
            tokio::time::timeout(connect_timeout, stream.writable())
                .await
                .map_err(|_| {
                    connect_error(io::Error::new(io::ErrorKind::TimedOut, "connect timeout"))
                })??;
            if let Some(e) = stream.take_error()? {
                return Err(connect_error(e));
            }
            Ok(stream)
        }
        Err(e) => Err(connect_error(e)),
    }
}

/// Resolve `addr` (`host:port`) and connect to the first available address
/// with the given optional `SO_MARK`.
pub async fn connect_marked(
    addr: &str,
    mark: Option<u32>,
    connect_timeout: Duration,
) -> io::Result<TcpStream> {
    let opts = SocketDialOptions {
        mark,
        ..Default::default()
    };
    connect_with_options(addr, &opts, connect_timeout, false).await
}

pub async fn connect_with_options(
    addr: &str,
    opts: &SocketDialOptions,
    connect_timeout: Duration,
    proxy: bool,
) -> io::Result<TcpStream> {
    // Server hostnames are resolved through the bootstrap resolver when one
    // is configured, so proxy-server DNS does not depend on the regular
    // (potentially self-intercepted) DNS path — see `bootstrap` module docs.
    let (host, port) = addr
        .rsplit_once(':')
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected host:port"))?;
    let port: u16 = port
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "bad port"))?;
    let resolution = crate::bootstrap::resolve(host);
    // Lookup observation enlarges the resolver future embedded by every dial
    // wrapper above this one; inert builds keep their unboxed resolver.
    #[cfg(feature = "flow_observation")]
    let resolution = Box::pin(resolution);
    let (resolution, selection) = crate::flow_observation::observe_resolution(resolution).await;
    let addrs: Vec<_> = resolution?
        .into_iter()
        .map(|ip| SocketAddr::new(ip, port))
        .collect();
    // Address fallback stays inside one authoritative node; policy selection
    // and its dial-admission accounting remain unchanged.
    crate::address_race::race_resolved_addrs(&addrs, |addr| {
        let selection = &selection;
        async move {
            if let Some(selection) = selection {
                selection.selected_ip(addr.ip());
            }
            connect_addr_with_options(addr, opts, connect_timeout, proxy).await
        }
    })
    .await
    .unwrap_or_else(|| {
        Err(io::Error::new(
            io::ErrorKind::AddrNotAvailable,
            "no address",
        ))
    })
}

pub async fn connect_addrs_with_options(
    addrs: &[SocketAddr],
    opts: &SocketDialOptions,
    connect_timeout: Duration,
    proxy: bool,
) -> io::Result<TcpStream> {
    crate::address_race::race_resolved_addrs(addrs, |addr| {
        connect_addr_with_options(addr, opts, connect_timeout, proxy)
    })
    .await
    .unwrap_or_else(|| {
        Err(io::Error::new(
            io::ErrorKind::AddrNotAvailable,
            "no address",
        ))
    })
}

/// Connect to the first of the already-resolved `addrs` that accepts, racing
/// them the way [`connect_marked`] does.
pub async fn connect_marked_resolved(
    addrs: &[SocketAddr],
    mark: Option<u32>,
    connect_timeout: Duration,
) -> io::Result<TcpStream> {
    let opts = SocketDialOptions {
        mark,
        ..Default::default()
    };
    connect_addrs_with_options(addrs, &opts, connect_timeout, false).await
}

/// Connect to a proxy server from the control plane, bypassing eBPF re-routing.
pub async fn connect_outbound(addr: &str, connect_timeout: Duration) -> io::Result<TcpStream> {
    connect_marked(addr, Some(bypass_mark()), connect_timeout).await
}

/// Bind a UDP socket with `SO_MARK` set so the local eBPF datapath treats it
/// as control-plane traffic and does not re-route it (Go dae `SoMarkFromDae`
/// parity).  Use for every UDP socket the control plane originates — proxy
/// relay sockets, direct UDP, DNS upstream — otherwise `wan_egress` would
/// classify and redirect the packets back into daens, creating a loop.
/// Single bypass-mark implementation shared with `quic::marked_udp_socket`.
pub fn marked_udp_socket(bind_addr: SocketAddr) -> io::Result<std::net::UdpSocket> {
    marked_udp_socket_with_mark(bind_addr, bypass_mark())
}

pub fn marked_udp_socket_with_mark(
    bind_addr: SocketAddr,
    mark: u32,
) -> io::Result<std::net::UdpSocket> {
    let opts = SocketDialOptions {
        mark: Some(mark),
        ..Default::default()
    };
    marked_udp_socket_with_options(bind_addr, &opts)
}

pub fn marked_udp_socket_with_options(
    bind_addr: SocketAddr,
    opts: &SocketDialOptions,
) -> io::Result<std::net::UdpSocket> {
    let effective_bind = if bind_addr.ip().is_unspecified() {
        let source = configured_source(opts, bind_addr.ip())?;
        SocketAddr::new(source.unwrap_or(bind_addr.ip()), bind_addr.port())
    } else {
        bind_addr
    };
    let domain = if effective_bind.is_ipv4() {
        socket2::Domain::IPV4
    } else {
        socket2::Domain::IPV6
    };
    let socket = crate::netns::within(opts.netns.as_deref(), || {
        socket2::Socket::new(domain, socket2::Type::DGRAM, None)
    })?;
    socket.set_nonblocking(true)?;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::fd::AsFd as _;
        if let Some(mark) = opts.mark {
            register_socket(&socket)?;
            set_mark_result_best_effort(socket.set_mark(mark))?;
        } else {
            register_socket(&socket)?;
        }
        bind_socket_interface(&socket, opts, opts.mark, Some(effective_bind.ip()))?;
        if let Some(fragment) = opts.udp_fragment {
            if effective_bind.is_ipv4() {
                let val = if fragment {
                    libc::IP_PMTUDISC_DONT
                } else {
                    libc::IP_PMTUDISC_DO
                };
                apply_sockopt_int(
                    socket.as_fd(),
                    libc::IPPROTO_IP,
                    libc::IP_MTU_DISCOVER,
                    val,
                    true,
                )?;
            } else {
                let val = if fragment {
                    libc::IPV6_PMTUDISC_DONT
                } else {
                    libc::IPV6_PMTUDISC_DO
                };
                apply_sockopt_int(
                    socket.as_fd(),
                    libc::IPPROTO_IPV6,
                    libc::IPV6_MTU_DISCOVER,
                    val,
                    true,
                )?;
            }
        }
    }
    // QUIC throughput is buffer-bound: Linux's 208 KiB rmem and Windows'
    // 64 KiB Winsock default drop packets under multi-stream bursts (quic-go
    // sets ~7 MiB). Request 8 MiB (stepping down on constrained hosts); Linux
    // clamps to 2×rmem_max and honk-core raises rmem_max/wmem_max at startup.
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
    {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let try_force = |opt: libc::c_int, size: usize| -> bool {
            use std::os::fd::AsRawFd;
            let val = size as libc::c_int;
            unsafe {
                libc::setsockopt(
                    socket.as_raw_fd(),
                    libc::SOL_SOCKET,
                    opt,
                    (&val as *const libc::c_int).cast(),
                    std::mem::size_of::<libc::c_int>() as libc::socklen_t,
                ) == 0
            }
        };
        for size in [8 << 20, 4 << 20, 2 << 20, 1 << 20] {
            #[cfg(any(target_os = "linux", target_os = "android"))]
            if try_force(libc::SO_RCVBUFFORCE, size) {
                break;
            }
            if socket.set_recv_buffer_size(size).is_ok() {
                break;
            }
        }
        for size in [8 << 20, 4 << 20, 2 << 20, 1 << 20] {
            #[cfg(any(target_os = "linux", target_os = "android"))]
            if try_force(libc::SO_SNDBUFFORCE, size) {
                break;
            }
            if socket.set_send_buffer_size(size).is_ok() {
                break;
            }
        }
    }
    socket.bind(&effective_bind.into())?;
    Ok(socket.into())
}

static MARK_DIRECT: AtomicBool = AtomicBool::new(false);

/// Direct sockets carry [`bypass_mark`] from now on. An auto-routed Linux TUN needs it: its
/// rules let that mark out, and an unmarked direct socket would come back in and loop.
pub fn mark_direct_sockets() {
    MARK_DIRECT.store(true, Ordering::Relaxed);
}

/// Unlike [`set_mark_best_effort`] this never binds the WAN device: a direct target may be
/// behind any interface.
#[cfg(target_os = "linux")]
fn mark_direct(socket: socket2::SockRef<'_>) -> io::Result<()> {
    if MARK_DIRECT.load(Ordering::Relaxed) {
        set_mark_result_best_effort(socket.set_mark(bypass_mark()))?;
    }
    Ok(())
}

/// Applies [`mark_direct_sockets`] to a UDP socket that has not sent or connected yet.
pub fn mark_direct_udp(socket: &tokio::net::UdpSocket) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    mark_direct(socket2::SockRef::from(socket))?;
    #[cfg(not(target_os = "linux"))]
    let _ = socket;
    Ok(())
}

/// [`TcpStream::connect`] honouring [`mark_direct_sockets`].
#[cfg(not(target_os = "windows"))]
pub async fn connect_direct(target: impl tokio::net::ToSocketAddrs) -> io::Result<TcpStream> {
    let addrs: Vec<SocketAddr> = tokio::net::lookup_host(target).await?.collect();
    let mut last = io::Error::new(io::ErrorKind::AddrNotAvailable, "no address");
    for addr in addrs {
        let socket = if addr.is_ipv4() {
            tokio::net::TcpSocket::new_v4()?
        } else {
            tokio::net::TcpSocket::new_v6()?
        };
        #[cfg(target_os = "linux")]
        mark_direct(socket2::SockRef::from(&socket))?;
        match socket.connect(addr).await {
            Ok(stream) => return Ok(stream),
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// [`marked_udp_socket`] as a tokio socket.
pub async fn udp_marked_bind(bind_addr: SocketAddr) -> io::Result<tokio::net::UdpSocket> {
    tokio::net::UdpSocket::from_std(marked_udp_socket(bind_addr)?)
}

#[cfg(test)]
mod wan_device_tests {
    use super::*;

    #[test]
    fn an_interface_sends_from_its_routable_address() {
        let addresses = ["169.254.7.1", "fe80::1", "192.0.2.5", "2001:db8::5"]
            .map(|address| address.parse::<IpAddr>().unwrap());
        let source = |ipv4| interface_source(addresses.into_iter(), ipv4);
        assert_eq!(source(true), Some(addresses[2]));
        assert_eq!(source(false), Some(addresses[3]));
        assert_eq!(interface_source(addresses[..2].iter().copied(), true), None);
    }

    #[test]
    fn only_bypass_marked_sockets_off_loopback_bind_the_wan_device() {
        let mark = bypass_mark();
        let peer = |ip: &str| Some(ip.parse::<IpAddr>().unwrap());
        assert_eq!(
            wan_device_for(Some("wlan0"), mark, peer("1.1.1.1")),
            Some("wlan0")
        );
        assert_eq!(
            wan_device_for(Some("wlan0"), mark, peer("0.0.0.0")),
            Some("wlan0")
        );
        assert_eq!(wan_device_for(Some("wlan0"), mark, None), Some("wlan0"));
        for loopback in ["127.0.0.1", "127.0.0.53", "::1", "::ffff:127.0.0.1"] {
            assert_eq!(wan_device_for(Some("wlan0"), mark, peer(loopback)), None);
        }
        // A `direct(mark: ...)` socket keeps its policy-route lookup.
        assert_eq!(
            wan_device_for(Some("wlan0"), mark ^ 0x200, peer("1.1.1.1")),
            None
        );
        assert_eq!(wan_device_for(None, mark, peer("1.1.1.1")), None);
    }
}
