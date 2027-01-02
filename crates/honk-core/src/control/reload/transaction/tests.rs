use super::*;
mod chain_membership;

fn subscription(id: u128, name: &str, ua: Option<&str>) -> honk_config::subscription::Subscription {
    honk_config::subscription::Subscription {
        id: uuid::Uuid::from_u128(id),
        name: name.into(),
        url: "http://same-url".into(),
        user_agent: ua.map(str::to_string),
        ..Default::default()
    }
}

fn with_header(
    mut sub: honk_config::subscription::Subscription,
    value: &str,
) -> honk_config::subscription::Subscription {
    sub.headers = vec![honk_config::subscription::SubscriptionHeader {
        key: "X-Token".into(),
        value: value.into(),
    }];
    sub
}

fn subscription_node(name: &str, subscription_id: u128) -> honk_config::node::Node {
    honk_config::node::Node {
        name: name.into(),
        subscription_id: Some(uuid::Uuid::from_u128(subscription_id)),
        ..Default::default()
    }
}

#[test]
fn rebase_matches_subscription_identity_beyond_url() {
    let mut current = Config {
        subscriptions: vec![
            subscription(1, "a", Some("ua-a")),
            subscription(2, "b", Some("ua-b")),
        ],
        ..Default::default()
    };
    current.extend_nodes([
        subscription_node("node-a", 1),
        subscription_node("node-b", 2),
    ]);

    // Same file with the subscription order swapped; a fresh parse assigns
    // fresh IDs.
    let mut candidate = Config {
        subscriptions: vec![
            subscription(3, "b", Some("ua-b")),
            subscription(4, "a", Some("ua-a")),
        ],
        ..Default::default()
    };

    rebase_subscription_nodes(&current, &mut candidate);

    assert_eq!(candidate.subscriptions[0].id, uuid::Uuid::from_u128(2));
    assert_eq!(candidate.subscriptions[1].id, uuid::Uuid::from_u128(1));
    let mut node_names: Vec<&str> = candidate.nodes().map(|node| node.name.as_str()).collect();
    node_names.sort_unstable();
    assert_eq!(node_names, ["node-a", "node-b"]);
    for node in candidate.nodes() {
        let expected = if node.name == "node-a" { 1 } else { 2 };
        assert_eq!(node.subscription_id, Some(uuid::Uuid::from_u128(expected)));
    }
}

#[test]
fn rebase_drops_nodes_built_with_another_dialer_override() {
    let mut old = subscription(1, "a", None);
    old.override_dialer = Some(honk_config::subscription::DialerOverride {
        detour: Some("front".into()),
        ..Default::default()
    });
    let mut current = Config {
        subscriptions: vec![old],
        ..Default::default()
    };
    current.push_node(subscription_node("active", 1));
    let mut candidate = Config {
        subscriptions: vec![subscription(2, "a", None)],
        ..Default::default()
    };
    candidate.push_node(subscription_node("cached", 2));

    let retained = rebase_subscription_nodes(&current, &mut candidate);

    assert!(retained.is_empty());
    let id = uuid::Uuid::from_u128(1);
    assert_eq!(candidate.subscriptions[0].id, id);
    let nodes: Vec<_> = candidate.nodes().collect();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].name, "cached");
    assert_eq!(nodes[0].subscription_id, Some(id));
}

#[test]
fn rebase_treats_changed_headers_as_a_new_subscription() {
    let mut current = Config {
        subscriptions: vec![with_header(subscription(1, "a", None), "old")],
        ..Default::default()
    };
    current.push_node(subscription_node("node-a", 1));
    let mut candidate = Config {
        subscriptions: vec![with_header(subscription(2, "a", None), "new")],
        ..Default::default()
    };

    rebase_subscription_nodes(&current, &mut candidate);

    assert_eq!(candidate.subscriptions[0].id, uuid::Uuid::from_u128(2));
    assert_eq!(candidate.node_count(), 0);
}

