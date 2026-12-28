use super::*;
use honk_group::alive::RouteHealthRevision;
use honk_group::group::{OwnedTarget, ScoreSelectionPlan, Target};
mod connectivity;
mod dns;
mod fingerprint;
mod policy;
mod subscription;
mod transaction;
mod warm;
pub(in crate::control) use warm::WarmTask;

#[cfg(test)]
pub(in crate::control) use crate::engine::reload::subscription_nodes_unchanged;
pub(in crate::control) use fingerprint::{
    declaring_sources_replaced, dns_routing_state_reusable, effective_config_unchanged,
    routing_policy_changed, routing_state_reusable,
};
pub use policy::{LogFiles, StartupDowngrades, restart_required_fields};
#[cfg(test)]
pub(in crate::control) use policy::{RestartField, restart_required_changes};
#[cfg(feature = "native_api")]
pub use transaction::rebase_subscription_nodes;

#[cfg(test)]
pub(in crate::control) use warm::{
    SelectorWarmResources, run_udp_warm_dispatches, selector_warm_candidates, udp_warm_candidates,
    warm_selector_candidate,
};

#[cfg(test)]
pub(in crate::control) use crate::engine::reload::config_with_subscription_nodes;

pub(in crate::control) use connectivity::{
    OutboundHealthIndex, bare_node_datapath_alive, build_outbound_id_map_with_plan,
    extend_route_health_dependencies, group_check_url_registrations, group_datapath_alive,
    health_registrations, idle_group_registrations, initial_route_connectivity,
    install_interrupt_callback, install_selector_warm_callback, open_group_connectivity,
    publish_group_connectivity, publish_group_probe_state, routing_plan_connectivity_snapshot,
    sync_probe_intervals,
};
#[cfg(test)]
pub(in crate::control) use connectivity::{
    build_outbound_id_map, group_connectivity_snapshot, sync_health_check_nodes,
};

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::control) enum OutboundConstraint {
    #[default]
    Any,
    Group,
    #[cfg(feature = "native_api")]
    Node(uuid::Uuid),
    #[cfg(feature = "native_api")]
    Unavailable,
}

#[derive(Debug, Clone)]
pub(super) struct ResolvedScorePlan {
    pub(super) mode: honk_group::group::SelectionPlanMode,
    pub(super) targets: Vec<OwnedTarget>,
    pub(super) health_family: IpVersion,
    pub(super) route_revision: RouteHealthRevision,
    pub(super) feedback: Vec<Option<honk_group::group::ScoreAttempt>>,
    pub(super) selection_chains: Vec<Vec<String>>,
    pub(super) final_owners: Vec<Vec<String>>,
    #[cfg(feature = "native_api")]
    pub(super) observation: Option<Arc<honk_group::group::observation::SelectionObservation>>,
}

