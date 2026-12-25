use super::handoff::HandoffResult;
use crate::control::*;
use honk_router::SniffPlan;

/// Clash lists captured hops exit first. A collapsed exit and the selected `direct` remain distinct.
pub(super) fn connection_chains(
    mut selection_chain: Vec<String>,
    node: &honk_config::node::Node,
    route_hops: Option<&[String]>,
    collapsed_from_direct: bool,
) -> Vec<String> {
    if collapsed_from_direct || selection_chain.last() != Some(&node.name) {
        selection_chain.push(node.name.clone());
    }
    match route_hops {
        Some(hops) => {
            let hops = match hops.split_first() {
                Some((first, rest)) if *first == node.name => rest,
                _ => hops,
            };
            selection_chain.extend(hops.iter().cloned());
        }
        None => selection_chain.extend(node.chain_hops().into_iter().flatten().cloned()),
    }
    selection_chain.reverse();
    selection_chain
}

#[derive(Debug)]
pub(super) struct RoutingDecision {
    pub(super) outbound: String,
    pub(super) must: bool,
    pub(super) mark: Option<honk_outbound::proxy::DirectMark>,
    pub(super) matched_rule: Option<(String, String)>,
    pub(super) reroute_by_sniffed_domain: bool,
    #[cfg(feature = "native_api")]
    pub(super) native_route: Option<super::observation::RouteObservation>,
}

impl RoutingDecision {
    /// Installs a mode override's replacement outbound, if any. A rule mark
    /// survives only on a routed `direct` flow that remains `direct`.
    pub(super) fn apply_final_outbound(&mut self, replacement: Option<String>) {
        let routed_direct = self.outbound == "direct";
        if let Some(outbound) = replacement {
            self.outbound = outbound;
        }
        if !routed_direct || self.outbound != "direct" {
            self.mark = None;
        }
    }
}

pub(super) fn build_connection_info(
    domain: Option<String>,
    original_dst: std::net::SocketAddr,
    client_addr: std::net::SocketAddr,
    protocol: &'static str,
    handoff: Option<&HandoffResult>,
    clash_mode: u8,
) -> ConnectionInfo {
    ConnectionInfo {
        domain,
        dst_ip: original_dst.ip(),
        dst_port: original_dst.port(),
        src_ip: client_addr.ip(),
        src_port: client_addr.port(),
        protocol,
        process_name: handoff.and_then(|ho| ho.process_name()),
        mac: handoff.and_then(|ho| ho.mac_address()),
        dscp: handoff.map(|ho| ho.dscp),
        clash_mode,
        inbound: None,
        inbound_type: None,
        auth_user: None,
        ..Default::default()
    }
}

pub(super) fn build_udp_connection_info(
    domain: Option<String>,
    sniffed_protocol: Option<&'static str>,
    original_dst: std::net::SocketAddr,
    client_addr: std::net::SocketAddr,
    handoff: Option<&HandoffResult>,
    clash_mode: u8,
) -> ConnectionInfo {
    let mut info = build_connection_info(
        domain,
        original_dst,
        client_addr,
        "udp",
        handoff,
        clash_mode,
    );
    info.sniffed_protocol = sniffed_protocol;
    info
}

