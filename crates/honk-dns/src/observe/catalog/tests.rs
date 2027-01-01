use super::*;
use honk_config::group::{Group, GroupPolicy};
use honk_config::{Config, node::Node};
use honk_group::group::catalog::{member_id, selection};
use honk_group::group::{GroupManager, SelectionNetwork};
use serde_json::Value;
use uuid::Uuid;

pub(crate) fn fixture() -> Config {
    let mut config = Config::default();
    let nodes: Vec<Node> = (1..=3)
        .map(|number| Node {
            id: Uuid::from_u128(number),
            name: format!("node-{number}"),
            ..Default::default()
        })
        .collect();
    let groups = vec![
        Group {
            name: "parent".into(),
            nodes: vec![nodes[0].id],
            groups: vec!["child".into()],
            ..Default::default()
        },
        Group {
            name: "child".into(),
            nodes: vec![nodes[1].id, nodes[2].id],
            ..Default::default()
        },
    ];
    config.extend_nodes(nodes);
    config.extend_groups(groups);
    config
}

#[test]
fn revision_and_members_follow_effective_duplicate_and_cycle_rules() {
    let mut config = fixture();
    let mut groups = config.groups_vec();
    let mut shadow = groups[0].clone();
    shadow.nodes.clear();
    groups.insert(0, shadow);
    groups[2].groups.push("parent".into());
    config.set_groups(groups);
    let catalog = Catalog::new(&config);
    let original = catalog.snapshot();
    config.groups_mut().next().unwrap().interrupt_connections ^= true;
    catalog.install(&config);
    assert_eq!(catalog.snapshot().revision, original.revision);
    let groups = config.groups_vec();
    let nodes = config.nodes_vec();
    let manager = GroupManager::new(&groups, &nodes);
    let effective = GroupManager::effective_groups(&groups);
    for (name, group) in &effective {
        assert_eq!(manager.group(name).unwrap(), group);
    }
    let before = catalog.snapshot().revision.clone();
    let node2_id = nodes[2].id;
    config.groups_mut().nth(1).unwrap().nodes.push(node2_id);
    catalog.install(&config);
    assert_ne!(catalog.snapshot().revision, before);
}

#[test]
fn cold_nested_selection_keeps_member_without_inventing_leaf() {
    let mut config = fixture();
    config.groups_mut().next().unwrap().default = Some("child".into());
    config.groups_mut().nth(1).unwrap().policy = GroupPolicy::URLTest;
    let manager = GroupManager::new(&config.groups_vec(), &config.nodes_vec());
    let identity = Catalog::new(&config).snapshot();
    let value = selection(
        &manager,
        manager.group("parent").unwrap(),
        SelectionNetwork::Tcp,
        &identity.groups,
    );
    assert_eq!(value["member_id"], identity.groups["child"]);
    assert_eq!(value["resolved_leaf_node_id"], Value::Null);
}

#[test]
fn check_url_reports_the_probed_url_without_fallback_entries() {
    let configured = "http://example.test/probe,192.0.2.1,http://other.test/";
    let group = Group {
        check_url: Some(configured.into()),
        ..Default::default()
    };
    let probed = honk_group::urltest::health_http_probe_request(configured, "")
        .unwrap()
        .uri()
        .to_string();
    assert_eq!(probed, "http://example.test/probe");
    assert_eq!(check_url(&group), Some(probed));
}

#[test]
fn native_probe_context_keeps_exact_members_without_expanding_probe_set() {
    let mut config = fixture();
    config.nodes_mut().next().unwrap().name = "child".into();
    config.nodes_mut().nth(1).unwrap().name = "child".into();
    let nodes = config.nodes_vec();
    config.groups_mut().next().unwrap().nodes.push(nodes[1].id);
    config.groups_mut().nth(1).unwrap().default = Some("node-3".into());
    let manager = GroupManager::new(&config.groups_vec(), &nodes);
    let identity = Catalog::new(&config).snapshot();
    let probes = manager.delay_test_targets("parent");
    assert_eq!(
        probes
            .iter()
            .map(|(member, _)| member_id(*member, &identity.groups).unwrap())
            .collect::<Vec<_>>(),
        vec![
            nodes[0].id.to_string(),
            nodes[1].id.to_string(),
            identity.groups["child"].clone()
        ]
    );
    assert_eq!(
        probes.iter().map(|(_, leaf)| leaf.id).collect::<Vec<_>>(),
        vec![nodes[0].id, nodes[1].id, nodes[2].id]
    );
    assert_eq!(
        probes.iter().map(|(_, leaf)| leaf.id).collect::<Vec<_>>(),
        manager
            .delay_test_members("parent")
            .iter()
            .map(|(_, leaf)| leaf.id)
            .collect::<Vec<_>>()
    );
    manager
        .set_selector_choice("child", "child", honk_group::group::SelectorNetworks::Both)
        .unwrap();
    let probes = manager.delay_test_targets("parent");
    assert_eq!(
        probes
            .iter()
            .map(|(member, _)| member_id(*member, &identity.groups).unwrap())
            .collect::<Vec<_>>(),
        vec![nodes[0].id.to_string(), nodes[1].id.to_string()]
    );
    assert_eq!(probes.len(), manager.delay_test_members("parent").len());
}

#[test]
fn manual_selector_reports_runtime_selection_source() {
    let config = fixture();
    let nodes = config.nodes_vec();
    let manager = GroupManager::new(&config.groups_vec(), &nodes);
    let identity = Catalog::new(&config).snapshot();
    let value = selection(
        &manager,
        manager.group("child").unwrap(),
        SelectionNetwork::Tcp,
        &identity.groups,
    );
    assert_eq!(value["member_id"], nodes[1].id.to_string());
    assert_eq!(value["source"], "runtime");
}
