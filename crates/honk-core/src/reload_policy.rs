//! What a reload changes for flows that are already open, for the gateway and userspace.

use honk_config::Config;
use honk_config::node::Group;

/// Gives groups of `candidate` the ids they have in `current`, and keeps parse times.
pub(crate) fn normalize_reload_metadata(current: &Config, candidate: &mut Config) {
    let current_nodes: std::collections::HashMap<_, _> = current
        .nodes()
        .map(|node| (node.id, (node.created_at, node.updated_at)))
        .collect();
    for node in candidate.nodes_mut() {
        if let Some(&(created_at, updated_at)) = current_nodes.get(&node.id) {
            node.created_at = created_at;
            node.updated_at = updated_at;
        }
    }
    let current_groups: Vec<&honk_config::group::Group> = current.groups().collect();
    let group_positions: Vec<usize> = candidate
        .outbounds
        .iter()
        .enumerate()
        .filter_map(|(pos, item)| item.as_group().map(|_| pos))
        .collect();
    // ponytail: quadratic matching is bounded by MAX_USER_GROUPS; index only if reload profiles justify it.
    for (g_idx, &pos) in group_positions.iter().enumerate().rev() {
        let name = candidate.outbounds[pos]
            .as_group()
            .expect("group position")
            .name
            .clone();
        let occurrence = group_positions[g_idx + 1..]
            .iter()
            .filter(|&&later_pos| {
                candidate.outbounds[later_pos]
                    .as_group()
                    .is_some_and(|later| later.name == name)
            })
            .count();
        let group = candidate.outbounds[pos]
            .as_group_mut()
            .expect("group position");
        let Some(current) = current_groups
            .iter()
            .rev()
            .filter(|current| current.name == group.name)
            .nth(occurrence)
        else {
            if current_groups.iter().any(|current| current.id == group.id) {
                group.id = uuid::Uuid::new_v4();
            }
            continue;
        };
        group.id = current.id;
        group.created_at = current.created_at;
    }
    let current_subs: std::collections::HashMap<_, _> = current
        .subscriptions
        .iter()
        .map(|sub| (sub.id, (sub.created_at, sub.last_updated, sub.node_count)))
        .collect();
    for subscription in &mut candidate.subscriptions {
        if let Some(&(created_at, last_updated, node_count)) = current_subs.get(&subscription.id) {
            subscription.created_at = created_at;
            subscription.last_updated = last_updated;
            subscription.node_count = node_count;
        }
    }
}

/// Whether a flow routed through `current` may take another group member now. Reordered
/// groups and new members leave it valid; a node or subgroup that still exists but left its
/// group does not. Group ids must match, see [`normalize_reload_metadata`].
pub(crate) fn groups_changed(
    current: &[Group],
    candidate: &[Group],
    survives: impl Fn(&uuid::Uuid) -> bool,
) -> bool {
    let definition = |group: &Group| Group {
        nodes: Vec::new(),
        // The tags `nodes` was resolved from.
        outbounds: Vec::new(),
        groups: Vec::new(),
        icon: None,
        created_at: Default::default(),
        ..group.clone()
    };
    current.len() != candidate.len()
        || current.iter().any(|group| {
            let Some(replacement) = candidate.iter().find(|other| other.id == group.id) else {
                return true;
            };
            let members: std::collections::HashSet<_> = replacement.nodes.iter().collect();
            definition(group) != definition(replacement)
                || group
                    .nodes
                    .iter()
                    .any(|id| !members.contains(id) && survives(id))
                || group
                    .groups
                    .iter()
                    .any(|tag| !replacement.groups.contains(tag))
        })
}
