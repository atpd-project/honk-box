use std::collections::BTreeSet;

use honk_config::group_graph::GroupGraph;

use super::*;
use crate::group_health::{group_leaf_ids, idle_groups};

/// Answers the routing plan from a manager the caller already holds; takes no lock.
fn group_udp(manager: &GroupManager) -> impl Fn(&str) -> routing_matcher::GroupUdp {
    move |name| routing_matcher::GroupUdp {
        present: manager.group(name).is_some(),
        composes: manager.group_can_compose_udp(name),
    }
}

/// Nodes reachable through group membership or explicit finals are probed
/// for alive display and recovery, including Selector leaves. Ungrouped
/// nodes are skipped unless no reachable leaves exist. An exit-only node
/// is never added to the raw probe set by that fallback.
pub(in crate::control) fn health_registrations<'a>(
    config: &'a Config,
    reachable: &OutboundHealthIndex,
) -> std::collections::HashMap<uuid::Uuid, (&'a str, Option<&'a str>)> {
    let exits: BTreeSet<_> = if reachable.is_empty() {
        config
            .groups()
            .filter_map(|group| group.exit.as_deref())
            .collect()
    } else {
        BTreeSet::new()
    };
    config
        .nodes()
        .filter(|node| {
            reachable.contains_key(&node.id)
                || (reachable.is_empty() && !exits.contains(node.name.as_str()))
        })
        .map(|node| {
            let address = node.has_raw_address().then_some(node.address.as_str());
            (node.id, (node.name.as_str(), address))
        })
        .collect()
}

#[cfg(test)]
pub(in crate::control) fn sync_health_check_nodes(
    alive_set: &AliveDialerSet,
    config: &Config,
) -> (usize, usize) {
    let leaves = build_outbound_id_map(config);
    alive_set.sync_registrations(health_registrations(config, &leaves))
}

/// [`idle_groups`] of `config`.
pub(in crate::control) fn idle_group_registrations(
    config: &Config,
) -> Vec<honk_group::alive::IdleGroupRegistration> {
    idle_groups(&config.groups_vec(), &config.nodes_vec())
}

/// Build `(group name, check_url)` for every group with a custom
/// `check_url` (sing-box urltest `url` option) — the input to
/// [`AliveDialerSet::sync_group_check_urls`]. Selector groups are
/// excluded (their check_url is ignored, sing-box parity). Members are
/// resolved dynamically each probe cycle through the group manager (the
/// url member resolver installed in `ControlPlane`), so sub-group picks
/// never go stale here.
pub(in crate::control) fn group_check_url_registrations(config: &Config) -> Vec<(String, String)> {
    config
        .groups()
        .filter(|g| g.policy != GroupPolicy::Selector && g.check_url.is_some())
        .map(|group| {
            (
                group.name.clone(),
                group.check_url.clone().unwrap_or_default(),
            )
        })
        .collect()
}

pub(in crate::control) fn sync_probe_intervals(alive_set: &AliveDialerSet, config: &Config) {
    let global = std::time::Duration::from_secs(config.runtime().check_interval_secs);
    alive_set.sync_probe_intervals(global, &config.groups_vec());
}

/// Publish idle-group membership, custom `check_url` targets, and fixed probe
/// selections under the caller's publication guards. Call `wake()` on the
/// returned token only after dropping those guards.
pub(in crate::control) fn publish_group_probe_state(
    alive_set: &AliveDialerSet,
    group_manager: &GroupManager,
    config: &Config,
    idle_groups: &[honk_group::alive::IdleGroupRegistration],
    check_urls: &[(String, String)],
) -> honk_group::group::SelectedProbeWake {
    alive_set.sync_idle_groups(idle_groups);
    alive_set.sync_group_check_urls(check_urls);
    sync_probe_intervals(alive_set, config);
    group_manager.stage_selected_probe_wake()
}

/// Automatic policy changes cancel captured group/network owners without rebuilding provenance.
pub(in crate::control) fn install_interrupt_callback(
    group_manager: &GroupManager,
    groups: &[honk_config::group::Group],
    tracker: &Arc<ConnectionTracker>,
    diagnostics: &honk_provider::config_diagnostics::SharedDiagnostics,
    generation: u64,
    native: Option<&Arc<crate::observe::Observation>>,
) {
    if group_manager.has_interrupt_connections() {
        tracker.enable_for_interrupts();
    }
    let identities: std::collections::HashMap<_, _> = groups
        .iter()
        .map(|group| (group.name.clone(), group.id.to_string()))
        .collect();
    let tracker = Arc::clone(tracker);
    let diagnostics = Arc::clone(diagnostics);
    let native = native.cloned();
    group_manager.set_interrupt_callback(Some(Arc::new(move |name, network| {
        if diagnostics.read().generation != generation {
            return;
        }
        let identity = identities.get(name).cloned();
        let identity = if let Some(native) = &native {
            native.catalog.snapshot().groups.get(name).cloned()
        } else {
            identity
        };
        let Some(identity) = identity else {
            return;
        };
        let network = match network {
            honk_group::group::SelectionNetwork::Tcp => "tcp",
            honk_group::group::SelectionNetwork::Udp => "udp",
        };
        for selected in tracker.snapshot_group(&identity, Some(network)) {
            // The transport/removal owner, not this synchronous callback, owns completion.
            drop(tracker.start_close(selected));
        }
    })));
}

