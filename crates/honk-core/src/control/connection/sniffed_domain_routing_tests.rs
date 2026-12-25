use super::*;

fn handoff(outbound: u8, must: u8) -> HandoffResult {
    HandoffResult {
        outbound,
        must,
        mark: 0,
        decision_token: 0,
        routing_generation: 0,
        dscp: 0,
        mac: [0; 6],
        pname: [0; 16],
        pid: 0,
        #[cfg(feature = "native_api")]
        trace_id: 0,
        #[cfg(feature = "native_api")]
        capture: None,
        #[cfg(feature = "native_api")]
        capture_gap: Some("not_instrumented"),
    }
}

#[test]
fn direct_mark_preserves_rule_and_clears_override() {
    let mark = honk_outbound::proxy::DirectMark::new(0x1234);
    for (routed, replacement, final_outbound, expected) in [
        ("direct", None, "direct", mark),
        ("direct", Some("direct"), "direct", mark),
        ("proxy", Some("direct"), "direct", None),
        ("direct", Some("proxy"), "proxy", None),
        ("proxy", None, "proxy", None),
    ] {
        let mut decision = RoutingDecision {
            outbound: routed.to_owned(),
            must: false,
            mark,
            matched_rule: None,
            reroute_by_sniffed_domain: false,
            #[cfg(feature = "native_api")]
            native_route: None,
        };
        decision.apply_final_outbound(replacement.map(str::to_owned));
        assert_eq!(decision.outbound, final_outbound);
        assert_eq!(decision.mark, expected);
    }
}

#[test]
fn udp_domain_modes_select_routing_identity() {
    assert!(ControlPlaneHandle::should_route_with_sniffed_domain(
        DialMode::Domain,
        Some("www.youtube.com"),
        true,
    ));
    assert!(!ControlPlaneHandle::should_route_with_sniffed_domain(
        DialMode::Domain,
        Some("www.youtube.com"),
        false,
    ));
    assert!(!ControlPlaneHandle::should_route_with_sniffed_domain(
        DialMode::DomainPlus,
        Some("www.youtube.com"),
        true,
    ));
    assert!(ControlPlaneHandle::should_route_with_sniffed_domain(
        DialMode::DomainPlusPlus,
        Some("www.youtube.com"),
        false,
    ));
}

#[test]
fn udp_domain_modes_reroute_only_eligible_handoffs() {
    let group = handoff(OutboundIndex::UserBase as u8, 0);
    assert!(ControlPlaneHandle::should_reroute_sniffed_domain(
        DialMode::Domain,
        Some("www.youtube.com"),
        true,
        Some(&group),
    ));
    assert!(!ControlPlaneHandle::should_reroute_sniffed_domain(
        DialMode::Domain,
        Some("www.youtube.com"),
        false,
        Some(&group),
    ));
    assert!(!ControlPlaneHandle::should_reroute_sniffed_domain(
        DialMode::DomainPlus,
        Some("www.youtube.com"),
        true,
        Some(&group),
    ));
    assert!(ControlPlaneHandle::should_reroute_sniffed_domain(
        DialMode::DomainPlusPlus,
        Some("www.youtube.com"),
        false,
        Some(&group),
    ));
}

async fn sniff_rule_handle(rules: serde_json::Value) -> ControlPlaneHandle {
    let mut config = Config::default();
    config.set_groups(vec![
        honk_config::node::Group {
            name: "proxy".into(),
            ..Default::default()
        },
        honk_config::node::Group {
            name: "other".into(),
            ..Default::default()
        },
    ]);
    config.routing =
        serde_json::from_value(serde_json::json!({ "rules": rules, "final": "proxy" })).unwrap();
    config.ensure_builtin_nodes();
    let router = Router::from_config(&config.routing).unwrap();
    let handle = crate::control::tests::support::control_plane(config).spawn_handle();
    *handle.router.write().await = router;
    handle
}

async fn learn_domain(handle: &ControlPlaneHandle, dst_ip: std::net::IpAddr, domain: &str) {
    let router = handle.router.read().await;
    let mut ebpf = handle.ebpf.write().await;
    let ids = std::collections::HashMap::<String, u8>::from([
        ("direct".into(), 0),
        ("block".into(), 1),
        ("proxy".into(), 2),
        ("other".into(), 3),
    ]);
    let plan = honk_ebpf_runtime::routing_matcher::RoutingPushPlan::compile(
        &router,
        &ids,
        DialMode::Domain,
    )
    .unwrap();
    let key = honk_ebpf_runtime::ebpf::maps::ip_addr_to_lpm_key(dst_ip);
    let facts = router.domain_bitmap(domain).unwrap();
    ebpf.publish_routing_plan(&plan, &[(key, facts)]).unwrap();
}