impl ControlPlaneHandle {
    /// Verify that a sniffed domain actually resolves to the given IP address.
    ///
    /// This is used by `dial_mode: domain` to prevent routing based on a fake
    /// SNI sent by the client. Both IPv4 and IPv6 results are checked.
    ///
    /// When the connection is dual-stack but our resolver only returns the
    /// other family (common with an `ipv4_only` or `ipv6_only` strategy), the
    /// check **trusts the SNI** instead of discarding it.
    /// Falling back to IP-only would mis-route CDN IPv6 (e.g. `tracker.m-team.cc`
    /// on Cloudflare AAAA) via `dport(443) → proxy` despite
    /// `domain(keyword: m-team) → direct`.
    pub(super) async fn verify_domain_reality(
        &self,
        domain: &str,
        expected: std::net::IpAddr,
        source: std::net::SocketAddr,
    ) -> RealityOutcome {
        let dns_timeout = std::time::Duration::from_millis(
            self.config.read().await.runtime().dns_resolve_timeout_ms,
        );
        let resolution = self.dns_resolver.resolve_for_source(domain, source);
        crate::observe::scope_pin!(resolution);
        let resolution =
            crate::observe::flows::dns::scope_purpose("domain_verification", resolution);
        match tokio::time::timeout(dns_timeout, resolution).await {
            Ok(Ok(resolved)) => {
                match domain_reality_outcome(expected, &resolved.ipv4, &resolved.ipv6) {
                    RealityOutcome::ExactMatch => RealityOutcome::ExactMatch,
                    RealityOutcome::OtherFamilyOnly => {
                        debug!(
                            "Domain reality check: {} has no records for {}; other family present — trusting SNI (got v4={:?} v6={:?})",
                            domain, expected, resolved.ipv4, resolved.ipv6
                        );
                        RealityOutcome::OtherFamilyOnly
                    }
                    RealityOutcome::Mismatch => {
                        debug!(
                            "Domain reality check failed: {} does not resolve to {} (got {:?} {:?})",
                            domain, expected, resolved.ipv4, resolved.ipv6
                        );
                        RealityOutcome::Mismatch
                    }
                }
            }
            Ok(Err(e)) => {
                debug!(
                    "Domain reality check failed: unable to resolve {}: {}",
                    domain, e
                );
                RealityOutcome::Mismatch
            }
            Err(_) => {
                debug!("Domain reality check timed out for {}", domain);
                RealityOutcome::Mismatch
            }
        }
    }

    pub(super) async fn apply_domain_reality_check(
        &self,
        dial_mode: DialMode,
        domain: Option<String>,
        original_dst: std::net::IpAddr,
        client_addr: std::net::SocketAddr,
    ) -> (Option<String>, bool, &'static str) {
        match (dial_mode, domain) {
            (DialMode::Domain, Some(domain)) => {
                match self
                    .verify_domain_reality(&domain, original_dst, client_addr)
                    .await
                {
                    RealityOutcome::ExactMatch => (Some(domain), true, "matched"),
                    RealityOutcome::OtherFamilyOnly => (Some(domain), true, "other_family_trusted"),
                    RealityOutcome::Mismatch => {
                        debug!(domain = %domain, destination = %original_dst,
                            "sniffed domain failed reality check; falling back to IP");
                        (None, false, "failed")
                    }
                }
            }
            (_, domain) => (domain, false, "not_required"),
        }
    }

    /// What to sniff an unsniffed flow for; `None` leaves it unsniffed.
    pub(super) async fn sniff_plan(&self, conn_info: &ConnectionInfo) -> Option<SniffPlan> {
        let router = self.router.read().await;
        let facts = if router.has_sniff_rules() {
            self.domain_facts(&router, conn_info.dst_ip).await
        } else {
            None
        };
        router.sniff_plan(conn_info, facts.as_ref())
    }

    /// What the kernel knows from DNS about the names behind `dst_ip`. The
    /// caller holds `router`, whose predicate ids the facts refer to.
    async fn domain_facts(
        &self,
        router: &Router,
        dst_ip: std::net::IpAddr,
    ) -> Option<honk_router::DomainRouting> {
        if router.domain_predicate_count() == 0 {
            return None;
        }
        let key = honk_ebpf_runtime::ebpf::maps::ip_addr_to_lpm_key(dst_ip);
        match self.ebpf.read().await.domain_ip_bitmap(&key) {
            Ok(facts) => facts,
            Err(error) => {
                debug!(%error, %dst_ip, "failed to read domain facts");
                None
            }
        }
    }

    /// Whether a sniffed domain should participate in userspace routing.
    /// `domain_verified` gates `domain`; `domain+` preserves the initial
    /// IP-rule decision, while `domain++` always re-evaluates it.
    pub(super) fn should_route_with_sniffed_domain(
        dial_mode: DialMode,
        domain: Option<&str>,
        domain_verified: bool,
    ) -> bool {
        domain.is_some()
            && match dial_mode {
                DialMode::Domain => domain_verified,
                DialMode::DomainPlusPlus => true,
                DialMode::Ip | DialMode::DomainPlus => false,
            }
    }

    /// Whether a sniffed domain is allowed to replace an eBPF handoff.
    /// Reserved handoffs and local `must` decisions remain final.
    pub(super) fn should_reroute_sniffed_domain(
        dial_mode: DialMode,
        domain: Option<&str>,
        domain_verified: bool,
        handoff: Option<&HandoffResult>,
    ) -> bool {
        Self::should_route_with_sniffed_domain(dial_mode, domain, domain_verified)
            && handoff.is_some_and(|handoff| {
                handoff.must == 0
                    && !matches!(
                        handoff.outbound,
                        x if x == OutboundIndex::Direct as u8
                            || x == OutboundIndex::Block as u8
                            || x == OutboundIndex::MustRules as u8
                            || x == OutboundIndex::ControlPlaneRouting as u8
                    )
            })
    }