/// Wake Selector warming and route-aware connectivity publication after a
/// manual choice changes. Both tasks read current policy outside the callback.
pub(in crate::control) fn install_selector_warm_callback(
    group_manager: &GroupManager,
    notify: &Arc<tokio::sync::Notify>,
    alive: &Arc<AliveDialerSet>,
) {
    let alive = Arc::downgrade(alive);
    let notify = Arc::clone(notify);
    group_manager.set_selector_change_callback(Some(Arc::new(move || {
        notify.notify_waiters();
        if let Some(alive) = alive.upgrade() {
            alive.notify_policy_change();
        }
    })));
}

/// The first containing group supplies the raw callback's slot hint. Routed
/// publication resolves every affected group against the committed routing plan.
pub(in crate::control) fn build_outbound_id_map(config: &Config) -> OutboundHealthIndex {
    let groups = config.groups_vec();
    let nodes = config.nodes_vec();
    let graph = GroupGraph::new(&groups, &nodes);
    let mut map = std::collections::HashMap::new();
    for i in 0..groups.len() {
        let id = OutboundIndex::UserBase as u8 + i as u8;
        for node_id in group_leaf_ids(&graph, i) {
            map.entry(node_id).or_insert(id);
        }
    }
    map
}

/// Extend [`build_outbound_id_map`] with S1 bare-node slots (and bound chain hops).
pub(in crate::control) fn build_outbound_id_map_with_plan(
    config: &Config,
    plan: &routing_matcher::RoutingPushPlan,
) -> OutboundHealthIndex {
    let mut map = build_outbound_id_map(config);
    for &(slot, ref name) in plan.group_slots.get(config.group_count()..).unwrap_or(&[]) {
        if let Some(node) = config
            .nodes()
            .find(|node| Config::is_s1_bare_node(node) && node.name == *name)
        {
            map.entry(node.id).or_insert(slot);
            if let Some(hops) = node.resolved_chain_hops() {
                for &hop in hops {
                    map.entry(hop).or_insert(slot);
                }
            }
        }
    }
    map
}

pub(in crate::control) type OutboundHealthIndex = std::collections::HashMap<uuid::Uuid, u8>;

/// Extend only the callback dispatch map, after raw probe registrations were derived.
pub(in crate::control) fn extend_route_health_dependencies(
    config: &Config,
    manager: &GroupManager,
    map: &mut OutboundHealthIndex,
) {
    for (index, group) in config.groups().enumerate() {
        let outbound = OutboundIndex::UserBase as u8 + index as u8;
        manager.visit_route_health_dependencies(&group.name, |node| {
            map.entry(node).or_insert(outbound);
            false
        });
    }
}

type GroupConnectivity = (u8, u32, u32, bool);

/// A sole TCP leaf with no configured fallback remains a userspace last resort:
/// suppressing it in TC would prevent real traffic from proving recovery.
pub(in crate::control) fn group_datapath_alive(
    group: &Group,
    group_manager: &GroupManager,
    alive_set: &AliveDialerSet,
    domain: ProbeDomain,
    ipver: IpVersion,
) -> bool {
    if let Some(alive) = group_manager.routed_group_available(&group.name, domain, ipver) {
        return alive;
    }
    if domain == ProbeDomain::Tcp {
        return (group.final_outbound.is_none()
            && group_manager.leaf_nodes_in_group(&group.name).len() == 1)
            || group_manager
                .reachable_leaf_nodes_in_group(&group.name)
                .iter()
                .any(|node| alive_set.is_alive_for(node.id, domain, ipver));
    }
    group_manager.any_udp_leaf_in_group(&group.name, |node| {
        (node.protocol() == NodeProtocol::Block || group_manager.node_carries_udp(node))
            && alive_set.is_alive_for(node.id, domain, ipver)
    })
}

pub(crate) fn group_connectivity_snapshot(
    config: &Config,
    group_manager: &GroupManager,
    alive_set: &AliveDialerSet,
) -> Vec<GroupConnectivity> {
    let group_list: Vec<_> = config.groups().collect();
    let groups = group_list
        .iter()
        .copied()
        .enumerate()
        .map(|(index, group)| (OutboundIndex::UserBase as u8 + index as u8, group));
    connectivity_snapshot(groups, |group, domain, family| {
        Some(group_datapath_alive(
            group,
            group_manager,
            alive_set,
            domain,
            family,
        ))
    })
}

