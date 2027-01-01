use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use honk_adapter::ReloadOutcome;
use honk_config::Config;
use honk_config::node::Node;
use honk_config::subscription::DialerOverride;
use honk_inbound::InboundRouter;
use tokio::sync::{Mutex, oneshot};

use super::EngineCore;
use super::flow_source::EngineFlowSource;
use crate::flow_router::source::FlowStateSource;

fn build_core(cfg: &Config) -> Arc<EngineCore> {
    EngineCore::build_with_options(cfg, None, None, None, true, None).expect("build EngineCore")
}

#[tokio::test]
async fn dropping_caller_mid_reload_or_between_reload_and_file_replace_completes_cleanly() {
    let base = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    let next = Config::from_json_str(
        r#"{"route":{"rules":[{"domain":["persisted.example"],"outbound":"block"}],"final":"direct"}}"#,
    )
    .unwrap();
    let core = build_core(&base);

    // Part A: drop caller mid-reload while reload_lock is held.
    let held_reload = core.reload_lock.lock().await;
    let mut reload_fut = Box::pin(core.reload_config(next.clone(), Vec::new()));
    assert!(futures::poll!(&mut reload_fut).is_pending());
    drop(reload_fut);
    drop(held_reload);
    tokio::time::timeout(Duration::from_secs(5), async {
        while core.generation() < 2 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("dropped reload caller must still finish on daemon");
    assert_eq!(core.view().config.routing.rules.len(), 1);

    // Part B: drop edit-and-save caller between reload() completing and disk replace().
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.json");
    let next2 = Config::from_json_str(
        r#"{"route":{"rules":[{"domain":["disk.example"],"outbound":"block"}],"final":"direct"}}"#,
    )
    .unwrap();
    let config_lock = Arc::new(Mutex::new(()));
    let (reloaded_tx, reloaded_rx) = oneshot::channel::<()>();
    let (proceed_tx, proceed_rx) = oneshot::channel::<()>();
    let daemon_core = Arc::clone(&core);
    let daemon_lock = Arc::clone(&config_lock);
    let daemon_file = file.clone();
    let daemon_next = next2.clone();
    let mut caller = Box::pin(core.run_daemon_mutation(async move {
        let _guard = daemon_lock.lock_owned().await;
        let outcome = daemon_core
            .reload_config(daemon_next, Vec::new())
            .await
            .unwrap();
        assert!(outcome.accepted());
        reloaded_tx.send(()).unwrap();
        proceed_rx.await.unwrap();
        std::fs::write(&daemon_file, "committed-next2").unwrap();
    }));
    assert!(futures::poll!(&mut caller).is_pending());
    reloaded_rx.await.unwrap();
    // Simulate HTTP client disconnect strictly between reload and staged file replace.
    drop(caller);
    assert!(
        config_lock.try_lock().is_err(),
        "config_lock must remain held"
    );
    proceed_tx.send(()).unwrap();
    let _guard = tokio::time::timeout(Duration::from_secs(5), config_lock.lock())
        .await
        .expect("daemon mutation must release config_lock after disk write");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "committed-next2");
    assert_eq!(
        core.view().config.routing.rules[0].condition.domain,
        ["disk.example"]
    );
}

#[tokio::test]
async fn engine_core_retains_dns_cache_and_reverse_mapping_across_reload() {
    let cfg = Config::from_json_str(
        r#"{
            "dns": {
                "servers": [{ "tag": "h", "type": "hosts", "predefined": { "keep.example": "127.0.0.1" } }],
                "reverse_mapping": true
            },
            "route": { "final": "direct" }
        }"#,
    )
    .unwrap();
    let core = build_core(&cfg);
    let cache_ptr = Arc::as_ptr(&core.dns.cache);
    let query = honk_dns::forwarder::build_dns_query("keep.example", 1);
    let src: SocketAddr = "127.0.0.1:50000".parse().unwrap();
    let answer = core
        .flow_router
        .handle_dns(&query, src, false)
        .await
        .expect("hosts answer");
    assert!(answer.ends_with(&[127, 0, 0, 1]));
    let ip: IpAddr = "127.0.0.1".parse().unwrap();
    assert_eq!(
        core.state.dns_names.domain(ip).as_deref(),
        Some("keep.example")
    );

    let mut updated = cfg.clone();
    updated.routing.rules = serde_json::from_value(serde_json::json!([
        { "domain": ["other.example"], "outbound": "block" }
    ]))
    .unwrap();
    let outcome = core.reload_config(updated, Vec::new()).await.unwrap();
    assert!(matches!(outcome, ReloadOutcome::Committed { .. }));
    assert_eq!(Arc::as_ptr(&core.dns.cache), cache_ptr);
    assert_eq!(
        core.state.dns_names.domain(ip).as_deref(),
        Some("keep.example")
    );
}

