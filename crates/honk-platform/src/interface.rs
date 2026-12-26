//! Cross-platform default WAN interface detection and change monitor.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

/// Summary of the host's currently active default egress network interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultInterface {
    pub name: String,
    pub index: u32,
}

#[cfg(unix)]
impl DefaultInterface {
    /// The interface of that name, if it exists.
    pub fn named(name: String) -> Option<Self> {
        let index = nix::net::if_::if_nametoindex(name.as_str()).ok()?;
        Some(Self { name, index })
    }
}

/// Parse Linux `/proc/net/route` content and pick the lowest-metric `RTF_UP | RTF_GATEWAY`
/// default route (`Destination == 00000000` and `Mask == 00000000`), skipping excluded names.
/// Falls back to the lowest-metric `RTF_UP` on-link default route (e.g. `default dev wg0`)
/// when no gateway default route is present.
pub fn parse_proc_net_route(content: &str, excluded: &[String]) -> Option<String> {
    const RTF_UP: u32 = 0x1;
    const RTF_GATEWAY: u32 = 0x2;

    let mut best_gateway: Option<(u32, String)> = None;
    let mut best_onlink: Option<(u32, String)> = None;
    for line in content.lines().skip(1) {
        let mut fields = line.split_whitespace();
        let Some(iface) = fields.next() else {
            continue;
        };
        let Some(dest) = fields.next() else {
            continue;
        };
        let _gateway = fields.next()?;
        let Some(flags_hex) = fields.next() else {
            continue;
        };
        let _refcnt = fields.next()?;
        let _use = fields.next()?;
        let Some(metric_str) = fields.next() else {
            continue;
        };
        let Some(mask) = fields.next() else {
            continue;
        };
        if dest != "00000000" || mask != "00000000" {
            continue;
        }
        let Ok(flags) = u32::from_str_radix(flags_hex, 16) else {
            continue;
        };
        if (flags & RTF_UP) == 0 {
            continue;
        }
        if excluded.iter().any(|ex| ex.eq_ignore_ascii_case(iface)) {
            continue;
        }
        let metric = metric_str.parse::<u32>().unwrap_or(u32::MAX);
        let target = if (flags & RTF_GATEWAY) != 0 {
            &mut best_gateway
        } else {
            &mut best_onlink
        };
        match target {
            Some((best_metric, _)) if metric >= *best_metric => {}
            _ => *target = Some((metric, iface.to_owned())),
        }
    }
    best_gateway.or(best_onlink).map(|(_, iface)| iface)
}

/// Parse Linux `/proc/net/ipv6_route` content and pick the lowest-metric IPv6
/// default route (`dest == ::/0`), preferring `RTF_GATEWAY` over on-link routes
/// and skipping excluded names.
pub fn parse_proc_net_ipv6_route(content: &str, excluded: &[String]) -> Option<String> {
    const RTF_UP: u32 = 0x1;
    const RTF_GATEWAY: u32 = 0x2;
    const ZERO_V6: &str = "00000000000000000000000000000000";

    let mut best_gateway: Option<(u32, String)> = None;
    let mut best_onlink: Option<(u32, String)> = None;
    for line in content.lines() {
        let mut fields = line.split_whitespace();
        let Some(dest) = fields.next() else { continue };
        let Some(dest_prefix_hex) = fields.next() else {
            continue;
        };
        let Some(_src) = fields.next() else { continue };
        let Some(_src_prefix) = fields.next() else {
            continue;
        };
        let Some(_next_hop) = fields.next() else {
            continue;
        };
        let Some(metric_hex) = fields.next() else {
            continue;
        };
        let Some(_refcnt) = fields.next() else {
            continue;
        };
        let Some(_use) = fields.next() else { continue };
        let Some(flags_hex) = fields.next() else {
            continue;
        };
        let Some(iface) = fields.next() else { continue };

        if dest != ZERO_V6 || dest_prefix_hex != "00" {
            continue;
        }
        let Ok(flags) = u32::from_str_radix(flags_hex, 16) else {
            continue;
        };
        if (flags & RTF_UP) == 0 {
            continue;
        }
        if excluded.iter().any(|ex| ex.eq_ignore_ascii_case(iface)) {
            continue;
        }
        let metric = u32::from_str_radix(metric_hex, 16).unwrap_or(u32::MAX);
        let target = if (flags & RTF_GATEWAY) != 0 {
            &mut best_gateway
        } else {
            &mut best_onlink
        };
        match target {
            Some((best_metric, _)) if metric >= *best_metric => {}
            _ => *target = Some((metric, iface.to_owned())),
        }
    }
    best_gateway.or(best_onlink).map(|(_, iface)| iface)
}

