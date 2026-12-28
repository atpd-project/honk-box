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

/// Startup-only bypass snapshot that invokes its resolver at most once so
/// subsequent reloads neither re-resolve node IPs nor mutate `Config`.
#[derive(Default)]
pub struct StartupBypassSnapshot {
    captured: tokio::sync::OnceCell<Vec<Ipv4Addr>>,
}

impl StartupBypassSnapshot {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn get_or_collect<F, Fut>(&self, collect: F) -> &[Ipv4Addr]
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Vec<Ipv4Addr>>,
    {
        self.captured.get_or_init(collect).await.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use honk_config::inbound::{CliTunOptions, synthesize_cli_tun};
    use honk_config::node::Node;
    use honk_config::reload_policy::shared_restart_required_fields;

    #[tokio::test]
    async fn bypass_snapshot_runs_once_and_node_reload_adds_no_tun_diff() {
        let calls = AtomicUsize::new(0);
        let snapshot = StartupBypassSnapshot::new();
        let opts = CliTunOptions {
            name: "honk".to_owned(),
            ip: Ipv4Addr::new(198, 18, 0, 1),
            auto_route: true,
        };

        let mut startup_cfg = Config::default();
        synthesize_cli_tun(&mut startup_cfg, Some(&opts)).unwrap();
        let first = snapshot
            .get_or_collect(|| async {
                calls.fetch_add(1, Ordering::SeqCst);
                vec![Ipv4Addr::new(203, 0, 113, 1)]
            })
            .await
            .to_vec();

        // Reload changes nodes, re-synthesizes CLI TUN, and re-queries snapshot.
        let mut reloaded_cfg = Config::default();
        reloaded_cfg
            .outbounds
            .push(honk_config::OutboundItem::Node(Box::new(Node {
                name: "new-node".to_owned(),
                host: "198.51.100.7".to_owned(),
                ..Default::default()
            })));
        synthesize_cli_tun(&mut reloaded_cfg, Some(&opts)).unwrap();
        let second = snapshot
            .get_or_collect(|| async {
                calls.fetch_add(1, Ordering::SeqCst);
                vec![Ipv4Addr::new(198, 51, 100, 7)]
            })
            .await
            .to_vec();

        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(first, second);
        assert!(shared_restart_required_fields(&startup_cfg, &reloaded_cfg).is_empty());
    }
}
