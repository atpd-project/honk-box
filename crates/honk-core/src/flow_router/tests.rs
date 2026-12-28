use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use honk_config::Config;
use honk_dns::{DnsResolver, DnsService, ReverseMapping};
use honk_group::alive::{AliveDialerSet, IpVersion, ProbeDomain};
use honk_group::group::GroupManager;
use honk_inbound::{BridgeVia, InboundMeta, InboundRouter, TargetAddr};
use honk_outbound::{proxy::ProxyRegistry, runtime::OutboundRuntimeRegistry};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};

use super::FlowRouter;
use super::dns::{FlowDns, SystemDnsFallback, SystemResolver};
use super::source::{FlowSnapshot, FlowStateSource, GenerationStamp};
use crate::bridged::Bridges;
use crate::flow_sniff::test_packets::{quic_hello, tls_hello};
use crate::mode::ModeState;

type HookFn = Box<dyn Fn(&str) + Send + Sync>;

struct CountingResolver {
    calls: AtomicUsize,
    answer: Option<Vec<IpAddr>>,
    err_kind: io::ErrorKind,
    hook: parking_lot::Mutex<Option<HookFn>>,
}

impl CountingResolver {
    fn returning(ips: Vec<IpAddr>) -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            answer: Some(ips),
            err_kind: io::ErrorKind::NotFound,
            hook: parking_lot::Mutex::new(None),
        })
    }

    fn failing() -> Arc<Self> {
        Self::failing_with(io::ErrorKind::NotFound)
    }

    fn failing_with(err_kind: io::ErrorKind) -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            answer: None,
            err_kind,
            hook: parking_lot::Mutex::new(None),
        })
    }

    fn with_hook(self: &Arc<Self>, hook: impl Fn(&str) + Send + Sync + 'static) {
        *self.hook.lock() = Some(Box::new(hook));
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl SystemResolver for CountingResolver {
    async fn resolve_system(
        &self,
        _mode: SystemDnsFallback,
        host: &str,
    ) -> io::Result<Vec<IpAddr>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let hook = self.hook.lock().take();
        if let Some(hook) = hook {
            hook(host);
        }
        self.answer
            .clone()
            .ok_or_else(|| io::Error::new(self.err_kind, format!("no answer for {host}")))
    }
}

struct TestGeneration {
    config: Arc<Config>,
    router: honk_router::Router,
    groups: Arc<GroupManager>,
    runtimes: Arc<OutboundRuntimeRegistry>,
    bridges: Arc<Bridges>,
    dns: FlowDns,
    mode: ModeState,
    #[cfg(feature = "native_api")]
    native_catalog: Option<Arc<crate::observe::catalog::CatalogIdentity>>,
}

impl TestGeneration {
    fn build(
        config: Config,
        alive: Option<Arc<AliveDialerSet>>,
        dns: FlowDns,
        mode: ModeState,
    ) -> Self {
        let mut nodes = config.nodes_vec();
        let _ = honk_config::node::bind_node_collection(&mut nodes);
        let mut groups_cfg = config.groups_vec();
        honk_config::resolve_group_filters(&mut groups_cfg, &nodes, &config.subscriptions);
        let router = honk_router::Router::from_config(&config.routing).unwrap();
        let groups = Arc::new(GroupManager::with_alive_set(&groups_cfg, &nodes, alive));
        let runtimes = Arc::new(OutboundRuntimeRegistry::build(&nodes).unwrap());
        let bridges = Arc::new(Bridges::of(config.nodes(), config.groups()));
        Self {
            config: Arc::new(config),
            router,
            groups,
            runtimes,
            bridges,
            dns,
            mode,
            #[cfg(feature = "native_api")]
            native_catalog: None,
        }
    }

    fn snapshot(&self) -> FlowSnapshot {
        FlowSnapshot {
            stamp: GenerationStamp {
                policy_fingerprint: self.router.policy_fingerprint(),
                mode_id: self.mode.mode_id,
            },
            generation: 1,
            config: Arc::clone(&self.config),
            router: self.router.clone(),
            groups: Arc::clone(&self.groups),
            runtimes: Arc::clone(&self.runtimes),
            endpoints: None,
            bridges: Arc::clone(&self.bridges),
            dns: self.dns.clone(),
            mode: self.mode.clone(),
            #[cfg(feature = "native_api")]
            native: None,
            #[cfg(feature = "native_api")]
            native_catalog: self.native_catalog.clone(),
            os_resolver: None,
            outbound_override: None,
            needs_process_lookup: false,
            connect_timeout: Duration::from_secs(5),
        }
    }
}

struct TestSource {
    current: parking_lot::RwLock<Arc<TestGeneration>>,
}

impl TestSource {
    fn new(generation: TestGeneration) -> Arc<Self> {
        Arc::new(Self {
            current: parking_lot::RwLock::new(Arc::new(generation)),
        })
    }

    fn current(&self) -> Arc<TestGeneration> {
        Arc::clone(&self.current.read())
    }

    fn swap(&self, generation: TestGeneration) {
        *self.current.write() = Arc::new(generation);
    }
}

#[async_trait]
impl FlowStateSource for TestSource {
    async fn snapshot(&self) -> FlowSnapshot {
        self.current.read().snapshot()
    }

    fn bridges_hint(&self) -> Option<Arc<[BridgeVia]>> {
        self.current.read().bridges.vias.clone()
    }
}

fn dns_service_for(config: &Config) -> DnsService {
    let resolver = DnsResolver::new(&config.dns).unwrap();
    DnsService::with_forwarder(resolver.forwarder())
}

fn flow_dns(
    service: Option<DnsService>,
    reverse: Option<ReverseMapping>,
    default_dns_fallback: bool,
    system_resolver: Arc<dyn SystemResolver>,
) -> FlowDns {
    FlowDns {
        service,
        reverse,
        default_dns_fallback,
        system_fallback: SystemDnsFallback::MarkedBootstrap,
        system_resolver,
    }
}

fn make_router(source: Arc<TestSource>) -> Arc<FlowRouter> {
    let registry = Arc::new(ProxyRegistry::default_resolver().unwrap());
    Arc::new(FlowRouter::new(source, registry))
}

fn meta(inbound_type: &'static str) -> InboundMeta {
    InboundMeta {
        inbound_name: inbound_type.into(),
        inbound_type,
        protocol: inbound_type,
        auth_user: None,
        src_addr: "127.0.0.1:50000".parse().unwrap(),
    }
}

async fn spawn_socks5_tcp_forwarder(listener: TcpListener, target: SocketAddr) {
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut greeting = [0u8; 2];
                if client.read_exact(&mut greeting).await.is_err() {
                    return;
                }
                let mut methods = vec![0u8; usize::from(greeting[1])];
                if client.read_exact(&mut methods).await.is_err() {
                    return;
                }
                if client.write_all(&[5, 0]).await.is_err() {
                    return;
                }
                let mut req = [0u8; 10];
                if client.read_exact(&mut req).await.is_err() || req[..4] != [5, 1, 0, 1] {
                    return;
                }
                let Ok(mut upstream) = tokio::net::TcpStream::connect(target).await else {
                    let _ = client.write_all(&[5, 5, 0, 1, 0, 0, 0, 0, 0, 0]).await;
                    return;
                };
                let _ = client.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await;
                let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
            });
        }
    });
}