#[tokio::test]
async fn stale_inflight_subscription_fetch_is_discarded_after_url_reload() {
    let config = |url: &str, detour: Option<&str>| {
        let mut sub = serde_json::json!({ "type": "remote", "tag": "sub", "url": url });
        if let Some(detour) = detour {
            sub["override_dialer"] = serde_json::json!({ "detour": detour });
        }
        Config::from_json_str(
            &serde_json::json!({
                "outbounds": [
                    { "tag": "front", "type": "socks", "server": "192.0.2.1", "server_port": 1080 }
                ],
                "providers": [sub],
                "route": { "final": "direct" }
            })
            .to_string(),
        )
        .unwrap()
    };
    let core = build_core(&config("https://old.example/sub", None));
    let sub_id = core.view().config.subscriptions[0].id;
    let rev1 = core
        .subscriptions
        .authorizations
        .lock()
        .committed(&core.view().config.subscriptions)[0]
        .revision;

    // URL change bumps revision and discards stale rev1 fetch.
    let outcome = core
        .reload_config(config("https://new.example/sub", None), Vec::new())
        .await
        .unwrap();
    assert!(outcome.accepted());
    let sub_id2 = core.view().config.subscriptions[0].id;
    let rev2 = core
        .subscriptions
        .authorizations
        .lock()
        .committed(&core.view().config.subscriptions)[0]
        .revision;
    assert_ne!(rev2, rev1);
    let stale_node = Node::from_share_link("socks5://192.0.2.9:1080#stale").unwrap();
    let reply = core
        .merge_authorized_subscription(sub_id, rev1, vec![stale_node.clone()], Vec::new())
        .await;
    assert_eq!(reply.outcome, ReloadOutcome::Rejected);
    assert!(core.view().config.nodes().all(|n| n.name != "stale"));

    // D1: override_dialer change alone (same URL) also bumps revision via same_worker_spec.
    let outcome = core
        .reload_config(config("https://new.example/sub", Some("front")), Vec::new())
        .await
        .unwrap();
    assert!(outcome.accepted());
    let current_sub = &core.view().config.subscriptions[0];
    assert_eq!(current_sub.id, sub_id2);
    assert_eq!(
        current_sub.override_dialer,
        Some(DialerOverride {
            detour: Some("front".into()),
            ..Default::default()
        })
    );
    let rev3 = core
        .subscriptions
        .authorizations
        .lock()
        .committed(&core.view().config.subscriptions)[0]
        .revision;
    assert_ne!(rev3, rev2);
    let stale_dialer = core
        .merge_authorized_subscription(sub_id2, rev2, vec![stale_node], Vec::new())
        .await;
    assert_eq!(stale_dialer.outcome, ReloadOutcome::Rejected);
    assert!(core.view().config.nodes().all(|n| n.name != "stale"));
}

fn dns_rule_set_config(
    rule_set: serde_json::Value,
    dns_rules: serde_json::Value,
    node_port: u16,
) -> Config {
    Config::from_json_str(
        &serde_json::json!({
            "outbounds": [
                { "tag": "front", "type": "socks", "server": "192.0.2.1", "server_port": node_port }
            ],
            "providers": [{ "type": "remote", "tag": "sub", "url": "https://sub.example/" }],
            "dns": {
                "servers": [{ "tag": "h", "type": "hosts", "predefined": { "keep.example": "127.0.0.1" } }],
                "rules": dns_rules
            },
            "route": { "rule_set": [rule_set], "final": "direct" }
        })
        .to_string(),
    )
    .unwrap()
}