    pub(super) fn should_write_sniffed_domain_bitmap(
        handoff: Option<&HandoffResult>,
        reroute_by_sniffed_domain: bool,
        plan: Option<&SniffPlan>,
    ) -> bool {
        // The kernel would apply the published name to the rules above the sniff too.
        !plan.is_some_and(|plan| plan.after_domain_rules)
            && (reroute_by_sniffed_domain
                || handoff
                    .map(|handoff| handoff.outbound == OutboundIndex::ControlPlaneRouting as u8)
                    .unwrap_or(true))
    }

    pub(super) async fn prepare_routing(
        &self,
        dial_mode: DialMode,
        conn_info: &ConnectionInfo,
        domain_verified: bool,
        handoff: Option<&HandoffResult>,
        handoff_group: Option<&str>,
        #[cfg(feature = "native_api")] record_route: bool,
    ) -> RoutingDecision {
        let reroute_by_sniffed_domain = Self::should_reroute_sniffed_domain(
            dial_mode,
            conn_info.domain.as_deref(),
            domain_verified,
            handoff,
        );
        let handoff_name = |index| async move {
            match handoff_group {
                Some(name) => name.to_owned(),
                None => self.outbound_index_to_name(index).await,
            }
        };
        if let Some(handoff) = handoff
            && handoff.outbound != OutboundIndex::ControlPlaneRouting as u8
            && !reroute_by_sniffed_domain
            && !self.connection_tracker.needs_rule_details()
        {
            return RoutingDecision {
                outbound: handoff_name(handoff.outbound).await,
                must: handoff.must != 0,
                mark: honk_outbound::proxy::DirectMark::new(handoff.mark),
                matched_rule: None,
                reroute_by_sniffed_domain: false,
                #[cfg(feature = "native_api")]
                native_route: record_route.then(super::observation::RouteObservation::kernel),
            };
        }
        let route_with_domain = Self::should_route_with_sniffed_domain(
            dial_mode,
            conn_info.domain.as_deref(),
            domain_verified,
        ) && (handoff.is_none()
            || handoff.is_some_and(|ho| ho.outbound == OutboundIndex::ControlPlaneRouting as u8)
            || reroute_by_sniffed_domain);
        let mut routing_conn_info = conn_info.clone();
        if !route_with_domain {
            routing_conn_info.domain = None;
        }
        #[cfg(feature = "native_api")]
        let mut native_route = (record_route
            && handoff.is_some_and(|handoff| {
                handoff.outbound != OutboundIndex::ControlPlaneRouting as u8
                    && !reroute_by_sniffed_domain
            }))
        .then(super::observation::RouteObservation::kernel);
        let (userspace_outbound, userspace_must, userspace_mark, matched_rule) = {
            let router = self.router.read().await;
            // A rule the kernel left to userspace may be followed by rules it
            // would have matched from DNS.
            let facts = if routing_conn_info.domain.is_none() || routing_conn_info.sniffed_by_rule {
                self.domain_facts(&router, routing_conn_info.dst_ip).await
            } else {
                None
            };
            #[cfg(feature = "native_api")]
            let matched = if record_route
                && native_route.is_none()
                && let Some(native) = &self.native
            {
                let _config = self.config.read().await;
                let generation = self.diagnostics.read().generation;
                let observed = router.route_full_observed(
                    &routing_conn_info,
                    facts.as_ref(),
                    crate::observe::flows::MAX_RULE_VALUES,
                );
                let rules = crate::observe::rules::observed_rule_evaluations(
                    &native.instance_id,
                    generation,
                    &router,
                    &observed.rules,
                );
                native_route = Some(super::observation::RouteObservation::userspace(
                    &native.instance_id,
                    generation,
                    &routing_conn_info,
                    &router,
                    observed.matched.as_ref(),
                    rules,
                    observed.truncated,
                ));
                observed.matched
            } else {
                router.route_full_with_domain_bitmap(&routing_conn_info, facts.as_ref())
            };
            #[cfg(not(feature = "native_api"))]
            let matched = router.route_full_with_domain_bitmap(&routing_conn_info, facts.as_ref());
            // First matching rule's action, else the configured fallback action.
            let action = matched.as_ref().map_or(router.fallback(), |hit| hit.action);
            (
                action.outbound.clone(),
                action.must,
                action.mark,
                matched.map(|hit| (hit.rule_type.to_string(), hit.rule_payload.to_string())),
            )
        };
        let (outbound, must, mark) = match handoff {
            Some(ho) => {
                debug!(
                    outbound = ho.outbound,
                    mark = ho.mark,
                    must = ho.must,
                    dscp = ho.dscp,
                    decision_token = ho.decision_token,
                    "eBPF routing handoff"
                );
                if ho.outbound == OutboundIndex::ControlPlaneRouting as u8
                    || reroute_by_sniffed_domain
                {
                    (userspace_outbound, userspace_must, userspace_mark)
                } else {
                    (
                        handoff_name(ho.outbound).await,
                        ho.must != 0,
                        honk_outbound::proxy::DirectMark::new(ho.mark),
                    )
                }
            }
            None => (userspace_outbound, userspace_must, userspace_mark),
        };
        RoutingDecision {
            outbound,
            must,
            mark,
            matched_rule,
            reroute_by_sniffed_domain,
            #[cfg(feature = "native_api")]
            native_route,
        }
    }