/// Connectivity state for an S1 bare-node slot, matching a 1-leaf explicit group
/// with no `final_outbound` (TCP stays open for recovery; UDP requires capability and liveness).
pub(in crate::control) fn bare_node_datapath_alive(
    node: &Node,
    group_manager: &GroupManager,
    alive_set: &AliveDialerSet,
    domain: ProbeDomain,
    ipver: IpVersion,
) -> bool {
    if domain == ProbeDomain::Tcp {
        return true;
    }
    if node.protocol() != NodeProtocol::Block && !group_manager.node_carries_udp(node) {
        return false;
    }
    if let Some(hops) = node.resolved_chain_hops()
        && !group_manager.udp_route_path_available(node.id, hops, domain, ipver)
    {
        return false;
    }
    alive_set.is_alive_for(node.id, domain, ipver)
}

pub(in crate::control) fn routing_plan_connectivity_snapshot(
    config: &Config,
    plan: &routing_matcher::RoutingPushPlan,
    group_manager: &GroupManager,
    alive_set: &AliveDialerSet,
) -> Vec<GroupConnectivity> {
    let mut snapshot = group_connectivity_snapshot(config, group_manager, alive_set);
    if let Some(s1_slots) = plan.group_slots.get(config.group_count()..) {
        snapshot.reserve(s1_slots.len() * 6);
        for &(outbound, ref name) in s1_slots {
            let Some(node) = group_manager
                .node_by_name(name)
                .filter(|node| Config::is_s1_bare_node(node))
            else {
                continue;
            };
            for domain in [ProbeDomain::Tcp, ProbeDomain::DnsUdp, ProbeDomain::DataUdp] {
                for family in [IpVersion::V4, IpVersion::V6] {
                    snapshot.push((
                        outbound,
                        domain as u32,
                        family as u32,
                        bare_node_datapath_alive(node, group_manager, alive_set, domain, family),
                    ));
                }
            }
        }
    }
    snapshot
}

pub(in crate::control) fn initial_route_connectivity(
    plan: &routing_matcher::RoutingPushPlan,
    manager: &GroupManager,
    alive_set: &AliveDialerSet,
) -> Vec<GroupConnectivity> {
    let groups = plan
        .group_slots
        .iter()
        .map(|(slot, name)| (*slot, name.as_str()));
    connectivity_snapshot(groups, |name, domain, family| {
        if let Some(alive) = manager.routed_group_available(name, domain, family) {
            return Some(alive);
        }
        if manager.group(name).is_none()
            && let Some(node) = manager
                .node_by_name(name)
                .filter(|node| Config::is_s1_bare_node(node))
        {
            return Some(bare_node_datapath_alive(
                node, manager, alive_set, domain, family,
            ));
        }
        None
    })
}

fn connectivity_snapshot<G: Copy>(
    groups: impl ExactSizeIterator<Item = (u8, G)>,
    mut check: impl FnMut(G, ProbeDomain, IpVersion) -> Option<bool>,
) -> Vec<GroupConnectivity> {
    let mut snapshot = Vec::with_capacity(groups.len() * 6);
    for (outbound, group) in groups {
        for domain in [ProbeDomain::Tcp, ProbeDomain::DnsUdp, ProbeDomain::DataUdp] {
            for family in [IpVersion::V4, IpVersion::V6] {
                if let Some(alive) = check(group, domain, family) {
                    snapshot.push((outbound, domain as u32, family as u32, alive));
                }
            }
        }
    }
    snapshot
}

pub(super) fn installed_group_connectivity(
    ebpf: &dyn EbpfBackend,
    group_count: usize,
) -> anyhow::Result<Vec<GroupConnectivity>> {
    let mut snapshot = Vec::with_capacity(group_count * 6);
    visit_group_connectivity_slots(group_count, |outbound, domain, ipver| {
        let alive = ebpf.get_outbound_alive(outbound, domain, ipver)?;
        snapshot.push((outbound, domain, ipver, alive));
        Ok(())
    })?;
    Ok(snapshot)
}

pub(crate) fn publish_group_connectivity(
    ebpf: &mut dyn EbpfBackend,
    snapshot: &[GroupConnectivity],
) -> anyhow::Result<()> {
    for &(outbound, domain, ipver, alive) in snapshot {
        ebpf.set_outbound_alive(outbound, domain, ipver, alive)?;
    }
    Ok(())
}