/// Detect the host's current default egress interface, skipping any names in `excluded`.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn detect_default_interface(excluded: &[String]) -> Option<DefaultInterface> {
    let v4 = std::fs::read_to_string("/proc/net/route")
        .ok()
        .and_then(|content| parse_proc_net_route(&content, excluded));
    let name = v4.or_else(|| {
        std::fs::read_to_string("/proc/net/ipv6_route")
            .ok()
            .and_then(|content| parse_proc_net_ipv6_route(&content, excluded))
    })?;
    let c_name = std::ffi::CString::new(name.as_str()).ok()?;
    // SAFETY: `c_name` is a valid NUL-terminated string.
    let index = unsafe { libc::if_nametoindex(c_name.as_ptr()) };
    Some(DefaultInterface { name, index })
}

/// Detect the interface of the best default route on Windows, skipping any names in `excluded`.
/// `GetBestInterface` has no exclusion: with honk's TUN up, it only ever finds the TUN.
#[cfg(windows)]
pub fn detect_default_interface(excluded: &[String]) -> Option<DefaultInterface> {
    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIpForwardTable2, MIB_IPFORWARD_ROW2, MIB_IPFORWARD_TABLE2,
    };
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC};

    let mut table: *mut MIB_IPFORWARD_TABLE2 = std::ptr::null_mut();
    // SAFETY: `table` receives a table the call allocates.
    if unsafe { GetIpForwardTable2(AF_UNSPEC, &mut table) } != NO_ERROR {
        return None;
    }
    // SAFETY: a successful call leaves `NumEntries` rows from `Table` on, readable until
    // `FreeMibTable`.
    let routes = unsafe {
        std::slice::from_raw_parts(
            (&raw const (*table).Table).cast::<MIB_IPFORWARD_ROW2>(),
            (*table).NumEntries as usize,
        )
    };
    let best = routes
        .iter()
        .filter(|route| route.DestinationPrefix.PrefixLength == 0)
        .filter_map(|route| {
            // SAFETY: every variant of the union starts with the address family.
            let family = unsafe { route.DestinationPrefix.Prefix.si_family };
            let name = interface_alias(&route.InterfaceLuid, route.InterfaceIndex);
            let usable = !excluded.iter().any(|ex| ex.eq_ignore_ascii_case(&name));
            let row = interface_row(family, route.InterfaceLuid).filter(|_| usable)?;
            let rank = (family != AF_INET, row.Metric.saturating_add(route.Metric));
            Some((rank, route.InterfaceIndex, name))
        })
        .min();
    // SAFETY: the table came from `GetIpForwardTable2` and `routes` is not read again.
    unsafe { FreeMibTable(table.cast()) };
    best.map(|(_, index, name)| DefaultInterface { name, index })
}

#[cfg(windows)]
fn interface_alias(
    luid: &windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH,
    index: u32,
) -> String {
    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::NetworkManagement::IpHelper::ConvertInterfaceLuidToAlias;
    use windows_sys::Win32::NetworkManagement::Ndis::IF_MAX_STRING_SIZE;

    let mut alias = [0u16; IF_MAX_STRING_SIZE as usize + 1];
    // SAFETY: `alias` is a valid writable buffer with exact length.
    if unsafe { ConvertInterfaceLuidToAlias(luid, alias.as_mut_ptr(), alias.len()) } != NO_ERROR {
        return format!("if{index}");
    }
    String::from_utf16_lossy(alias.split(|&unit| unit == 0).next().unwrap_or_default())
}

/// `None` for an interface that is not connected, whose routes carry nothing.
#[cfg(windows)]
fn interface_row(
    family: windows_sys::Win32::Networking::WinSock::ADDRESS_FAMILY,
    luid: windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH,
) -> Option<windows_sys::Win32::NetworkManagement::IpHelper::MIB_IPINTERFACE_ROW> {
    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetIpInterfaceEntry, MIB_IPINTERFACE_ROW,
    };

    let mut row = MIB_IPINTERFACE_ROW {
        Family: family,
        InterfaceLuid: luid,
        ..Default::default()
    };
    // SAFETY: the key fields the call reads are filled in.
    let code = unsafe { GetIpInterfaceEntry(&mut row) };
    (code == NO_ERROR && row.Connected).then_some(row)
}

/// The largest packet the interface that has the address `ip` sends.
#[cfg(windows)]
pub fn mtu_of(ip: std::net::IpAddr) -> Option<u32> {
    unicast_addresses(|row, net| {
        // SAFETY: every variant of the union starts with the address family.
        let family = unsafe { row.Address.si_family };
        let interface = || interface_row(family, row.InterfaceLuid);
        (net.addr() == ip).then(interface)?.map(|row| row.NlMtu)
    })
    .into_iter()
    .next()
}