    /// Publish all matching domain predicates, independently of the flow's
    /// non-domain conditions. Publication failure remains health-neutral.
    pub(super) async fn push_sniffed_domain_bitmap(&self, domain: &str, dst_ip: std::net::IpAddr) {
        // Keep the same router generation until the backend write completes;
        // reload acquires these locks in this order before replacing either.
        let router = self.router.read().await;
        let Some(bitmap) = router.domain_bitmap(domain) else {
            return;
        };
        let lpm_key = honk_ebpf_runtime::ebpf::maps::ip_addr_to_lpm_key(dst_ip);
        let mut ebpf = self.ebpf.write().await;
        match ebpf.add_domain_ip_bitmap(&lpm_key, &bitmap) {
            Ok(()) => debug!(%domain, %dst_ip, "sniffed domain facts published"),
            Err(error) => {
                debug!(%error, %domain, %dst_ip, "failed to publish sniffed domain facts")
            }
        }
    }
}

/// Outcome of comparing a connection destination IP against DNS answers for
/// the sniffed domain (`dial_mode: domain` reality check).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::control) enum RealityOutcome {
    /// Exact IP present in the same-family answer set.
    ExactMatch,
    /// No answers for the connection's family, but the other family has
    /// records — trust SNI (Happy Eyeballs / Ipv4Only DNS / single-stack auth).
    OtherFamilyOnly,
    /// Same-family answers exist but do not contain the destination, or the
    /// domain did not resolve at all.
    Mismatch,
}

/// Pure reality-check decision (unit-tested). See [`ControlPlane::verify_domain_reality`].
pub(in crate::control) fn domain_reality_outcome(
    expected: std::net::IpAddr,
    ipv4: &[std::net::IpAddr],
    ipv6: &[std::net::IpAddr],
) -> RealityOutcome {
    match expected {
        std::net::IpAddr::V4(v4) => {
            if ipv4.iter().any(|ip| ip == &std::net::IpAddr::V4(v4)) {
                RealityOutcome::ExactMatch
            } else if ipv4.is_empty() && !ipv6.is_empty() {
                RealityOutcome::OtherFamilyOnly
            } else {
                RealityOutcome::Mismatch
            }
        }
        std::net::IpAddr::V6(v6) => {
            if ipv6.iter().any(|ip| ip == &std::net::IpAddr::V6(v6)) {
                RealityOutcome::ExactMatch
            } else if ipv6.is_empty() && !ipv4.is_empty() {
                // The m-team.cc / Cloudflare IPv6 case: client dials AAAA anycast
                // while our resolver (often Ipv4Only) only has A records.
                RealityOutcome::OtherFamilyOnly
            } else {
                RealityOutcome::Mismatch
            }
        }
    }
}

#[cfg(test)]
#[path = "sniffed_domain_routing_tests.rs"]
mod sniffed_domain_routing_tests;

#[cfg(test)]
mod chains_tests {
    use super::connection_chains;
    use honk_config::node::{Node, OutboundConfig};

