use std::collections::HashMap;

use regex::Regex;

use crate::node::Node;
pub use crate::node::{Group, GroupPolicy, LoadBalanceStrategy, OwnOptions};
use crate::subscription::Subscription;

/// Groups one selection path may cross: the root is at depth 0 and a group
/// at depth `d` is entered only while `d < MAX_GROUP_DEPTH`.
pub const MAX_GROUP_DEPTH: usize = 8;

/// Resolve group member selectors (`outbounds`, `filter`, `exclude_filter`, `providers`)
/// into concrete node UUIDs.
pub fn resolve_group_filters(groups: &mut [Group], nodes: &[Node], subscriptions: &[Subscription]) {
    resolve_group_members(groups, nodes, subscriptions);
}

/// Resolve selectors and source-derived wildcards while retaining explicit member lists.
pub fn resolve_programmatic_groups(
    groups: &mut [Group],
    nodes: &[Node],
    subscriptions: &[Subscription],
) {
    resolve_group_members(groups, nodes, subscriptions);
}

fn resolve_group_members(groups: &mut [Group], nodes: &[Node], subscriptions: &[Subscription]) {
    let mut subscription_tags: HashMap<uuid::Uuid, Vec<&str>> = HashMap::new();
    for subscription in subscriptions {
        subscription_tags
            .entry(subscription.id)
            .or_default()
            .push(subscription.name.as_str());
    }
    if nodes.iter().any(unbound_chain) {
        return;
    }

    for group in groups.iter_mut() {
        let has_outbounds = !group.outbounds.is_empty();
        let has_dynamic_filter = group.filter.is_some()
            || group.exclude_filter.is_some()
            || !group.providers.is_empty()
            || group.use_all_providers;

        if !has_outbounds && !has_dynamic_filter {
            if group.own.implicit_all_nodes && group.groups.is_empty() {
                for node in nodes.iter().filter(|node| !is_builtin(node)) {
                    if !group.nodes.contains(&node.id) {
                        group.nodes.push(node.id);
                    }
                }
            }
            continue;
        }

        let include_re = match group.filter.as_deref() {
            Some(pat) => match Regex::new(pat) {
                Ok(re) => Some(re),
                Err(err) => {
                    tracing::warn!(
                        group = %group.name,
                        field = "filter",
                        error = %err,
                        "invalid group regex; clearing resolved members"
                    );
                    group.nodes.clear();
                    continue;
                }
            },
            None => None,
        };
        let exclude_re = match group.exclude_filter.as_deref() {
            Some(pat) => match Regex::new(pat) {
                Ok(re) => Some(re),
                Err(err) => {
                    tracing::warn!(
                        group = %group.name,
                        field = "exclude_filter",
                        error = %err,
                        "invalid group regex; clearing resolved members"
                    );
                    group.nodes.clear();
                    continue;
                }
            },
            None => None,
        };

        group.nodes.clear();

        // Explicit outbound tags/UUIDs (builtins are admitted only when named literally).
        for tag in &group.outbounds {
            let parsed_uuid = uuid::Uuid::parse_str(tag).ok();
            for node in nodes {
                if (node.name == *tag || parsed_uuid == Some(node.id))
                    && !group.nodes.contains(&node.id)
                {
                    group.nodes.push(node.id);
                }
            }
        }

        // Dynamic filters (`providers`, `use_all_providers`, `filter`, `exclude_filter`) over non-builtin nodes.
        if has_dynamic_filter {
            for node in nodes.iter().filter(|node| !is_builtin(node)) {
                if !group.providers.is_empty() {
                    let in_provider = node
                        .subscription_id
                        .and_then(|id| subscription_tags.get(&id))
                        .is_some_and(|tags| {
                            tags.iter()
                                .any(|tag| group.providers.iter().any(|p| p == tag))
                        });
                    if !in_provider {
                        continue;
                    }
                } else if group.use_all_providers && node.subscription_id.is_none() {
                    continue;
                }
                if let Some(re) = &include_re
                    && !re.is_match(&node.name)
                {
                    continue;
                }
                if let Some(re) = &exclude_re
                    && re.is_match(&node.name)
                {
                    continue;
                }
                if !group.nodes.contains(&node.id) {
                    group.nodes.push(node.id);
                }
            }
        }
    }
}