#[tokio::test]
async fn flow_dns_asks_service_before_default_fallback_and_never_leaks_on_reject() {
    let config = Config::from_json_str(
        &serde_json::json!({
            "dns": {
                "servers": [{
                    "tag": "main",
                    "type": "hosts",
                    "predefined": { "service.invalid": "198.51.100.1" }
                }],
                "rules": [
                    { "domain": ["reject.invalid"], "action": "reject" },
                    { "domain": ["asis.invalid"], "action": "as_is" }
                ],
                "final": "main"
            }
        })
        .to_string(),
    )
    .unwrap();
    let svc = dns_service_for(&config);
    let src = "127.0.0.1:50000".parse().unwrap();
    let fallback_ip: IpAddr = "203.0.113.9".parse().unwrap();

    // Default fallback still queries DnsService first (Android bootstrap protection).
    let sys = CountingResolver::returning(vec![fallback_ip]);
    let dns = flow_dns(Some(svc.clone()), None, true, sys.clone());
    assert_eq!(
        dns.resolve_for_source("service.invalid", src)
            .await
            .unwrap(),
        vec!["198.51.100.1".parse::<IpAddr>().unwrap()]
    );
    assert_eq!(sys.calls(), 0);
    assert_eq!(
        dns.resolve_for_source("missing.invalid", src)
            .await
            .unwrap(),
        vec![fallback_ip]
    );
    assert_eq!(sys.calls(), 1);
    assert_eq!(
        dns.resolve_for_source("asis.invalid", src).await.unwrap(),
        vec![fallback_ip]
    );
    assert_eq!(sys.calls(), 2);

    // Explicit DNS config fails closed on reject and never leaks to system fallback,
    // while `MissingOriginalDestination` (`as_is`) still delegates to the system resolver.
    let strict_sys = CountingResolver::returning(vec![fallback_ip]);
    let strict_dns = flow_dns(Some(svc), None, false, strict_sys.clone());
    assert!(
        strict_dns
            .resolve_for_source("reject.invalid", src)
            .await
            .is_err()
    );
    assert_eq!(strict_sys.calls(), 0);
    assert_eq!(
        strict_dns
            .resolve_for_source("asis.invalid", src)
            .await
            .unwrap(),
        vec![fallback_ip]
    );
    assert_eq!(strict_sys.calls(), 1);
}

#[tokio::test]
async fn clash_and_native_mode_override_honours_global_direct_and_must_rules() {
    let config = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [
                { "tag": "node-a", "type": "socks", "server": "127.0.0.1", "server_port": 9 },
                { "tag": "proxy", "type": "selector", "outbounds": ["node-a"] }
            ],
            "route": {
                "rules": [
                    { "domain": ["must-direct.example"], "outbound": "direct", "must": true },
                    { "domain": ["blocked.example"], "outbound": "block" }
                ],
                "final": "direct"
            }
        })
        .to_string(),
    )
    .unwrap();
    let dns = flow_dns(None, None, false, CountingResolver::failing());
    let target = TargetAddr::Ip("127.0.0.1:9".parse().unwrap());
    let run_mode = |mode: ModeState| {
        let config = config.clone();
        let dns = dns.clone();
        let target = target.clone();
        async move {
            #[cfg(feature = "native_api")]
            let mut generation = TestGeneration::build(config, None, dns, mode);
            #[cfg(not(feature = "native_api"))]
            let generation = TestGeneration::build(config, None, dns, mode);
            #[cfg(feature = "native_api")]
            {
                generation.native_catalog =
                    Some(Arc::new(crate::observe::catalog::CatalogIdentity {
                        revision: "rev-1".into(),
                        groups: [("proxy".into(), "grp-proxy".into())].into_iter().collect(),
                    }));
            }
            let router = make_router(TestSource::new(generation));
            let m = meta("socks");
            let sniffed = honk_router::Sniffed::default();
            let rule = router
                .decide_flow(super::decide::RouteReq(&m, &target, "tcp", None, &sniffed))
                .await
                .unwrap();
            let must_target = TargetAddr::Domain("must-direct.example".into(), 443);
            let must = router
                .decide_flow(super::decide::RouteReq(
                    &m,
                    &must_target,
                    "tcp",
                    None,
                    &sniffed,
                ))
                .await
                .unwrap();
            let block_target = TargetAddr::Domain("blocked.example".into(), 443);
            let block = router
                .decide_flow(super::decide::RouteReq(
                    &m,
                    &block_target,
                    "tcp",
                    None,
                    &sniffed,
                ))
                .await
                .unwrap();
            (rule.outbound, must.outbound, block.outbound)
        }
    };

    use super::source::ResolvedOutbound;
    let (r, m, b) = run_mode(ModeState::new("Global", "proxy")).await;
    assert!(matches!(r, ResolvedOutbound::Node(n) if n.node.name == "node-a"));
    assert!(matches!(m, ResolvedOutbound::Direct));
    assert!(matches!(b, ResolvedOutbound::Block));

    let (r, m, b) = run_mode(ModeState::new("Direct", "proxy")).await;
    assert!(matches!(r, ResolvedOutbound::Direct));
    assert!(matches!(m, ResolvedOutbound::Direct));
    assert!(matches!(b, ResolvedOutbound::Block));

    let (r, _, _) = run_mode(ModeState::new("Global", "missing")).await;
    assert!(matches!(r, ResolvedOutbound::Direct));

    #[cfg(feature = "native_api")]
    {
        use crate::mode::{ModeTarget, Selection};
        let node_a = config.nodes().find(|n| n.name == "node-a").unwrap();
        let modes: Arc<[String]> = Arc::from(ModeState::new("Rule", "").modes());

        let mut node_global = ModeState::native(Arc::clone(&modes));
        assert!(node_global.set_mode_str("Global"));
        node_global.selection = Selection::Target(Some(ModeTarget::Node {
            id: node_a.id,
            name: node_a.name.clone(),
        }));
        let (r, m, b) = run_mode(node_global).await;
        assert!(matches!(r, ResolvedOutbound::Node(n) if n.node.id == node_a.id));
        assert!(matches!(m, ResolvedOutbound::Direct));
        assert!(matches!(b, ResolvedOutbound::Block));

        let mut group_global = ModeState::native(Arc::clone(&modes));
        assert!(group_global.set_mode_str("Global"));
        group_global.selection = Selection::Target(Some(ModeTarget::Group {
            id: "grp-proxy".into(),
            name: "proxy".into(),
        }));
        let (r, m, b) = run_mode(group_global).await;
        assert!(matches!(r, ResolvedOutbound::Node(n) if n.node.id == node_a.id));
        assert!(matches!(m, ResolvedOutbound::Direct));
        assert!(matches!(b, ResolvedOutbound::Block));

        let mut native_direct = ModeState::native(Arc::clone(&modes));
        assert!(native_direct.set_mode_str("Direct"));
        native_direct.selection = Selection::Target(Some(ModeTarget::Node {
            id: node_a.id,
            name: node_a.name.clone(),
        }));
        let (r, m, b) = run_mode(native_direct).await;
        assert!(matches!(r, ResolvedOutbound::Direct));
        assert!(matches!(m, ResolvedOutbound::Direct));
        assert!(matches!(b, ResolvedOutbound::Block));

        // Missing catalog in native mode fails closed to Block.
        let mut missing_catalog = ModeState::native(modes);
        assert!(missing_catalog.set_mode_str("Global"));
        let generation = TestGeneration::build(config, None, dns, missing_catalog);
        let router = make_router(TestSource::new(generation));
        let m = meta("socks");
        let sniffed = honk_router::Sniffed::default();
        let dec = router
            .decide_flow(super::decide::RouteReq(&m, &target, "tcp", None, &sniffed))
            .await
            .unwrap();
        assert!(matches!(dec.outbound, ResolvedOutbound::Block));
    }
}

