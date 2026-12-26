//! Members that take over a connection the selected one could not open.

use honk_config::config::{BLOCK_NODE_ID, DIRECT_NODE_ID};
use honk_config::types::NodeProtocol;

use super::{
    GroupManager, IpVersion, OwnedTarget, ProbeDomain, ScoreSelectionContext, SelectionNetwork,
    Target,
};

impl GroupManager {
    /// Counts the result of a real TCP dial in the health of the node behind it. Successes
    /// matter too: only they end a streak of failures.
    pub fn report_tcp_dial(
        &self,
        target: &OwnedTarget,
        outcome: Result<(), &anyhow::Error>,
        family: IpVersion,
    ) {
        // Health checks judge a route. One offline peer, or a login still pending, says
        // nothing about a tailnet.
        if target.uses_route_evidence() || target.node.protocol() == NodeProtocol::Tailscale {
            return;
        }
        let Some(alive) = &self.alive_set else {
            return;
        };
        match outcome {
            Ok(()) => alive.report_available_traffic(target.node.id, ProbeDomain::Tcp, family),
            Err(error) => {
                if let Some(owner) = target.failure_owner(error) {
                    alive.report_unavailable_traffic(owner, ProbeDomain::Tcp, family);
                    alive.record_dial_failure(owner, ProbeDomain::Tcp, family);
                    alive.notify_check_tcp(owner);
                }
            }
        }
    }

    /// Members that can take a TCP connection `failed` could not open, each with its whole
    /// selection chain: the alternatives in the outermost group of `chain` that has any.
    /// `chain` is the one `failed` was selected through.
    pub fn other_members(
        &self,
        failed: &OwnedTarget,
        chain: &[String],
        family: IpVersion,
    ) -> Vec<(OwnedTarget, Vec<String>)> {
        let context =
            ScoreSelectionContext::aggregate(SelectionNetwork::Tcp, ProbeDomain::Tcp, family);
        for (index, name) in chain.iter().enumerate() {
            let Some(entry) = self.groups.get(name) else {
                continue;
            };
            let mut entries = self.urltest_retry_dial_plan(name, &context, None).0.entries;
            if entries.is_empty() {
                entries = self.fallback_retry_dial_plan(name, &context).0.entries;
            }
            let others: Vec<_> = entries
                .into_iter()
                .filter(|entry| ![DIRECT_NODE_ID, BLOCK_NODE_ID].contains(&entry.node.id))
                .map(|entry| {
                    let (node, route) = (entry.node, entry.route);
                    let mut path = chain[..index].to_vec();
                    path.extend(entry.selection_chain);
                    (self.own_target(Target { node, route }), path)
                })
                .filter(|(other, _)| other.key() != failed.key())
                .collect();
            // The plan of an inner group leaves out the exits of the groups around it.
            if !others.is_empty() || entry.group.exit.is_some() {
                return others;
            }
        }
        Vec::new()
    }
}