fn dns_router(core: &EngineCore) -> Arc<honk_dns::routing::DnsRouter> {
    core.dns.provider.current().forwarder().routing_snapshot()
}

async fn merge_sub(
    core: &Arc<EngineCore>,
    link: &str,
) -> honk_provider::subscription::SubscriptionMergeReply {
    let sub = core.committed_subscriptions(&core.view().config.subscriptions)[0].clone();
    let node = Node::from_share_link(link).unwrap();
    core.merge_authorized_subscription(sub.subscription.id, sub.revision, vec![node], Vec::new())
        .await
}

#[tokio::test]
async fn a_degraded_component_keeps_unchanged_reloads_off_the_noop_path() {
    let ads = serde_json::json!({
        "tag": "ads", "type": "inline", "rules": [{ "domain_suffix": ["ads.example"] }]
    });
    let core = build_core(&dns_rule_set_config(ads, serde_json::json!([]), 1080));
    let fetched = "socks5://192.0.2.9:1080#fetched";
    merge_sub(&core, fetched).await;
    let unchanged = || async {
        let config = core.view().config.as_ref().clone();
        let reload = core.reload_config(config, Vec::new()).await.unwrap();
        (reload, merge_sub(&core, fetched).await.outcome)
    };
    let noop = |outcome: &ReloadOutcome| matches!(outcome, ReloadOutcome::Noop { .. });
    let committed = |outcome: &ReloadOutcome| matches!(outcome, ReloadOutcome::Committed { .. });

    let (reload, merge) = unchanged().await;
    assert!(noop(&reload) && noop(&merge), "{reload:?} {merge:?}");

    let runtime = crate::box_runtime::degraded_runtime();
    core.attach_box_runtime(&runtime);
    let (reload, merge) = unchanged().await;
    assert!(committed(&reload), "{reload:?}");
    assert!(committed(&merge), "{merge:?}");

    drop(runtime);
    let (reload, merge) = unchanged().await;
    assert!(noop(&reload) && noop(&merge), "{reload:?} {merge:?}");
}

#[tokio::test]
async fn dns_rule_sets_survive_reloads_that_reuse_the_traffic_router() {
    use honk_dns::routing::DnsRequestDecision::Reject;
    let ads = serde_json::json!({
        "tag": "ads", "type": "inline", "rules": [{ "domain_suffix": ["ads.example"] }]
    });
    let by_set = serde_json::json!({ "rule_set": ["ads"], "action": "reject" });
    let config = |rules, port| dns_rule_set_config(ads.clone(), rules, port);
    let core = build_core(&config(serde_json::json!([by_set]), 1080));
    let original = dns_router(&core);

    let reply = merge_sub(&core, "socks5://192.0.2.9:1080#fetched").await;
    assert!(reply.outcome.accepted(), "{:?}", reply.rejection);
    assert!(core.view().config.nodes().any(|n| n.name == "fetched"));
    assert!(Arc::ptr_eq(&original, &dns_router(&core)));

    let outcome = core
        .reload_config(config(serde_json::json!([by_set]), 1081), Vec::new())
        .await
        .unwrap();
    assert!(matches!(outcome, ReloadOutcome::Committed { .. }));
    assert!(Arc::ptr_eq(&original, &dns_router(&core)));

    // Changed DNS rules rebuild the DNS router while the traffic router is still reused.
    let by_name = serde_json::json!({ "domain": ["new.example"], "action": "reject" });
    let outcome = core
        .reload_config(
            config(serde_json::json!([by_set, by_name]), 1081),
            Vec::new(),
        )
        .await
        .unwrap();
    assert!(matches!(outcome, ReloadOutcome::Committed { .. }));
    let rebuilt = dns_router(&core);
    for (name, rejected) in [
        ("x.ads.example", true),
        ("new.example", true),
        ("keep.example", false),
    ] {
        let decision = rebuilt.select_request_normalized(name, 1, None);
        assert_eq!(decision == Reject, rejected, "{name}");
    }
}

