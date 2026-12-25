//! Another group member takes a TCP connection the selected one could not open.

use super::*;

/// A connection through a member other than the selected one.
pub(super) struct Replacement {
    pub(super) stream: ProxyStream,
    pub(super) target: OwnedTarget,
    /// The groups on the path to `target`, outermost first.
    pub(super) groups: Vec<String>,
}

impl UserspaceRouter {
    /// Dials the alternatives to `failed` in the outermost of `groups` that has any.
    /// No application byte was sent yet, so another member can take the connection.
    /// Which member later connections try first stays a matter of health.
    pub(super) async fn dial_other_member(
        &self,
        state: &UserspaceState,
        failed: &OwnedTarget,
        groups: &[String],
        dial_target: &TargetAddr,
        src_addr: SocketAddr,
        family: IpVersion,
    ) -> Option<Replacement> {
        let context =
            ScoreSelectionContext::aggregate(SelectionNetwork::Tcp, ProbeDomain::Tcp, family);
        let has_exit = |name: &String| {
            let mut all = state.config.groups();
            all.any(|group| group.name == *name && group.exit.is_some())
        };
        for (index, group) in groups.iter().enumerate() {
            // The plan of an inner group leaves out the exits of the groups around it.
            if groups[..index].iter().any(has_exit) {
                return None;
            }
            let (plan, _) = state.groups.urltest_retry_dial_plan(group, &context, None);
            let mut entries = plan.entries;
            if entries.is_empty() {
                let (plan, _) = state.groups.fallback_retry_dial_plan(group, &context);
                entries = plan.entries;
            }
            let others: Vec<_> = entries
                .into_iter()
                .filter(|entry| ![DIRECT_NODE_ID, BLOCK_NODE_ID].contains(&entry.node.id))
                .map(|entry| {
                    let (node, route) = (entry.node, entry.route);
                    let target = state.groups.own_target(Target { node, route });
                    (target, entry.selection_chain)
                })
                .filter(|(other, _)| other.key() != failed.key())
                .collect();
            if others.is_empty() {
                continue;
            }
            for (target, chain) in others {
                let dialed = self
                    .dial_node(state, &target, dial_target, src_addr, family)
                    .await;
                let Ok(stream) = dialed else {
                    continue;
                };
                let mut path = groups[..index].to_vec();
                path.extend(groups_on_path(&state.groups, &chain));
                return Some(Replacement {
                    stream,
                    target,
                    groups: path,
                });
            }
            return None;
        }
        None
    }
}