fn own_score_plan(
    group_manager: &GroupManager,
    (plan, route_revision): (ScoreSelectionPlan<'_>, RouteHealthRevision),
) -> ResolvedScorePlan {
    let mut targets = Vec::with_capacity(plan.entries.len());
    let mut feedback = Vec::with_capacity(plan.entries.len());
    let mut selection_chains = Vec::with_capacity(plan.entries.len());
    let mut final_owners = Vec::with_capacity(plan.entries.len());
    for entry in plan.entries {
        targets.push(match entry.route {
            None => OwnedTarget {
                node: entry.node.clone(),
                route: None,
                collapse: entry.collapse,
            },
            route => group_manager.own_target(Target {
                node: entry.node,
                route,
            }),
        });
        feedback.push(entry.feedback);
        selection_chains.push(entry.selection_chain);
        final_owners.push(entry.final_owners);
    }
    ResolvedScorePlan {
        mode: plan.mode,
        targets,
        health_family: plan.health_family,
        route_revision,
        feedback,
        selection_chains,
        final_owners,
        #[cfg(feature = "native_api")]
        observation: plan.observation,
    }
}

pub(super) fn resolve_urltest_retry_plan_for_target(
    group_manager: &GroupManager,
    outbound_name: &str,
    context: &honk_group::group::ScoreSelectionContext,
    original: Option<&honk_group::group::ScoreContinuation>,
) -> ResolvedScorePlan {
    own_score_plan(
        group_manager,
        group_manager.urltest_retry_dial_plan(outbound_name, context, original),
    )
}

pub(super) fn resolve_score_retry_plan_for_target(
    group_manager: &GroupManager,
    outbound_name: &str,
    context: &honk_group::group::ScoreSelectionContext,
    failed_node: uuid::Uuid,
    final_owners: &[String],
    original: &honk_group::group::ScoreContinuation,
) -> ResolvedScorePlan {
    own_score_plan(
        group_manager,
        group_manager.score_retry_dial_plan(
            outbound_name,
            context,
            failed_node,
            final_owners,
            original,
        ),
    )
}

pub(super) fn resolve_outbound_plan_for_target(
    config: &Config,
    group_manager: &GroupManager,
    outbound_name: &str,
    context: &honk_group::group::ScoreSelectionContext,
    constraint: OutboundConstraint,
) -> ResolvedScorePlan {
    if matches!(constraint, OutboundConstraint::Group)
        && (group_manager.group(outbound_name).is_some()
            || !config.is_s1_routing_target(outbound_name))
    {
        return resolve_group_outbound_plan_for_target(group_manager, outbound_name, context);
    }
    #[cfg(feature = "native_api")]
    if match constraint {
        OutboundConstraint::Unavailable => true,
        OutboundConstraint::Node(id) => !config.nodes().any(|node| node.id == id),
        OutboundConstraint::Any | OutboundConstraint::Group => false,
    } {
        return ResolvedScorePlan {
            mode: honk_group::group::SelectionPlanMode::Authoritative,
            targets: Vec::new(),
            health_family: context.health_family,
            route_revision: RouteHealthRevision::default(),
            feedback: Vec::new(),
            selection_chains: Vec::new(),
            final_owners: Vec::new(),
            #[cfg(feature = "native_api")]
            observation: None,
        };
    }
    if matches!(constraint, OutboundConstraint::Any)
        && let Some(node) = config.builtin_node(outbound_name)
    {
        return ResolvedScorePlan {
            mode: honk_group::group::SelectionPlanMode::Authoritative,
            targets: vec![OwnedTarget::node(node)],
            health_family: context.health_family,
            route_revision: RouteHealthRevision::default(),
            feedback: vec![None],
            selection_chains: vec![vec![outbound_name.to_owned()]],
            final_owners: vec![Vec::new()],
            #[cfg(feature = "native_api")]
            observation: None,
        };
    }
    if let Some(node) = config.nodes().find(|node| match constraint {
        OutboundConstraint::Any => node.name == outbound_name,
        OutboundConstraint::Group => Config::is_s1_bare_node(node) && node.name == outbound_name,
        #[cfg(feature = "native_api")]
        OutboundConstraint::Node(id) => node.id == id,
        #[cfg(feature = "native_api")]
        OutboundConstraint::Unavailable => false,
    }) {
        let is_s1_target = Config::is_s1_bare_node(node) && config.is_s1_routing_target(&node.name);
        // A bridge has no server that can be down. An S1 bare node retains the
        // sole-TCP-leaf recovery dial matching a 1-leaf explicit group.
        let health_family = if node.protocol() == NodeProtocol::Bridge
            || group_manager.is_node_selectable_for_domain(
                node.id,
                context.probe_domain,
                context.health_family,
            ) {
            Some(context.health_family)
        } else if context.health_family == IpVersion::V6
            && group_manager.is_node_selectable_for_domain(
                node.id,
                context.probe_domain,
                IpVersion::V4,
            )
        {
            Some(IpVersion::V4)
        } else if is_s1_target && context.probe_domain == ProbeDomain::Tcp {
            Some(context.health_family)
        } else {
            None
        };
        return ResolvedScorePlan {
            mode: honk_group::group::SelectionPlanMode::Authoritative,
            targets: health_family
                .map(|_| OwnedTarget::node(node.clone()))
                .into_iter()
                .collect(),
            health_family: health_family.unwrap_or(context.health_family),
            route_revision: if context.network == honk_group::group::SelectionNetwork::Udp
                && node.protocol() == NodeProtocol::Chain
                && health_family.is_some()
            {
                group_manager.udp_node_revision(node)
            } else {
                RouteHealthRevision::default()
            },
            feedback: health_family.map(|_| None).into_iter().collect(),
            selection_chains: health_family
                .map(|_| vec![node.name.clone()])
                .into_iter()
                .collect(),
            final_owners: health_family.map(|_| Vec::new()).into_iter().collect(),
            #[cfg(feature = "native_api")]
            observation: None,
        };
    }
    if !config.groups().any(|group| group.name == outbound_name) {
        return ResolvedScorePlan {
            mode: honk_group::group::SelectionPlanMode::Authoritative,
            targets: vec![OwnedTarget::node(Config::builtin_direct_node())],
            health_family: context.health_family,
            route_revision: RouteHealthRevision::default(),
            feedback: vec![None],
            selection_chains: vec![vec![Config::BUILTIN_DIRECT_NODE.to_owned()]],
            final_owners: vec![Vec::new()],
            #[cfg(feature = "native_api")]
            observation: None,
        };
    }
    resolve_group_outbound_plan_for_target(group_manager, outbound_name, context)
}

pub(super) fn resolve_group_outbound_plan_for_target(
    group_manager: &GroupManager,
    group_name: &str,
    context: &honk_group::group::ScoreSelectionContext,
) -> ResolvedScorePlan {
    own_score_plan(
        group_manager,
        group_manager.dial_plan_for_target(group_name, context, None),
    )
}
