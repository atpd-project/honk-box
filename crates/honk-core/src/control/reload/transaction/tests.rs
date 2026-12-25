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