#[tokio::test]
async fn a_rejected_subscription_merge_logs_its_cause() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ads.json");
    std::fs::write(
        &path,
        r#"{"version":1,"rules":[{"domain_suffix":["ads.example"]}]}"#,
    )
    .unwrap();
    let core = build_core(&dns_rule_set_config(
        serde_json::json!({ "tag": "ads", "type": "local", "format": "source", "path": path }),
        serde_json::json!([{ "rule_set": ["ads"], "action": "reject" }]),
        1080,
    ));
    std::fs::write(&path, "broken").unwrap();

    let log = tempfile::NamedTempFile::new().unwrap();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::WARN)
        .with_writer(Arc::new(log.reopen().unwrap()))
        .finish();
    let reply = {
        let _subscriber = tracing::subscriber::set_default(subscriber);
        merge_sub(&core, "socks5://192.0.2.9:1080#fetched").await
    };
    assert_eq!(reply.rejection, Some("reload-build-failed"));
    let log = std::fs::read_to_string(log.path()).unwrap();
    assert_eq!(
        log.matches("Subscription merge rejected").count(),
        1,
        "{log}"
    );
    assert!(log.contains("reload-build-failed"), "{log}");
    assert!(
        log.contains("failed to parse source rule-set JSON"),
        "{log}"
    );
}

#[tokio::test]
async fn concurrent_reload_never_yields_torn_engine_flow_snapshot() {
    let make_cfg = |group: &str, port: u16| {
        Config::from_json_str(
            &serde_json::json!({
                "outbounds": [
                    { "tag": "n", "type": "socks", "server": "127.0.0.1", "server_port": port },
                    { "tag": group, "type": "selector", "outbounds": ["n"] }
                ],
                "route": { "final": group }
            })
            .to_string(),
        )
        .unwrap()
    };
    let c1 = make_cfg("g1", 1081);
    let c2 = make_cfg("g2", 1082);
    let core = build_core(&c1);
    let source = EngineFlowSource::new(Arc::clone(&core.state));
    let stop = Arc::new(AtomicBool::new(false));
    let reader_stop = Arc::clone(&stop);
    let reader = tokio::spawn(async move {
        let mut seen = 0usize;
        while !reader_stop.load(Ordering::Relaxed) {
            let snap = source.snapshot();
            let default = snap.config.routing.default_outbound.as_str();
            assert!(
                snap.groups.get_group_policy(default).is_some(),
                "torn snapshot: default '{default}' missing from GroupManager"
            );
            seen += 1;
            tokio::task::yield_now().await;
        }
        seen
    });
    for i in 0..20 {
        let cfg = if i % 2 == 0 { c2.clone() } else { c1.clone() };
        assert!(
            core.reload_config(cfg, Vec::new())
                .await
                .unwrap()
                .accepted()
        );
    }
    stop.store(true, Ordering::Relaxed);
    assert!(reader.await.unwrap() > 0);
}