fn unbound_chain(node: &Node) -> bool {
    node.chain_hops().is_some() && node.resolved_chain_hops().is_none()
}

fn is_builtin(node: &Node) -> bool {
    matches!(
        node.outbound,
        crate::node::OutboundConfig::Direct
            | crate::node::OutboundConfig::Block
            | crate::node::OutboundConfig::Bridge(_)
            | crate::node::OutboundConfig::Tailscale
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::OutboundConfig;

    #[test]
    fn use_all_providers_selects_subscription_nodes_with_include_exclude() {
        let sub_id = uuid::Uuid::new_v4();
        let sub_hk = Node {
            id: uuid::Uuid::new_v4(),
            name: "hk-01".into(),
            outbound: OutboundConfig::Trojan(Default::default()),
            subscription_id: Some(sub_id),
            ..Default::default()
        };
        let sub_us = Node {
            id: uuid::Uuid::new_v4(),
            name: "us-01".into(),
            outbound: OutboundConfig::Trojan(Default::default()),
            subscription_id: Some(sub_id),
            ..Default::default()
        };
        let inline_hk = Node {
            id: uuid::Uuid::new_v4(),
            name: "hk-inline".into(),
            outbound: OutboundConfig::Trojan(Default::default()),
            subscription_id: None,
            ..Default::default()
        };
        let mut group: Group = serde_json::from_value(serde_json::json!({
            "type": "selector",
            "tag": "auto",
            "use_all_providers": true,
            "include": "^hk-",
            "exclude": "inline"
        }))
        .unwrap();
        let sub = Subscription {
            id: sub_id,
            name: "airport".into(),
            ..Default::default()
        };
        let mut groups = vec![group.clone()];
        resolve_group_filters(&mut groups, &[sub_hk.clone(), sub_us, inline_hk], &[sub]);
        group = groups.pop().unwrap();
        assert_eq!(group.nodes, vec![sub_hk.id]);
    }

    #[test]
    fn empty_explicit_group_stays_empty_and_implicit_group_expands() {
        let proxy_a = Node {
            id: uuid::Uuid::new_v4(),
            name: "proxy-a".into(),
            outbound: OutboundConfig::Trojan(Default::default()),
            ..Default::default()
        };
        let proxy_b = Node {
            id: uuid::Uuid::new_v4(),
            name: "proxy-b".into(),
            outbound: OutboundConfig::Trojan(Default::default()),
            ..Default::default()
        };
        let direct = Node {
            id: uuid::Uuid::new_v4(),
            name: "direct".into(),
            outbound: OutboundConfig::Direct,
            ..Default::default()
        };
        let nodes = [proxy_a.clone(), proxy_b.clone(), direct];

        let explicit = Group {
            name: "empty-explicit".into(),
            ..Default::default()
        };
        let implicit = Group {
            name: "implicit-all".into(),
            own: OwnOptions {
                implicit_all_nodes: true,
                ..Default::default()
            },
            ..Default::default()
        };

        for resolver in [resolve_group_filters, resolve_programmatic_groups] {
            let mut groups = vec![explicit.clone(), implicit.clone()];
            resolver(&mut groups, &nodes, &[]);
            assert!(
                groups[0].nodes.is_empty(),
                "explicit empty group must not expand to all nodes"
            );
            assert_eq!(
                groups[1].nodes,
                vec![proxy_a.id, proxy_b.id],
                "implicit_all_nodes group must expand to all non-builtin nodes"
            );
        }
    }
}
