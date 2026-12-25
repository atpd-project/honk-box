//! Rules the kernel cannot evaluate reach userspace instead of being skipped.

use super::{assert_route, decision, domain_entry, input, object, outbound_ids};
use honk_config::types::DialMode;
use honk_ebpf_common::{DaeParam, OutboundIndex, RoutingDecision};
use honk_ebpf_runtime::ebpf::EbpfBackend;
use honk_ebpf_runtime::ebpf::real::RealEbpfBackend;
use honk_ebpf_runtime::routing_matcher::RoutingPushPlan;
use honk_router::{ConnectionInfo, Router, golden};

fn to_userspace(rule_id: u32) -> RoutingDecision {
    decision(
        OutboundIndex::ControlPlaneRouting as u32,
        0,
        false,
        0,
        rule_id,
    )
}

#[test]
#[ignore = "requires root, Linux 6.12+, and HONK_ROUTING_TEST_OBJECT"]
fn undecidable_rules_reach_userspace_at_their_position() {
    let config = honk_config::Config::from_json_str(
        r#"{
            "route": {
                "rule_set": [
                    { "tag": "names", "type": "inline", "rules": [{ "domain_suffix": ["a.test"] }] },
                    { "tag": "mixed", "type": "inline",
                      "rules": [{ "domain_suffix": ["b.test"] }, { "ip_cidr": ["203.0.113.0/24"] }] }
                ],
                "rules": [
                    { "name": "names", "rule_set": ["names"], "outbound": "proxy", "must": true },
                    { "name": "quic", "protocol": ["quic"], "port": [443], "outbound": "block" },
                    { "name": "not-tls", "not": { "protocol": ["tls"] }, "port": [8080], "outbound": "block" },
                    { "name": "mixed", "rule_set": ["mixed"], "source_ip_cidr": ["198.51.100.0/24"], "outbound": "block" }
                ],
                "final": "direct"
            }
        }"#,
    )
    .unwrap();
    let router = Router::from_config(&config.routing).unwrap();
    let flow = |protocol, src: &str, dst: &str, dst_port| ConnectionInfo {
        protocol,
        src_ip: src.parse().unwrap(),
        dst_ip: dst.parse().unwrap(),
        dst_port,
        ..golden::connection()
    };
    let known = flow("tcp", "10.0.0.2", "192.0.2.1", 443);
    let facts = [domain_entry(&router, &known, "www.a.test")];
    let direct = decision(0, 0, false, 0, u32::MAX);

    let mut backend =
        RealEbpfBackend::load_routing_test_fixture(&object(), DaeParam::default()).unwrap();
    for trace in [false, true] {
        let mut plan =
            RoutingPushPlan::compile(&router, &outbound_ids(), DialMode::Domain).unwrap();
        plan.enable_trace(trace);
        backend.publish_routing_plan(&plan, &facts).unwrap();
        for (label, connection, expected) in [
            ("domain rule set", known.clone(), decision(2, 0, true, 1, 0)),
            (
                "quic on UDP",
                flow("udp", "10.0.0.2", "192.0.2.9", 443),
                to_userspace(1),
            ),
            (
                "quic on TCP",
                flow("tcp", "10.0.0.2", "192.0.2.9", 443),
                direct,
            ),
            (
                "quic on another port",
                flow("udp", "10.0.0.2", "192.0.2.9", 444),
                direct,
            ),
            (
                "negated protocol",
                flow("tcp", "10.0.0.2", "192.0.2.9", 8080),
                to_userspace(2),
            ),
            (
                "mixed rule set",
                flow("tcp", "198.51.100.7", "192.0.2.9", 443),
                to_userspace(3),
            ),
        ] {
            assert_route(
                &mut backend,
                &format!("{label}, trace {trace}"),
                &input(&connection),
                expected,
            );
        }
        let dns = flow("udp", "198.51.100.7", "203.0.113.7", 53);
        let actual = backend.run_routing_test(&input(&dns)).unwrap();
        assert_eq!(actual.decision.rule_id, u32::MAX, "port 53 skips the rule");
    }
}