#[tokio::test]
async fn reload_during_implicit_or_terminal_dns_lookup_dials_live_generation() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let _accept = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            drop(stream);
        }
    });
    let loopback = vec![IpAddr::V4(Ipv4Addr::LOCALHOST)];
    let m = meta("socks");
    let target = TargetAddr::Domain("live.invalid".into(), port);

    // Case A: implicit pre-route lookup with old_runtimes retired mid-lookup.
    {
        let sys = CountingResolver::returning(loopback.clone());
        let old_cfg = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "dead", "type": "socks", "server": "127.0.0.1", "server_port": 9 }],
                "route": {
                    "rules": [{ "ip_cidr": ["10.0.0.0/8"], "outbound": "block" }],
                    "final": "dead"
                }
            }"#,
        )
        .unwrap();
        let new_cfg = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
        let dns = flow_dns(None, None, false, sys.clone());
        let source = TestSource::new(TestGeneration::build(
            old_cfg,
            None,
            dns.clone(),
            ModeState::new("Rule", ""),
        ));
        let old_rt = Arc::clone(&source.current().runtimes);
        let swap_src = Arc::clone(&source);
        sys.with_hook(move |_| {
            old_rt.begin_retirement();
            swap_src.swap(TestGeneration::build(
                new_cfg.clone(),
                None,
                dns.clone(),
                ModeState::new("Rule", ""),
            ));
        });
        let router = make_router(source);
        router.open_tcp(&m, &target).await.unwrap();
        assert_eq!(sys.calls(), 1);
    }

    // Case B: terminal-hop Bridge lookup with old_runtimes retired mid-lookup.
    {
        let sys = CountingResolver::returning(loopback.clone());
        let cfg = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "b", "type": "bridge" }],
                "route": { "final": "b" }
            }"#,
        )
        .unwrap();
        let dns = flow_dns(None, None, false, sys.clone());
        let source = TestSource::new(TestGeneration::build(
            cfg.clone(),
            None,
            dns.clone(),
            ModeState::new("Rule", ""),
        ));
        let old_rt = Arc::clone(&source.current().runtimes);
        let swap_src = Arc::clone(&source);
        sys.with_hook(move |_| {
            old_rt.begin_retirement();
            swap_src.swap(TestGeneration::build(
                cfg.clone(),
                None,
                dns.clone(),
                ModeState::new("Rule", ""),
            ));
        });
        let router = make_router(source);
        router.open_tcp(&m, &target).await.unwrap();
        assert_eq!(sys.calls(), 1);
    }

    // Case C: userspace-style reload where old_runtimes is NOT retired, only swapped.
    {
        let sys = CountingResolver::returning(loopback);
        let old_cfg = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "s4", "type": "socks", "version": "4", "server": "127.0.0.1", "server_port": 9 }],
                "route": { "final": "s4" }
            }"#,
        )
        .unwrap();
        let new_cfg = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
        let dns = flow_dns(None, None, false, sys.clone());
        let source = TestSource::new(TestGeneration::build(
            old_cfg,
            None,
            dns.clone(),
            ModeState::new("Rule", ""),
        ));
        let swap_src = Arc::clone(&source);
        sys.with_hook(move |_| {
            swap_src.swap(TestGeneration::build(
                new_cfg.clone(),
                None,
                dns.clone(),
                ModeState::new("Rule", ""),
            ));
        });
        let router = make_router(source);
        router.open_tcp(&m, &target).await.unwrap();
        assert_eq!(sys.calls(), 1);
    }
}

#[tokio::test]
async fn resolve_rule_aborts_when_policy_fingerprint_or_mode_changes_mid_lookup() {
    let m = meta("socks");
    let target = TargetAddr::Domain("site.invalid".into(), 443);
    let base_cfg =
        Config::from_json_str(r#"{"route":{"rules":[{"action":"resolve"}],"final":"direct"}}"#)
            .unwrap();
    let changed_policy_cfg =
        Config::from_json_str(r#"{"route":{"rules":[{"action":"resolve"}],"final":"block"}}"#)
            .unwrap();

    for change_mode in [false, true] {
        let sys = CountingResolver::returning(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
        let dns = flow_dns(None, None, false, sys.clone());
        let source = TestSource::new(TestGeneration::build(
            base_cfg.clone(),
            None,
            dns.clone(),
            ModeState::new("Rule", ""),
        ));
        let swap_src = Arc::clone(&source);
        let next_cfg = if change_mode {
            base_cfg.clone()
        } else {
            changed_policy_cfg.clone()
        };
        let next_mode = if change_mode {
            ModeState::new("Direct", "")
        } else {
            ModeState::new("Rule", "")
        };
        sys.with_hook(move |_| {
            swap_src.swap(TestGeneration::build(
                next_cfg.clone(),
                None,
                dns.clone(),
                next_mode.clone(),
            ));
        });
        let router = make_router(source);
        let err = router.open_tcp(&m, &target).await.unwrap_err();
        assert!(
            err.to_string().contains("the routing rules changed while"),
            "change_mode={change_mode}: {err}"
        );
    }
}

#[tokio::test]
async fn configured_dns_resolves_ip_only_outbounds_and_blocks_trusttunnel_udp_on_reject() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let config = Config::from_json_str(
        &serde_json::json!({
            "dns": {
                "servers": [{
                    "tag": "main",
                    "type": "hosts",
                    "predefined": { "site.invalid": "127.0.0.1" }
                }],
                "rules": [{ "domain": ["reject.invalid"], "action": "reject" }],
                "final": "main"
            },
            "outbounds": [{
                "tag": "tt",
                "type": "trusttunnel",
                "server": "127.0.0.1",
                "server_port": 9,
                "username": "u",
                "password": "p",
                "tls": { "enabled": true, "server_name": "tt.example" }
            }],
            "route": {
                "rules": [{ "domain": ["reject.invalid"], "outbound": "tt" }],
                "final": "direct"
            }
        })
        .to_string(),
    )
    .unwrap();
    let sys = CountingResolver::failing();
    let dns = flow_dns(Some(dns_service_for(&config)), None, false, sys.clone());
    let router = make_router(TestSource::new(TestGeneration::build(
        config,
        None,
        dns,
        ModeState::new("Rule", ""),
    )));
    let m = meta("socks");

    let site = TargetAddr::Domain("site.invalid".into(), port);
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::try_join!(router.open_tcp(&m, &site), listener.accept())
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(sys.calls(), 0);

    let err = router
        .open_udp(&m, &TargetAddr::Domain("reject.invalid".into(), 443))
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("configured DNS failed"),
        "unexpected error: {err}"
    );
    assert_eq!(sys.calls(), 0);
}

#[tokio::test]
async fn udp_domain_matched_before_ip_rules_skips_local_dns_lookup() {
    let config = Config::from_json_str(
        r#"{
            "route": {
                "rules": [
                    { "domain": ["blocked.example"], "outbound": "block" },
                    { "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" }
                ],
                "final": "direct"
            }
        }"#,
    )
    .unwrap();
    let sys = CountingResolver::failing();
    let dns = flow_dns(None, None, false, sys.clone());
    let router = make_router(TestSource::new(TestGeneration::build(
        config,
        None,
        dns,
        ModeState::new("Rule", ""),
    )));
    let m = meta("socks");
    let target = TargetAddr::Domain("blocked.example".into(), 443);
    assert_eq!(
        router.open_tcp(&m, &target).await.unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(
        router.open_udp(&m, &target).await.unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(sys.calls(), 0);
}

#[tokio::test]
async fn an_unresolved_domain_goes_direct_only_when_no_ip_rule_was_skipped() {
    let host = "name.invalid";
    let ip_rule = serde_json::json!({ "ip_cidr": ["10.0.0.0/8"], "outbound": "block" });
    let port_rule = serde_json::json!({ "port": [443], "outbound": "direct" });
    let m = meta("socks");
    let target = TargetAddr::Domain(host.into(), 443);
    for (rules, direct) in [
        (serde_json::json!([]), true),
        (serde_json::json!([ip_rule]), false),
        (serde_json::json!([ip_rule, port_rule]), false),
        (serde_json::json!([port_rule, ip_rule]), true),
    ] {
        let config = Config::from_json_str(
            &serde_json::json!({ "route": { "rules": rules, "final": "direct" } }).to_string(),
        )
        .unwrap();
        let sys = CountingResolver::failing();
        let dns = flow_dns(None, None, false, sys);
        let router = make_router(TestSource::new(TestGeneration::build(
            config,
            None,
            dns,
            ModeState::new("Rule", ""),
        )));
        let sniffed = honk_router::Sniffed::default();
        for outcome in [
            router
                .decide_flow(super::decide::RouteReq(&m, &target, "tcp", None, &sniffed))
                .await
                .map(drop),
            router
                .decide_flow(super::decide::RouteReq(&m, &target, "udp", None, &sniffed))
                .await
                .map(drop),
        ] {
            match outcome {
                Ok(()) => assert!(direct, "{rules}"),
                Err(error) => {
                    assert!(!direct, "{rules}: {error}");
                    assert!(error.to_string().contains("did not resolve"), "{error}");
                }
            }
        }
    }
}

#[tokio::test]
async fn another_member_takes_a_connection_the_first_could_not_open() {
    let closed = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap()
    };
    let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let destination = echo.local_addr().unwrap();
    let _echo = tokio::spawn(async move {
        while let Ok((stream, _)) = echo.accept().await {
            drop(stream);
        }
    });
    let live = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let live_addr = live.local_addr().unwrap();
    spawn_socks5_tcp_forwarder(live, destination).await;
    let node = |tag: &str, addr: SocketAddr| {
        serde_json::json!({
            "tag": tag, "type": "socks", "server": addr.ip(), "server_port": addr.port()
        })
    };
    let m = meta("mixed");
    for (policy, last, replaced) in [
        ("fallback", "proxy", true),
        ("fallback", "outer", true),
        ("urltest", "proxy", true),
        ("selector", "proxy", false),
    ] {
        let config = Config::from_json_str(
            &serde_json::json!({
                "outbounds": [
                    node("dead", closed),
                    node("live", live_addr),
                    { "tag": "proxy", "type": policy, "outbounds": ["dead", "live"] },
                    { "tag": "outer", "type": "selector", "outbounds": ["proxy"] }
                ],
                "route": { "final": last }
            })
            .to_string(),
        )
        .unwrap();
        let nodes = config.nodes_vec();
        let alive = Arc::new(AliveDialerSet::new());
        let id = |tag: &str| nodes.iter().find(|n| n.name == tag).unwrap().id;
        for (tag, latency) in [("dead", 1), ("live", 500)] {
            alive.restore_latency(
                id(tag),
                Duration::from_millis(latency),
                std::time::SystemTime::now(),
            );
        }
        let dns = flow_dns(None, None, false, FlowDns::default_system_resolver());
        let router = make_router(TestSource::new(TestGeneration::build(
            config,
            Some(Arc::clone(&alive)),
            dns,
            ModeState::new("Rule", ""),
        )));
        let demoted =
            |tag: &str| alive.is_failure_demoted(id(tag), ProbeDomain::Tcp, IpVersion::V4);
        for repeated in [false, true] {
            let opened = router.open_tcp(&m, &TargetAddr::Ip(destination)).await;
            assert_eq!(opened.is_ok(), replaced, "{policy}, {last}");
            assert_eq!(demoted("dead"), repeated, "{policy}, {last}");
        }
        assert!(!demoted("live"));
    }
}

#[tokio::test]
async fn a_tun_flow_leaves_by_the_bridge_its_rule_names_until_a_reload() {
    let build_cfg = |route: &str| {
        let text = format!(
            r#"{{"outbounds":[{{"type":"bridge","tag":"lan","interface":"eth7"}},{{"type":"direct"}}],
            "route":{{"rules":[{{"port":53,"outbound":"direct"}}],"final":"{route}"}}}}"#
        );
        Config::from_json_str(&text).unwrap()
    };
    let dns = flow_dns(None, None, false, FlowDns::default_system_resolver());
    let source = TestSource::new(TestGeneration::build(
        build_cfg("lan"),
        None,
        dns.clone(),
        ModeState::new("Rule", ""),
    ));
    let router = make_router(Arc::clone(&source));
    let m = InboundMeta {
        inbound_name: "tun-in".into(),
        inbound_type: "tun",
        protocol: "tun",
        auth_user: None,
        src_addr: "10.0.0.2:50000".parse().unwrap(),
    };
    let [web, dns_dst] = ["192.0.2.1:443", "192.0.2.1:53"].map(|dst| dst.parse().unwrap());
    for network in ["tcp", "udp", "icmp"] {
        let grant = router.bridge_flow(&m, network, web, b"x").await.unwrap();
        assert_eq!(grant.via.interface.as_deref(), Some("eth7"));
        assert!(
            router
                .bridge_flow(&m, network, dns_dst, b"x")
                .await
                .is_none()
        );
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let host = TargetAddr::Ip(listener.local_addr().unwrap());
    let refused = |error: io::Error| error.kind() == io::ErrorKind::ConnectionRefused;
    assert!(router.open_tcp(&m, &host).await.is_err_and(refused));
    assert!(router.open_udp(&m, &host).await.is_err_and(refused));

    let before = router.bridges().unwrap();
    assert!(Arc::ptr_eq(&before, &router.bridges().unwrap()));
    source.swap(TestGeneration::build(
        Config::default(),
        None,
        dns,
        ModeState::new("Rule", ""),
    ));
    assert!(router.bridges().is_none());
}