    #[test]
    fn chain_hops_follow_the_selected_node_with_the_exit_first() {
        let node = Node::chain("via", vec!["front".into(), "land".into()]);
        assert_eq!(
            connection_chains(vec!["proxy".into(), "via".into()], &node, None, false),
            ["land", "front", "via", "proxy"]
        );
        let leaf = Node {
            name: "hk".into(),
            ..Node::default()
        };
        assert_eq!(
            connection_chains(vec!["proxy".into()], &leaf, None, false),
            ["hk", "proxy"]
        );
        let route_hops = ["hk".to_owned(), "land".to_owned()];
        assert_eq!(
            connection_chains(
                vec!["proxy".into(), "hk".into()],
                &leaf,
                Some(&route_hops),
                false,
            ),
            ["land", "hk", "proxy"]
        );
        let chain_hops = ["front".to_owned(), "land".to_owned(), "exit".to_owned()];
        assert_eq!(
            connection_chains(vec!["proxy".into()], &node, Some(&chain_hops), false),
            ["exit", "land", "front", "via", "proxy"]
        );
    }

    #[test]
    fn collapsed_direct_keeps_a_same_name_exit_in_the_clash_chain() {
        let exit = Node {
            name: "direct".into(),
            outbound: OutboundConfig::Socks5(Default::default()),
            ..Node::default()
        };
        assert_eq!(
            connection_chains(vec!["proxy".into(), "direct".into()], &exit, None, true),
            ["direct", "direct", "proxy"]
        );
        assert_eq!(
            connection_chains(vec!["proxy".into(), "direct".into()], &exit, None, false),
            ["direct", "proxy"]
        );
    }
}

#[cfg(all(test, feature = "native_api"))]
mod native_tests {
    use super::*;

    #[tokio::test]
    async fn native_final_handoff_does_not_wait_for_router_evidence() {
        let mut config = Config::default();
        config.ensure_builtin_nodes();
        let plane = crate::control::tests::support::control_plane(config);
        let handle = plane.spawn_handle();
        handle.connection_tracker.disable_api();
        handle.connection_tracker.enable_native();
        let handoff = HandoffResult::from(RoutingHandoffEntry {
            result: RoutingResult {
                outbound: OutboundIndex::Direct as u8,
                ..Default::default()
            },
            ..Default::default()
        });
        let info = build_connection_info(
            None,
            "192.0.2.1:443".parse().unwrap(),
            "127.0.0.1:1234".parse().unwrap(),
            "tcp",
            Some(&handoff),
            0,
        );
        let _router = handle.router.write().await;
        let decision = tokio::time::timeout(
            Duration::from_millis(100),
            handle.prepare_routing(DialMode::Ip, &info, false, Some(&handoff), None, false),
        )
        .await
        .expect("native observation must not repeat routing");
        assert_eq!(decision.outbound, "direct");
        assert!(decision.matched_rule.is_none());
        handle.connection_tracker.disable_native();
    }
}

#[cfg(test)]
mod udp_sniff_routing_tests {
    use super::*;
    use crate::control::packet_sniffer::UdpSniffProtocol;
    use crate::control::quic::test_utils as quic_test_utils;
    use honk_config::routing::{RoutingCondition, RoutingOutbound, RoutingRule};

    fn make_udp_sniff_config(rules: Vec<RoutingRule>) -> Config {
        let mut config = Config::default();
        let mut groups = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for rule in &rules {
            let target = rule.outbound.as_str();
            if !matches!(
                target,
                Config::BUILTIN_DIRECT_NODE | Config::BUILTIN_BLOCK_NODE
            ) && seen.insert(target.to_owned())
            {
                groups.push(honk_config::node::Group {
                    name: target.to_owned(),
                    ..Default::default()
                });
            }
        }
        config.set_groups(groups);
        config.routing.rules = rules;
        config.routing.default_outbound = "direct".into();
        config.ensure_builtin_nodes();
        config
    }

    async fn control_plane_handle_with_router(config: Config) -> ControlPlaneHandle {
        let router = Router::from_config(&config.routing).expect("test router");
        let plane = crate::control::tests::support::control_plane(config);
        let handle = plane.spawn_handle();
        *handle.router.write().await = router;
        handle
    }

