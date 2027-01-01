//! Process-local group identities and `honk-group` selection formatting.

use honk_config::group::{Group, GroupPolicy};
use honk_group::group::{GroupManager, GroupMember, SelectionNetwork};
use serde_json::{Value, json};

pub use honk_observe::catalog::{
    Catalog, CatalogIdentity, check_url, interrupt_connections, normalized_check_url, revision_for,
    tolerance,
};

pub fn member_id(member: GroupMember<'_>, identity: &CatalogIdentity) -> Option<String> {
    match member {
        GroupMember::Node(node) => Some(node.id.to_string()),
        GroupMember::Group(group) => identity.groups.get(&group.name).cloned(),
    }
}

/// A group's current `{tcp, udp}` selections, `null` where none is formed.
pub fn runtime_selection(
    manager: &GroupManager,
    identity: &CatalogIdentity,
    group_name: &str,
) -> Value {
    let group = manager.group(group_name);
    let [tcp, udp] = [SelectionNetwork::Tcp, SelectionNetwork::Udp].map(|network| {
        group.map_or(Value::Null, |group| {
            selection(manager, group, network, identity)
        })
    });
    json!({ "tcp": tcp, "udp": udp })
}

pub fn selection(
    manager: &GroupManager,
    group: &Group,
    network: SelectionNetwork,
    identity: &CatalogIdentity,
) -> Value {
    let Some(selection) = manager.peek_selection(&group.name, network) else {
        return Value::Null;
    };
    let Some(member_id) = member_id(selection.member, identity) else {
        return Value::Null;
    };
    json!({
        "member_id": member_id,
        "resolved_leaf_node_id": selection.leaf.map(|node| node.id.to_string()),
        "source": match group.policy {
            _ if manager.has_override(&group.name, network) => "override",
            GroupPolicy::Selector => "runtime",
            GroupPolicy::URLTest => "health",
            _ => "policy",
        }
    })
}

#[cfg(test)]
pub(crate) mod tests;