#[tokio::test]
async fn tun_flows_are_routed_by_the_name_they_start_with() {
    let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let m = InboundMeta {
        inbound_name: "tun-in".into(),
        inbound_type: "tun",
        protocol: "tun",
        auth_user: None,
        src_addr: "127.0.0.1:50000".parse().unwrap(),
    };
    for (name, blocked) in [("www.blocked.example", true), ("www.other.example", false)] {
        let config = Config::from_json_str(
            r#"{"route":{"rules":[{"domain_suffix":["blocked.example"],"outbound":"block"}],"final":"direct"}}"#,
        )
        .unwrap();
        let dns = flow_dns(None, None, false, FlowDns::default_system_resolver());
        let router = make_router(TestSource::new(TestGeneration::build(
            config,
            None,
            dns,
            ModeState::new("Rule", ""),
        )));

        let hello = tls_hello(name, &[]);
        let (mut client, mut server) = tokio::io::duplex(4096);
        client.write_all(&hello).await.unwrap();
        let target = TargetAddr::Ip(tcp.local_addr().unwrap());
        match router.open_tcp_with_sniff(&m, &target, &mut server).await {
            Ok((_, buffered)) => assert!(!blocked && buffered == hello, "{name}"),
            Err(error) => assert!(blocked, "{name}: {error}"),
        }

        let [first, second] = quic_hello(name, &[]);
        let (sender, mut more) = tokio::sync::mpsc::channel(1);
        sender.send(second.clone()).await.unwrap();
        let mut held = vec![first.clone()];
        let target = TargetAddr::Ip(udp.local_addr().unwrap());
        let opened = router
            .open_udp_with_sniff(&m, &target, &mut held, Some(&mut more))
            .await;
        assert_eq!(opened.is_err(), blocked, "{name}");
        assert_eq!(held, [first, second], "{name}");
    }
}

#[tokio::test]
async fn resolve_rules_route_and_dial_what_they_found() {
    let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = tcp.local_addr().unwrap().port();
    let m = meta("socks");
    let block = |cidr: &str| serde_json::json!({ "ip_cidr": cidr, "outbound": "block" });
    let resolve = serde_json::json!({ "action": "resolve" });
    let other = serde_json::json!({
        "action": "resolve", "server": "other", "route_only": true
    });
    for (rules, name, outcome) in [
        (serde_json::json!([resolve]), "site.invalid", Ok(())),
        (
            serde_json::json!([block("127.0.0.0/8"), resolve]),
            "site.invalid",
            Ok(()),
        ),
        (
            serde_json::json!([resolve, block("127.0.0.0/8")]),
            "site.invalid",
            Err("blocked"),
        ),
        (
            serde_json::json!([other, block("192.0.2.0/24")]),
            "site.invalid",
            Err("blocked"),
        ),
        (
            serde_json::json!([resolve]),
            "unknown.invalid",
            Err("unknown.invalid"),
        ),
    ] {
        let config = Config::from_json_str(
            &serde_json::json!({
                "dns": {
                    "servers": [
                        { "tag": "main", "type": "hosts",
                          "predefined": { "site.invalid": "127.0.0.1" } },
                        { "tag": "other", "type": "hosts",
                          "predefined": { "site.invalid": "192.0.2.7" } }
                    ],
                    "final": "main"
                },
                "route": { "rules": rules, "final": "direct" }
            })
            .to_string(),
        )
        .unwrap();
        let dns = flow_dns(
            Some(dns_service_for(&config)),
            None,
            false,
            FlowDns::default_system_resolver(),
        );
        let router = make_router(TestSource::new(TestGeneration::build(
            config,
            None,
            dns,
            ModeState::new("Rule", ""),
        )));
        let target = TargetAddr::Domain(name.into(), port);
        for opened in [
            router.open_tcp(&m, &target).await.map(drop),
            router.open_udp(&m, &target).await.map(drop),
        ] {
            match (opened, outcome) {
                (Ok(()), Ok(())) => {}
                (Err(error), Err(expected)) => {
                    assert!(error.to_string().contains(expected), "{rules}: {error}");
                }
                (opened, _) => panic!("{rules}: {opened:?}"),
            }
        }
    }
}