fn s1_rule(domain: &str, outbound: &str) -> honk_config::routing::RoutingRule {
    honk_config::routing::RoutingRule {
        name: String::new(),
        condition: honk_config::routing::RoutingCondition {
            domain: vec![domain.into()],
            ..Default::default()
        },
        outbound: honk_config::routing::RoutingOutbound::Simple(outbound.into()),
        priority: 0,
        must: false,
        mark: 0,
    }
}

fn enabled_sub(name: &str, url: &str) -> honk_config::subscription::Subscription {
    honk_config::subscription::Subscription {
        id: uuid::Uuid::new_v4(),
        name: name.into(),
        url: url.into(),
        download_detour: "direct".into(),
        update_interval: 0,
        enabled: true,
        ..Default::default()
    }
}

fn s1_control_plane(config: Config) -> ControlPlane {
    let config = config
        .assemble(honk_config::resolve_programmatic_groups)
        .unwrap();
    let router = Router::from_config(&config.routing_for_router()).unwrap();
    let (_, policy_id) = crate::engine::build::load_hosts_and_policy(&config).unwrap();
    let cache = Arc::new(tokio::sync::Mutex::new(honk_dns::cache::DnsCache::new(100)));
    let dns_router = Arc::new(
        honk_dns::routing::DnsRouter::new(&honk_config::dns::DnsRouting::default()).unwrap(),
    );
    let upstream_pool = Arc::new(
        honk_dns::upstream_pool::UpstreamPool::new(
            &[honk_config::dns::DnsUpstream {
                name: "default".into(),
                address: "8.8.8.8:53".into(),
                protocol: honk_config::types::DnsProtocol::Udp,
                tls_server_name: None,
                outbound: None,
                ..Default::default()
            }],
            Arc::clone(&dns_router),
        )
        .unwrap(),
    );
    let forwarder = Arc::new(
        honk_dns::forwarder::DnsForwarder::new(upstream_pool, cache, dns_router)
            .with_cache_enabled(false)
            .with_policy_id(policy_id),
    );
    ControlPlane::new(
        config,
        Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
        router,
        Arc::new(honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap()),
        honk_dns::DnsResolver::new(&honk_config::dns::DnsConfig::default()).unwrap(),
        forwarder,
    )
    .unwrap()
}

