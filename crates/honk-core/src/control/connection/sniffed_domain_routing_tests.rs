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

#[tokio::test]
async fn a_kernel_domain_match_above_the_sniff_rule_is_kept() {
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
    let plan = |outbound: u8| {
        let (handle, conn) = (handle.clone(), conn.clone());
        async move {
            let handoff = handoff(outbound, 0);
            handle.sniff_plan(&conn, Some(&handoff), None).await
        }
    };
    let base = OutboundIndex::UserBase as u8;
    assert!(plan(base).await.is_some(), "fell through to the sniff rule");
    assert!(plan(base + 1).await.is_none(), "matched above it from DNS");
    let undecided = plan(OutboundIndex::ControlPlaneRouting as u8)
        .await
        .unwrap();
    assert!(undecided.after_domain_rules);

    // Published facts would let the kernel match the domain rule above the sniff.
    let write = |plan| ControlPlaneHandle::should_write_sniffed_domain_bitmap(None, true, plan);
    assert!(!write(Some(&undecided)));
    assert!(write(Some(&SniffPlan::ALL)));
    assert!(write(None));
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
