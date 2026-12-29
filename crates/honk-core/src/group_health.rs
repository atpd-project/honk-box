//! Which nodes a group's health probes cover, for the gateway and userspace.

use std::collections::{BTreeSet, HashMap};
use std::ops::ControlFlow;

use honk_config::Config;
use honk_config::group_graph::{GroupGraph, Leaf, Step, Visitor};
use honk_config::node::{Group, GroupPolicy, Node};
use honk_group::alive::{IdleGroupKind, IdleGroupRegistration};

/// Leaf ids `group` reaches through membership and explicit final edges.
/// This walks the configuration's graph, whose cycles GroupManager's copy
/// cuts, so the leaf sets (and the eBPF outbound ids built from them) do
/// not depend on which back edge that cut removed. Exits are not followed:
/// health is registered on leaves only.
pub(crate) fn group_leaf_ids(graph: &GroupGraph<'_>, group: usize) -> BTreeSet<uuid::Uuid> {
    struct Leaves<'g, 'a> {
        graph: &'g GroupGraph<'a>,
        path: Vec<&'a str>,
        ids: BTreeSet<uuid::Uuid>,
    }
    impl Visitor for Leaves<'_, '_> {
        // Groups of one name share a path entry, as when groups were
        // looked up by name.
        fn enter(&mut self, group: usize, depth: usize, _: &[uuid::Uuid]) -> ControlFlow<(), Step> {
            let name = self.graph.name(group);
            self.path.truncate(depth);
            if self.path.contains(&name) {
                return ControlFlow::Continue(Step::Skip);
            }
            self.path.push(name);
            ControlFlow::Continue(Step::Descend)
        }

        fn leaf(&mut self, leaf: Leaf, _: &[uuid::Uuid]) -> ControlFlow<()> {
            self.ids.insert(match leaf {
                Leaf::Node(id) => id,
                Leaf::Direct => honk_config::config::DIRECT_NODE_ID,
                Leaf::Block => honk_config::config::BLOCK_NODE_ID,
            });
            ControlFlow::Continue(())
        }
    }
    let mut leaves = Leaves {
        graph,
        path: Vec::with_capacity(honk_group::group::MAX_GROUP_DEPTH),
        ids: BTreeSet::new(),
    };
    let _ = graph.visit(group, &mut leaves);
    leaves.ids
}

/// Direct idle-group registrations for the alive set, covering every policy.
///
/// Each entry lists only that group's direct node members and any direct-node
/// `final` edge so activating an automatic group wakes its own members while
/// chosen subgroups activate on traversal, and `Selector` groups stay isolated
/// to their fixed selections. Automatic groups also carry their reachable
/// non-builtin TCP and UDP recovery leaves for datapath-parity idle recovery.
pub(crate) fn idle_groups(groups: &[Group], nodes: &[Node]) -> Vec<IdleGroupRegistration> {
    let graph = GroupGraph::new(groups, nodes);
    let node_by_id: HashMap<uuid::Uuid, &Node> = nodes.iter().map(|node| (node.id, node)).collect();
    groups
        .iter()
        .enumerate()
        .map(|(index, group)| {
            let mut members: BTreeSet<uuid::Uuid> = group.nodes.iter().copied().collect();
            match group.final_outbound.as_deref() {
                None => {}
                Some(Config::BUILTIN_DIRECT_NODE) => {
                    members.insert(honk_config::config::DIRECT_NODE_ID);
                }
                Some(Config::BUILTIN_BLOCK_NODE) => {
                    members.insert(honk_config::config::BLOCK_NODE_ID);
                }
                Some(name) => {
                    if let Some(node) = nodes.iter().find(|node| node.name == name) {
                        members.insert(node.id);
                    }
                }
            }
            let (kind, tcp_recovery_members, udp_recovery_members) =
                if group.policy == GroupPolicy::Selector {
                    (IdleGroupKind::Selector, Vec::new(), Vec::new())
                } else {
                    let tcp: Vec<uuid::Uuid> = group_leaf_ids(&graph, index)
                        .into_iter()
                        .filter(|id| {
                            *id != honk_config::config::DIRECT_NODE_ID
                                && *id != honk_config::config::BLOCK_NODE_ID
                        })
                        .collect();
                    let udp: Vec<uuid::Uuid> = tcp
                        .iter()
                        .copied()
                        .filter(|id| {
                            node_by_id.get(id).is_some_and(|node| {
                                honk_outbound::descriptor::node_carries_udp(node, |hop| {
                                    node_by_id.get(hop).copied()
                                })
                            })
                        })
                        .collect();
                    (IdleGroupKind::Automatic, tcp, udp)
                };
            IdleGroupRegistration {
                name: group.name.clone(),
                members: members.into_iter().collect(),
                idle_timeout: group.idle_timeout.map(std::time::Duration::from_secs),
                kind,
                tcp_recovery_members,
                udp_recovery_members,
            }
        })
        .collect()
}