#[tokio::test]
async fn a_dns_fact_matched_above_the_sniff_rule_skips_sniffing() {
    let handle = sniff_rule_handle(serde_json::json!([
        { "domain": "a.example", "outbound": "other" },
        { "action": "sniff" }
    ]))
    .await;
    let conn = ConnectionInfo {
        dst_ip: "192.0.2.1".parse().unwrap(),
        dst_port: 443,
        protocol: "tcp",
        ..Default::default()
    };
    learn_domain(&handle, "192.0.2.1".parse().unwrap(), "b.example").await;
    let plan = handle.sniff_plan(&conn).await.expect("reaches the sniff");
    assert!(plan.after_domain_rules);
    learn_domain(&handle, "192.0.2.1".parse().unwrap(), "a.example").await;
    assert!(handle.sniff_plan(&conn).await.is_none());

    // Published facts would let the kernel match the domain rule above the sniff.
    let write = |plan| ControlPlaneHandle::should_write_sniffed_domain_bitmap(None, true, plan);
    assert!(!write(Some(&plan)));
    assert!(write(Some(&SniffPlan::ALL)));
    assert!(write(None));
}

#[tokio::test]
async fn a_flow_the_kernel_could_not_decide_still_matches_domain_rules_from_dns() {
    let handle = sniff_rule_handle(serde_json::json!([
        { "type": "logical", "mode": "or",
          "rules": [{ "port": 1 }, { "port": 2 }], "outbound": "direct" },
        { "domain": "a.example", "outbound": "other" }
    ]))
    .await;
    let route = |domain: Option<&str>| {
        let conn = ConnectionInfo {
            dst_ip: "192.0.2.1".parse().unwrap(),
            dst_port: 443,
            protocol: "tcp",
            domain: domain.map(Into::into),
            ..Default::default()
        };
        let handle = handle.clone();
        async move {
            let handoff = handoff(OutboundIndex::ControlPlaneRouting as u8, 0);
            handle
                .prepare_routing(
                    DialMode::Domain,
                    &conn,
                    true,
                    Some(&handoff),
                    None,
                    #[cfg(feature = "native_api")]
                    false,
                )
                .await
                .outbound
        }
    };
    learn_domain(&handle, "192.0.2.1".parse().unwrap(), "a.example").await;
    assert_eq!(route(None).await, "other");
    assert_eq!(
        route(Some("b.example")).await,
        "proxy",
        "the sniffed name wins over what DNS said about the address"
    );
}

#[test]
fn udp_domain_reroute_preserves_reserved_and_final_decisions() {
    for outbound in [
        OutboundIndex::Direct as u8,
        OutboundIndex::Block as u8,
        OutboundIndex::MustRules as u8,
        OutboundIndex::ControlPlaneRouting as u8,
    ] {
        assert!(!ControlPlaneHandle::should_reroute_sniffed_domain(
            DialMode::DomainPlusPlus,
            Some("www.youtube.com"),
            false,
            Some(&handoff(outbound, 0)),
        ));
    }
    assert!(!ControlPlaneHandle::should_reroute_sniffed_domain(
        DialMode::DomainPlusPlus,
        Some("www.youtube.com"),
        false,
        Some(&handoff(OutboundIndex::UserBase as u8, 1)),
    ));
    assert!(!ControlPlaneHandle::should_reroute_sniffed_domain(
        DialMode::DomainPlusPlus,
        None,
        false,
        Some(&handoff(OutboundIndex::UserBase as u8, 0)),
    ));
}

#[tokio::test]
async fn handoff_process_fields_decode_and_fail_closed() {
    let mut ho = handoff(OutboundIndex::UserBase as u8, 0);
    assert_eq!(ho.process_name(), None, "zeroed pname means no process");
    assert_eq!(ho.process_path().await, None, "pid 0 means no process");

    ho.pname[..4].copy_from_slice(b"curl");
    assert_eq!(ho.process_name().as_deref(), Some("curl"));

    ho.pid = std::process::id();
    assert!(ho.process_path().await.is_some());
    // A dead/invalid pid just omits the path instead of erroring.
    ho.pid = u32::MAX;
    assert_eq!(ho.process_path().await, None);
}