#[tokio::test]
async fn s1_slot_reused_or_uuid_changed_fences_old_generation_cold_udp_for_plain_and_chain_nodes() {
    let hop1 = Node::from_share_link("socks5://127.0.0.1:11001#hop1").unwrap();
    let hop2 = Node::from_share_link("socks5://127.0.0.1:11002#hop2").unwrap();
    let plain_a = Node::from_share_link("trojan://pw1@127.0.0.1:11003#plain_a").unwrap();
    let chain_a = Node::chain("chain_a", vec!["hop1".into(), "hop2".into()]);

    let mut cfg = Config::default();
    cfg.ebpf_inbound_mut().nfqueue_enable = false;
    cfg.ensure_builtin_nodes();
    cfg.extend_nodes([hop1, hop2, plain_a, chain_a]);
    cfg.routing.rules = vec![
        s1_rule("plain.example", "plain_a"),
        s1_rule("chain.example", "chain_a"),
    ];

    let cp = s1_control_plane(cfg);
    let handle = cp.spawn_handle();
    let base = OutboundIndex::UserBase as u8;
    assert_eq!(
        cp.routing.active_routing_plan.read().plan.group_slots,
        vec![
            (base, "plain_a".to_owned()),
            (base + 1, "chain_a".to_owned())
        ]
    );

    // D3: s1_slot_owners seeded at startup so an identical reload is a true no-op.
    let initial_cfg = cp.core.state.config.read().await.as_ref().clone();
    let gen0 = cp.datapath.ebpf.read().await.routing_policy_generation();
    assert!(matches!(
        cp.apply_runtime_config(
            initial_cfg.clone(),
            Default::default(),
            &DrainTracker::new()
        )
        .await,
        ReloadOutcome::Noop { .. }
    ));
    assert_eq!(
        cp.datapath.ebpf.read().await.routing_policy_generation(),
        gen0
    );
    {
        let backend = cp.datapath.ebpf.read().await;
        assert_eq!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base, gen0)
                .unwrap(),
            "plain_a"
        );
        assert_eq!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base + 1, gen0)
                .unwrap(),
            "chain_a"
        );
    }

    // C3 + B3: UUID-only change on a plain S1 node publishes a new generation and fences it.
    let mut cfg1 = initial_cfg.clone();
    cfg1.retain_nodes(|n| n.name != "plain_a");
    cfg1.push_node(Node::from_share_link("trojan://pw2@127.0.0.1:11003#plain_a").unwrap());
    assert!(matches!(
        cp.apply_runtime_config(cfg1.clone(), Default::default(), &DrainTracker::new())
            .await,
        ReloadOutcome::Committed { .. }
    ));
    let gen1 = cp.datapath.ebpf.read().await.routing_policy_generation();
    assert!(gen1 > gen0);
    {
        let backend = cp.datapath.ebpf.read().await;
        assert!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base, gen0)
                .is_err()
        );
        assert_eq!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base, gen1)
                .unwrap(),
            "plain_a"
        );
        assert_eq!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base + 1, gen0)
                .unwrap(),
            "chain_a"
        );
    }

    // Reusing slot `base` for a different plain node (`plain_a` -> `plain_b`) fences `gen1`.
    let mut cfg2 = cfg1;
    cfg2.retain_nodes(|n| n.name != "plain_a");
    cfg2.push_node(Node::from_share_link("trojan://pw3@127.0.0.1:11004#plain_b").unwrap());
    cfg2.routing.rules[0].outbound =
        honk_config::routing::RoutingOutbound::Simple("plain_b".into());
    assert!(matches!(
        cp.apply_runtime_config(cfg2.clone(), Default::default(), &DrainTracker::new())
            .await,
        ReloadOutcome::Committed { .. }
    ));
    let gen2 = cp.datapath.ebpf.read().await.routing_policy_generation();
    assert!(gen2 > gen1);
    assert_eq!(
        cp.routing.active_routing_plan.read().plan.group_slots,
        vec![
            (base, "plain_b".to_owned()),
            (base + 1, "chain_a".to_owned())
        ]
    );
    {
        let backend = cp.datapath.ebpf.read().await;
        assert!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base, gen1)
                .is_err()
        );
        assert_eq!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base, gen2)
                .unwrap(),
            "plain_b"
        );
    }

    // Changing a chain hop re-derives the chain UUID and fences old-generation cold UDP.
    let mut cfg3 = cfg2;
    cfg3.retain_nodes(|n| n.name != "hop2" && n.name != "chain_a");
    cfg3.push_node(Node::from_share_link("socks5://127.0.0.1:11012#hop2").unwrap());
    cfg3.push_node(Node::chain("chain_a", vec!["hop1".into(), "hop2".into()]));
    assert!(matches!(
        cp.apply_runtime_config(cfg3, Default::default(), &DrainTracker::new())
            .await,
        ReloadOutcome::Committed { .. }
    ));
    let gen3 = cp.datapath.ebpf.read().await.routing_policy_generation();
    assert!(gen3 > gen2);
    {
        let backend = cp.datapath.ebpf.read().await;
        assert!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base + 1, gen2)
                .is_err()
        );
        assert_eq!(
            handle
                .resolve_udp_handoff_group(backend.as_ref(), base + 1, gen3)
                .unwrap(),
            "chain_a"
        );
    }
}

