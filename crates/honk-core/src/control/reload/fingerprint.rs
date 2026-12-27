pub(in crate::control) use crate::engine::reload::{
    declaring_sources_replaced, dns_routing_state_reusable, effective_config_unchanged,
    routing_policy_changed, routing_state_reusable, subscription_nodes_unchanged,
};

#[cfg(test)]
mod tests {
    use super::*;
    use honk_config::Config;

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