/// The addresses of `interface` with their prefix lengths.
#[cfg(windows)]
pub(crate) fn addresses(interface: &DefaultInterface) -> Vec<ipnet::IpNet> {
    unicast_addresses(|row, net| (row.InterfaceIndex == interface.index).then_some(net))
}

/// The addresses of the interface called `name` in Windows' own list, with their prefix lengths.
#[cfg(windows)]
pub fn addresses_of(name: &str) -> Vec<ipnet::IpNet> {
    unicast_addresses(|row, net| {
        interface_alias(&row.InterfaceLuid, row.InterfaceIndex)
            .eq_ignore_ascii_case(name)
            .then_some(net)
    })
}

#[cfg(windows)]
fn unicast_addresses<T>(
    pick: impl Fn(
        &windows_sys::Win32::NetworkManagement::IpHelper::MIB_UNICASTIPADDRESS_ROW,
        ipnet::IpNet,
    ) -> Option<T>,
) -> Vec<T> {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetUnicastIpAddressTable, MIB_UNICASTIPADDRESS_ROW,
        MIB_UNICASTIPADDRESS_TABLE,
    };
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC};

    let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = std::ptr::null_mut();
    // SAFETY: `table` receives a table the call allocates.
    if unsafe { GetUnicastIpAddressTable(AF_UNSPEC, &mut table) } != NO_ERROR {
        return Vec::new();
    }
    // SAFETY: a successful call leaves `NumEntries` rows from `Table` on, readable until
    // `FreeMibTable`.
    let rows = unsafe {
        std::slice::from_raw_parts(
            (&raw const (*table).Table).cast::<MIB_UNICASTIPADDRESS_ROW>(),
            (*table).NumEntries as usize,
        )
    };
    let addresses = rows
        .iter()
        .filter_map(|row| {
            // SAFETY: every variant of the union starts with the address family, which names the
            // variant that is filled in.
            let ip: IpAddr = unsafe {
                match row.Address.si_family {
                    AF_INET => {
                        Ipv4Addr::from(row.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes()).into()
                    }
                    AF_INET6 => Ipv6Addr::from(row.Address.Ipv6.sin6_addr.u.Byte).into(),
                    _ => return None,
                }
            };
            pick(row, ipnet::IpNet::new(ip, row.OnLinkPrefixLength).ok()?)
        })
        .collect();
    // SAFETY: the table came from `GetUnicastIpAddressTable` and `rows` is not read again.
    unsafe { FreeMibTable(table.cast()) };
    addresses
}

/// The addresses of `interface` with their prefix lengths.
#[cfg(unix)]
pub(crate) fn addresses(interface: &DefaultInterface) -> Vec<ipnet::IpNet> {
    use nix::sys::socket::SockaddrStorage;
    use std::net::IpAddr;

    fn ip(address: &SockaddrStorage) -> Option<IpAddr> {
        address
            .as_sockaddr_in()
            .map(|v4| v4.ip().into())
            .or_else(|| address.as_sockaddr_in6().map(|v6| v6.ip().into()))
    }

    let Ok(all) = nix::ifaddrs::getifaddrs() else {
        return Vec::new();
    };
    all.filter(|entry| entry.interface_name == interface.name)
        .filter_map(|entry| {
            let (address, mask) = (ip(&entry.address?)?, ip(&entry.netmask?)?);
            ipnet::IpNet::with_netmask(address, mask).ok()
        })
        .collect()
}