#[tokio::test]
async fn an_address_is_routed_by_the_name_dns_answered_it_for() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = Config::from_json_str(
        r#"{
            "dns": { "servers": [{ "tag": "h", "type": "hosts",
                "predefined": { "site.invalid": "127.0.0.1" } }] },
            "route": { "rules": [{ "domain": "site.invalid", "outbound": "block" }],
                "final": "direct" }
        }"#,
    )
    .unwrap();
    let service = dns_service_for(&config);
    service.reverse.set_enabled(true);
    let reverse = service.reverse.clone();
    let dns = flow_dns(
        Some(service),
        Some(reverse),
        false,
        FlowDns::default_system_resolver(),
    );
    let router = make_router(TestSource::new(TestGeneration::build(
        config,
        None,
        dns,
        ModeState::new("Rule", ""),
    )));
    let m = meta("socks");
    let target = TargetAddr::Ip(listener.local_addr().unwrap());
    assert!(router.open_tcp(&m, &target).await.is_ok());
    assert!(router.open_udp(&m, &target).await.is_ok());
    let query = honk_dns::forwarder::build_dns_query("site.invalid", 1);
    router.handle_dns(&query, m.src_addr, false).await.unwrap();
    assert!(router.open_tcp(&m, &target).await.is_err());
    assert!(router.open_udp(&m, &target).await.is_err());
}

#[cfg(feature = "userspace")]
crate::proxy_sniff_tests::proxy_sniff_tests!(|config: Config| {
    let dns = flow_dns(None, None, false, FlowDns::default_system_resolver());
    make_router(TestSource::new(TestGeneration::build(
        config,
        None,
        dns,
        ModeState::new("Rule", ""),
    ))) as Arc<dyn InboundRouter>
});

#[tokio::test]
async fn bridge_refusing_host_ip_in_fallback_group_does_not_fail_over_or_demote() {
    let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let destination = echo.local_addr().unwrap();
    let _echo = tokio::spawn(async move {
        while let Ok((stream, _)) = echo.accept().await {
            drop(stream);
        }
    });
    let live = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let live_addr = live.local_addr().unwrap();
    spawn_socks5_tcp_forwarder(live, destination).await;
    let config = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [
                { "tag": "lan", "type": "bridge" },
                { "tag": "live", "type": "socks", "server": live_addr.ip(), "server_port": live_addr.port() },
                { "tag": "proxy", "type": "fallback", "outbounds": ["lan", "live"] }
            ],
            "route": { "final": "proxy" }
        })
        .to_string(),
    )
    .unwrap();
    let lan_id = config.nodes().find(|n| n.name == "lan").unwrap().id;
    let alive = Arc::new(AliveDialerSet::new());
    let dns = flow_dns(None, None, false, FlowDns::default_system_resolver());
    let router = make_router(TestSource::new(TestGeneration::build(
        config,
        Some(Arc::clone(&alive)),
        dns,
        ModeState::new("Rule", ""),
    )));
    let tun_meta = InboundMeta {
        inbound_name: "tun-in".into(),
        inbound_type: "tun",
        protocol: "tun",
        auth_user: None,
        src_addr: "10.0.0.2:50000".parse().unwrap(),
    };
    for _ in 0..2 {
        let err = router
            .open_tcp(&tun_meta, &TargetAddr::Ip(destination))
            .await
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::ConnectionRefused);
    }
    assert!(!alive.is_failure_demoted(lan_id, ProbeDomain::Tcp, IpVersion::V4));
}

#[tokio::test]
async fn tcp_failover_to_pre_resolve_member_resolves_through_flow_dns_and_refuses_host() {
    let closed = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap()
    };
    let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = echo.local_addr().unwrap().port();
    let _echo = tokio::spawn(async move {
        while let Ok((stream, _)) = echo.accept().await {
            drop(stream);
        }
    });
    let config = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [
                { "tag": "dead", "type": "socks", "server": closed.ip(), "server_port": closed.port() },
                { "tag": "lan", "type": "bridge" },
                { "tag": "proxy", "type": "fallback", "outbounds": ["dead", "lan"] }
            ],
            "route": { "final": "proxy" }
        })
        .to_string(),
    )
    .unwrap();
    let lan_id = config.nodes().find(|n| n.name == "lan").unwrap().id;
    let target = TargetAddr::Domain("live.invalid".into(), port);

    for (inbound_type, expect_ok) in [("socks", true), ("tun", false)] {
        let sys = CountingResolver::returning(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
        let alive = Arc::new(AliveDialerSet::new());
        let dns = flow_dns(None, None, false, sys.clone());
        let router = make_router(TestSource::new(TestGeneration::build(
            config.clone(),
            Some(Arc::clone(&alive)),
            dns,
            ModeState::new("Rule", ""),
        )));
        let res = router.open_tcp(&meta(inbound_type), &target).await;
        assert_eq!(sys.calls(), 1, "{inbound_type}");
        if expect_ok {
            res.unwrap();
        } else {
            assert_eq!(res.unwrap_err().kind(), io::ErrorKind::ConnectionRefused);
        }
        assert!(!alive.is_failure_demoted(lan_id, ProbeDomain::Tcp, IpVersion::V4));
    }
}

async fn accept_socks5_domain_ok(listener: &TcpListener) -> io::Result<String> {
    let (mut client, _) = listener.accept().await?;
    let mut greeting = [0u8; 2];
    client.read_exact(&mut greeting).await?;
    let mut methods = vec![0u8; usize::from(greeting[1])];
    client.read_exact(&mut methods).await?;
    client.write_all(&[5, 0]).await?;
    let mut req = [0u8; 4];
    client.read_exact(&mut req).await?;
    assert_eq!(req, [5, 1, 0, 3]);
    let len = usize::from(client.read_u8().await?);
    let mut host = vec![0u8; len];
    client.read_exact(&mut host).await?;
    let mut port = [0u8; 2];
    client.read_exact(&mut port).await?;
    client.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
    Ok(String::from_utf8(host).unwrap())
}

#[tokio::test]
async fn tcp_failover_dns_connection_refused_continues_to_next_member() {
    let closed = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap()
    };
    let live = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let live_addr = live.local_addr().unwrap();
    let config = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [
                { "tag": "dead", "type": "socks", "server": closed.ip(), "server_port": closed.port() },
                { "tag": "lan", "type": "bridge" },
                { "tag": "live", "type": "socks", "server": live_addr.ip(), "server_port": live_addr.port() },
                { "tag": "proxy", "type": "fallback", "outbounds": ["dead", "lan", "live"] }
            ],
            "route": { "final": "proxy" }
        })
        .to_string(),
    )
    .unwrap();
    let lan_id = config.nodes().find(|n| n.name == "lan").unwrap().id;
    let sys = CountingResolver::failing_with(io::ErrorKind::ConnectionRefused);
    let alive = Arc::new(AliveDialerSet::new());
    let dns = flow_dns(None, None, false, sys.clone());
    let router = make_router(TestSource::new(TestGeneration::build(
        config,
        Some(Arc::clone(&alive)),
        dns,
        ModeState::new("Rule", ""),
    )));
    let target = TargetAddr::Domain("live.invalid".into(), 443);
    let tun_m = meta("tun");
    let (_stream, host) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::try_join!(
            router.open_tcp(&tun_m, &target),
            accept_socks5_domain_ok(&live)
        )
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(host, "live.invalid");
    assert_eq!(sys.calls(), 1);
    assert!(!alive.is_failure_demoted(lan_id, ProbeDomain::Tcp, IpVersion::V4));
}

