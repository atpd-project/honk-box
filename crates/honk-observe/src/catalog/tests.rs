use super::*;
use honk_config::node::Node;

fn fixture() -> Config {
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
fn identities_survive_reordering_but_not_removal_or_restart() {
    let mut config = fixture();
    let catalog = Catalog::new(&config);
    let original = catalog.snapshot();
    let mut groups = config.groups_vec();
    groups.reverse();
    for group in &mut groups {
        group.id = Uuid::new_v4();
    }
    config.set_groups(groups);
    config.experimental.native_api.secret = "not part of a group revision".into();
    catalog.install(&config);
    assert_eq!(catalog.snapshot().revision, original.revision);
    assert_eq!(catalog.snapshot().groups, original.groups);

    // Only URLTest reports a tolerance, so it is not part of this group's revision.
    config.groups_mut().next().unwrap().tolerance += 1;
    catalog.install(&config);
    assert_eq!(catalog.snapshot().revision, original.revision);
    config
        .groups_mut()
        .next()
        .unwrap()
        .own
        .interrupt_connections = true;
    catalog.install(&config);
    assert_ne!(catalog.snapshot().revision, original.revision);
    assert_eq!(catalog.snapshot().groups, original.groups);

    let mut groups = config.groups_vec();
    let removed = groups.remove(0);
    config.set_groups(groups);
    catalog.install(&config);
    assert!(!catalog.snapshot().groups.contains_key(&removed.name));
    config.push_group(removed);
    catalog.install(&config);
    assert_ne!(catalog.snapshot().groups["child"], original.groups["child"]);
    assert_eq!(
        catalog.snapshot().groups["parent"],
        original.groups["parent"]
    );
    assert_ne!(
        Catalog::new(&config).snapshot().groups["parent"],
        original.groups["parent"]
    );
}

#[test]
fn check_urls_remove_userinfo_and_fragments_without_rewriting_request_target() {
    let group = Group {
        check_url: Some("https://user:password@example.com:8443/a/../probe?round=1#private".into()),
        ..Default::default()
    };
    assert_eq!(
        check_url(&group).as_deref(),
        Some("https://example.com:8443/a/../probe?round=1")
    );
    assert_eq!(
        check_url(&Group {
            check_url: Some("file:///private/path".into()),
            ..Default::default()
        }),
        None
    );
}