/// Fallback default egress interface probe for BSD/macOS targets.
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
pub fn detect_default_interface(excluded: &[String]) -> Option<DefaultInterface> {
    let output = std::process::Command::new("route")
        .args(["-n", "get", "default"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let name = stdout.lines().find_map(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix("interface:")
            .map(|rest| rest.trim().to_owned())
    })?;
    if excluded.iter().any(|ex| ex.eq_ignore_ascii_case(&name)) {
        return None;
    }
    let c_name = std::ffi::CString::new(name.as_str()).ok()?;
    // SAFETY: `c_name` is a valid NUL-terminated string.
    let index = unsafe { libc::if_nametoindex(c_name.as_ptr()) };
    Some(DefaultInterface { name, index })
}

/// Background monitor that watches for default WAN interface changes and publishes
/// updates over a [`tokio::sync::watch`] channel. Stops automatically on [`Drop`].
pub struct DefaultInterfaceMonitor {
    rx: watch::Receiver<Option<DefaultInterface>>,
    task: tokio::task::JoinHandle<()>,
}

impl DefaultInterfaceMonitor {
    /// Start monitoring the host's default interface every `interval`, ignoring `excluded`
    /// interface names (for example the local TUN adapter name).
    pub fn start(excluded: Vec<String>, interval: Duration) -> Self {
        let excluded = Arc::new(excluded);
        Self::start_with_probe(interval, move || detect_default_interface(&excluded))
    }

    /// Start a monitor driven by a custom probe closure (useful for testing).
    pub fn start_with_probe<F>(interval: Duration, probe: F) -> Self
    where
        F: Fn() -> Option<DefaultInterface> + Send + Sync + 'static,
    {
        let initial = probe();
        let (tx, rx) = watch::channel(initial);
        let period = interval.max(Duration::from_millis(50));
        let task = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(period);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            // First tick fires immediately; we already ran the initial probe synchronously.
            ticker.tick().await;
            loop {
                ticker.tick().await;
                let next = probe();
                if *tx.borrow() != next {
                    let _ = tx.send(next);
                }
            }
        });
        Self { rx, task }
    }

    /// Return the most recently observed default interface.
    pub fn current(&self) -> Option<DefaultInterface> {
        self.rx.borrow().clone()
    }

    /// Subscribe to future default-interface change notifications.
    pub fn subscribe(&self) -> watch::Receiver<Option<DefaultInterface>> {
        self.rx.clone()
    }
}

impl Drop for DefaultInterfaceMonitor {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn parse_proc_net_route_picks_lowest_metric_and_skips_excluded() {
        let sample = "\
Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT
tun0\t00000000\t0100000A\t0003\t0\t0\t10\t00000000\t0\t0\t0
wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0
eth0\t00000000\t0100A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0
eth1\t00000000\t0100A8C0\t0001\t0\t0\t5\t00000000\t0\t0\t0
";
        let excluded = vec!["tun0".to_owned()];
        assert_eq!(
            parse_proc_net_route(sample, &excluded).as_deref(),
            Some("eth0")
        );
        let excluded_both = vec!["tun0".to_owned(), "eth0".to_owned()];
        assert_eq!(
            parse_proc_net_route(sample, &excluded_both).as_deref(),
            Some("wlan0")
        );
        // When all gateway routes are excluded, fall back to on-link default route.
        let excluded_all_gw = vec!["tun0".to_owned(), "eth0".to_owned(), "wlan0".to_owned()];
        assert_eq!(
            parse_proc_net_route(sample, &excluded_all_gw).as_deref(),
            Some("eth1")
        );
    }

    #[test]
    fn parse_proc_net_ipv6_route_picks_gateway_then_onlink_and_skips_excluded() {
        let sample = "\
00000000000000000000000000000000 00 00000000000000000000000000000000 00 fe800000000000000000000000000001 00000064 00000001 00000000 00000003 tun0
00000000000000000000000000000000 00 00000000000000000000000000000000 00 fe800000000000000000000000000001 00000200 00000001 00000000 00000003 eth0
00000000000000000000000000000000 00 00000000000000000000000000000000 00 00000000000000000000000000000000 00000010 00000001 00000000 00000001 wg0
";
        assert_eq!(
            parse_proc_net_ipv6_route(sample, &["tun0".to_owned()]).as_deref(),
            Some("eth0")
        );
        assert_eq!(
            parse_proc_net_ipv6_route(sample, &["tun0".to_owned(), "eth0".to_owned()]).as_deref(),
            Some("wg0")
        );
    }

    #[tokio::test]
    async fn monitor_publishes_changes_and_stops_on_drop() {
        let step = Arc::new(AtomicUsize::new(0));
        let step_probe = Arc::clone(&step);
        let monitor =
            DefaultInterfaceMonitor::start_with_probe(Duration::from_millis(50), move || {
                let n = step_probe.fetch_add(1, Ordering::Relaxed);
                if n == 0 {
                    Some(DefaultInterface {
                        name: "eth0".to_owned(),
                        index: 2,
                    })
                } else {
                    Some(DefaultInterface {
                        name: "wlan0".to_owned(),
                        index: 3,
                    })
                }
            });
        assert_eq!(
            monitor.current().as_ref().map(|i| i.name.as_str()),
            Some("eth0")
        );
        let mut rx = monitor.subscribe();
        tokio::time::timeout(Duration::from_secs(1), rx.changed())
            .await
            .expect("interface change should fire")
            .expect("channel should stay open");
        assert_eq!(rx.borrow().as_ref().map(|i| i.name.as_str()), Some("wlan0"));
        drop(monitor);
    }
}