#[tokio::test]
async fn reload_during_failover_dns_upgrades_instead_of_dialing_retired_runtime() {
    let closed = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap()
    };
    let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = echo.local_addr().unwrap().port();
    let old_cfg = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [
                { "tag": "dead", "type": "socks", "server": closed.ip(), "server_port": closed.port() },
                { "tag": "lan", "type": "bridge" },
                { "tag": "proxy", "type": "fallback", "outbounds": ["dead", "lan"] }
            ],
            "route": { "final": "proxy" }
        })
        .to_string(),
    )
    .unwrap();
    let new_cfg = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    let sys = CountingResolver::returning(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
    let dns = flow_dns(None, None, false, sys.clone());
    let source = TestSource::new(TestGeneration::build(
        old_cfg,
        None,
        dns.clone(),
        ModeState::new("Rule", ""),
    ));
    let old_rt = Arc::clone(&source.current().runtimes);
    let swap_src = Arc::clone(&source);
    sys.with_hook(move |_| {
        old_rt.begin_retirement();
        swap_src.swap(TestGeneration::build(
            new_cfg.clone(),
            None,
            dns.clone(),
            ModeState::new("Rule", ""),
        ));
    });
    let tracker = Arc::new(crate::connection_tracker::ConnectionTracker::new());
    tracker.enable();
    let router = FlowRouter::new(source, Arc::new(ProxyRegistry::default_resolver().unwrap()))
        .with_tracker(Some(Arc::clone(&tracker)));
    let target = TargetAddr::Domain("live.invalid".into(), port);
    let socks_m = meta("socks");
    let (_stream, _) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::try_join!(router.open_tcp(&socks_m, &target), echo.accept())
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(sys.calls(), 1);
    let snap = tracker.snapshot();
    assert_eq!(snap.len(), 1);
    assert_eq!(snap[0].proxy, "direct");
}

#[tokio::test]
async fn stale_swap_during_udp_terminal_dns_to_domain_capable_outbound_preserves_domain() {
    let old_cfg = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [{
                "tag": "tt", "type": "trusttunnel", "server": "127.0.0.1", "server_port": 9,
                "username": "u", "password": "p",
                "tls": { "enabled": true, "server_name": "tt.example" }
            }],
            "route": { "final": "tt" }
        })
        .to_string(),
    )
    .unwrap();
    let trojan_node = serde_json::json!({
        "tag": "tr", "type": "trojan", "server": "127.0.0.1", "server_port": 9, "password": "p"
    });
    let plain_new = Config::from_json_str(
        &serde_json::json!({
            "outbounds": [trojan_node],
            "route": { "final": "tr" }
        })
        .to_string(),
    )
    .unwrap();
    let route_only_new = Config::from_json_str(
        &serde_json::json!({
            "dns": {
                "servers": [{
                    "tag": "main", "type": "hosts",
                    "predefined": { "site.invalid": "192.0.2.9" }
                }],
                "final": "main"
            },
            "outbounds": [{
                "tag": "tr", "type": "trojan", "server": "127.0.0.1", "server_port": 9, "password": "p"
            }],
            "route": {
                "rules": [{ "action": "resolve", "route_only": true }],
                "final": "tr"
            }
        })
        .to_string(),
    )
    .unwrap();
    let m = meta("socks");
    let target = TargetAddr::Domain("site.invalid".into(), 443);
    for (case, next_cfg, next_svc) in [
        ("plain", plain_new, None),
        (
            "route_only",
            route_only_new.clone(),
            Some(dns_service_for(&route_only_new)),
        ),
    ] {
        let sys = CountingResolver::returning(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
        let old_dns = flow_dns(None, None, false, sys.clone());
        let next_dns = flow_dns(next_svc, None, false, sys.clone());
        let source = TestSource::new(TestGeneration::build(
            old_cfg.clone(),
            None,
            old_dns,
            ModeState::new("Rule", ""),
        ));
        let swap_src = Arc::clone(&source);
        sys.with_hook(move |_| {
            swap_src.swap(TestGeneration::build(
                next_cfg.clone(),
                None,
                next_dns.clone(),
                ModeState::new("Rule", ""),
            ));
        });
        let router = make_router(source);
        let sniffed = honk_router::Sniffed::default();
        let req = super::decide::RouteReq(&m, &target, "udp", None, &sniffed);
        let decision = router.decide_flow(req).await.unwrap();
        let (upgraded, addrs) = router.prepare_dial(decision, req, true).await.unwrap();
        assert_eq!(sys.calls(), 1, "{case}");
        assert!(
            addrs.is_empty(),
            "{case}: expected domain_opt preserved, got {addrs:?}"
        );
        assert_eq!(upgraded.dial_target, target, "{case}");
    }
}