#[tokio::test]
async fn userspace_reload_rejects_restart_required_sections_even_without_box_runtime() {
    let base = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    let core = build_core(&base);

    let with_tun = Config::from_json_str(
        r#"{
            "inbounds": [{"type": "tun", "tag": "tun-in", "interface_name": "tun0", "address": ["172.19.0.1/30"]}],
            "route": {"final": "direct"}
        }"#,
    )
    .unwrap();
    let err = core
        .reload_config(with_tun, Vec::new())
        .await
        .expect_err("adding inbounds.tun must be rejected");
    assert_eq!(err.diagnostic.setting.to_string(), "inbounds.tun");

    let with_cp = Config::from_json_str(
        r#"{
            "certificate_providers": [{"type": "acme", "tag": "acme-1", "domain": ["example.com"]}],
            "route": {"final": "direct"}
        }"#,
    )
    .unwrap();
    let err = core
        .reload_config(with_cp, Vec::new())
        .await
        .expect_err("adding certificate_providers must be rejected");
    assert_eq!(err.diagnostic.setting.to_string(), "certificate_providers");

    let with_svc = Config::from_json_str(
        r#"{
            "services": [{"type": "oomkiller", "tag": "oom-1", "memory_limit": 536870912}],
            "route": {"final": "direct"}
        }"#,
    )
    .unwrap();
    let err = core
        .reload_config(with_svc, Vec::new())
        .await
        .expect_err("adding non-api/mcp service must be rejected");
    assert_eq!(err.diagnostic.setting.to_string(), "services");
}

#[tokio::test]
async fn reload_and_persist_holds_reload_lock_across_persist_and_rollback() {
    let base = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    let next = Config::from_json_str(
        r#"{"route":{"rules":[{"domain":["failed-persist.example"],"outbound":"block"}],"final":"direct"}}"#,
    )
    .unwrap();
    let core = build_core(&base);
    let core_ref = Arc::clone(&core);
    let res = core
        .reload_and_persist(next, move || {
            assert!(
                core_ref.reload_lock.try_lock().is_err(),
                "reload_lock must stay held across persist and rollback"
            );
            Err::<(), _>("disk full")
        })
        .await
        .expect("reload itself succeeded before persist failed");
    assert_eq!(res.unwrap_err(), "disk full");
    assert!(
        core.view().config.routing.rules.is_empty(),
        "rollback under reload_lock must restore previous config"
    );
}

#[tokio::test]
async fn connect_timeout_clamping_is_unified_across_userspace_gateway_and_reloads() {
    let make_cfg = |ms: u64| {
        let mut c = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
        c.runtime_mut().connect_timeout_ms = ms;
        c
    };

    // Userspace EngineCore + reload: below-min (250ms -> 1s), in-range (4500ms), above-max (30s -> 10s).
    let core = build_core(&make_cfg(250));
    let source = EngineFlowSource::new(Arc::clone(&core.state));
    assert_eq!(source.snapshot().connect_timeout, Duration::from_secs(1));
    assert_eq!(core.check_schedule().1, Duration::from_secs(1));

    assert!(
        core.reload_config(make_cfg(4_500), Vec::new())
            .await
            .unwrap()
            .accepted()
    );
    assert_eq!(
        source.snapshot().connect_timeout,
        Duration::from_millis(4_500)
    );
    assert_eq!(core.check_schedule().1, Duration::from_millis(4_500));

    assert!(
        core.reload_config(make_cfg(30_000), Vec::new())
            .await
            .unwrap()
            .accepted()
    );
    assert_eq!(source.snapshot().connect_timeout, Duration::from_secs(10));
    assert_eq!(core.check_schedule().1, Duration::from_secs(10));

    // Gateway ControlPlane + EngineCore path: exact same 1-10s clamp on startup and reload.
    #[cfg(all(unix, feature = "ebpf"))]
    {
        for (configured_ms, expected) in [
            (250, Duration::from_secs(1)),
            (4_500, Duration::from_millis(4_500)),
            (30_000, Duration::from_secs(10)),
        ] {
            let mut cfg = make_cfg(configured_ms);
            cfg.ebpf_inbound_mut().nfqueue_enable = false;
            cfg.ensure_builtin_nodes();
            let router = honk_router::Router::from_config(&cfg.routing_for_router()).unwrap();
            let dns_router = Arc::new(
                honk_dns::routing::DnsRouter::new(&honk_config::dns::DnsRouting::default())
                    .unwrap(),
            );
            let upstream_pool = Arc::new(
                honk_dns::upstream_pool::UpstreamPool::new(
                    &[honk_config::dns::DnsUpstream {
                        name: "default".into(),
                        address: "8.8.8.8:53".into(),
                        protocol: honk_config::types::DnsProtocol::Udp,
                        ..Default::default()
                    }],
                    Arc::clone(&dns_router),
                )
                .unwrap(),
            );
            let forwarder = Arc::new(
                honk_dns::forwarder::DnsForwarder::new(
                    upstream_pool,
                    Arc::new(tokio::sync::Mutex::new(honk_dns::cache::DnsCache::new(16))),
                    dns_router,
                )
                .with_cache_enabled(false),
            );
            let cp = crate::control::ControlPlane::new(
                cfg,
                Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
                router,
                Arc::new(honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap()),
                honk_dns::DnsResolver::new(&honk_config::dns::DnsConfig::default()).unwrap(),
                forwarder,
            )
            .unwrap();
            assert_eq!(
                cp.core().view().connect_timeout,
                expected,
                "gateway connect_timeout_ms={configured_ms}"
            );
            assert_eq!(cp.core().check_schedule().1, expected);
        }
    }
}