    fn protocol_rule(proto: &str, outbound: &str) -> RoutingRule {
        RoutingRule {
            name: format!("proto-{proto}"),
            condition: RoutingCondition {
                protocol: vec![proto.into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple(outbound.into()),
            priority: 0,
            must: false,
            mark: 0,
        }
    }

    #[tokio::test]
    async fn udp_data_plane_sniff_routes_all_six_l7_protocols_and_skips_when_disabled() {
        let config = make_udp_sniff_config(vec![
            protocol_rule("stun", "stun-out"),
            protocol_rule("dtls", "dtls-out"),
            protocol_rule("ntp", "ntp-out"),
            protocol_rule("bittorrent", "bt-out"),
            protocol_rule("quic", "quic-out"),
            protocol_rule("dns", "dns-out"),
        ]);
        let handle = control_plane_handle_with_router(config).await;
        let client: std::net::SocketAddr = "10.0.0.2:41000".parse().unwrap();
        let dst: std::net::SocketAddr = "198.51.100.10:443".parse().unwrap();

        let mut stun = vec![0u8; 20];
        stun[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);

        let mut dtls = vec![0u8; 20];
        dtls[0] = 22;
        dtls[1] = 0xfe;
        dtls[2] = 0xfd;
        dtls[11..13].copy_from_slice(&7u16.to_be_bytes());

        let mut ntp = vec![0u8; 48];
        ntp[0] = 0x23;

        let mut bt = vec![0u8; 16];
        bt[0..8].copy_from_slice(&0x0000_0417_2710_1980u64.to_be_bytes());

        let quic = quic_test_utils::rfc9001_client_initial();

        let mut dns = vec![
            0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        dns.extend_from_slice(&[
            7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0, 0x00, 0x01, 0x00,
            0x01,
        ]);

        let cases: &[(&[u8], UdpSniffProtocol, &str)] = &[
            (&stun, UdpSniffProtocol::Stun, "stun-out"),
            (&dtls, UdpSniffProtocol::Dtls, "dtls-out"),
            (&ntp, UdpSniffProtocol::Ntp, "ntp-out"),
            (&bt, UdpSniffProtocol::BitTorrent, "bt-out"),
            (&quic, UdpSniffProtocol::Quic, "quic-out"),
            (&dns, UdpSniffProtocol::Dns, "dns-out"),
        ];

        for (payload, expected_proto, expected_outbound) in cases {
            let sniffed = handle
                .sniff_udp_first_datagram(Some(&SniffPlan::ALL), client, dst, payload, None)
                .await;
            assert_eq!(sniffed.protocol, Some(*expected_proto));
            let info = build_udp_connection_info(
                sniffed.domain,
                sniffed.protocol.map(UdpSniffProtocol::as_str),
                dst,
                client,
                None,
                0,
            );
            let decision = handle
                .prepare_routing(
                    DialMode::DomainPlusPlus,
                    &info,
                    false,
                    None,
                    None,
                    #[cfg(feature = "native_api")]
                    false,
                )
                .await;
            assert_eq!(
                decision.outbound, *expected_outbound,
                "protocol {:?} should route to {expected_outbound}",
                expected_proto
            );

            // When sniffing is disabled (skip_sniff = true, e.g. DialMode::Ip),
            // neither domain nor sniffed_protocol is populated and routing falls back.
            let skipped = handle
                .sniff_udp_first_datagram(None, client, dst, payload, None)
                .await;
            assert_eq!(skipped.domain, None);
            assert_eq!(skipped.protocol, None);
            let skipped_info = build_udp_connection_info(
                skipped.domain,
                skipped.protocol.map(UdpSniffProtocol::as_str),
                dst,
                client,
                None,
                0,
            );
            let skipped_decision = handle
                .prepare_routing(
                    DialMode::Ip,
                    &skipped_info,
                    false,
                    None,
                    None,
                    #[cfg(feature = "native_api")]
                    false,
                )
                .await;
            assert_eq!(skipped_decision.outbound, "direct");
        }
    }

    #[tokio::test]
    async fn udp_data_plane_reads_quic_positive_domain_cache_for_subsequent_flow() {
        let config = make_udp_sniff_config(vec![
            RoutingRule {
                name: "example-quic-domain".into(),
                condition: RoutingCondition {
                    domain: vec!["example.com".into()],
                    ..Default::default()
                },
                outbound: RoutingOutbound::Simple("quic-domain-out".into()),
                priority: 0,
                must: false,
                mark: 0,
            },
            protocol_rule("stun", "stun-out"),
            protocol_rule("quic", "quic-proto-out"),
        ]);
        let handle = control_plane_handle_with_router(config).await;
        let src1: std::net::SocketAddr = "10.0.0.9:12345".parse().unwrap();
        let src2: std::net::SocketAddr = "10.0.0.9:54321".parse().unwrap();
        let dst: std::net::SocketAddr = "8.8.8.8:443".parse().unwrap();

        // 1) Initial QUIC handshake populates the 5m positive domain cache.
        let initial = quic_test_utils::rfc9001_client_initial();
        let first = handle
            .sniff_udp_first_datagram(Some(&SniffPlan::ALL), src1, dst, &initial, None)
            .await;
        assert_eq!(first.domain.as_deref(), Some("example.com"));
        assert_eq!(first.protocol, Some(UdpSniffProtocol::Quic));

        // 2) Subsequent non-Initial (short-header) datagram from a new source port
        // to the same (src_ip, dst_ip, dst_port) reuses the cached domain on the data path.
        let short_header = vec![0x43u8; 40];
        let second = handle
            .sniff_udp_first_datagram(Some(&SniffPlan::ALL), src2, dst, &short_header, None)
            .await;
        assert_eq!(second.domain.as_deref(), Some("example.com"));
        assert_eq!(second.protocol, Some(UdpSniffProtocol::Quic));

        let info2 = build_udp_connection_info(
            second.domain,
            second.protocol.map(UdpSniffProtocol::as_str),
            dst,
            src2,
            None,
            0,
        );
        let decision2 = handle
            .prepare_routing(
                DialMode::DomainPlusPlus,
                &info2,
                false,
                None,
                None,
                #[cfg(feature = "native_api")]
                false,
            )
            .await;
        assert_eq!(decision2.outbound, "quic-domain-out");

        // 3) A STUN packet to the same dst must NOT inherit the cached QUIC domain.
        let mut stun = vec![0u8; 20];
        stun[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
        let stun_res = handle
            .sniff_udp_first_datagram(Some(&SniffPlan::ALL), src2, dst, &stun, None)
            .await;
        assert_eq!(stun_res.domain, None);
        assert_eq!(stun_res.protocol, Some(UdpSniffProtocol::Stun));
    }

    #[tokio::test]
    async fn a_quic_hello_with_ech_routes_by_domain_is_ech() {
        use crate::control::udp_endpoint::EndpointReservation;

        let mut config = make_udp_sniff_config(vec![
            RoutingRule {
                name: "outer-name".into(),
                condition: RoutingCondition {
                    domain: vec!["outer.example".into()],
                    ..Default::default()
                },
                outbound: RoutingOutbound::Simple("outer-out".into()),
                priority: 0,
                must: false,
                mark: 0,
            },
            RoutingRule {
                name: "ech".into(),
                condition: RoutingCondition {
                    domain_is_ech: true,
                    ..Default::default()
                },
                outbound: RoutingOutbound::Simple("ech-out".into()),
                priority: 0,
                must: false,
                mark: 0,
            },
        ]);
        config.routing.default_outbound = "block".into();
        let handle = control_plane_handle_with_router(config).await;
        let ech = [0xfe, 0x0d, 0x00, 0x04, 0x00, 0x01, 0x02, 0x03];
        let hello = quic_test_utils::build_client_hello_with(Some("outer.example"), &ech);
        let packet = quic_test_utils::protect_initial_packet(
            b"dcid1234",
            b"",
            1,
            0,
            1,
            &quic_test_utils::wrap_crypto_frame(0, &hello),
        );
        let permit = Arc::new(tokio::sync::Semaphore::new(1))
            .try_acquire_owned()
            .unwrap();
        let EndpointReservation::Initializing(lease) = handle.udp_pool.reserve_or_enqueue(
            "10.0.0.9:12345".parse().unwrap(),
            "192.0.2.1:443".parse().unwrap(),
            &packet,
            permit,
            &handle.stats,
        ) else {
            panic!("fresh lease");
        };
        // The group has no members, so the flow ends once it is charged to it.
        handle.serve_udp_connection(lease).await.unwrap();
        let stats = handle.stats.snapshot();
        assert_eq!(stats.get("ech-out").map(|out| out.total_conns), Some(1));
        assert!(!stats.contains_key("outer-out"));
    }
}
