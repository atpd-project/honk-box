//! Thin cross-platform [`InboundRouter`] facade over [`crate::engine::EngineCore`].
use crate::{
    connection_tracker::ConnectionTracker,
    engine::{EngineCore, MutationCancelled, PublishedEngineView},
    mode::{ModeMutationError, ModeState, SharedModeState},
    stats::StatsManager,
};
use async_trait::async_trait;
use honk_config::{Config, node::Node};
use honk_dns::DnsResolver;
use honk_endpoint::{Endpoint, EndpointManager};
use honk_group::{
    alive::AliveDialerSet,
    group::{GroupManager, OwnedTarget},
};
use honk_inbound::{InboundMeta, InboundRouter, InboundStatus, TargetAddr};
use honk_outbound::{
    proxy::{AsyncReadWrite, PacketTransport, ProxyRegistry},
    runtime::OutboundRuntimeRegistry,
};
use honk_provider::state::StateDb;
use std::{
    collections::HashMap,
    io,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

mod decide;
mod inspect;

/// Update the global WAN egress interface used by bypass-marked outbound sockets.
pub use honk_transport::util::set_wan_device;

/// Optional platform hook resolving a client socket's owning process name.
pub use crate::flow_router::ProcessLookupFn;

/// Resolved outbound decision from [`UserspaceRouter::decide`].
#[derive(Clone)]
pub enum RouteDecision {
    Direct,
    Block,
    Node(Box<OwnedTarget>),
    Endpoint(Arc<dyn Endpoint>),
}

impl std::fmt::Debug for RouteDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Direct => f.write_str("Direct"),
            Self::Block => f.write_str("Block"),
            Self::Node(n) => f.debug_tuple("Node").field(&n.node.name).finish(),
            Self::Endpoint(ep) => f.debug_tuple("Endpoint").field(&ep.tag()).finish(),
        }
    }
}

/// Thin facade delegating routing, reload, mode, and subscriptions to [`EngineCore`].
pub struct UserspaceRouter {
    core: Arc<EngineCore>,
}

impl UserspaceRouter {
    pub fn from_config(
        cfg: &Config,
        outbound_override: Option<&str>,
        process_lookup: Option<ProcessLookupFn>,
    ) -> anyhow::Result<Self> {
        Self::from_config_with_options(cfg, outbound_override, process_lookup, true, None)
    }
    pub fn from_config_with_options(
        cfg: &Config,
        outbound_override: Option<&str>,
        process_lookup: Option<ProcessLookupFn>,
        instance_locked: bool,
        legacy_config_dir: Option<&std::path::Path>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            core: EngineCore::build_with_options(
                cfg,
                outbound_override,
                process_lookup,
                None,
                instance_locked,
                legacy_config_dir,
            )?,
        })
    }
    #[cfg(feature = "native_api")]
    pub fn from_config_with_observation(
        cfg: &Config,
        outbound_override: Option<&str>,
        process_lookup: Option<ProcessLookupFn>,
        instance_locked: bool,
        legacy_config_dir: Option<&std::path::Path>,
        observation: Option<Arc<crate::observe::Observation>>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            core: EngineCore::build_with_observation(
                cfg,
                outbound_override,
                process_lookup,
                None,
                instance_locked,
                legacy_config_dir,
                observation,
            )?,
        })
    }
    pub fn engine(&self) -> &Arc<EngineCore> {
        &self.core
    }
    pub async fn run_daemon_mutation<T, F>(&self, fut: F) -> Result<T, MutationCancelled>
    where
        T: Send + 'static,
        F: std::future::Future<Output = T> + Send + 'static,
    {
        self.core.run_daemon_mutation(fut).await
    }
    pub fn with_os_resolver(self, server: Option<IpAddr>) -> Self {
        self.core.set_os_resolver(server);
        self
    }
    fn view(&self) -> Arc<PublishedEngineView> {
        self.core.view()
    }
    /// Atomically reload and persist under a single `reload_lock`, rolling back on persist error.
    pub async fn reload_and_persist<E>(
        &self,
        cfg: &Config,
        persist: impl FnOnce() -> Result<(), E>,
    ) -> Result<Result<(), E>, anyhow::Error> {
        match self.core.reload_and_persist(cfg.clone(), persist).await? {
            Ok(outcome) => {
                anyhow::ensure!(outcome.accepted(), "configuration reload rejected");
                Ok(Ok(()))
            }
            Err(err) => Ok(Err(err)),
        }
    }
    /// Atomically reload routing rules, groups, nodes, runtimes, and DNS via [`EngineCore`].
    pub async fn reload(&self, cfg: &Config) -> anyhow::Result<()> {
        let outcome = self
            .core
            .reload_config(cfg.clone(), Vec::new())
            .await
            .map_err(anyhow::Error::from)?;
        anyhow::ensure!(outcome.accepted(), "configuration reload rejected");
        let restart = self.restart_sections(cfg);
        if !restart.is_empty() {
            tracing::warn!(
                sections = restart.join(", "),
                "configuration reloaded, except for sections that only a restart applies"
            );
        }
        Ok(())
    }
    pub fn subscriptions(&self) -> Vec<honk_config::subscription::Subscription> {
        self.view()
            .config
            .subscriptions
            .iter()
            .filter(|subscription| subscription.enabled)
            .cloned()
            .collect()
    }
    pub fn has_subscription_nodes(&self, name: &str) -> bool {
        let view = self.view();
        let delivered = self.core.delivered_subscriptions.lock();
        view.config
            .subscriptions
            .iter()
            .find(|s| s.name == name)
            .is_some_and(|s| delivered.contains(&s.id))
    }
    /// Merges nodes for each named enabled subscription through [`EngineCore`].
    pub async fn set_subscription_nodes(
        &self,
        fetched: HashMap<String, Vec<Node>>,
    ) -> anyhow::Result<usize> {
        let mut total = 0usize;
        for (name, mut nodes) in fetched {
            let Some((sub, rev)) = self.core.authorized_subscription(&name)? else {
                continue;
            };
            if let Some(dialer) = &sub.override_dialer {
                nodes.retain_mut(|node| dialer.apply_to_node(node));
            }
            let reply = self
                .core
                .merge_authorized_subscription(sub.id, rev, nodes, Vec::new())
                .await;
            anyhow::ensure!(
                reply.outcome.accepted(),
                "subscription '{name}' merge rejected"
            );
            total += reply.node_count;
        }
        Ok(total)
    }
    pub async fn refresh_subscription(&self, name: &str) -> anyhow::Result<usize> {
        self.core.refresh_subscription(name).await
    }
    pub fn config(&self) -> Arc<Config> {
        Arc::clone(&self.view().config)
    }
    pub fn endpoints(&self) -> Arc<EndpointManager> {
        Arc::clone(&self.view().endpoints)
    }
    pub fn alive_set(&self) -> &Arc<AliveDialerSet> {
        &self.core.alive_set
    }
    pub fn dns_resolver(&self) -> Arc<DnsResolver> {
        Arc::clone(&self.core.dns_resolver)
    }
    pub fn clear_dns_names(&self) {
        self.core.state.dns_names.clear();
    }
    pub fn check_schedule(&self) -> (Duration, Duration) {
        self.core.check_schedule()
    }
    pub fn connection_tracker(&self) -> &Arc<ConnectionTracker> {
        &self.core.connection_tracker
    }
    pub fn stats(&self) -> &Arc<StatsManager> {
        &self.core.stats
    }
    pub fn state_db(&self) -> Option<Arc<StateDb>> {
        self.core.state_db.clone()
    }
    pub fn mode_state(&self) -> &SharedModeState {
        self.core.state.mode_controller.shared_state()
    }
    pub async fn set_mode(&self, mode: &str) -> Result<ModeState, ModeMutationError> {
        self.core.set_clash_mode(mode.to_owned()).await
    }
    pub async fn set_global_selection(
        &self,
        selection: String,
    ) -> Result<ModeState, ModeMutationError> {
        self.core.set_clash_global_selection(selection).await
    }
    pub fn publish_mode(&self) {
        self.core.publish_mode();
    }
    pub fn groups(&self) -> Arc<GroupManager> {
        Arc::clone(&self.view().groups)
    }
    pub fn outbound_view(&self) -> (Arc<Config>, Arc<GroupManager>, Arc<OutboundRuntimeRegistry>) {
        let view = self.view();
        (
            Arc::clone(&view.config),
            Arc::clone(&view.groups),
            Arc::clone(&view.runtimes),
        )
    }
    pub fn proxy_registry(&self) -> &Arc<ProxyRegistry> {
        &self.core.proxy_registry
    }
    pub fn group_names(&self) -> Vec<String> {
        self.view()
            .config
            .groups()
            .map(|g| g.name.clone())
            .collect()
    }
    pub fn nodes(&self) -> Arc<HashMap<String, Node>> {
        let view = self.view();
        Arc::new(
            view.config
                .nodes()
                .map(|n| (n.name.clone(), n.clone()))
                .collect(),
        )
    }
    pub fn rule_summaries(&self) -> Vec<(String, String, String)> {
        self.view()
            .config
            .routing
            .rules
            .iter()
            .map(|r| {
                let c = &r.condition;
                let (kind, list) = [
                    ("DOMAIN-SUFFIX", &c.domain_suffix),
                    ("DOMAIN", &c.domain),
                    ("IP-CIDR", &c.ip),
                    ("RULE-SET", &c.rule_set),
                    ("PROCESS-NAME", &c.process_name),
                ]
                .into_iter()
                .find(|(_, l)| !l.is_empty())
                .unwrap_or(("RULE", &c.domain));
                (
                    kind.to_owned(),
                    list.first().cloned().unwrap_or_default(),
                    r.outbound.as_str().to_owned(),
                )
            })
            .collect()
    }
}

