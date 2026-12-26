//! Connects the process's Tailscale engines to the userspace router: rules, groups and DNS
//! reach a tailnet, and an engine's `detour` and inbound forwarding reach the outbounds.

use std::sync::Arc;

use honk_group::alive::{AliveDialerSet, IpVersion, ProbeDomain};
use honk_provider::download_route::SharedOutbounds;

use super::{UserspaceRouter, UserspaceState};
use crate::tailscale::TailscaleManager;

type SharedState = Arc<parking_lot::RwLock<Arc<UserspaceState>>>;

pub(super) struct Tailnets {
    pub(super) manager: Arc<TailscaleManager>,
    /// What the engines dial through; follows the active state.
    outbounds: SharedOutbounds,
}

impl Tailnets {
    pub(super) fn serve_dns(&self, state: &UserspaceState) {
        let lookup = |name: &str| self.manager.get(name);
        state.dns_pool.sync_tailscale_handles(lookup);
    }

    /// Hands the engines the active state. A task does it because routing waits on an async
    /// lock; it reads the state under that lock, so the last of several tasks wins.
    pub(super) fn publish(&self, state: &SharedState) {
        let (outbounds, state) = (self.outbounds.clone(), Arc::clone(state));
        tokio::spawn(async move {
            let mut router = outbounds.router.write().await;
            let mut config = outbounds.config.write().await;
            let state = Arc::clone(&state.read());
            *router = state.router.clone();
            *config = Arc::clone(&state.config);
            *outbounds.group_manager.write() = Arc::clone(&state.groups);
            *outbounds.runtime_registry.write() = Arc::clone(&state.runtimes);
        });
    }
}

/// Groups pass over a tailnet that is not connected, for example while its login is pending.
fn set_connected(alive: &AliveDialerSet, tailnet: uuid::Uuid, connected: bool) {
    for domain in [ProbeDomain::Tcp, ProbeDomain::DataUdp] {
        for family in [IpVersion::V4, IpVersion::V6] {
            if connected {
                alive.report_available_traffic(tailnet, domain, family);
            } else {
                alive.report_unavailable_forced(tailnet, domain, family);
            }
        }
    }
}

impl UserspaceRouter {
    /// Starts the engines of the Tailscale endpoints this router was built with.
    pub(crate) async fn start_tailscale(&self) -> anyhow::Result<Arc<TailscaleManager>> {
        let outbounds = self.shared_outbounds();
        let manager = TailscaleManager::start_all_with_outbounds(
            &self.started,
            self.state_db.clone(),
            Some(outbounds.clone()),
            Arc::new(|name| tracing::debug!(instance = %name, "tailscale liveness changed")),
        )
        .await?;
        self.attach_tailnets(Arc::clone(&manager), outbounds);
        Ok(manager)
    }

    fn shared_outbounds(&self) -> SharedOutbounds {
        let state = self.state();
        SharedOutbounds {
            router: Arc::new(tokio::sync::RwLock::new(state.router.clone())),
            config: Arc::new(tokio::sync::RwLock::new(Arc::clone(&state.config))),
            group_manager: Arc::new(parking_lot::RwLock::new(Arc::clone(&state.groups))),
            proxy_registry: Arc::clone(&self.registry),
            runtime_registry: Arc::new(parking_lot::RwLock::new(Arc::clone(&state.runtimes))),
        }
    }