pub(crate) fn open_group_connectivity(
    ebpf: &mut dyn EbpfBackend,
    group_count: usize,
) -> anyhow::Result<()> {
    visit_group_connectivity_slots(group_count, |outbound, domain, ipver| {
        ebpf.set_outbound_alive(outbound, domain, ipver, true)
    })
}

fn visit_group_connectivity_slots(
    group_count: usize,
    mut visit: impl FnMut(u8, u32, u32) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    for index in 0..group_count {
        let offset = u8::try_from(index)
            .map_err(|_| anyhow::anyhow!("too many outbound groups: {group_count}"))?;
        let outbound = (OutboundIndex::UserBase as u8)
            .checked_add(offset)
            .ok_or_else(|| anyhow::anyhow!("too many outbound groups: {group_count}"))?;
        for domain in 0..3 {
            for ipver in 0..2 {
                visit(outbound, domain, ipver)?;
            }
        }
    }
    Ok(())
}

impl ControlPlane {
    /// Rebuild ordinary groups without replacing the DNS generation. If either graph has an
    /// exit, submit the candidate to [`Self::reload_runtime_config`] without prewriting it.
    pub async fn reload_group_manager(&self) -> anyhow::Result<()> {
        let router_guard = self.core.state.router.read().await;
        let config = self.core.state.config.read().await;
        let router = router_guard.clone();
        drop(router_guard);
        let score = {
            let current = self.core.state.group_manager.read();
            anyhow::ensure!(
                !current.has_exits() && config.groups().all(|g| g.exit.is_none()),
                "group exits require a full configuration reload"
            );
            current.score_state()
        };
        let config_groups = config.groups_vec();
        let config_nodes = config.nodes_vec();
        let new_gm = Arc::new(GroupManager::with_alive_set_and_score_state(
            &config_groups,
            &config_nodes,
            Some(Arc::clone(&self.core.alive_set)),
            score,
        ));
        let runtimes = self.core.state.runtime_registry.read().clone();
        new_gm.bind_transport_quality(&runtimes);
        // Migrate runtime choices before wiring callbacks: migration must
        // not fire persistence or connection interruption.
        new_gm.migrate_selector_choices_from(&self.core.state.group_manager.read());
        install_interrupt_callback(
            &new_gm,
            &config_groups,
            &self.core.connection_tracker,
            &self.core.diagnostics,
            self.core.diagnostics.read().generation,
            self.core.observation().as_ref(),
        );
        let owns_udp_routes = new_gm.has_udp_route_health();
        if owns_udp_routes {
            install_selector_warm_callback(
                &new_gm,
                &self.selector_warm_notify,
                &self.core.alive_set,
            );
        }
        if let Some(db) = self.core.cache_db() {
            new_gm.set_persist_callback(Some(Arc::new(move |group, network, member| {
                db.save_network_selector(group, network, member);
            })));
        }
        let targets = health_registrations(&config, &build_outbound_id_map(&config));
        let idle_groups = idle_group_registrations(&config);
        let check_urls = group_check_url_registrations(&config);
        let group_count = config_groups.len();
        let ((added, removed), probe_wake) = {
            #[cfg(all(any(test, feature = "test_support"), feature = "clash_api"))]
            let _after_unlock = self.clash_publication_pause.lock().take();
            let mut group_manager = self.core.state.group_manager.write();
            new_gm.publish_score_membership();
            let probe_wake = publish_group_probe_state(
                &self.core.alive_set,
                &new_gm,
                &config,
                &idle_groups,
                &check_urls,
            );
            let retain_delay = |id: &uuid::Uuid| new_gm.retains_manual_delay(id, &runtimes);
            let changes = if owns_udp_routes || group_manager.has_udp_route_health() {
                let changes = self.core.alive_set.sync_registrations_retaining_routes(
                    targets,
                    retain_delay,
                    |id| new_gm.retains_udp_route_health_node(*id),
                );
                new_gm.republish_route_health();
                changes
            } else {
                self.core
                    .alive_set
                    .sync_registrations_retaining_delays(targets, retain_delay)
            };
            self.active_routing_plan.write().rebind_manager(
                group_udp(&group_manager),
                group_udp(&new_gm),
                &config,
            );
            *group_manager = new_gm;
            let endpoints_guard = self.core.state.endpoints.read();
            let mut published_guard = self.core.state.published_view.write();
            let generation = self.core.diagnostics.read().generation;
            self.core.publish_sync_view(
                &mut published_guard,
                Arc::clone(&config),
                router,
                Arc::clone(&group_manager),
                Arc::clone(&runtimes),
                Arc::clone(&endpoints_guard),
                generation,
            );
            (changes, probe_wake)
        };
        drop(config);
        probe_wake.wake();
        info!(
            "Group manager rebuilt: {} group(s), health checks +{}/-{} node(s)",
            group_count, added, removed,
        );
        Ok(())
    }
}