#[async_trait]
impl InboundRouter for UserspaceRouter {
    async fn open_tcp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        self.core.flow_router.open_tcp(meta, target).await
    }
    async fn open_tcp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        stream: &mut (dyn tokio::io::AsyncRead + Unpin + Send),
    ) -> io::Result<(Box<dyn AsyncReadWrite>, Vec<u8>)> {
        self.core
            .flow_router
            .open_tcp_with_sniff(meta, target, stream)
            .await
    }
    async fn open_udp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.core.flow_router.open_udp(meta, target).await
    }
    async fn open_udp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        held: &mut Vec<Vec<u8>>,
        more: Option<&mut tokio::sync::mpsc::Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.core
            .flow_router
            .open_udp_with_sniff(meta, target, held, more)
            .await
    }
    fn bridges(&self) -> Option<Arc<[honk_inbound::BridgeVia]>> {
        self.core.flow_router.bridges()
    }
    async fn bridge_flow(
        &self,
        meta: &InboundMeta,
        network: &'static str,
        dst: SocketAddr,
        first: &[u8],
    ) -> Option<honk_inbound::BridgeGrant> {
        self.core
            .flow_router
            .bridge_flow(meta, network, dst, first)
            .await
    }
    fn inbound_started(&self, status: InboundStatus) {
        self.core.flow_router.inbound_started(status);
    }
    fn inbound_stopped(&self, tag: &str) {
        self.core.flow_router.inbound_stopped(tag);
    }
    fn supports_dns(&self) -> bool {
        self.core.flow_router.supports_dns()
    }
    async fn handle_dns(
        &self,
        query: &[u8],
        src_addr: SocketAddr,
        stream: bool,
    ) -> Option<Vec<u8>> {
        self.core
            .flow_router
            .handle_dns(query, src_addr, stream)
            .await
    }
}