#[tokio::test]
async fn userspace_engine_installs_reloads_and_queries_tag_bootstrap_without_system_dns() {
    struct ResetGlobal;
    impl Drop for ResetGlobal {
        fn drop(&mut self) {
            honk_transport::bootstrap::set_global(None);
        }
    }
    let _reset = ResetGlobal;

    async fn spawn_a_stub(answer_ip: [u8; 4]) -> (SocketAddr, tokio::task::JoinHandle<()>) {
        let sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let addr = sock.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let mut buf = [0u8; 512];
            while let Ok((len, peer)) = sock.recv_from(&mut buf).await {
                if len < 16 {
                    continue;
                }
                let qtype = u16::from_be_bytes([buf[len - 4], buf[len - 3]]);
                let mut resp = buf[..len].to_vec();
                resp[2] = 0x81;
                resp[3] = 0x80;
                if qtype == 1 {
                    resp[6] = 0;
                    resp[7] = 1;
                    resp.extend_from_slice(&[0xC0, 0x0C]);
                    resp.extend_from_slice(&1u16.to_be_bytes());
                    resp.extend_from_slice(&1u16.to_be_bytes());
                    resp.extend_from_slice(&60u32.to_be_bytes());
                    resp.extend_from_slice(&4u16.to_be_bytes());
                    resp.extend_from_slice(&answer_ip);
                } else {
                    resp[6] = 0;
                    resp[7] = 0;
                }
                let _ = sock.send_to(&resp, peer).await;
            }
        });
        (addr, handle)
    }

    let (stub_a, task_a) = spawn_a_stub([198, 51, 100, 11]).await;
    let (stub_b, task_b) = spawn_a_stub([198, 51, 100, 22]).await;

    let make_tag_cfg = |port: u16| {
        Config::from_json_str(&format!(
            r#"{{
                "dns": {{
                    "servers": [{{ "type": "udp", "tag": "bootstrap", "server": "127.0.0.1", "server_port": {port} }}]
                }},
                "route": {{ "default_domain_resolver": "bootstrap", "final": "direct" }}
            }}"#
        ))
        .unwrap()
    };

    honk_transport::bootstrap::set_global(None);
    let core = build_core(&make_tag_cfg(stub_a.port()));
    let installed_a = honk_transport::bootstrap::global()
        .expect("EngineCore startup must install global bootstrap resolver from tag");
    assert_eq!(installed_a.server(), stub_a);
    assert!(!installed_a.uses_tcp());
    // Direct query bypasses /etc/hosts and /etc/resolv.conf, matching Android where neither exists.
    let ips_a = installed_a.query("proxy-node.honk.invalid").await.unwrap();
    assert_eq!(ips_a, vec![IpAddr::from([198, 51, 100, 11])]);

    // Reload changing the referenced DNS server updates the global bootstrap resolver.
    let outcome = core
        .reload_config(make_tag_cfg(stub_b.port()), Vec::new())
        .await
        .unwrap();
    assert!(outcome.accepted());
    let installed_b = honk_transport::bootstrap::global()
        .expect("EngineCore reload must update global bootstrap resolver");
    assert_eq!(installed_b.server(), stub_b);
    let ips_b = installed_b.query("proxy-node.honk.invalid").await.unwrap();
    assert_eq!(ips_b, vec![IpAddr::from([198, 51, 100, 22])]);

    // Invalid resolver on reload fails closed and leaves the active global resolver intact.
    let bad = Config::from_json_str(
        r#"{
            "dns": { "servers": [{ "type": "udp", "tag": "bad", "server": "dns.alidns.com" }] },
            "route": { "default_domain_resolver": "bad", "final": "direct" }
        }"#,
    )
    .unwrap();
    assert!(core.reload_config(bad, Vec::new()).await.is_err());
    assert_eq!(
        honk_transport::bootstrap::global().map(|r| r.server()),
        Some(stub_b)
    );

    // Removing default_domain_resolver clears the global resolver cleanly.
    let cleared = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    assert!(
        core.reload_config(cleared, Vec::new())
            .await
            .unwrap()
            .accepted()
    );
    assert_eq!(honk_transport::bootstrap::global(), None);

    task_a.abort();
    task_b.abort();
}

