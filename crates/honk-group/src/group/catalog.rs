//! Current selections as the control APIs report them.

use std::collections::HashMap;

use honk_config::group::{Group, GroupPolicy};
use serde_json::{Value, json};

use super::{GroupManager, GroupMember, SelectionNetwork};

/// Group name to the ID this process gave it.
type GroupIds = HashMap<String, String>;

pub fn member_id(member: GroupMember<'_>, ids: &GroupIds) -> Option<String> {
    match member {
        GroupMember::Node(node) => Some(node.id.to_string()),
        GroupMember::Group(group) => ids.get(&group.name).cloned(),
    }
}

/// A group's current `{tcp, udp}` selections, `null` where none is formed.
pub fn runtime_selection(manager: &GroupManager, ids: &GroupIds, group_name: &str) -> Value {
    let group = manager.group(group_name);
    let [tcp, udp] = [SelectionNetwork::Tcp, SelectionNetwork::Udp]
        .map(|network| group.map_or(Value::Null, |group| selection(manager, group, network, ids)));
    json!({ "tcp": tcp, "udp": udp })
}

pub fn selection(
    manager: &GroupManager,
    group: &Group,
    network: SelectionNetwork,
    ids: &GroupIds,
) -> Value {
    let Some(selection) = manager.peek_selection(&group.name, network) else {
        return Value::Null;
    };
    let Some(member_id) = member_id(selection.member, ids) else {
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