#[cfg(test)]
mod bridge;
#[cfg(test)]
mod resolve;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow_router::dns::{FlowDns, SystemDnsFallback};
    use crate::flow_sniff::test_packets::{ECH, quic_hello, tls_hello};
    use honk_config::dns::{DnsConfig, DnsRequestAction};
    use honk_group::alive::{IpVersion, ProbeDomain};
    use honk_group::group::SelectorNetworks;
    use tokio::net::UdpSocket;

    fn flow_dns_for(router: &UserspaceRouter) -> FlowDns {
        FlowDns {
            service: Some(router.core.state.dns_service.clone()),
            reverse: Some(router.core.state.dns_names.clone()),
            default_dns_fallback: router
                .core
                .state
                .raw_default_dns
                .load(std::sync::atomic::Ordering::Relaxed),
            system_fallback: SystemDnsFallback::UserspaceHostOrBesideTun,
            system_resolver: FlowDns::default_system_resolver(),
        }
    }

    fn local_src() -> SocketAddr {
        "127.0.0.1:50000".parse().unwrap()
    }

    fn json_router(config: serde_json::Value) -> anyhow::Result<UserspaceRouter> {
        let config = Config::from_json_str(&config.to_string()).unwrap();
        UserspaceRouter::from_config(&config, None, None)
    }

    fn hysteria2_pair(last: Option<&str>) -> UserspaceRouter {
        let server = |tag: &str, host: &str| {
            serde_json::json!({
                "tag": tag, "type": "hysteria2", "server": host, "server_port": 443,
                "password": "secret", "tls": { "enabled": true, "server_name": "example.com" }
            })
        };
        let mut config = serde_json::json!({
            "outbounds": [
                server("a", "192.0.2.10"),
                server("b", "192.0.2.11"),
                { "tag": "proxy", "type": "fallback", "outbounds": ["a", "b"] }
            ],
            "route": { "final": "proxy" }
        });
        if let Some(last) = last {
            config["outbounds"][2]["final"] = last.into();
        }
        let config = Config::from_json_str(&config.to_string()).unwrap();
        UserspaceRouter::from_config(&config, None, None).unwrap()
    }

    fn kill_all(router: &UserspaceRouter) {
        for node in router.nodes().values() {
            for domain in [ProbeDomain::Tcp, ProbeDomain::DataUdp, ProbeDomain::DnsUdp] {
                for family in [IpVersion::V4, IpVersion::V6] {
                    router
                        .alive_set()
                        .report_unavailable_forced(node.id, domain, family);
                }
            }
        }
    }

    fn exit_router(
        front: SocketAddr,
        land: serde_json::Value,
        last: Option<&str>,
    ) -> UserspaceRouter {
        let mut config = serde_json::json!({
            "outbounds": [
                { "tag": "front", "type": "socks", "server": front.ip(), "server_port": front.port() },
                land,
                { "tag": "inner", "type": "selector", "outbounds": ["front"], "exit": "land" },
                { "tag": "proxy", "type": "selector", "outbounds": ["inner"] },
                { "tag": "all", "type": "selector", "outbounds": ["front", "land"] }
            ],
            "route": { "final": "proxy" }
        });
        if let Some(last) = last {
            config["outbounds"][3]["final"] = last.into();
        }
        let mut config = Config::from_json_str(&config.to_string()).unwrap();
        for tls in config.nodes_mut().filter_map(Node::tls_mut) {
            tls.enabled = false;
        }
        UserspaceRouter::from_config(&config, None, None).unwrap()
    }

    #[test]
    fn raw_health_has_no_address_for_a_detoured_node() {
        let config = Config::from_json_str(
            r#"{
            "outbounds": [
                { "tag": "front", "type": "socks", "server": "127.0.0.1", "server_port": 1080 },
                { "tag": "land", "type": "socks", "server": "127.0.0.1", "server_port": 1081, "detour": "front" },
                { "tag": "elsewhere", "type": "socks", "server": "127.0.0.1", "server_port": 1082, "netns": "lab" }
            ]
        }"#,
        )
        .unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        let raw: HashMap<_, _> = router
            .alive_set()
            .registered_nodes()
            .into_values()
            .map(|node| (node.name, node.raw_probe_address.is_some()))
            .collect();
        assert_eq!(raw.get("front"), Some(&true));
        assert_eq!(raw.get("land"), Some(&false));
        assert_eq!(raw.get("elsewhere"), Some(&false));
    }

    #[test]
    fn raw_health_never_connects_to_an_exit() {
        let router = exit_router(
            "127.0.0.1:1080".parse().unwrap(),
            serde_json::json!({ "tag": "land", "type": "socks", "server": "127.0.0.1", "server_port": 1081 }),
            None,
        );
        for node in router.alive_set().registered_nodes().into_values() {
            assert_eq!(node.raw_probe_address.is_some(), node.name == "front");
        }
    }

    #[test]
    fn raw_health_never_connects_to_a_udp_only_server() {
        let nodes = hysteria2_pair(None).alive_set().registered_nodes();
        assert_eq!(nodes.len(), 2);
        assert!(nodes.values().all(|node| node.raw_probe_address.is_none()));
    }

    #[test]
    fn a_group_with_no_usable_member_goes_direct_only_by_final() {
        let ip = Some("192.0.2.1".parse().unwrap());
        for (last, direct) in [
            (None, false),
            (Some("block"), false),
            (Some("direct"), true),
        ] {
            let router = hysteria2_pair(last);
            let decide =
                |port, protocol| router.decide(None, ip, port, local_src(), protocol, None);
            assert!(matches!(decide(443, "tcp"), RouteDecision::Node(_)));
            kill_all(&router);
            for protocol in ["tcp", "udp"] {
                let decision = decide(443, protocol);
                let expected = if direct {
                    matches!(decision, RouteDecision::Direct)
                } else {
                    matches!(decision, RouteDecision::Block)
                };
                assert!(expected, "final {last:?}, {protocol}: {decision:?}");
            }
        }
    }

    #[tokio::test]
    async fn dns_passes_a_dead_group_only_to_known_resolvers() {
        let router = hysteria2_pair(None).with_os_resolver(Some("192.0.2.54".parse().unwrap()));
        let mut config = (*router.config()).clone();
        config.dns.servers = serde_json::from_value(serde_json::json!([
            { "type": "udp", "tag": "plain", "server": "192.0.2.53" }
        ]))
        .unwrap();
        config.dns.routing.request.fallback = DnsRequestAction::Upstream("plain".to_owned());
        router.reload(&config).await.unwrap();
        kill_all(&router);
        for (ip, port, direct) in [
            (Some("192.0.2.53"), 53, true),
            (Some("192.0.2.54"), 53, true),
            (Some("192.168.1.1"), 53, true),
            (Some("192.168.1.1"), 443, false),
            (Some("192.0.2.1"), 53, false),
            (Some("2001:db8::1"), 53, false),
            (None, 53, false),
        ] {
            let ip: Option<IpAddr> = ip.map(|ip| ip.parse().unwrap());
            for protocol in ["tcp", "udp"] {
                let decision = router.decide(None, ip, port, local_src(), protocol, None);
                let expected = if direct {
                    matches!(decision, RouteDecision::Direct)
                } else {
                    matches!(decision, RouteDecision::Block)
                };
                assert!(expected, "{ip:?}:{port}/{protocol}: {decision:?}");
            }
        }
    }

    #[cfg(all(unix, feature = "ebpf"))]
    #[tokio::test]
    async fn a_provider_override_picks_the_dns_server_of_its_nodes() {
        if crate::test_support::run_exact_in_child(
            "HONK_NODE_RESOLVER_TEST_CHILD",
            "userspace::tests::a_provider_override_picks_the_dns_server_of_its_nodes",
        ) {
            return;
        }
        let server = crate::test_support::name_server([127, 0, 0, 1].into()).await;
        let proxy = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = proxy.local_addr().unwrap().port();
        let config = |resolver: serde_json::Value| {
            let config = serde_json::json!({
                "dns": { "servers": [{
                    "tag": "plain", "type": "udp",
                    "server": server.ip().to_string(), "server_port": server.port()
                }] },
                "providers": [{
                    "type": "remote", "tag": "P", "url": "https://sub.invalid/",
                    "override_dialer": { "domain_resolver": resolver }
                }]
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let router = UserspaceRouter::from_config(&config("plain".into()), None, None).unwrap();
        let node = Node::from_share_link(&format!("socks5://node.invalid:{port}#node")).unwrap();
        router
            .set_subscription_nodes(HashMap::from([("P".to_owned(), vec![node.clone()])]))
            .await
            .unwrap();
        let connect = async |router: &UserspaceRouter| {
            let node = router.nodes()["node"].clone();
            honk_transport::dialer::OutboundDialer::from_node(&node, Duration::from_secs(5))
                .connect_proxy_tcp(&format!("{}:{}", node.host(), node.port))
                .await
        };
        connect(&router).await.unwrap();

        let ipv6 = serde_json::json!({ "server": "plain", "strategy": "ipv6_only" });
        router.reload(&config(ipv6)).await.unwrap();
        router
            .set_subscription_nodes(HashMap::from([("P".to_owned(), vec![node])]))
            .await
            .unwrap();
        let error = connect(&router).await.unwrap_err().to_string();
        assert!(error.contains("no A/AAAA records"), "{error}");
    }

    #[test]
    fn a_group_without_a_usable_exit_path_never_goes_direct() {
        let router = exit_router(
            "127.0.0.1:1080".parse().unwrap(),
            serde_json::json!({ "tag": "land", "type": "socks", "server": "127.0.0.1", "server_port": 1081 }),
            None,
        );
        let ip: IpAddr = "192.0.2.1".parse().unwrap();
        let decide =
            |port, protocol| router.decide(None, Some(ip), port, local_src(), protocol, None);
        assert!(matches!(decide(443, "tcp"), RouteDecision::Node(_)));
        assert!(matches!(decide(443, "udp"), RouteDecision::Block));
        assert!(matches!(decide(53, "udp"), RouteDecision::Block));
    }

    #[test]
    fn an_ipv6_target_crosses_an_exit_reached_over_ipv4() {
        let router = exit_router(
            "127.0.0.1:1080".parse().unwrap(),
            serde_json::json!({
                "tag": "land", "type": "trojan", "server": "127.0.0.1", "server_port": 1081,
                "password": "secret"
            }),
            Some("block"),
        );
        for node in router.nodes().values() {
            for domain in [ProbeDomain::Tcp, ProbeDomain::DataUdp] {
                router
                    .alive_set()
                    .report_unavailable_forced(node.id, domain, IpVersion::V6);
            }
        }
        let target = Some("2001:db8::1".parse().unwrap());
        assert!(matches!(
            router.decide(None, target, 443, local_src(), "udp", None),
            RouteDecision::Node(n) if n.route().is_some()
        ));
    }

    #[test]
    fn routes_by_pname_domain_cidr_and_srs() {
        let srs_bytes = honk_router::srs::SrsRuleSet::from_source_json(
            r#"{ "version": 3, "rules": [{ "domain_suffix": ["anthropic.com"] }] }"#,
        )
        .expect("build srs")
        .to_bytes()
        .expect("encode srs");
        let dir = tempfile::tempdir().unwrap();
        let srs_path = dir.path().join("ai.srs");
        std::fs::write(&srs_path, &srs_bytes).unwrap();
        let json = format!(
            r#"{{
                "outbounds": [
                    {{ "tag": "proxy_a", "type": "socks", "server": "127.0.0.1", "server_port": 1080 }},
                    {{ "tag": "g_proxy", "type": "selector", "outbounds": ["proxy_a"] }}
                ],
                "route": {{
                    "rule_set": [
                        {{ "tag": "ai-bin", "type": "local", "format": "binary", "path": "{}" }}
                    ],
                    "rules": [
                        {{ "process_name": ["curl"], "outbound": "block" }},
                        {{ "rule_set": "ai-bin", "outbound": "g_proxy" }},
                        {{ "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" }}
                    ],
                    "final": "direct"
                }}
            }}"#,
            srs_path.display().to_string().replace('\\', "\\\\")
        );
        let cfg = Config::from_json_str(&json).expect("parse json");
        let router = UserspaceRouter::from_config(&cfg, None, None).expect("build router");
        assert!(matches!(
            router.decide(
                Some("example.com"),
                None,
                443,
                local_src(),
                "tcp",
                Some("curl.exe")
            ),
            RouteDecision::Block
        ));
        assert!(matches!(
            router.decide(Some("api.anthropic.com"), None, 443, local_src(), "tcp", None),
            RouteDecision::Node(n) if n.node.name == "proxy_a"
        ));
        assert!(matches!(
            router.decide(
                None,
                Some("10.1.2.3".parse().unwrap()),
                80,
                local_src(),
                "tcp",
                None
            ),
            RouteDecision::Direct
        ));
        *router.mode_state().write() = ModeState::new("Direct", "g_proxy");
        assert!(matches!(
            router.decide(
                Some("api.anthropic.com"),
                None,
                443,
                local_src(),
                "tcp",
                None
            ),
            RouteDecision::Direct
        ));
    }

    #[tokio::test]
    async fn reload_atomically_updates_rules_and_wires_dns_resolver() {
        let cfg1 = Config::from_json_str(
            r#"{
                "dns": { "servers": [{ "tag": "cf", "type": "udp", "server": "1.1.1.1" }] },
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": {
                    "rules": [{ "domain": ["blocked.example"], "outbound": "block" }],
                    "final": "direct"
                }
            }"#,
        )
        .expect("cfg1");
        let router = UserspaceRouter::from_config(&cfg1, None, None).expect("router");
        assert!(matches!(
            router.decide(Some("blocked.example"), None, 443, local_src(), "tcp", None),
            RouteDecision::Block
        ));
        let cfg2 = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": {
                    "rules": [{ "domain": ["other.example"], "outbound": "block" }],
                    "final": "direct"
                }
            }"#,
        )
        .expect("cfg2");
        router.reload(&cfg2).await.expect("reload");
        assert!(matches!(
            router.decide(Some("blocked.example"), None, 443, local_src(), "tcp", None),
            RouteDecision::Direct
        ));
        assert!(matches!(
            router.decide(Some("other.example"), None, 443, local_src(), "tcp", None),
            RouteDecision::Block
        ));
    }

    #[tokio::test]
    async fn a_reload_keeps_fetched_nodes_and_a_refresh_keeps_the_reload() {
        let config = |final_outbound: &str, sections: serde_json::Value| {
            let mut value = serde_json::json!({
                "providers": [{ "type": "remote", "tag": "sub", "url": "https://example.com/s" }],
                "outbounds": [
                    { "tag": "own", "type": "socks", "server": "192.0.2.1", "server_port": 1080 }
                ],
                "route": { "final": final_outbound }
            });
            value
                .as_object_mut()
                .unwrap()
                .extend(sections.as_object().unwrap().clone());
            Config::from_json_str(&value.to_string()).unwrap()
        };
        let started = config("own", serde_json::json!({}));
        let router = UserspaceRouter::from_config(&started, None, None).unwrap();
        let provider = config(
            "own",
            serde_json::json!({ "outbounds": [
                { "tag": "own", "type": "socks", "server": "192.0.2.2", "server_port": 1080 }
            ] }),
        );
        let mut fetched = provider.nodes().next().unwrap().clone();
        fetched.name = "fetched".into();
        let nodes = || HashMap::from([("sub".to_owned(), vec![fetched.clone()])]);
        assert_eq!(router.set_subscription_nodes(nodes()).await.unwrap(), 1);
        let reloaded = config("direct", serde_json::json!({}));
        router.reload(&reloaded).await.unwrap();
        assert!(router.nodes().contains_key("fetched"));
        router.set_subscription_nodes(nodes()).await.unwrap();
        assert_eq!(router.config().routing.default_outbound.as_str(), "direct");
        assert!(router.restart_sections(&reloaded).is_empty());
        let listener = serde_json::json!({
            "inbounds": [{ "type": "socks", "listen": "127.0.0.1", "listen_port": 1080 }]
        });
        assert_eq!(
            router.restart_sections(&config("own", listener)),
            ["inbounds"]
        );
    }

    #[tokio::test]
    async fn a_reload_refuses_names_nothing_defines() {
        const URL: &str = "https://sub.invalid/";
        let config = |last: &str, member: &str, provider: &str| {
            let mut config = serde_json::json!({
                "outbounds": [
                    { "tag": "node", "type": "socks", "server": "192.0.2.1", "server_port": 1080 },
                    { "tag": "group", "type": "selector", "outbounds": [member] }
                ],
                "route": { "final": last }
            });
            if !provider.is_empty() {
                config["providers"] = serde_json::json!([
                    { "type": "remote", "tag": "sub", "url": provider }
                ]);
            }
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let router = UserspaceRouter::from_config(&config("node", "node", ""), None, None).unwrap();
        for (last, member) in [("typo", "node"), ("node", "typo")] {
            router.reload(&config(last, member, "")).await.unwrap_err();
            assert_eq!(router.config().routing.default_outbound.as_str(), "node");
        }
        let error = router
            .reload(&config("typo", "node", ""))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("routing.fallback"), "{error}");

        router.reload(&config("group", "node", "")).await.unwrap();
        router
            .reload(&config("fetched", "node", URL))
            .await
            .unwrap();
        let node = Node::from_share_link("socks5://192.0.2.2:1080#fetched").unwrap();
        router
            .set_subscription_nodes(HashMap::from([("sub".to_owned(), vec![node])]))
            .await
            .unwrap();
        router
            .reload(&config("fetched", "node", URL))
            .await
            .unwrap();
        router
            .reload(&config("typo", "node", URL))
            .await
            .unwrap_err();
        router
            .reload(&config("new", "node", "https://other.invalid/"))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn rules_match_a_declared_clash_mode_across_reloads() {
        let config = serde_json::json!({
            "experimental": { "clash_api": { "mode_list": ["Work"] } },
            "route": { "rules": [{ "clash_mode": ["Work"], "outbound": "block" }] }
        });
        let router = json_router(config.clone()).unwrap();
        let decide = || router.decide(None, None, 443, local_src(), "tcp", None);
        assert!(matches!(decide(), RouteDecision::Direct));
        assert!(router.set_mode("Work").await.is_ok());
        assert!(matches!(decide(), RouteDecision::Block));
        let mode = router.mode_state().read().mode_id;
        assert_ne!(mode, 0);
        assert_eq!(honk_adapter::published_mode_id(), mode, "DNS rules see it");
        assert!(router.set_mode("Unknown").await.is_err());
        assert_eq!(honk_adapter::published_mode_id(), mode);
        router
            .reload(&Config::from_json_str(&config.to_string()).unwrap())
            .await
            .unwrap();
        assert!(matches!(decide(), RouteDecision::Block));
    }

    #[test]
    fn an_undefined_outbound_is_blocked() {
        let router = json_router(serde_json::json!({
            "route": { "rules": [{ "port": [443], "outbound": "typo" }], "final": "typo" }
        }))
        .unwrap();
        for protocol in ["tcp", "udp"] {
            for port in [80, 443] {
                assert!(matches!(
                    router.decide(None, None, port, local_src(), protocol, None),
                    RouteDecision::Block
                ));
            }
        }
        assert!(matches!(
            router.decide(
                None,
                Some([192, 168, 1, 1].into()),
                53,
                local_src(),
                "udp",
                None
            ),
            RouteDecision::Direct
        ));
    }

    #[tokio::test]
    async fn os_dns_answers_only_for_default_or_as_is_dns() {
        let lookup = async |dns: serde_json::Value| {
            let router = json_router(serde_json::json!({ "dns": dns })).unwrap();
            flow_dns_for(&router)
                .resolve_for_source("localhost", local_src())
                .await
        };
        assert!(
            json_router(serde_json::json!({}))
                .unwrap()
                .core
                .state
                .raw_default_dns
                .load(std::sync::atomic::Ordering::Relaxed)
        );
        assert_eq!(
            DnsConfig::default(),
            json_router(serde_json::json!({})).unwrap().config().dns
        );
        let server = serde_json::json!([{ "tag": "d", "type": "udp", "server": "127.0.0.1" }]);
        assert!(
            lookup(serde_json::json!({
                "servers": server, "rules": [{ "domain": ["localhost"], "action": "reject" }]
            }))
            .await
            .is_err()
        );
        let hosts = serde_json::json!([
            { "tag": "h", "type": "hosts", "predefined": { "localhost": "127.0.0.1" } }
        ]);
        assert!(
            lookup(serde_json::json!({
                "servers": hosts, "rules": [{ "domain": ["localhost"], "action": "reject" }]
            }))
            .await
            .is_err()
        );
        assert!(
            lookup(serde_json::json!({ "servers": hosts }))
                .await
                .is_ok()
        );
        let as_is = lookup(serde_json::json!({ "servers": server, "final": "as_is" }))
            .await
            .unwrap();
        assert!(as_is.iter().all(IpAddr::is_loopback), "{as_is:?}");
    }

    #[tokio::test]
    async fn reverse_mapping_matches_an_address_by_the_name_asked_for() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let config = |enabled: bool| {
            serde_json::json!({
                "dns": {
                    "servers": [{ "tag": "h", "type": "hosts",
                        "predefined": { "site.example": "127.0.0.1" } }],
                    "reverse_mapping": enabled
                },
                "route": {
                    "rules": [{ "domain": "site.example", "outbound": "block" }],
                    "final": "direct"
                }
            })
        };
        let meta = InboundMeta {
            inbound_name: "tun-in".to_owned(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: local_src(),
        };
        let query = honk_dns::forwarder::build_dns_query("site.example", 1);
        for enabled in [true, false] {
            let router = json_router(config(enabled)).unwrap();
            let opens = async || {
                (
                    router.open_tcp(&meta, &target).await.is_ok(),
                    router.open_udp(&meta, &target).await.is_ok(),
                )
            };
            assert_eq!(opens().await, (true, true));
            router.handle_dns(&query, local_src(), false).await.unwrap();
            assert_eq!(opens().await, (!enabled, !enabled));
            if enabled {
                let off = Config::from_json_str(&config(false).to_string()).unwrap();
                router.reload(&off).await.unwrap();
                assert_eq!(opens().await, (true, true));
                router
                    .reload(&Config::from_json_str(&config(true).to_string()).unwrap())
                    .await
                    .unwrap();
                router.handle_dns(&query, local_src(), false).await.unwrap();
                assert_eq!(opens().await, (false, false));
                router.clear_dns_names();
                assert_eq!(opens().await, (true, true));
            }
        }
    }

    #[tokio::test]
    async fn a_group_switch_ends_the_flows_of_interrupting_groups_only() {
        use tokio::io::AsyncReadExt;
        for interrupt in [true, false] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let target = TargetAddr::Ip(listener.local_addr().unwrap());
            let dir = tempfile::tempdir().unwrap();
            let config = serde_json::json!({
                "experimental": { "cache_file": { "enabled": false } },
                "outbounds": [
                    {
                        "tag": "inner", "type": "selector", "outbounds": ["direct", "block"],
                        "interrupt_exist_connections": interrupt
                    },
                    { "tag": "outer", "type": "selector", "outbounds": ["inner"] }
                ],
                "route": { "final": "outer" }
            });
            let mut cfg = Config::from_json_str(&config.to_string()).unwrap();
            cfg.runtime_mut().data_dir = dir.path().to_string_lossy().into_owned();
            let router = UserspaceRouter::from_config(&cfg, None, None).unwrap();
            router.reload(&cfg).await.unwrap();
            router.connection_tracker().enable();
            let meta = InboundMeta {
                inbound_name: "tun".into(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: local_src(),
            };
            let mut stream = router.open_tcp(&meta, &target).await.unwrap();
            let session = router.open_udp(&meta, &target).await.unwrap();
            router
                .groups()
                .set_selector_choice("inner", "block", SelectorNetworks::Both)
                .unwrap();
            let read = tokio::time::timeout(Duration::from_millis(100), stream.read_u8()).await;
            assert_eq!(read.is_ok(), interrupt);
            let receive =
                tokio::time::timeout(Duration::from_millis(100), session.recv_packet(&mut [0; 8]))
                    .await;
            assert_eq!(receive.is_ok(), interrupt);
        }
    }

    #[tokio::test]
    async fn process_lookup_follows_the_loaded_rules() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let meta = InboundMeta {
            inbound_name: "tun".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: local_src(),
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("apps.json");
        let config = |rule: serde_json::Value, find_process: bool| {
            let set = serde_json::json!({ "version": 3, "rules": [rule] });
            std::fs::write(&path, set.to_string()).unwrap();
            let config = serde_json::json!({
                "route": {
                    "find_process": find_process,
                    "rule_set": [{
                        "tag": "apps", "type": "local", "format": "source",
                        "path": path.to_str().unwrap()
                    }],
                    "rules": [{ "rule_set": "apps", "outbound": "block" }]
                }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let domain = serde_json::json!({ "domain_suffix": ["ads.example"] });
        let process_path = serde_json::json!({ "process_path": ["/usr/bin/curl"] });
        let process_name = serde_json::json!({
            "type": "logical", "mode": "or",
            "rules": [{ "process_name": ["curl"] }, { "domain": ["ads.example"] }]
        });
        let lookups = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let seen = Arc::clone(&lookups);
        let lookup: ProcessLookupFn = Arc::new(move |_, is_udp| {
            seen.lock().push((is_udp, std::thread::current().id()));
            Some("curl.exe".to_owned())
        });
        let router =
            UserspaceRouter::from_config(&config(domain.clone(), false), None, Some(lookup))
                .unwrap();
        for (rule, find_process, looked_up, blocked) in [
            (domain.clone(), false, false, false),
            (process_path, false, false, false),
            (process_name, false, true, true),
            (domain, true, true, false),
        ] {
            router.reload(&config(rule, find_process)).await.unwrap();
            let errors = [
                router.open_tcp(&meta, &target).await.err(),
                router.open_udp(&meta, &target).await.err(),
            ];
            for error in errors {
                let kind = error.map(|error| error.kind());
                let expected = blocked.then_some(io::ErrorKind::PermissionDenied);
                assert_eq!(kind, expected);
            }
            let calls = std::mem::take(&mut *lookups.lock());
            let networks: Vec<bool> = calls.iter().map(|(is_udp, _)| *is_udp).collect();
            let expected: &[bool] = if looked_up { &[false, true] } else { &[] };
            assert_eq!(networks, expected);
        }
    }

    #[tokio::test]
    async fn tcp_and_udp_sniff_and_block() {
        use tokio::io::AsyncWriteExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let meta = InboundMeta {
            inbound_name: "tun-in".to_owned(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: local_src(),
        };
        let router = json_router(serde_json::json!({
            "route": {
                "rules": [
                    { "protocol": "tls", "outbound": "block" },
                    { "domain_is_ech": true, "outbound": "block" }
                ],
                "final": "direct"
            }
        }))
        .unwrap();
        for data in [
            tls_hello("www.example.com", &[]),
            tls_hello("www.example.com", ECH),
        ] {
            let (mut client, mut server) = tokio::io::duplex(4096);
            client.write_all(&data).await.unwrap();
            assert_eq!(
                router
                    .open_tcp_with_sniff(&meta, &target, &mut server)
                    .await
                    .err()
                    .map(|e| e.kind()),
                Some(io::ErrorKind::PermissionDenied)
            );
        }
        let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let udp_target = TargetAddr::Ip(peer.local_addr().unwrap());
        let mut held = quic_hello("www.example.com", ECH).to_vec();
        assert!(
            router
                .open_udp_with_sniff(&meta, &udp_target, &mut held, None)
                .await
                .is_err()
        );
    }

    #[cfg(feature = "tailscale")]
    #[tokio::test]
    async fn tailnet_rules_dns_and_liveness_follow_reloads() {
        use honk_tailscale::control::{ControlEvent, DnsMapConfig, MapSnapshot, PeerInfo};
        use honk_tailscale::engine::TailscaleEngine;
        use honk_tailscale::keys::NodeIdentity;
        use honk_tailscale::transport::MarkedDirectTransport;

        let config = |last: &str| {
            let cfg = serde_json::json!({
                "endpoints": [{ "type": "tailscale", "tag": "home", "control_url": "http://127.0.0.1:9" }],
                "outbounds": [{ "type": "selector", "tag": "pick", "outbounds": ["home", "direct"] }],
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
            Config::from_json_str(&cfg.to_string()).unwrap()
        };
        let router = UserspaceRouter::from_config(&config("direct"), None, None).unwrap();
        let snapshot = MapSnapshot {
            self_addresses: vec!["100.64.0.1/32".parse().unwrap()],
            peers: vec![PeerInfo {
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
            }],
            dns_config: Some(DnsMapConfig {
                hosts: [(
                    "nas.tailnet.ts.net".to_owned(),
                    vec!["100.64.0.2".parse().unwrap()],
                )]
                .into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let (engine, handle, control) = TailscaleEngine::from_manual_snapshot_for_tests(
            NodeIdentity::generate(),
            Arc::new(MarkedDirectTransport::new(0, None)),
            None,
        );
        let mgr = crate::tailscale::TailscaleManager::with_engine_for_test("home", engine, handle);
        router.core.attach_tailscale(Arc::clone(&mgr)).await;
        let home = router.nodes()["home"].id;
        assert!(
            !router
                .alive_set()
                .is_alive_for(home, ProbeDomain::Tcp, IpVersion::V4)
        );
        control.send(ControlEvent::Map(snapshot)).await.unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            while !router
                .alive_set()
                .is_alive_for(home, ProbeDomain::DataUdp, IpVersion::V6)
            {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        router.reload(&config("home")).await.unwrap();
        let found = router
            .dns_resolver()
            .resolve_without_fallback("nas.tailnet.ts.net")
            .await
            .unwrap();
        assert_eq!(
            found.into_addrs(),
            ["100.64.0.2".parse::<IpAddr>().unwrap()]
        );
        mgr.shutdown().await;
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn proxy_hostnames_resolve_without_a_configured_resolver() {
        let ips = honk_transport::bootstrap::resolve("localhost")
            .await
            .unwrap();
        assert!(ips.iter().all(IpAddr::is_loopback), "{ips:?}");
    }

    #[cfg(all(unix, feature = "ebpf"))]
    #[tokio::test]
    async fn tcp_and_udp_cross_the_exit_of_their_group() {
        use crate::test_support::routed_udp::{PASSWORD, Peer, dns_reply, front, trojan_peer};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        for protocol in ["tcp", "udp"] {
            let dns = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let target = if protocol == "tcp" {
                echo.local_addr().unwrap()
            } else {
                dns.local_addr().unwrap()
            };
            let server = tokio::spawn(async move {
                if protocol == "tcp" {
                    let (mut stream, _) = echo.accept().await.unwrap();
                    let mut ping = [0; 4];
                    stream.read_exact(&mut ping).await.unwrap();
                    stream.write_all(&ping).await.unwrap();
                } else {
                    let mut query = [0; 512];
                    let (len, peer) = dns.recv_from(&mut query).await.unwrap();
                    dns.send_to(&dns_reply(&query[..len]), peer).await.unwrap();
                }
            });
            let exit = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let exit_addr = exit.local_addr().unwrap();
            let exit = Peer::start(exit, move |stream, _| async move {
                if protocol == "tcp" {
                    front(stream, target, false).await;
                } else {
                    trojan_peer(stream, &[target], target).await;
                }
            });
            let entry = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let entry_addr = entry.local_addr().unwrap();
            let entry = Peer::start(entry, move |stream, _| front(stream, exit_addr, false));

            let mut land = serde_json::json!({
                "tag": "land", "server": exit_addr.ip(), "server_port": exit_addr.port()
            });
            if protocol == "tcp" {
                land["type"] = "socks".into();
            } else {
                land["type"] = "trojan".into();
                land["password"] = PASSWORD.into();
            }
            let router = exit_router(entry_addr, land, None);
            let meta = InboundMeta {
                inbound_name: "tun".into(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: "127.0.0.1:50000".parse().unwrap(),
            };
            let target = TargetAddr::Ip(target);
            let exchange = async {
                if protocol == "tcp" {
                    let mut stream = router.open_tcp(&meta, &target).await.unwrap();
                    stream.write_all(b"ping").await.unwrap();
                    let mut pong = [0; 4];
                    stream.read_exact(&mut pong).await.unwrap();
                    assert_eq!(&pong, b"ping");
                } else {
                    let transport = router.open_udp(&meta, &target).await.unwrap();
                    honk_dns::forwarder::udp_dns_probe(&*transport)
                        .await
                        .unwrap();
                }
            };
            tokio::time::timeout(Duration::from_secs(5), exchange)
                .await
                .unwrap_or_else(|_| panic!("{protocol}: no answer"));
            entry.finish(1).await;
            exit.finish(1).await;
            server.await.unwrap();
        }
    }

    #[cfg(all(unix, feature = "ebpf"))]
    #[tokio::test]
    async fn a_failed_member_is_replaced_and_loses_rank() {
        use crate::test_support::routed_udp::{Peer, front};
        use tokio::net::TcpListener;

        let closed = {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            listener.local_addr().unwrap()
        };
        let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let destination = echo.local_addr().unwrap();
        let live = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let live_addr = live.local_addr().unwrap();
        let _live = Peer::start(live, move |stream, _| front(stream, destination, false));
        let node = |tag: &str, addr: SocketAddr| {
            serde_json::json!({
                "tag": tag, "type": "socks", "server": addr.ip(), "server_port": addr.port()
            })
        };
        for (policy, last, replaced) in [
            ("urltest", "proxy", true),
            ("fallback", "proxy", true),
            ("fallback", "outer", true),
            ("selector", "proxy", false),
        ] {
            let router = json_router(serde_json::json!({
                "outbounds": [
                    node("dead", closed),
                    node("live", live_addr),
                    { "tag": "proxy", "type": policy, "outbounds": ["dead", "live"] },
                    { "tag": "outer", "type": "selector", "outbounds": ["proxy"] }
                ],
                "route": { "final": last }
            }))
            .unwrap();
            let (dead, live) = (router.nodes()["dead"].id, router.nodes()["live"].id);
            for (id, millis) in [(dead, 1), (live, 900)] {
                router.alive_set().report_dial_latency(
                    id,
                    ProbeDomain::Tcp,
                    IpVersion::V4,
                    Duration::from_millis(millis),
                );
            }
            let meta = InboundMeta {
                inbound_name: "tun".into(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: local_src(),
            };
            let target = TargetAddr::Ip(destination);
            for _ in 0..10 {
                let opened = router.open_tcp(&meta, &target).await;
                assert_eq!(opened.is_ok(), replaced, "{policy}, {last}");
                if let Err(error) = opened {
                    assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused);
                }
                if replaced {
                    break;
                }
            }
            if !replaced {
                let alive = router.alive_set();
                assert!(alive.is_failure_demoted(dead, ProbeDomain::Tcp, IpVersion::V4));
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    #[tokio::test]
    async fn direct_tries_the_next_address() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let open = listener.local_addr().unwrap();
        let router = json_router(serde_json::json!({
            "dns": {
                "servers": [{
                    "tag": "h", "type": "hosts",
                    "predefined": { "dual.example": ["127.0.0.2", "127.0.0.1"] }
                }],
                "final": "h"
            },
            "route": { "final": "direct" }
        }))
        .unwrap();
        let target = TargetAddr::Domain("dual.example".into(), open.port());
        let tm = tun_meta();
        tokio::time::timeout(Duration::from_secs(5), async {
            tokio::try_join!(router.open_tcp(&tm, &target), listener.accept())
        })
        .await
        .unwrap()
        .unwrap();
    }

    #[test]
    fn windows_process_names_match_with_or_without_exe() {
        let rule_set = |pattern: &str| {
            serde_json::json!({
                "rule_set": [{
                    "tag": "apps", "type": "inline", "rules": [{ "process_name": [pattern] }]
                }],
                "rules": [{ "rule_set": "apps", "outbound": "block" }]
            })
        };
        let inline = |pattern: &str| {
            serde_json::json!({
                "rules": [{ "process_name": [pattern], "outbound": "block" }]
            })
        };
        for (pattern, name, blocked) in [
            ("chrome.exe", "chrome.exe", true),
            ("chrome", "chrome.exe", true),
            ("chrome", "chrome.EXE", true),
            ("GoogleUpdate.exe", "GoogleUpdate.exe", true),
            ("微信", "微信", true),
            ("chrome.exe", "firefox.exe", false),
        ] {
            for route in [inline(pattern), rule_set(pattern)] {
                let router = json_router(serde_json::json!({ "route": route })).unwrap();
                let ip = Some("192.0.2.1".parse().unwrap());
                let decision = router.decide(None, ip, 443, local_src(), "tcp", Some(name));
                assert_eq!(
                    matches!(decision, RouteDecision::Block),
                    blocked,
                    "{route}, {name}: {decision:?}"
                );
            }
        }
    }

    #[test]
    fn a_selector_can_default_to_a_built_in_outbound() {
        let ip = Some("192.0.2.1".parse().unwrap());
        for (tag, kind) in [
            ("direct", "direct"),
            ("block", "block"),
            ("REJECT", "block"),
        ] {
            let router = json_router(serde_json::json!({
                "outbounds": [
                    { "tag": "a", "type": "socks", "server": "127.0.0.1", "server_port": 1080 },
                    { "tag": tag, "type": kind },
                    { "tag": "proxy", "type": "selector", "outbounds": ["a", tag], "default": tag }
                ],
                "route": { "final": "proxy" }
            }))
            .unwrap();
            for protocol in ["tcp", "udp"] {
                let decision = router.decide(None, ip, 443, local_src(), protocol, None);
                let expected = if kind == "block" {
                    matches!(decision, RouteDecision::Block)
                } else {
                    matches!(decision, RouteDecision::Direct)
                };
                assert!(expected, "{tag}, {protocol}: {decision:?}");
            }
            assert_eq!(router.alive_set().registered_nodes().len(), 1);
        }
    }

    #[tokio::test]
    async fn rules_that_do_not_compile_are_refused_and_keep_the_active_state() {
        let config = |tag: &str, path: &str| {
            serde_json::json!({
                "outbounds": [
                    { "tag": tag, "type": "socks", "server": "127.0.0.1", "server_port": 1080 }
                ],
                "route": {
                    "rule_set": [{ "tag": "ads", "type": "local", "format": "source", "path": path }],
                    "rules": [{ "rule_set": "ads", "outbound": "block" }]
                }
            })
        };
        let dir = tempfile::tempdir().unwrap();
        let ads = dir.path().join("ads.json");
        std::fs::write(
            &ads,
            r#"{ "version": 3, "rules": [{ "domain_suffix": ["ads.example"] }] }"#,
        )
        .unwrap();
        let missing = dir.path().join("missing.json");
        let missing = missing.to_str().unwrap();

        assert!(json_router(config("new", missing)).is_err());

        let router = json_router(config("old", ads.to_str().unwrap())).unwrap();
        let broken = Config::from_json_str(&config("new", missing).to_string()).unwrap();
        assert!(router.reload(&broken).await.is_err());
        assert!(matches!(
            router.decide(Some("x.ads.example"), None, 443, local_src(), "tcp", None),
            RouteDecision::Block
        ));
        let probed: Vec<_> = router
            .alive_set()
            .registered_nodes()
            .into_values()
            .map(|node| node.name)
            .collect();
        assert_eq!(probed, ["old"]);
    }

    #[tokio::test]
    async fn intercepted_dns_is_answered_by_the_configured_servers() {
        let router = json_router(serde_json::json!({ "dns": {
            "servers": [{ "tag": "h", "type": "hosts", "predefined": { "site.example": "192.0.2.7" } }],
            "rules": [{ "source_ip_cidr": ["198.51.100.0/24"], "action": "reject" }]
        } }))
        .unwrap();
        assert!(router.supports_dns());
        let a_query = |name: &str| {
            let mut query = b"\0\0\x01\0\0\x01\0\0\0\0\0\0".to_vec();
            for label in name.split('.') {
                query.push(label.len() as u8);
                query.extend_from_slice(label.as_bytes());
            }
            query.extend_from_slice(&[0, 0, 1, 0, 1]);
            query
        };
        let query = a_query("site.example");
        for stream in [false, true] {
            let answer = router
                .handle_dns(&query, local_src(), stream)
                .await
                .unwrap();
            assert_eq!(answer[..2], query[..2]);
            assert!(answer.ends_with(&[192, 0, 2, 7]), "{answer:?}");
            let rejected = router
                .handle_dns(&query, "198.51.100.9:5000".parse().unwrap(), stream)
                .await;
            assert!(
                rejected.is_none_or(|answer| !answer.ends_with(&[192, 0, 2, 7])),
                "the DNS rules do not see the client's address"
            );
        }
        let query = a_query("localhost");
        let as_is = json_router(serde_json::json!({ "dns": {
            "servers": [{ "tag": "d", "type": "udp", "server": "127.0.0.1" }], "final": "as_is"
        } }))
        .unwrap()
        .handle_dns(&query, local_src(), false)
        .await
        .unwrap();
        assert!(as_is.ends_with(&[127, 0, 0, 1]), "{as_is:?}");
        assert!(
            router
                .handle_dns(b"junk", local_src(), false)
                .await
                .is_none()
        );
    }

    #[cfg(all(unix, feature = "ebpf"))]
    #[tokio::test]
    async fn dns_uses_rule_sets_and_crosses_its_detour() {
        use crate::test_support::routed_udp::{Peer, front};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let dns = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dns_addr = dns.local_addr().unwrap();
        let _dns = Peer::start(dns, |mut stream, _| async move {
            while let Ok(len) = stream.read_u16().await {
                let mut reply = vec![0; len.into()];
                stream.read_exact(&mut reply).await.unwrap();
                let (_, qtype) = honk_dns::forwarder::parse_dns_question(&reply).unwrap();
                reply[2..4].copy_from_slice(&[0x81, 0x80]);
                if qtype == 1 {
                    reply[6..8].copy_from_slice(&1_u16.to_be_bytes());
                    let mut name_end = 12;
                    assert!(honk_dns::wire::skip_dns_name(&reply, &mut name_end));
                    reply.truncate(name_end + 4);
                    reply[10..12].copy_from_slice(&[0, 0]);
                    reply.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
                    reply.extend_from_slice(&[192, 0, 2, 1]);
                }
                stream.write_u16(reply.len() as u16).await.unwrap();
                stream.write_all(&reply).await.unwrap();
            }
        });
        let entry = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let entry_addr = entry.local_addr().unwrap();
        let entry = Peer::start(entry, move |stream, _| front(stream, dns_addr, false));

        for detour in ["front", "proxy"] {
            let crossed = entry.count();
            let router = json_router(serde_json::json!({
                "dns": {
                    "servers": [{
                        "tag": "remote", "type": "tcp", "server": dns_addr.ip(),
                        "server_port": dns_addr.port(), "detour": detour
                    }],
                    "rules": [{ "rule_set": ["ads"], "action": "reject" }]
                },
                "outbounds": [
                    { "tag": "front", "type": "socks", "server": entry_addr.ip(), "server_port": entry_addr.port() },
                    { "tag": "proxy", "type": "selector", "outbounds": ["front"] }
                ],
                "route": {
                    "rule_set": [{ "tag": "ads", "type": "inline", "rules": [{ "domain_suffix": ["ads.example"] }] }]
                }
            }))
            .unwrap();
            let dns = flow_dns_for(&router);
            let lookup = |host| dns.resolve_for_source(host, local_src());
            let ips = tokio::time::timeout(Duration::from_secs(5), lookup("site.example"))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(ips, ["192.0.2.1".parse::<IpAddr>().unwrap()]);
            assert!(entry.count() > crossed, "{detour} was not used");
            assert!(lookup("x.ads.example").await.is_err());
        }
    }

    fn sniffing_router(rules: serde_json::Value, last: &str) -> UserspaceRouter {
        json_router(serde_json::json!({ "route": { "rules": rules, "final": last } })).unwrap()
    }

    fn tun_meta() -> InboundMeta {
        InboundMeta {
            inbound_name: "tun-in".to_owned(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: local_src(),
        }
    }

    async fn sniffed_tcp(
        router: &UserspaceRouter,
        listener: &tokio::net::TcpListener,
        data: &[u8],
    ) -> Option<Vec<u8>> {
        use tokio::io::AsyncWriteExt;
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let (mut client, mut server) = tokio::io::duplex(4096);
        client.write_all(data).await.unwrap();
        match router
            .open_tcp_with_sniff(&tun_meta(), &target, &mut server)
            .await
        {
            Ok((_, buffered)) => Some(buffered),
            Err(error) => {
                assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
                None
            }
        }
    }

    #[tokio::test]
    async fn tcp_is_routed_by_what_its_first_bytes_show() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let plain = tls_hello("www.example.com", &[]);
        let ech = tls_hello("www.example.com", ECH);
        for (rule, data, blocked) in [
            (serde_json::json!({ "protocol": "tls" }), &plain, true),
            (
                serde_json::json!({ "protocol": "tls", "invert": true }),
                &plain,
                false,
            ),
            (
                serde_json::json!({ "domain_suffix": ["example.com"] }),
                &plain,
                true,
            ),
            (serde_json::json!({ "domain_is_ech": true }), &plain, false),
            (serde_json::json!({ "domain_is_ech": true }), &ech, true),
        ] {
            let mut full = rule.clone();
            full["outbound"] = "block".into();
            let router = sniffing_router(serde_json::json!([full]), "direct");
            let expected = (!blocked).then(|| data.clone());
            assert_eq!(
                sniffed_tcp(&router, &listener, data).await,
                expected,
                "{rule}"
            );
        }
    }

    #[tokio::test]
    async fn a_flow_whose_rule_needs_no_sniffing_is_not_read() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let router = sniffing_router(
            serde_json::json!([
                { "ip_cidr": ["127.0.0.0/8"], "outbound": "direct" },
                { "protocol": "tls", "outbound": "block" }
            ]),
            "block",
        );
        let hello = tls_hello("www.example.com", &[]);
        assert_eq!(
            sniffed_tcp(&router, &listener, &hello).await,
            Some(Vec::new())
        );
    }

    #[tokio::test]
    async fn protocols_a_sniff_rule_does_not_ask_for_do_not_turn_sniffing_off() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let router = sniffing_router(
            serde_json::json!([
                { "action": "sniff", "sniffer": "tls" },
                { "protocol": "tls", "outbound": "block" }
            ]),
            "direct",
        );
        for _ in 0..4 {
            assert!(
                sniffed_tcp(&router, &listener, b"SSH-2.0-client\r\n")
                    .await
                    .is_some()
            );
        }
        let hello = tls_hello("www.example.com", &[]);
        assert_eq!(sniffed_tcp(&router, &listener, &hello).await, None);
    }

    #[tokio::test]
    async fn udp_is_routed_by_what_its_first_packets_show() {
        let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(peer.local_addr().unwrap());
        let mut stun = vec![0; 20];
        stun[1] = 1;
        stun[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
        let plain = quic_hello("www.example.com", &[]).to_vec();
        let ech = quic_hello("www.example.com", ECH).to_vec();
        for (rule, packets, blocked) in [
            (serde_json::json!({ "protocol": "stun" }), vec![stun], true),
            (
                serde_json::json!({ "domain_suffix": ["example.com"] }),
                plain.clone(),
                true,
            ),
            (
                serde_json::json!({ "domain_suffix": ["example.com"] }),
                plain[..1].to_vec(),
                false,
            ),
            (serde_json::json!({ "domain_is_ech": true }), plain, false),
            (serde_json::json!({ "domain_is_ech": true }), ech, true),
        ] {
            let mut full = rule.clone();
            full["outbound"] = "block".into();
            let router = sniffing_router(serde_json::json!([full]), "direct");
            let (sender, mut more) = tokio::sync::mpsc::channel(4);
            let mut held = vec![packets[0].clone()];
            for packet in &packets[1..] {
                sender.send(packet.clone()).await.unwrap();
            }
            let opened = router
                .open_udp_with_sniff(&tun_meta(), &target, &mut held, Some(&mut more))
                .await;
            assert_eq!(opened.is_err(), blocked, "{rule}");
            assert_eq!(held, packets, "{rule}");
        }
    }

    #[tokio::test]
    async fn udp_domain_block_before_ip_rule_does_not_resolve_first() {
        let router = json_router(serde_json::json!({
            "route": {
                "rules": [
                    { "domain": ["blocked.invalid"], "outbound": "block" },
                    { "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" }
                ],
                "final": "direct"
            }
        }))
        .unwrap();
        let target = TargetAddr::Domain("blocked.invalid".into(), 443);
        let err = router
            .open_udp(&tun_meta(), &target)
            .await
            .map(drop)
            .expect_err("blocked domain must fail");
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied, "{err}");
    }

    crate::proxy_sniff_tests::proxy_sniff_tests!(|config: Config| {
        Arc::new(UserspaceRouter::from_config(&config, None, None).unwrap())
            as Arc<dyn InboundRouter>
    });
}

#[cfg(test)]
mod reload_tests {
    use super::*;
    use crate::connection_tracker::FlowPath;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const WAIT: Duration = Duration::from_secs(5);

    fn meta() -> InboundMeta {
        InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "mixed",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        }
    }

    struct Flow {
        client: Box<dyn AsyncReadWrite>,
        remote: tokio::net::TcpStream,
    }

    impl Flow {
        async fn open(
            router: &UserspaceRouter,
            target: SocketAddr,
            server: &TcpListener,
            socks: bool,
        ) -> Self {
            let accept = async {
                let (mut remote, _) = server.accept().await.unwrap();
                if socks {
                    remote.read_exact(&mut [0; 3]).await.unwrap();
                    remote.write_all(&[5, 0]).await.unwrap();
                    remote.read_exact(&mut [0; 10]).await.unwrap();
                    remote
                        .write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0])
                        .await
                        .unwrap();
                }
                remote
            };
            let target = TargetAddr::Ip(target);
            let meta = meta();
            let (client, remote) = tokio::time::timeout(WAIT, async {
                tokio::join!(router.open_tcp(&meta, &target), accept)
            })
            .await
            .unwrap();
            Self {
                client: client.unwrap(),
                remote,
            }
        }

        async fn is_open(&mut self) -> bool {
            tokio::time::timeout(WAIT, async {
                if self.client.write_all(b"q").await.is_err() {
                    return false;
                }
                assert_eq!(self.remote.read_u8().await.unwrap(), b'q');
                self.remote.write_all(b"r").await.unwrap();
                self.client.read_u8().await.is_ok()
            })
            .await
            .unwrap()
        }
    }

    /// #290
    #[tokio::test]
    async fn a_reload_ends_only_the_flows_it_no_longer_covers() {
        let [kept, changed, direct] = [
            TcpListener::bind("127.0.0.1:0").await.unwrap(),
            TcpListener::bind("127.0.0.1:0").await.unwrap(),
            TcpListener::bind("127.0.0.1:0").await.unwrap(),
        ];
        let port = |listener: &TcpListener| listener.local_addr().unwrap().port();
        let config = |changed_port: u16, last: &str| {
            let node = |tag: &str, port: u16| {
                serde_json::json!({
                    "tag": tag, "type": "socks", "server": "127.0.0.1", "server_port": port
                })
            };
            let config = serde_json::json!({
                "outbounds": [
                    node("kept", port(&kept)),
                    node("changed", changed_port),
                    { "tag": "one", "type": "selector", "outbounds": ["kept"] },
                    { "tag": "two", "type": "selector", "outbounds": ["changed", "kept"] }
                ],
                "route": {
                    "rules": [
                        { "port": [1001], "outbound": "one" },
                        { "port": [1002], "outbound": "two" }
                    ],
                    "final": last
                }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let first = config(port(&changed), "direct");
        let router = UserspaceRouter::from_config(&first, None, None).unwrap();
        router.connection_tracker().enable();
        let direct_addr = direct.local_addr().unwrap();
        let mut on_kept = Flow::open(&router, "192.0.2.1:1001".parse().unwrap(), &kept, true).await;
        let mut on_changed =
            Flow::open(&router, "192.0.2.1:1002".parse().unwrap(), &changed, true).await;
        let mut on_direct = Flow::open(&router, direct_addr, &direct, false).await;
        let session = router
            .open_udp(&meta(), &TargetAddr::Ip(direct_addr))
            .await
            .unwrap();
        let mut buf = [0; 8];

        router
            .reload(&config(port(&changed), "direct"))
            .await
            .unwrap();
        router
            .reload(&config(port(&changed), "typo"))
            .await
            .unwrap_err();
        for flow in [&mut on_kept, &mut on_changed, &mut on_direct] {
            assert!(flow.is_open().await);
        }

        router.reload(&config(1, "direct")).await.unwrap();
        assert!(!on_changed.is_open().await);
        assert!(on_kept.is_open().await);
        assert!(on_direct.is_open().await);
        let receive =
            tokio::time::timeout(Duration::from_millis(100), session.recv_packet(&mut buf)).await;
        assert!(receive.is_err(), "the UDP session stays open");

        router.reload(&config(1, "block")).await.unwrap();
        assert!(!on_direct.is_open().await);
        let receive = tokio::time::timeout(WAIT, session.recv_packet(&mut buf)).await;
        assert!(receive.unwrap().is_err());
        assert!(
            !on_kept.is_open().await,
            "routed by rules that were replaced"
        );
    }

    /// #302
    #[tokio::test]
    async fn new_and_deleted_group_members_leave_the_other_flows_open() {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = server.local_addr().unwrap().port();
        let config = |nodes: &[&str], members: &[&str], inner: &[&str]| {
            let mut outbounds: Vec<_> = nodes
                .iter()
                .enumerate()
                .map(|(i, tag)| {
                    let port = if *tag == "used" { port } else { 1 + i as u16 };
                    serde_json::json!({
                        "tag": tag, "type": "socks", "server": "127.0.0.1", "server_port": port
                    })
                })
                .collect();
            outbounds.extend([
                serde_json::json!({ "tag": "edited", "type": "selector", "outbounds": members }),
                serde_json::json!({ "tag": "outer", "type": "selector", "outbounds": inner }),
                serde_json::json!({ "tag": "inner", "type": "selector", "outbounds": ["used"] }),
                serde_json::json!({ "tag": "other", "type": "selector", "outbounds": ["used"] }),
            ]);
            let config = serde_json::json!({
                "outbounds": outbounds, "route": { "final": "other" }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let first = config(&["used", "a"], &["used", "a"], &["used"]);
        let router = UserspaceRouter::from_config(&first, None, None).unwrap();
        router.connection_tracker().enable();
        let target = "192.0.2.1:80".parse().unwrap();
        let mut flow = Flow::open(&router, target, &server, true).await;

        for (step, next) in [
            (
                "new node",
                config(&["used", "a", "b"], &["used", "a", "b"], &["used"]),
            ),
            (
                "new order",
                config(&["used", "a", "b"], &["b", "a", "used"], &["used"]),
            ),
            (
                "deleted node",
                config(&["used", "a"], &["a", "used"], &["used"]),
            ),
            (
                "new subgroup",
                config(&["used", "a"], &["a", "used"], &["used", "inner"]),
            ),
        ] {
            router.reload(&next).await.unwrap();
            assert!(flow.is_open().await, "{step}");
        }

        router
            .reload(&config(&["used", "a"], &["a", "used"], &["used"]))
            .await
            .unwrap();
        assert!(!flow.is_open().await);
        let mut flow = Flow::open(&router, target, &server, true).await;
        router
            .reload(&config(&["used", "a"], &["used"], &["used"]))
            .await
            .unwrap();
        assert!(!flow.is_open().await);
    }

    #[tokio::test]
    async fn an_unchanged_reload_keeps_provider_members_and_their_flows() {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = server.local_addr().unwrap().port();
        let parse = || {
            let config = serde_json::json!({
                "providers": [
                    { "tag": "sub", "type": "remote", "url": "https://sub.example/nodes" }
                ],
                "outbounds": [
                    { "tag": "picked", "type": "selector", "providers": ["sub"] }
                ],
                "route": { "final": "picked" }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let node = serde_json::json!({ "outbounds": [
            { "tag": "fetched", "type": "socks", "server": "127.0.0.1", "server_port": port }
        ]});
        let fetched: Vec<_> = Config::from_json_str(&node.to_string())
            .unwrap()
            .nodes()
            .cloned()
            .collect();

        let router = UserspaceRouter::from_config(&parse(), None, None).unwrap();
        router.connection_tracker().enable();
        router
            .set_subscription_nodes(HashMap::from([("sub".to_owned(), fetched)]))
            .await
            .unwrap();
        let target = "192.0.2.1:80".parse().unwrap();
        let mut flow = Flow::open(&router, target, &server, true).await;

        router.reload(&parse()).await.unwrap();
        assert!(flow.is_open().await);
        Flow::open(&router, target, &server, true).await;
    }

    #[tokio::test]
    async fn a_flow_routed_before_the_reload_ends_when_it_is_listed_after() {
        let tracker = Arc::new(ConnectionTracker::new());
        tracker.enable();
        let path = || FlowPath {
            dial: None,
            reloads: 0,
        };
        let track = |path: FlowPath| {
            let (client, remote) = tokio::io::duplex(8);
            let source = "127.0.0.1:50000".parse().unwrap();
            let client = tracker.track_stream(
                Box::new(client),
                source,
                "192.0.2.1:1".into(),
                None,
                "direct".into(),
                "Fallback".into(),
                None,
                Vec::new(),
                path,
            );
            (client, remote)
        };
        let (mut before, _remote) = track(path());
        assert_eq!(tracker.close_after_reload(false, |_| false), 0);
        before.write_u8(1).await.unwrap();

        let (mut late, _remote) = track(path());
        late.write_u8(1).await.unwrap_err();
    }
}

#[cfg(all(test, unix, feature = "ebpf"))]
mod health_tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const WAIT: Duration = Duration::from_secs(5);
    type Paths = Arc<parking_lot::Mutex<std::collections::BTreeSet<String>>>;

    async fn origin() -> (SocketAddr, Paths) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let paths = Paths::default();
        let seen = Arc::clone(&paths);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let seen = Arc::clone(&seen);
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    while let Ok(byte) = stream.read_u8().await {
                        request.push(byte);
                        if !request.ends_with(b"\r\n\r\n") {
                            continue;
                        }
                        let text = String::from_utf8(std::mem::take(&mut request)).unwrap();
                        let path = text.split(' ').nth(1).unwrap().to_owned();
                        seen.lock().insert(path);
                        let reply = b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n";
                        if stream.write_all(reply).await.is_err() {
                            return;
                        }
                    }
                });
            }
        });
        (addr, paths)
    }

    /// #321
    #[tokio::test]
    async fn probes_go_through_the_nodes_of_the_applied_configuration() {
        let relay = crate::test_support::socks5_relay().await;
        let (origin, paths) = origin().await;
        let config = |global: &str, group: &str| {
            let url = |path: &str| format!("http://{origin}{path}");
            let config = serde_json::json!({
                "outbounds": [
                    { "tag": "node", "type": "socks",
                      "server": "127.0.0.1", "server_port": relay.addr.port() },
                    { "tag": "auto", "type": "urltest", "outbounds": ["node"], "url": url(group) },
                    { "tag": "pick", "type": "selector", "outbounds": ["node"], "url": url("/pick") }
                ],
                "route": { "final": "auto" },
                "experimental": { "runtime": { "tcp_check_url": [url(global)] } }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let asked = || {
            std::mem::take(&mut *paths.lock())
                .into_iter()
                .collect::<Vec<_>>()
        };
        let router =
            UserspaceRouter::from_config(&config("/global", "/group"), None, None).unwrap();
        let alive = router.alive_set();
        let meta = InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "mixed",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        drop(
            router
                .open_tcp(&meta, &TargetAddr::Ip(origin))
                .await
                .unwrap(),
        );
        alive.run_health_check_cycle(WAIT).await;
        assert_eq!(asked(), ["/global", "/group"]);
        assert!(relay.requests.lock().iter().all(|target| *target == origin));
        let url = format!("http://{origin}/group");
        assert!(alive.get_avg_latency_for_url("node", &url).is_some());

        router.reload(&config("/global2", "/group2")).await.unwrap();
        alive.run_health_check_cycle(WAIT).await;
        assert_eq!(asked(), ["/global2", "/group2"]);
    }

    #[tokio::test]
    async fn an_exit_is_never_probed_without_its_front() {
        let relay = crate::test_support::socks5_relay().await;
        let land = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (origin, paths) = origin().await;
        let node = |tag: &str, port: u16| {
            serde_json::json!({ "tag": tag, "type": "socks",
                "server": "127.0.0.1", "server_port": port })
        };
        let config = serde_json::json!({
            "outbounds": [
                node("front", relay.addr.port()),
                node("land", land.local_addr().unwrap().port()),
                { "tag": "through", "type": "selector", "outbounds": ["front"], "exit": "land" }
            ],
            "experimental": { "runtime": { "tcp_check_url": [format!("http://{origin}/global")] } }
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        router.alive_set().run_health_check_cycle(WAIT).await;
        assert!(paths.lock().contains("/global"));
        let probe = tokio::time::timeout(Duration::from_millis(100), land.accept()).await;
        assert!(probe.is_err());
    }

    #[tokio::test]
    async fn the_nodes_of_an_unused_group_are_not_probed() {
        let relay = crate::test_support::socks5_relay().await;
        let (origin, paths) = origin().await;
        let config = serde_json::json!({
            "outbounds": [
                { "tag": "node", "type": "socks",
                  "server": "127.0.0.1", "server_port": relay.addr.port() },
                { "tag": "auto", "type": "urltest", "outbounds": ["node"],
                  "url": format!("http://{origin}/group") }
            ],
            "experimental": { "runtime": { "tcp_check_url": [format!("http://{origin}/global")] } }
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        router.alive_set().run_health_check_cycle(WAIT).await;
        assert!(paths.lock().is_empty());
    }
}

#[cfg(all(test, feature = "tailscale"))]
mod tailscale_tests {
    use super::*;
    use crate::tailscale::TailscaleManager;
    use honk_group::alive::{IpVersion, ProbeDomain};
    use honk_tailscale::control::{ControlEvent, DnsMapConfig, MapSnapshot, PeerInfo};
    use honk_tailscale::engine::TailscaleEngine;
    use honk_tailscale::keys::NodeIdentity;
    use honk_tailscale::transport::MarkedDirectTransport;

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
        router.decide(None, Some(ip.parse().unwrap()), 443, source, "tcp", None)
    }

    fn snapshot() -> MapSnapshot {
        MapSnapshot {
            self_addresses: vec!["100.64.0.1/32".parse().unwrap()],
            peers: vec![PeerInfo {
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
            }],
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
        (
            TailscaleManager::with_engine_for_test("home", engine, handle),
            control,
        )
    }

    #[tokio::test]
    async fn rules_and_groups_reach_a_tailnet() {
        let router = router();
        for last in ["home", "pick"] {
            router.reload(&config(last)).await.unwrap();
            router.reload(&router.config()).await.unwrap();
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
        assert!(
            router
                .dns_resolver()
                .resolve_without_fallback(name)
                .await
                .is_err()
        );
        let (manager, _control) = manager(Some(snapshot()));
        router.core.attach_tailscale(Arc::clone(&manager)).await;
        for _ in 0..2 {
            let found = router
                .dns_resolver()
                .resolve_without_fallback(name)
                .await
                .unwrap();
            assert_eq!(
                found.into_addrs(),
                ["100.64.0.2".parse::<IpAddr>().unwrap()]
            );
            router.reload(&config("direct")).await.unwrap();
        }
        manager.shutdown().await;
    }

    #[tokio::test]
    async fn the_engines_dial_through_the_reloaded_rules() {
        let router = router();
        let (manager, _control) = manager(Some(snapshot()));
        let outbounds = router.shared_outbounds();
        router.core.attach_tailscale(Arc::clone(&manager)).await;
        router.reload(&config("block")).await.unwrap();
        let blocked = async {
            loop {
                let decision = outbounds
                    .outbounds()
                    .decide(None, "test", "test", ("192.0.2.1", 443), None, None)
                    .await;
                if matches!(
                    decision.unwrap().route,
                    honk_provider::download_route::Route::Block
                ) {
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
        router.core.attach_tailscale(Arc::clone(&manager)).await;
        let home = router.nodes()["home"].id;
        let alive = |domain, family| router.alive_set().is_alive_for(home, domain, family);
        assert!(!alive(ProbeDomain::Tcp, IpVersion::V4));
        router.reload(&config("direct")).await.unwrap();
        assert!(!alive(ProbeDomain::DataUdp, IpVersion::V6));

        control.send(ControlEvent::Map(snapshot())).await.unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            while !alive(ProbeDomain::DataUdp, IpVersion::V6) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        assert!(alive(ProbeDomain::Tcp, IpVersion::V4));
        manager.shutdown().await;
    }

    #[tokio::test]
    async fn a_failed_dial_does_not_mark_the_tailnet_dead() {
        let router = router();
        let node = router.nodes()["home"].clone();
        assert!(!router.alive_set().is_registered(node.id));
        let meta = InboundMeta {
            inbound_name: "tun".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        let peer: SocketAddr = "100.64.0.9:443".parse().unwrap();
        for _ in 0..5 {
            assert!(router.open_tcp(&meta, &TargetAddr::Ip(peer)).await.is_err());
        }
        let alive = router.alive_set();
        assert!(alive.is_alive_for(node.id, ProbeDomain::Tcp, IpVersion::V4));
        assert!(!alive.is_failure_demoted(node.id, ProbeDomain::Tcp, IpVersion::V4));
    }
}