    fn attach_tailnets(&self, manager: Arc<TailscaleManager>, outbounds: SharedOutbounds) {
        manager.register_outbounds(&self.registry);
        for tailnet in self.started.tailscales() {
            let Some(handle) = manager.get(&tailnet.name) else {
                continue;
            };
            let (alive, id) = (Arc::clone(&self.alive), tailnet.id);
            let mut ready = handle.readiness_watcher();
            set_connected(&alive, id, *ready.borrow_and_update());
            tokio::spawn(async move {
                while ready.changed().await.is_ok() {
                    set_connected(&alive, id, *ready.borrow_and_update());
                }
            });
        }
        // A reload that runs meanwhile must see the engines, or this must see its state.
        let _sources = self.sources.lock();
        let tailnets = self
            .tailnets
            .get_or_init(|| Tailnets { manager, outbounds });
        tailnets.serve_dns(&self.state());
        tailnets.publish(&self.state);
    }
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, SocketAddr};
    use std::time::Duration;

    use honk_config::Config;
    use honk_tailscale::control::{ControlEvent, DnsMapConfig, MapSnapshot, PeerInfo};
    use honk_tailscale::engine::TailscaleEngine;
    use honk_tailscale::keys::NodeIdentity;
    use honk_tailscale::transport::MarkedDirectTransport;

    use super::super::RouteDecision;
    use super::*;

    fn config(last: &str) -> Config {
        let config = serde_json::json!({
            "endpoints": [{
                "type": "tailscale", "tag": "home", "control_url": "http://127.0.0.1:9"
            }],
            "outbounds": [
                { "type": "selector", "tag": "pick", "outbounds": ["home", "direct"] }
            ],
            "dns": {
                "servers": [
                    { "tag": "tailnet", "type": "tailscale", "endpoint": "home" },
                    { "tag": "other", "type": "hosts" }
                ],
                "rules": [{ "preferred_by": "tailnet", "server": "tailnet" }],
                "final": "other"
            },
            "route": {
                "rules": [{ "ip_cidr": ["100.64.0.0/10"], "outbound": "home" }],
                "final": last
            }
        });
        Config::from_json_str(&config.to_string()).unwrap()
    }

    fn router() -> UserspaceRouter {
        UserspaceRouter::from_config(&config("direct"), None, None).unwrap()
    }

    fn decide(router: &UserspaceRouter, ip: &str) -> RouteDecision {
        let source = "127.0.0.1:50000".parse().unwrap();
        let ip = ip.parse::<IpAddr>().unwrap();
        router.decide(None, Some(ip), 443, source, "tcp", None)
    }

    fn snapshot() -> MapSnapshot {
        let peer = PeerInfo {
            id: 1,
            node_key: NodeIdentity::generate().node.public,
            disco_key: None,
            name: "nas.tailnet.ts.net.".into(),
            addresses: vec!["100.64.0.2/32".parse().unwrap()],
            allowed_ips: vec!["100.64.0.2/32".parse().unwrap()],
            endpoints: Vec::new(),
            home_derp: None,
            online: true,
            hybrid: false,
        };
        MapSnapshot {
            self_addresses: vec!["100.64.0.1/32".parse().unwrap()],
            peers: vec![peer],
            dns_config: Some(DnsMapConfig {
                hosts: [(
                    "nas.tailnet.ts.net".to_owned(),
                    vec!["100.64.0.2".parse().unwrap()],
                )]
                .into(),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    /// An engine without a control server, connected when it has a snapshot.
    fn manager(
        snapshot: Option<MapSnapshot>,
    ) -> (
        Arc<TailscaleManager>,
        tokio::sync::mpsc::Sender<ControlEvent>,
    ) {
        let (engine, handle, control) = TailscaleEngine::from_manual_snapshot_for_tests(
            NodeIdentity::generate(),
            Arc::new(MarkedDirectTransport::new(0, None)),
            snapshot,
        );
        let manager = TailscaleManager::with_engine_for_test("home", engine, handle);
        (manager, control)
    }

    #[test]
    fn rules_and_groups_reach_a_tailnet() {
        let router = router();
        for last in ["home", "pick"] {
            router.reload(&config(last)).unwrap();
            // The APIs reload what is active.
            router.reload(&router.config()).unwrap();
            for ip in ["100.64.0.2", "192.0.2.1"] {
                let decision = decide(&router, ip);
                assert!(
                    matches!(&decision, RouteDecision::Node(target) if target.node.name == "home"),
                    "{last} {ip}: {decision:?}"
                );
            }
        }
    }

    #[tokio::test]
    async fn a_tailnet_answers_its_names_also_after_a_reload() {
        let router = router();
        let name = "nas.tailnet.ts.net";
        let unknown = router.dns_resolver().resolve_without_fallback(name).await;
        assert!(unknown.is_err());
        let (manager, _control) = manager(Some(snapshot()));
        router.attach_tailnets(Arc::clone(&manager), router.shared_outbounds());
        for _ in 0..2 {
            let resolver = router.dns_resolver();
            let found = resolver.resolve_without_fallback(name).await.unwrap();
            assert_eq!(
                found.into_addrs(),
                ["100.64.0.2".parse::<IpAddr>().unwrap()]
            );
            router.reload(&config("direct")).unwrap();
        }
        manager.shutdown().await;
    }

    #[tokio::test]
    async fn the_engines_dial_through_the_reloaded_rules() {
        let router = router();
        let (manager, _control) = manager(Some(snapshot()));
        let outbounds = router.shared_outbounds();
        router.attach_tailnets(Arc::clone(&manager), outbounds.clone());
        router.reload(&config("block")).unwrap();
        let blocked = async {
            loop {
                let target = ("192.0.2.1", 443);
                let shared = outbounds.outbounds();
                let decision = shared
                    .decide(None, "test", "test", target, None, None)
                    .await;
                if decision.unwrap().outbound_tag == "block" {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(5), blocked)
            .await
            .expect("the engines follow a reload");
        manager.shutdown().await;
    }

    #[tokio::test]
    async fn a_group_passes_over_a_tailnet_until_it_connects() {
        let router = router();
        let (manager, control) = manager(None);
        router.attach_tailnets(Arc::clone(&manager), router.shared_outbounds());
        let home = router.state().nodes["home"].id;
        let alive = |domain, family| router.alive_set().is_alive_for(home, domain, family);
        assert!(!alive(ProbeDomain::Tcp, IpVersion::V4));
        router.reload(&config("direct")).unwrap();
        assert!(
            !alive(ProbeDomain::DataUdp, IpVersion::V6),
            "a reload keeps it"
        );

        control.send(ControlEvent::Map(snapshot())).await.unwrap();
        let connected = async {
            while !alive(ProbeDomain::DataUdp, IpVersion::V6) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(5), connected)
            .await
            .expect("the tailnet connects");
        assert!(alive(ProbeDomain::Tcp, IpVersion::V4));
        manager.shutdown().await;
    }

    #[tokio::test]
    async fn a_failed_dial_does_not_mark_the_tailnet_dead() {
        let router = router();
        let state = router.state();
        let node = state.nodes["home"].clone();
        assert!(!router.alive_set().is_registered(node.id));
        let target = honk_group::group::OwnedTarget::node(node.clone());
        let peer: SocketAddr = "100.64.0.9:443".parse().unwrap();
        for _ in 0..5 {
            let dialed = router
                .dial_node(
                    &state,
                    &target,
                    &honk_inbound::TargetAddr::Ip(peer),
                    "127.0.0.1:50000".parse().unwrap(),
                    IpVersion::V4,
                )
                .await;
            assert!(dialed.is_err(), "no engine runs");
        }
        let alive = router.alive_set();
        assert!(alive.is_alive_for(node.id, ProbeDomain::Tcp, IpVersion::V4));
    }
}
