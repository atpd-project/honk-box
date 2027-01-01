//! Flow-producer helpers that map `honk-group` selection observations onto
//! [`honk_observe::flows::record::Selection`].

use honk_transport::flow_observation::{FlowEvent, FlowObserver, GapReason};

pub use honk_observe::flows::producer::{bounded, captured_selection};

use super::MAX_RULE_VALUES;

pub fn ip_family(version: honk_group::alive::IpVersion) -> &'static str {
    match version {
        honk_group::alive::IpVersion::V4 => "ipv4",
        honk_group::alive::IpVersion::V6 => "ipv6",
    }
}

pub fn map_selection_observation(
    observation: &honk_group::group::observation::SelectionObservation,
    catalog: &crate::observe::catalog::CatalogIdentity,
    observer: &FlowObserver,
) -> Vec<super::record::Selection> {
    use honk_group::group::observation::ObservedMember;
    fn member(
        value: &ObservedMember,
        catalog: &crate::observe::catalog::CatalogIdentity,
        observer: &FlowObserver,
    ) -> Option<(String, Option<String>)> {
        match value {
            ObservedMember::Node { id, name } => {
                Some((id.to_string(), name.as_deref().map(bounded)))
            }
            ObservedMember::Group { name } => match catalog.groups.get(name) {
                Some(id) => Some((id.clone(), Some(bounded(name)))),
                None => {
                    observer.publish(FlowEvent::Gap(GapReason::NotInstrumented));
                    None
                }
            },
        }
    }
    if observation.truncated || observation.decisions.len() > 64 {
        observer.publish(FlowEvent::Gap(GapReason::BufferOverflow));
    }
    let mut remaining = MAX_RULE_VALUES;
    observation
        .decisions
        .iter()
        .take(64)
        .filter_map(|decision| {
            let Some(group_id) = catalog.groups.get(&decision.group_name) else {
                observer.publish(FlowEvent::Gap(GapReason::NotInstrumented));
                return None;
            };
            let selected = decision
                .selected_member
                .as_ref()
                .and_then(|value| member(value, catalog, observer));
            let previous = decision
                .previous_member
                .as_ref()
                .and_then(|value| member(value, catalog, observer));
            let count = decision.candidates.len().min(remaining);
            remaining -= count;
            if count != decision.candidates.len() {
                observer.publish(FlowEvent::Gap(GapReason::BufferOverflow));
            }
            let candidates = decision
                .candidates
                .iter()
                .take(count)
                .filter_map(|candidate| {
                    let (member_id, member_name) = member(&candidate.member, catalog, observer)?;
                    Some(super::record::SelectionCandidate {
                        member_id,
                        member_name,
                        leaf_node_id: candidate.leaf_node_id.map(|id| id.to_string()),
                        leaf_node_name: candidate.leaf_node_name.as_deref().map(bounded),
                        eligible: candidate.eligible,
                        sorting_latency_ms: candidate.sorting_latency_ms,
                        score: candidate.score,
                        selected: candidate.selected,
                        reason: candidate.reason,
                    })
                })
                .collect();
            Some(super::record::Selection {
                group_id: group_id.clone(),
                member_id: selected.as_ref().map(|(id, _)| id.clone()),
                member_name: selected.and_then(|(_, name)| name),
                policy: decision.policy,
                reason: decision.reason,
                health_family: Some(ip_family(decision.health_family)),
                applied: Some(decision.applied),
                selection: Some(super::record::SelectionDecision {
                    previous_member_id: previous.map(|(id, _)| id),
                    metric: decision.metric,
                    previous_leaf_node_id: decision.previous_leaf_node_id.map(|id| id.to_string()),
                    tolerance_ms: decision.tolerance_ms,
                    candidates,
                }),
            })
        })
        .collect()
}