#[tokio::test]
async fn engine_flow_source_caches_snapshot_and_invalidates_on_mutations() {
    let base = Config::from_json_str(r#"{"route":{"final":"direct"}}"#).unwrap();
    let core = build_core(&base);
    let source = EngineFlowSource::new(Arc::clone(&core.state));

    // Steady state reuses the exact same Arc<FlowSnapshot> and fast-paths is_current + dns_handles.
    let s1 = source.snapshot();
    let s2 = source.snapshot();
    assert!(Arc::ptr_eq(&s1, &s2));
    assert!(source.is_current(&s1));
    assert!(source.dns_handles().is_some());

    // set_os_resolver invalidates and refreshes immediately.
    let os_ip: IpAddr = "198.51.100.53".parse().unwrap();
    core.set_os_resolver(Some(os_ip));
    assert!(!source.is_current(&s1));
    let s3 = source.snapshot();
    assert!(!Arc::ptr_eq(&s1, &s3));
    assert_eq!(s3.os_resolver, Some(os_ip));
    assert!(source.is_current(&s3));

    // set_outbound_override invalidates and refreshes immediately.
    core.set_outbound_override(Some("direct".to_owned()));
    assert!(!source.is_current(&s3));
    let s4 = source.snapshot();
    assert_eq!(s4.outbound_override.as_deref(), Some("direct"));
    assert!(source.is_current(&s4));

    // Mode change bumps mode epoch and invalidates cached snapshot.
    core.set_clash_mode("Direct".to_owned()).await.unwrap();
    assert!(!source.is_current(&s4));
    let s5 = source.snapshot();
    assert_eq!(s5.mode.mode, "Direct");
    assert!(source.is_current(&s5));

    // Reload invalidates and refreshes atomically.
    let next = Config::from_json_str(
        r#"{"route":{"rules":[{"domain":["cached.example"],"outbound":"block"}],"final":"direct"}}"#,
    )
    .unwrap();
    assert!(
        core.reload_config(next.clone(), Vec::new())
            .await
            .unwrap()
            .accepted()
    );
    assert!(!source.is_current(&s5));
    let s6 = source.snapshot();
    assert_eq!(s6.config.routing.rules.len(), 1);
    assert!(source.is_current(&s6));

    // Native attachment and catalog commit invalidate cached snapshot.
    let obs = crate::observe::Observation::for_test(&next);
    core.state.set_native(Some(Arc::clone(&obs)));
    assert!(!source.is_current(&s6));
    let s7 = source.snapshot();
    assert!(s7.native.is_some());
    assert!(source.is_current(&s7));

    let prepared = obs.catalog.prepare(&base);
    obs.committed(prepared, 2, 3);
    assert!(!source.is_current(&s7));
    let s8 = source.snapshot();
    assert!(!Arc::ptr_eq(&s7, &s8));
    assert!(source.is_current(&s8));
}
