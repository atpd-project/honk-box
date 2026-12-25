//! Proxy server addresses for the Windows TUN loop-bypass list.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr};

use honk_config::Config;

/// Resolve all configured outbound node server addresses to IPv4 addresses
/// before installing default routes, so they can be pinned to the physical
/// gateway to avoid proxy traffic looping back into Wintun.
pub async fn collect_bypass_server_ips(cfg: &Config) -> Vec<Ipv4Addr> {
    let mut ips = BTreeSet::new();
    for node in cfg.nodes() {
        let host = if !node.host.is_empty() {
            node.host.as_str()
        } else {
            node.address.as_str()
        };
        if host.is_empty() {
            continue;
        }
        if let Ok(ip) = host.parse::<IpAddr>() {
            if let IpAddr::V4(v4) = ip
                && !v4.is_loopback()
                && !v4.is_unspecified()
            {
                ips.insert(v4);
            }
            continue;
        }
        // The lookup the dial makes, so the pinned addresses are the dialed ones.
        if let Ok(addrs) = honk_transport::bootstrap::resolve(host).await {
            for ip in addrs {
                if let IpAddr::V4(v4) = ip
                    && !v4.is_loopback()
                    && !v4.is_unspecified()
                {
                    ips.insert(v4);
                }
            }
        }
    }
    ips.into_iter().collect()
}
