//! Where the operating system keeps its hosts file and its DNS servers.
//!
//! With honk's TUN up, the system's resolver asks the TUN's DNS address, so a lookup honk itself
//! makes through it would come back to honk. On Windows `strict_route` even blocks the other
//! adapters. Such lookups go straight to the system's other servers instead.

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

/// The addresses at which honk's TUNs answer DNS.
static TUN_SERVERS: parking_lot::RwLock<Vec<IpAddr>> = parking_lot::RwLock::new(Vec::new());

/// Registers the DNS addresses of a TUN before it starts.
pub fn register_tun_servers(servers: impl IntoIterator<Item = IpAddr>) {
    let mut own = TUN_SERVERS.write();
    for server in servers {
        if !own.contains(&server) {
            own.push(server);
        }
    }
    drop(own);
    // The system's resolver may have answered through another adapter until now.
    crate::bootstrap::clear_bootstrap_cache();
}

pub fn hosts_path() -> PathBuf {
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        PathBuf::from(root).join(r"System32\drivers\etc\hosts")
    } else {
        PathBuf::from("/etc/hosts")
    }
}

/// The system's DNS servers other than honk's TUN, maybe none. `None` without such a TUN: the
/// system's own resolver is safe to ask then.
pub fn nameservers_beside_tun() -> Option<Vec<SocketAddr>> {
    let own = TUN_SERVERS.read().clone();
    // Android names its servers in no file.
    if own.is_empty() || cfg!(target_os = "android") {
        return None;
    }
    let servers = system_nameservers(&own);
    Some(
        servers
            .into_iter()
            .map(|ip| SocketAddr::new(ip, 53))
            .collect(),
    )
}

#[cfg(not(windows))]
fn system_nameservers(own: &[IpAddr]) -> Vec<IpAddr> {
    ["/run/systemd/resolve/resolv.conf", "/etc/resolv.conf"]
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .map(|contents| servers_beside(&contents, own))
        .find(|servers| !servers.is_empty())
        .unwrap_or_default()
}

/// systemd-resolved's stub is left out as well: it asks the TUN's address.
#[cfg(any(not(windows), test))]
fn servers_beside(resolv_conf: &str, own: &[IpAddr]) -> Vec<IpAddr> {
    let stub = IpAddr::from([127, 0, 0, 53]);
    let mut servers = parse_nameservers(resolv_conf);
    // Without its zone a link-local address is unreachable.
    servers.retain(|ip| {
        *ip != stub
            && !own.contains(ip)
            && !matches!(ip, IpAddr::V6(v6) if v6.is_unicast_link_local())
    });
    servers
}

/// The distinct `nameserver` addresses of a `resolv.conf`, without their zones.
pub fn parse_nameservers(resolv_conf: &str) -> Vec<IpAddr> {
    let mut servers = Vec::new();
    for line in resolv_conf.lines() {
        let trimmed = line.split('#').next().unwrap_or("").trim();
        let mut parts = trimmed.split_whitespace();
        if parts.next() == Some("nameserver")
            && let Some(raw_ip) = parts.next()
            && let Ok(ip) = raw_ip.split('%').next().unwrap_or(raw_ip).parse::<IpAddr>()
            && !servers.contains(&ip)
        {
            servers.push(ip);
        }
    }
    servers
}

/// The DNS servers of the physical adapter.
///
/// shortcut: reads the adapter's IPv4 settings only, so honk's system lookups fail on a host with
/// only IPv6 DNS servers; read `Tcpip6` too when such a host needs it.
#[cfg(windows)]
fn system_nameservers(own: &[IpAddr]) -> Vec<IpAddr> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    const INTERFACES: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
    let Some(local) = crate::util::physical_ipv4() else {
        return Vec::new();
    };
    let Ok(interfaces) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(INTERFACES) else {
        return Vec::new();
    };
    let mut servers = interfaces
        .enum_keys()
        .flatten()
        .filter_map(|name| interfaces.open_subkey(name).ok())
        .map(|key| adapter_nameservers(local, |value| key.get_value(value).unwrap_or_default()))
        .find(|servers| !servers.is_empty())
        .unwrap_or_default();
    servers.retain(|ip| !own.contains(ip));
    servers
}

/// The servers in one adapter's registry values when `local` is its address. A server the user
/// set, for the network or the adapter, replaces those from DHCP.
#[cfg(any(windows, test))]
fn adapter_nameservers(local: IpAddr, value: impl Fn(&str) -> String) -> Vec<IpAddr> {
    let addresses = |name: &str| -> Vec<IpAddr> {
        value(name)
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    if !["IPAddress", "DhcpIPAddress"]
        .iter()
        .any(|name| addresses(name).contains(&local))
    {
        return Vec::new();
    }
    ["ProfileNameServer", "NameServer", "DhcpNameServer"]
        .iter()
        .map(|name| addresses(name))
        .find(|servers| !servers.is_empty())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adapter_is_found_by_its_address_and_its_set_servers_win() {
        let local = "192.168.1.5".parse().unwrap();
        let servers = |values: &[(&str, &str)]| {
            adapter_nameservers(local, |name| {
                values
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map_or_else(String::new, |(_, value)| (*value).to_owned())
            })
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
        };
        let dhcp = ("DhcpNameServer", "192.168.1.1 192.168.1.2");
        assert_eq!(
            servers(&[("DhcpIPAddress", "192.168.1.5"), ("NameServer", ""), dhcp]),
            ["192.168.1.1", "192.168.1.2"]
        );
        assert_eq!(
            servers(&[
                ("IPAddress", "10.0.0.2\n192.168.1.5"),
                ("NameServer", "9.9.9.9,1.1.1.1"),
                dhcp
            ]),
            ["9.9.9.9", "1.1.1.1"]
        );
        assert!(servers(&[("DhcpIPAddress", "192.168.1.50"), dhcp]).is_empty());
    }

    #[test]
    fn a_tun_and_the_stub_that_asks_it_are_no_servers_for_honk() {
        let own = ["172.19.0.2".parse().unwrap()];
        let servers = |conf| servers_beside(conf, &own);
        assert_eq!(
            servers("nameserver 172.19.0.2\nnameserver 192.168.1.1\nnameserver fe80::1%eth0\n"),
            ["192.168.1.1".parse::<IpAddr>().unwrap()]
        );
        assert!(servers("nameserver 127.0.0.53\n").is_empty());
    }

    #[test]
    fn without_a_tun_the_system_resolver_is_left_alone() {
        assert!(nameservers_beside_tun().is_none());
    }

    /// The build machine has an IPv4 default route and a DNS server.
    #[cfg(windows)]
    #[test]
    fn windows_names_its_hosts_file_and_adapter_servers() {
        assert!(hosts_path().exists());
        assert!(!system_nameservers(&[]).is_empty());
    }
}