#[tokio::test]
async fn restart_with_cached_subscription_body_passes_pre_merge_validation_and_resolves_s1_target()
{
    let sub = enabled_sub("prov", "https://example.com/sub");
    let sub_id = sub.id;
    let mut cfg = Config::default();
    cfg.ebpf_inbound_mut().nfqueue_enable = false;
    cfg.ensure_builtin_nodes();
    cfg.subscriptions.push(sub);
    cfg.routing.rules.push(s1_rule("sub.example", "sub-node"));

    let source = honk_config::diagnostic::DiagnosticSources::new(None).root();
    let mut warnings = Vec::new();
    cfg.validate_detailed().unwrap();
    cfg.append_unresolved_routing_target_warnings(&source, true, &mut warnings);
    assert!(warnings.iter().any(|d| {
        d.code == "unresolved-routing-target-awaiting-subscription"
            && d.value == honk_config::diagnostic::SafeValue::Redacted
    }));
    assert!(!format!("{warnings:?}").contains("sub-node"));

    cfg.push_node(crate::control::tests::support::canonical_socks5(
        "sub-node",
        "127.0.0.1",
        12001,
        Some(sub_id),
    ));
    let assembled = cfg.assemble(honk_config::resolve_group_filters).unwrap();
    let cp = s1_control_plane(assembled);
    assert_eq!(
        cp.routing.active_routing_plan.read().plan.group_slots,
        vec![(OutboundIndex::UserBase as u8, "sub-node".to_owned())]
    );
    assert!(
        cp.core
            .diagnostics
            .read()
            .buckets
            .static_diagnostics
            .is_empty()
    );
}

#[tokio::test]
async fn restart_after_refresh_removed_subscription_target_starts_fail_closed_to_block_with_diagnostic()
 {
    let sub = enabled_sub("prov", "https://example.com/sub");
    let sub_id = sub.id;
    let mut cfg = Config::default();
    cfg.ebpf_inbound_mut().nfqueue_enable = false;
    cfg.ensure_builtin_nodes();
    cfg.subscriptions.push(sub);
    cfg.push_node(crate::control::tests::support::canonical_socks5(
        "other-node",
        "127.0.0.1",
        12002,
        Some(sub_id),
    ));
    cfg.routing
        .rules
        .push(s1_rule("removed.example", "removed-node"));

    cfg.validate_detailed().unwrap();
    let assembled = cfg.assemble(honk_config::resolve_group_filters).unwrap();
    let cp = s1_control_plane(assembled);
    assert!(
        cp.routing
            .active_routing_plan
            .read()
            .plan
            .group_slots
            .is_empty()
    );
    assert_eq!(
        cp.core.state.router.read().await.compiled_routes()[0]
            .action
            .outbound,
        "block"
    );
    assert_eq!(
        cp.routing.active_routing_plan.read().plan.rules[0]
            .action
            .outbound,
        OutboundIndex::Block as u8
    );
    let static_diags = &cp.core.diagnostics.read().buckets.static_diagnostics;
    assert!(static_diags.iter().any(|d| {
        d.code == "missing-subscription-routing-target"
            && d.value == honk_config::diagnostic::SafeValue::Redacted
    }));
    assert!(!format!("{static_diags:?}").contains("removed-node"));
}