#[tokio::test]
async fn router_builders_wire_tracker_process_lookup_and_supports_dns() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let _accept = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            drop(stream);
        }
    });
    let config = Config::from_json_str(
        r#"{
            "route": {
                "find_process": true,
                "rules": [{ "process_name": ["blocked-app"], "outbound": "block" }],
                "final": "direct"
            }
        }"#,
    )
    .unwrap();
    let dns = flow_dns(None, None, false, FlowDns::default_system_resolver());
    let source = TestSource::new(TestGeneration::build(
        config,
        None,
        dns,
        ModeState::new("Rule", ""),
    ));
    let tracker = Arc::new(crate::connection_tracker::ConnectionTracker::new());
    tracker.enable();
    struct ProcSource(Arc<TestSource>);
    #[async_trait]
    impl FlowStateSource for ProcSource {
        async fn snapshot(&self) -> FlowSnapshot {
            let mut snap = self.0.current().snapshot();
            snap.needs_process_lookup = true;
            snap
        }
        fn bridges_hint(&self) -> Option<Arc<[BridgeVia]>> {
            self.0.bridges_hint()
        }
    }
    let router = FlowRouter::new(
        Arc::new(ProcSource(source)),
        Arc::new(ProxyRegistry::default_resolver().unwrap()),
    )
    .with_tracker(Some(Arc::clone(&tracker)))
    .with_process_lookup(Some(Arc::new(|_, _| Some("blocked-app".to_owned()))))
    .with_supports_dns(true);
    assert!(router.supports_dns());
    let m = meta("socks");
    assert_eq!(
        router
            .open_tcp(&m, &TargetAddr::Ip(addr))
            .await
            .unwrap_err()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
    // Re-run with allowed process name and verify tracker records it.
    let router_ok = FlowRouter::new(
        Arc::new(ProcSource(TestSource::new(TestGeneration::build(
            Config::from_json_str(r#"{"route":{"find_process":true,"final":"direct"}}"#).unwrap(),
            None,
            flow_dns(None, None, false, FlowDns::default_system_resolver()),
            ModeState::new("Rule", ""),
        )))),
        Arc::new(ProxyRegistry::default_resolver().unwrap()),
    )
    .with_tracker(Some(Arc::clone(&tracker)))
    .with_process_lookup(Some(Arc::new(|_, _| Some("allowed-app".to_owned()))))
    .with_supports_dns(false);
    assert!(!router_ok.supports_dns());
    let _stream = router_ok.open_tcp(&m, &TargetAddr::Ip(addr)).await.unwrap();
    let snap = tracker.snapshot();
    assert_eq!(snap.len(), 1);
    assert_eq!(snap[0].process.as_deref(), Some("allowed-app"));
}

#[cfg(unix)]
#[tokio::test]
async fn inbound_udp_crosses_every_hop_of_its_outbound() {
    use crate::test_support::routed_udp::{PASSWORD, Peer, dns_reply, front, trojan_peer};
    use honk_config::{group::Group, node::Node};

    for case in ["detour", "chain", "group exit", "TCP-only first member"] {
        let dns = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let target = dns.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let mut query = [0; 512];
            let (len, peer) = dns.recv_from(&mut query).await.unwrap();
            dns.send_to(&dns_reply(&query[..len]), peer).await.unwrap();
        });
        let exit = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let exit_addr = exit.local_addr().unwrap();
        let exit = Peer::start(exit, move |stream, _| async move {
            trojan_peer(stream, &[target], target).await
        });
        let entry = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let entry_addr = entry.local_addr().unwrap();
        let entry = Peer::start(entry, move |stream, _| front(stream, exit_addr, false));

        let front_node = Node::from_share_link(&format!("socks5://{entry_addr}#front")).unwrap();
        let mut land =
            Node::from_share_link(&format!("trojan://{PASSWORD}@{exit_addr}#land")).unwrap();
        land.tls_mut().unwrap().enabled = false;
        if matches!(case, "detour" | "TCP-only first member") {
            land.dialer.detour = Some("front".into());
        }
        land.id = land.derive_id();
        let mut nodes = vec![front_node, land];
        if case == "chain" {
            nodes.push(Node::chain_from_nodes("via", &[&nodes[0], &nodes[1]]).unwrap());
        }
        if case == "TCP-only first member" {
            let mut mute = Node::from_share_link(&format!("socks5://{exit_addr}#mute")).unwrap();
            mute.dialer.detour = Some("front".into());
            mute.id = mute.derive_id();
            nodes.push(mute);
        }
        honk_config::node::bind_node_collection(&mut nodes).unwrap();
        let (members, group_exit) = match case {
            "detour" => (vec![nodes[1].id], None),
            "chain" => (vec![nodes[2].id], None),
            "group exit" => (vec![nodes[0].id], Some("land".into())),
            _ => (vec![nodes[2].id, nodes[1].id], None),
        };
        let mut config = Config::default();
        config.push_group(Group {
            name: "proxy".into(),
            policy: honk_config::group::GroupPolicy::Fallback,
            nodes: members,
            exit: group_exit,
            ..Default::default()
        });
        config.extend_nodes(nodes.clone());
        let router_compiled = honk_router::Router::new(&[], "proxy").unwrap();
        let groups = Arc::new(GroupManager::new(&config.groups_vec(), &nodes));
        let runtimes = Arc::new(OutboundRuntimeRegistry::build(&nodes).unwrap());
        let bridges = Arc::new(Bridges::of(config.nodes(), config.groups()));
        let generation = TestGeneration {
            config: Arc::new(config),
            router: router_compiled,
            groups,
            runtimes,
            bridges,
            dns: flow_dns(None, None, false, FlowDns::default_system_resolver()),
            mode: ModeState::new("Rule", ""),
            #[cfg(feature = "native_api")]
            native_catalog: None,
        };
        let router = make_router(TestSource::new(generation));
        let m = meta("socks");

        let exchange = async {
            let transport = router
                .open_udp(&m, &TargetAddr::Ip(target))
                .await
                .unwrap_or_else(|error| panic!("{case}: {error}"));
            honk_dns::forwarder::udp_dns_probe(&*transport)
                .await
                .unwrap_or_else(|error| panic!("{case}: {error:#}"));
        };
        tokio::time::timeout(Duration::from_secs(5), exchange)
            .await
            .unwrap_or_else(|_| panic!("{case}: no UDP answer"));
        entry.finish(1).await;
        exit.finish(1).await;
        server.await.unwrap();
    }
}

