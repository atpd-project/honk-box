use honk_config::Config;

use crate::reload_policy::{groups_changed, normalize_reload_metadata};

pub(in crate::control) fn effective_config_unchanged(
    current: &Config,
    candidate: &mut Config,
) -> bool {
    normalize_reload_metadata(current, candidate);
    current.log == candidate.log
        && current.inbounds == candidate.inbounds
        && current.nodes().eq(candidate.nodes())
        && current.groups().eq(candidate.groups())
        && current.endpoints == candidate.endpoints
        && current.subscriptions == candidate.subscriptions
        && current.routing == candidate.routing
        && current.dns == candidate.dns
        && current.experimental == candidate.experimental
        && current.http_clients == candidate.http_clients
        && current.services == candidate.services
        && current.certificate_providers == candidate.certificate_providers
        && current.certificate == candidate.certificate
        && current.ntp == candidate.ntp
        && current.network_namespaces == candidate.network_namespaces
}

/// Equal configurations may still come from a fresh source table, which later
/// refresh diagnostics name their declaring file through.
pub(in crate::control) fn declaring_sources_replaced(current: &Config, candidate: &Config) -> bool {
    current
        .subscriptions
        .iter()
        .zip(&candidate.subscriptions)
        .any(
            |(current, candidate)| match (&current.source, &candidate.source) {
                (Some(current), Some(candidate)) => !current.0.same_source(&candidate.0),
                (current, candidate) => current.is_some() != candidate.is_some(),
            },
        )
}

pub(in crate::control) fn dns_routing_state_reusable(current: &Config, candidate: &Config) -> bool {
    // A router with `preferred_by` holds the servers of its own upstream pool.
    !candidate.dns.routing.request.uses_preferred_by()
        && current.dns.routing == candidate.dns.routing
        && current.dns.fixed_domain_ttl == candidate.dns.fixed_domain_ttl
        && current.dns.default_reject_rcode == candidate.dns.default_reject_rcode
        && current.routing.rule_set == candidate.routing.rule_set
}
/// Whether a fetched subscription would change the effective node set.
/// Parse timestamps are metadata; every other node field participates in the
/// comparison so display, provenance, group filters, and dial tuning changes
/// still trigger a generation rebuild.
pub(in crate::control) fn subscription_nodes_unchanged(
    current: &Config,
    subscription_id: uuid::Uuid,
    candidate: &mut [honk_config::node::Node],
) -> bool {
    let existing = || {
        current
            .nodes()
            .filter(|node| node.subscription_id == Some(subscription_id))
    };
    if existing().count() != candidate.len() {
        return false;
    }
    let unchanged = existing()
        .zip(candidate.iter_mut())
        .all(|(previous, node)| {
            let created_at = node.created_at;
            let updated_at = node.updated_at;
            node.created_at = previous.created_at;
            node.updated_at = previous.updated_at;
            let unchanged = previous == node;
            node.created_at = created_at;
            node.updated_at = updated_at;
            unchanged
        });
    if unchanged {
        for (previous, node) in existing().zip(candidate) {
            node.created_at = previous.created_at;
            node.updated_at = previous.updated_at;
        }
    }
    unchanged
}

pub(in crate::control) fn routing_state_reusable(current: &Config, candidate: &Config) -> bool {
    current.routing == candidate.routing
        && current.ebpf_inbound().dial_mode == candidate.ebpf_inbound().dial_mode
        && current
            .groups()
            .map(|group| &group.name)
            .eq(candidate.groups().map(|group| &group.name))
}

/// Whether flows routed under `current` may be routed differently now, apart
/// from nodes that are gone. Reordered groups and members added by a
/// subscription refresh leave them valid; a surviving member that left its
/// group does not. Call after `effective_config_unchanged` has matched group IDs.
pub(in crate::control) fn routing_policy_changed(
    current: &Config,
    candidate: &Config,
    survives: impl Fn(&uuid::Uuid) -> bool,
) -> bool {
    current.routing != candidate.routing
        || current.ebpf_inbound().dial_mode != candidate.ebpf_inbound().dial_mode
        || groups_changed(&current.groups_vec(), &candidate.groups_vec(), survives)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unrelated_fields_reuse_routing_state() {
        let first = Config::default();
        let mut second = first.clone();
        second.runtime_mut().check_interval_secs += 1;
        assert!(routing_state_reusable(&first, &second));

        second
            .routing
            .rules
            .push(honk_config::routing::RoutingRule {
                name: String::new(),
                condition: honk_config::routing::RoutingCondition {
                    rule_set: vec!["cn".into()],
                    ..Default::default()
                },
                outbound: honk_config::routing::RoutingOutbound::Simple("direct".into()),
                priority: 0,
                must: false,
                mark: 0,
            });
        assert!(!routing_state_reusable(&first, &second));
    }

    #[test]
    fn unrelated_dns_fields_reuse_router_but_compiled_ones_do_not() {
        let first = Config::default();
        let mut second = first.clone();
        second.dns.cache.ttl += 1;
        assert!(dns_routing_state_reusable(&first, &second));

        second.dns.fixed_domain_ttl.insert("example.com".into(), 60);
        assert!(!dns_routing_state_reusable(&first, &second));

        second = first.clone();
        second.dns = serde_json::from_str(
            r#"{"servers":[{"tag":"h","type":"hosts"}],"rules":[{"preferred_by":"h","server":"h"}]}"#,
        )
        .unwrap();
        assert!(!dns_routing_state_reusable(&second, &second));

        second = first.clone();
        second.dns.default_reject_rcode = Some(honk_config::dns::DnsRcode::NOERROR);
        assert!(!dns_routing_state_reusable(&first, &second));
    }

    #[test]
    fn effective_config_ignores_only_runtime_metadata() {
        let mut current = Config::default();
        current.push_node(honk_config::node::Node::default());
        let repeated = honk_config::node::Group {
            name: "repeated".into(),
            ..Default::default()
        };
        let mut effective = repeated.clone();
        effective.id = uuid::Uuid::new_v4();
        effective.created_at += jiff::SignedDuration::from_secs(2);
        current.push_group(repeated);
        current.push_group(effective);
        current
            .subscriptions
            .push(honk_config::subscription::Subscription::default());
        let mut candidate = current.clone();
        let cand_node = candidate.nodes_mut().next().unwrap();
        cand_node.created_at += jiff::SignedDuration::from_secs(1);
        cand_node.updated_at += jiff::SignedDuration::from_secs(1);
        let cand_group = candidate.groups_mut().next().unwrap();
        cand_group.id = uuid::Uuid::new_v4();
        cand_group.created_at += jiff::SignedDuration::from_secs(1);
        candidate.subscriptions[0].created_at += jiff::SignedDuration::from_secs(1);
        candidate.subscriptions[0].last_updated = Some(jiff::Timestamp::now());
        candidate.subscriptions[0].node_count += 1;
        assert!(effective_config_unchanged(&current, &mut candidate));

        candidate
            .nodes_mut()
            .next()
            .unwrap()
            .shadowsocks_mut()
            .unwrap()
            .password = Some("changed".into());
        assert!(!effective_config_unchanged(&current, &mut candidate));
    }
}