#[tokio::test]
async fn subscription_merge_enforces_250_slot_limit_and_operator_reload_rejects_unknown_when_not_awaiting()
 {
    let sub = enabled_sub("prov", "https://example.com/sub");
    let sub_id = sub.id;
    let mut cfg = Config::default();
    cfg.ebpf_inbound_mut().nfqueue_enable = false;
    cfg.ensure_builtin_nodes();
    cfg.extend_groups(["g0", "g1"].into_iter().map(|name| Group {
        name: name.into(),
        ..Default::default()
    }));
    for i in 0..248 {
        let name = format!("n{i}");
        cfg.push_node(crate::control::tests::support::canonical_socks5(
            &name,
            "127.0.0.1",
            13000 + i as u16,
            None,
        ));
        cfg.routing
            .rules
            .push(s1_rule(&format!("{name}.example"), &name));
    }
    cfg.subscriptions.push(sub);
    cfg.routing
        .rules
        .push(s1_rule("extra.example", "sub-extra"));
    cfg.validate_detailed().unwrap();

    let extra = crate::control::tests::support::canonical_socks5(
        "sub-extra",
        "127.0.0.1",
        14000,
        Some(sub_id),
    );
    let err = config_with_subscription_nodes(&cfg, sub_id, vec![extra.clone()]).unwrap_err();
    assert_eq!(err.diagnostic.code, "S1_SYNTHETIC_GROUP_LIMIT");
    assert_eq!(
        err.diagnostic.value,
        honk_config::diagnostic::SafeValue::Redacted
    );
    assert!(
        err.diagnostic
            .message
            .contains("2 groups + 249 direct-node targets exceed maximum 250 slots")
    );
    assert!(!format!("{err}{err:?}").contains("sub-extra"));

    let mut overflow = cfg;
    overflow.push_node(extra);
    let overflow_router = Router::from_config(&overflow.routing_for_router()).unwrap();
    let downcast = ControlPlane::compile_routing_plan(&overflow, &overflow_router)
        .unwrap_err()
        .downcast::<honk_config::error::DetailedConfigError>()
        .unwrap();
    assert_eq!(downcast.diagnostic.code, "S1_SYNTHETIC_GROUP_LIMIT");
    assert_eq!(
        downcast.diagnostic.value,
        honk_config::diagnostic::SafeValue::Redacted
    );
    overflow.inbounds.clear();
    overflow.validate_detailed().unwrap();

    // Operator reload rejects unknown targets when all enabled subscriptions already have bodies.
    let sub = enabled_sub("prov", "https://example.com/sub");
    let sub_id = sub.id;
    let mut active_cfg = Config::default();
    active_cfg.ebpf_inbound_mut().nfqueue_enable = false;
    active_cfg.ensure_builtin_nodes();
    active_cfg.subscriptions.push(sub);
    active_cfg.push_node(crate::control::tests::support::canonical_socks5(
        "sub-ok",
        "127.0.0.1",
        14001,
        Some(sub_id),
    ));
    active_cfg
        .routing
        .rules
        .push(s1_rule("ok.example", "sub-ok"));
    let cp = s1_control_plane(active_cfg.clone());
    let mut auth =
        honk_provider::subscription::SubscriptionAuthorizations::new(&active_cfg.subscriptions)
            .unwrap();

    let mut candidate = active_cfg;
    candidate.retain_nodes(|n| n.subscription_id.is_none());
    candidate
        .routing
        .rules
        .push(s1_rule("bad.example", "bogus-target"));
    let err = cp
        .apply_sighup_config(
            candidate.clone(),
            Vec::new(),
            &DrainTracker::new(),
            &mut auth,
            None,
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(err.diagnostic.code, "unknown-routing-target");
    assert_eq!(
        err.diagnostic.value,
        honk_config::diagnostic::SafeValue::Redacted
    );

    // Enabling a new un-fetched subscription makes it awaiting and fail-closes to block.
    candidate
        .subscriptions
        .push(enabled_sub("prov2", "https://example.com/sub2"));
    assert!(matches!(
        cp.apply_sighup_config(
            candidate,
            Vec::new(),
            &DrainTracker::new(),
            &mut auth,
            None,
            None,
        )
        .await
        .unwrap(),
        ReloadOutcome::Committed { .. }
    ));
    assert_eq!(
        cp.core.state.router.read().await.compiled_routes()[1]
            .action
            .outbound,
        "block"
    );
    assert!(
        cp.core
            .diagnostics
            .read()
            .buckets
            .static_diagnostics
            .iter()
            .any(|d| {
                d.code == "unresolved-routing-target-awaiting-subscription"
                    && d.value == honk_config::diagnostic::SafeValue::Redacted
            })
    );
}

#[tokio::test]
async fn s1_health_publisher_updates_all_six_slots_for_plain_and_chain_prefix_hop_flips() {
    let hop1 = crate::control::tests::support::canonical_socks5("hop1", "127.0.0.1", 15001, None);
    let hop1_id = hop1.id;
    let hop2 = Node::from_share_link("trojan://pw@127.0.0.1:15002#hop2").unwrap();
    let plain = crate::control::tests::support::canonical_socks5("plain", "127.0.0.1", 15003, None);
    let plain_id = plain.id;
    let chain = Node::chain("chain", vec!["hop1".into(), "hop2".into()]);

    let mut cfg = Config::default();
    cfg.ebpf_inbound_mut().nfqueue_enable = false;
    cfg.ensure_builtin_nodes();
    cfg.extend_nodes([hop1, hop2, plain, chain]);
    cfg.routing.rules = vec![
        s1_rule("plain.example", "plain"),
        s1_rule("chain.example", "chain"),
    ];
    let cp = s1_control_plane(cfg);
    let base = OutboundIndex::UserBase as u8;
    let publisher = Arc::new(crate::control::runtime::OutboundHealthPublisher::new(
        cp.ebpf_handle(),
        cp.config_handle(),
        Arc::clone(&cp.routing.active_routing_plan),
        cp.group_manager(),
        cp.alive_set(),
    ));

    // Plain S1 node: flipping DnsUdp/V4 dead must update DnsUdp/V4 even when publish() is invoked
    // with a different raw_slot (Tcp/V4), while keeping Tcp/V4 open for sole-leaf recovery.
    cp.core
        .alive_set
        .report_unavailable_forced(plain_id, ProbeDomain::DnsUdp, IpVersion::V4);
    Arc::clone(&publisher)
        .publish(
            Some(plain_id),
            Some((ProbeDomain::Tcp as u32, IpVersion::V4 as u32)),
        )
        .await;
    {
        let backend = cp.datapath.ebpf.read().await;
        assert!(
            backend
                .get_outbound_alive(base, ProbeDomain::Tcp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
        assert!(
            !backend
                .get_outbound_alive(base, ProbeDomain::DnsUdp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
    }

    // S1 chain node: a prefix-hop Tcp/V4 failure must close DnsUdp/V4 and DataUdp/V4 (while
    // keeping Tcp/V4 open), and recovery must reopen both — including via raw_slot == None.
    cp.core
        .alive_set
        .report_unavailable_forced(hop1_id, ProbeDomain::Tcp, IpVersion::V4);
    Arc::clone(&publisher)
        .publish(
            Some(hop1_id),
            Some((ProbeDomain::Tcp as u32, IpVersion::V4 as u32)),
        )
        .await;
    {
        let backend = cp.datapath.ebpf.read().await;
        assert!(
            backend
                .get_outbound_alive(base + 1, ProbeDomain::Tcp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
        assert!(
            !backend
                .get_outbound_alive(base + 1, ProbeDomain::DnsUdp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
        assert!(
            !backend
                .get_outbound_alive(base + 1, ProbeDomain::DataUdp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
    }

    cp.core
        .alive_set
        .report_available_traffic(hop1_id, ProbeDomain::Tcp, IpVersion::V4);
    Arc::clone(&publisher).publish(Some(hop1_id), None).await;
    {
        let backend = cp.datapath.ebpf.read().await;
        assert!(
            backend
                .get_outbound_alive(base + 1, ProbeDomain::DnsUdp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
        assert!(
            backend
                .get_outbound_alive(base + 1, ProbeDomain::DataUdp as u32, IpVersion::V4 as u32)
                .unwrap()
        );
    }
}

#[tokio::test]
async fn s1_subscription_refresh_clears_startup_warning_and_never_duplicates_across_providers() {
    let is_target_warning = |d: &honk_config::diagnostic::DetailedDiagnostic| {
        matches!(
            d.code,
            "unresolved-routing-target-awaiting-subscription"
                | "missing-subscription-routing-target"
        )
    };

    // Case 1: awaiting startup warning clears once the subscription delivers the target.
    let sub1 = enabled_sub("prov1", "https://example.com/sub1");
    let sub1_id = sub1.id;
    let mut awaiting_cfg = Config::default();
    awaiting_cfg.ebpf_inbound_mut().nfqueue_enable = false;
    awaiting_cfg.ensure_builtin_nodes();
    awaiting_cfg.subscriptions.push(sub1);
    awaiting_cfg
        .routing
        .rules
        .push(s1_rule("sub.example", "sub-node"));
    let cp_awaiting = s1_control_plane(awaiting_cfg);
    assert_eq!(
        cp_awaiting
            .core
            .diagnostics
            .read()
            .buckets
            .static_diagnostics
            .iter()
            .filter(|d| d.code == "unresolved-routing-target-awaiting-subscription")
            .count(),
        1
    );
    let delivered =
        crate::control::tests::support::canonical_socks5("sub-node", "127.0.0.1", 15101, None);
    cp_awaiting
        .merge_subscription_nodes(sub1_id, vec![delivered], Vec::new())
        .await;
    {
        let buckets = &cp_awaiting.core.diagnostics.read().buckets;
        assert!(!buckets.static_diagnostics.iter().any(is_target_warning));
        assert!(
            buckets
                .providers
                .iter()
                .all(|(_, rows)| !rows.iter().any(is_target_warning))
        );
    }
    assert_eq!(
        cp_awaiting
            .routing
            .active_routing_plan
            .read()
            .plan
            .group_slots,
        vec![(OutboundIndex::UserBase as u8, "sub-node".to_owned())]
    );

    // Case 2: 2 loaded subscriptions with missing target keep exactly one warning in
    // static_diagnostics (never duplicated into provider buckets) and clear it on restore.
    let sub1 = enabled_sub("prov1", "https://example.com/sub1");
    let sub1_id = sub1.id;
    let sub2 = enabled_sub("prov2", "https://example.com/sub2");
    let sub2_id = sub2.id;
    let mut cfg = Config::default();
    cfg.ebpf_inbound_mut().nfqueue_enable = false;
    cfg.ensure_builtin_nodes();
    cfg.subscriptions.extend([sub1, sub2]);
    let other1 = crate::control::tests::support::canonical_socks5(
        "other1",
        "127.0.0.1",
        15102,
        Some(sub1_id),
    );
    let other2 = crate::control::tests::support::canonical_socks5(
        "other2",
        "127.0.0.1",
        15103,
        Some(sub2_id),
    );
    cfg.extend_nodes([other1.clone(), other2.clone()]);
    cfg.routing.rules.push(s1_rule("sub.example", "sub-node"));
    let cp = s1_control_plane(cfg);
    assert_eq!(
        cp.core
            .diagnostics
            .read()
            .buckets
            .static_diagnostics
            .iter()
            .filter(|d| d.code == "missing-subscription-routing-target")
            .count(),
        1
    );

    // Refresh sub2 without restoring the missing target.
    let other2b =
        crate::control::tests::support::canonical_socks5("other2b", "127.0.0.1", 15104, None);
    cp.merge_subscription_nodes(sub2_id, vec![other2, other2b], Vec::new())
        .await;
    {
        let buckets = &cp.core.diagnostics.read().buckets;
        assert_eq!(
            buckets
                .static_diagnostics
                .iter()
                .filter(|d| d.code == "missing-subscription-routing-target")
                .count(),
            1
        );
        assert!(
            buckets
                .providers
                .iter()
                .all(|(_, rows)| !rows.iter().any(is_target_warning))
        );
    }

    // Refresh sub1 restoring the target: warning clears completely.
    let restored =
        crate::control::tests::support::canonical_socks5("sub-node", "127.0.0.1", 15105, None);
    cp.merge_subscription_nodes(sub1_id, vec![other1, restored], Vec::new())
        .await;
    {
        let buckets = &cp.core.diagnostics.read().buckets;
        assert!(!buckets.static_diagnostics.iter().any(is_target_warning));
        assert!(
            buckets
                .providers
                .iter()
                .all(|(_, rows)| !rows.iter().any(is_target_warning))
        );
    }
    assert_eq!(
        cp.core.state.router.read().await.compiled_routes()[0]
            .action
            .outbound,
        "sub-node"
    );
}