#[tokio::test]
async fn prepare_dial_upgrades_stale_literal_ip_and_pre_resolved_for_tcp_and_udp() {
    use super::decide::RouteReq;
    use honk_router::Sniffed;

    let direct_cfg = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    let block_cfg = Config::from_json_str(r#"{"route":{"final":"block"}}"#).unwrap();
    let dns = || flow_dns(None, None, false, FlowDns::default_system_resolver());

    let source = TestSource::new(TestGeneration::build(
        direct_cfg.clone(),
        None,
        dns(),
        ModeState::new("Rule", ""),
    ));
    let router = make_router(Arc::clone(&source));
    let m = meta("socks");
    let sn = Sniffed::default();

    // Case 1: literal IP (no DNS await between decide_flow and dial_tcp/dial_udp).
    let target_ip = TargetAddr::Ip("127.0.0.1:9".parse().unwrap());
    let tcp_req = RouteReq(&m, &target_ip, "tcp", None, &sn);
    let udp_req = RouteReq(&m, &target_ip, "udp", None, &sn);
    let tcp_dec = router.decide_flow(tcp_req).await.unwrap();
    let udp_dec = router.decide_flow(udp_req).await.unwrap();

    // Reload lands strictly between decide_flow and dial_tcp / dial_udp.
    source.swap(TestGeneration::build(
        block_cfg.clone(),
        None,
        dns(),
        ModeState::new("Rule", ""),
    ));
    assert_eq!(
        router
            .dial_tcp(tcp_dec, tcp_req, None, &super::observe::FlowRecord::none())
            .await
            .err()
            .map(|e| e.kind()),
        Some(io::ErrorKind::PermissionDenied),
        "literal-IP TCP flow must upgrade to new generation instead of dialing retired direct"
    );
    assert_eq!(
        router
            .dial_udp(udp_dec, udp_req, None, &super::observe::FlowRecord::none())
            .await
            .err()
            .map(|e| e.kind()),
        Some(io::ErrorKind::PermissionDenied),
        "literal-IP UDP flow must upgrade to new generation instead of dialing retired direct"
    );

    // Case 2: pre-resolved domain (no DNS await in prepare_dial).
    source.swap(TestGeneration::build(
        direct_cfg,
        None,
        dns(),
        ModeState::new("Rule", ""),
    ));
    let target_dom = TargetAddr::Domain("pre.example".into(), 443);
    let tcp_dom_req = RouteReq(&m, &target_dom, "tcp", None, &sn);
    let udp_dom_req = RouteReq(&m, &target_dom, "udp", None, &sn);
    let mut tcp_pre = router.decide_flow(tcp_dom_req).await.unwrap();
    tcp_pre.pre_resolved = Some(vec!["127.0.0.1".parse().unwrap()]);
    let mut udp_pre = router.decide_flow(udp_dom_req).await.unwrap();
    udp_pre.pre_resolved = Some(vec!["127.0.0.1".parse().unwrap()]);

    source.swap(TestGeneration::build(
        block_cfg,
        None,
        dns(),
        ModeState::new("Rule", ""),
    ));
    assert_eq!(
        router
            .dial_tcp(
                tcp_pre,
                tcp_dom_req,
                None,
                &super::observe::FlowRecord::none(),
            )
            .await
            .err()
            .map(|e| e.kind()),
        Some(io::ErrorKind::PermissionDenied),
        "pre-resolved TCP flow must upgrade to new generation"
    );
    assert_eq!(
        router
            .dial_udp(
                udp_pre,
                udp_dom_req,
                None,
                &super::observe::FlowRecord::none(),
            )
            .await
            .err()
            .map(|e| e.kind()),
        Some(io::ErrorKind::PermissionDenied),
        "pre-resolved UDP flow must upgrade to new generation"
    );
}

#[tokio::test]
async fn prepare_dial_aborts_explicit_resolve_rule_on_pre_resolved_generation_change() {
    use super::decide::RouteReq;
    use honk_router::Sniffed;

    let resolver = CountingResolver::returning(vec!["127.0.0.1".parse().unwrap()]);
    let dns = || {
        flow_dns(
            None,
            None,
            false,
            Arc::clone(&resolver) as Arc<dyn SystemResolver>,
        )
    };
    let cfg1 = Config::from_json_str(
        r#"{
            "route": {
                "rules": [{"domain": ["resolve.example"], "action": "resolve"}],
                "final": "direct"
            }
        }"#,
    )
    .unwrap();
    let cfg2 = Config::from_json_str(r#"{"route":{"final":"block"}}"#).unwrap();
    let source = TestSource::new(TestGeneration::build(
        cfg1,
        None,
        dns(),
        ModeState::new("Rule", ""),
    ));
    let router = make_router(Arc::clone(&source));
    let m = meta("socks");
    let sn = Sniffed::default();
    let target = TargetAddr::Domain("resolve.example".into(), 443);
    let req = RouteReq(&m, &target, "tcp", None, &sn);
    let dec = router.decide_flow(req).await.unwrap();
    assert!(!dec.resolved.is_empty());
    source.swap(TestGeneration::build(
        cfg2,
        None,
        dns(),
        ModeState::new("Rule", ""),
    ));
    let err = router
        .prepare_dial(dec, req, false)
        .await
        .err()
        .expect("explicit resolve rule must abort on generation change");
    assert_eq!(err.kind(), io::ErrorKind::Other);
    assert!(
        err.to_string().contains("routing rules changed"),
        "unexpected error: {err}"
    );
}

#[tokio::test]
async fn direct_udp_fallback_and_multi_target_destinations() {
    use honk_adapter::{MultiTargetTransport, PacketTransport};

    let peer1 = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let peer1_addr = peer1.local_addr().unwrap();
    let peer2 = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let peer2_addr = peer2.local_addr().unwrap();

    // Failing first address falls back to the working second address.
    let bad_addr: SocketAddr = "198.51.100.1:5353".parse().unwrap();
    let probed = Arc::new(parking_lot::Mutex::new(Vec::new()));
    let probed_ref = Arc::clone(&probed);
    let transport = super::dial::connect_direct_udp_with(&[bad_addr, peer1_addr], move |addr| {
        probed_ref.lock().push(addr);
        async move {
            if addr == bad_addr {
                Err(io::Error::new(
                    io::ErrorKind::NetworkUnreachable,
                    "simulated unreachable first address",
                ))
            } else {
                honk_transport::util::udp_bind_addr(addr)
            }
        }
    })
    .await
    .expect("must fall back to second resolved address");
    assert_eq!(*probed.lock(), vec![bad_addr, peer1_addr]);
    assert_eq!(transport.relay_addr(), peer1_addr);

    // Default send_packet reaches peer1.
    transport.send_packet(b"hello-peer1").await.unwrap();
    let mut buf = [0u8; 64];
    let (n1, _) = tokio::time::timeout(Duration::from_secs(2), peer1.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&buf[..n1], b"hello-peer1");

    // Multi-target send_to reaches peer2 (socket is unconnected, never pinned to peer1).
    transport
        .send_to(peer2_addr, None, b"hello-peer2", false, None)
        .await
        .unwrap();
    let (n2, _) = tokio::time::timeout(Duration::from_secs(2), peer2.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&buf[..n2], b"hello-peer2");
    assert!(
        peer1.try_recv_from(&mut buf).is_err(),
        "peer1 must not receive datagrams addressed to peer2"
    );
}

#[tokio::test]
async fn udp_member_failover_only_before_establishment_without_duplication() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    async fn spawn_socks5_udp_relay(
        accept_count: Arc<AtomicUsize>,
        packet_count: Arc<AtomicUsize>,
    ) -> SocketAddr {
        let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tcp_addr = tcp.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = tcp.accept().await {
                accept_count.fetch_add(1, Ordering::Relaxed);
                let packets = Arc::clone(&packet_count);
                tokio::spawn(async move {
                    let mut h = [0u8; 2];
                    if s.read_exact(&mut h).await.is_err() {
                        return;
                    }
                    let mut m = vec![0u8; usize::from(h[1])];
                    if s.read_exact(&mut m).await.is_err() {
                        return;
                    }
                    if s.write_all(&[5, 0]).await.is_err() {
                        return;
                    }
                    let mut req = [0u8; 10];
                    if s.read_exact(&mut req).await.is_err() || req[1] != 3 {
                        return;
                    }
                    let udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
                    let uaddr = udp.local_addr().unwrap();
                    let std::net::IpAddr::V4(ip) = uaddr.ip() else {
                        return;
                    };
                    let mut rep = vec![5, 0, 0, 1];
                    rep.extend_from_slice(&ip.octets());
                    rep.extend_from_slice(&uaddr.port().to_be_bytes());
                    if s.write_all(&rep).await.is_err() {
                        return;
                    }
                    let mut buf = [0u8; 2048];
                    let mut ctrl = [0u8; 1];
                    loop {
                        tokio::select! {
                            res = udp.recv_from(&mut buf) => {
                                let Ok((n, client)) = res else { break; };
                                if n > 10 && buf[3] == 1 {
                                    packets.fetch_add(1, Ordering::Relaxed);
                                    let _ = udp.send_to(&buf[..n], client).await;
                                }
                            }
                            res = s.read(&mut ctrl) => {
                                if !matches!(res, Ok(1..)) { break; }
                            }
                        }
                    }
                });
            }
        });
        tcp_addr
    }

    // Closed port causes immediate pre-establishment node fault on `bad`.
    let closed_tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bad_addr = closed_tcp.local_addr().unwrap();
    drop(closed_tcp);

    let good_accepts = Arc::new(AtomicUsize::new(0));
    let good_packets = Arc::new(AtomicUsize::new(0));
    let good_addr =
        spawn_socks5_udp_relay(Arc::clone(&good_accepts), Arc::clone(&good_packets)).await;

    let backup_accepts = Arc::new(AtomicUsize::new(0));
    let backup_packets = Arc::new(AtomicUsize::new(0));
    let backup_addr =
        spawn_socks5_udp_relay(Arc::clone(&backup_accepts), Arc::clone(&backup_packets)).await;

    let cfg = Config::from_json_str(&format!(
        r#"{{
            "outbounds": [
                {{"tag":"bad","type":"socks","server":"127.0.0.1","server_port":{}}},
                {{"tag":"good","type":"socks","server":"127.0.0.1","server_port":{}}},
                {{"tag":"backup","type":"socks","server":"127.0.0.1","server_port":{}}},
                {{"tag":"g","type":"fallback","outbounds":["bad","good","backup"]}}
            ],
            "route": {{"final":"g"}}
        }}"#,
        bad_addr.port(),
        good_addr.port(),
        backup_addr.port()
    ))
    .unwrap();
    let source = TestSource::new(TestGeneration::build(
        cfg,
        None,
        flow_dns(None, None, false, FlowDns::default_system_resolver()),
        ModeState::new("Rule", ""),
    ));
    let router = make_router(source);
    let m = meta("socks");
    let dst = TargetAddr::Ip("127.0.0.1:5353".parse().unwrap());

    // Pre-establishment failure on `bad` fails over to `good`.
    let tp = router
        .open_udp(&m, &dst)
        .await
        .expect("UDP must fail over from dead member `bad` to `good` before establishment");
    assert_eq!(good_accepts.load(Ordering::Relaxed), 1);
    assert_eq!(backup_accepts.load(Ordering::Relaxed), 0);

    // Deliver one datagram on the established session: no duplication, no fallback to `backup`.
    tp.send_packet(b"ping").await.unwrap();
    let mut reply = [0u8; 64];
    let (n, _) = tokio::time::timeout(Duration::from_secs(2), tp.recv_packet(&mut reply))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&reply[..n], b"ping");
    assert_eq!(
        good_packets.load(Ordering::Relaxed),
        1,
        "established session must deliver datagram once without duplication"
    );
    assert_eq!(
        backup_accepts.load(Ordering::Relaxed),
        0,
        "backup must never be dialed after establishment"
    );
    assert_eq!(backup_packets.load(Ordering::Relaxed), 0);
}
