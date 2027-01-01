//! Which group or bare node owns a numeric UDP slot, and proof that it still does.

use std::sync::Arc;

use honk_config::Config;
use honk_config::node::Group;
use honk_ebpf_common::OutboundIndex;
use honk_ebpf_runtime::ebpf::EbpfBackend;
use honk_ebpf_runtime::routing_matcher;
use honk_group::group::GroupManager;

use super::context::ControlPlaneHandle;
use crate::control::S1SlotFences;
use crate::control::reload::OutboundConstraint;

/// The original numeric owner survives sniffing and explicitly selected replacements.
pub(super) struct UdpGroupProof {
    slot: u8,
    generation: u64,
    plan: Arc<routing_matcher::RoutingPushPlan>,
}

impl UdpGroupProof {
    pub(super) fn name(&self) -> &str {
        self.plan
            .group_name(self.slot)
            .expect("captured UDP group slot")
    }
}

/// Owner of a committed numeric UDP slot in `active_routing_plan`.
pub(in crate::control) enum CommittedUdpOwner<'a> {
    Group(&'a Group),
    BareNode(&'a str),
}

impl<'a> CommittedUdpOwner<'a> {
    pub(in crate::control) fn name(self) -> &'a str {
        match self {
            Self::Group(group) => group.name.as_str(),
            Self::BareNode(name) => name,
        }
    }
}

fn is_s1_bare_node_in_manager(manager: &GroupManager, name: &str) -> bool {
    manager
        .node_by_name(name)
        .is_some_and(Config::is_s1_bare_node)
}

fn check_udp_group(
    manager: &GroupManager,
    routing: &routing_matcher::ActiveRoutingPlan,
    s1_slot_fences: &S1SlotFences,
    slot: u8,
    generation: u64,
    expected_name: Option<&str>,
) -> anyhow::Result<()> {
    let Some(idx) = usize::from(slot)
        .checked_sub(usize::from(OutboundIndex::UserBase as u8))
        .filter(|&idx| idx < honk_config::Config::S1_USER_SLOTS)
    else {
        return Err(honk_outbound::proxy::PacketRejection::Cancelled.into());
    };
    if generation < s1_slot_fences[idx] {
        return Err(honk_outbound::proxy::PacketRejection::Cancelled.into());
    }
    if routing.cold_udp_group(slot, generation).is_none_or(|name| {
        expected_name.is_some_and(|expected| name != expected)
            || (manager.group(name).is_none() && !is_s1_bare_node_in_manager(manager, name))
    }) {
        return Err(honk_outbound::proxy::PacketRejection::Cancelled.into());
    }
    Ok(())
}

impl ControlPlaneHandle {
    /// Resolve an index while the caller holds the backend read for its publication.
    pub(in crate::control) fn committed_udp_owner<'a>(
        &self,
        manager: &'a GroupManager,
        index: u8,
    ) -> Option<CommittedUdpOwner<'a>> {
        let routing = self.active_routing_plan.read();
        let name = routing.plan.group_name(index)?;
        if let Some(group) = manager.group(name) {
            return Some(CommittedUdpOwner::Group(group));
        }
        let node = manager
            .node_by_name(name)
            .filter(|node| Config::is_s1_bare_node(node))?;
        Some(CommittedUdpOwner::BareNode(node.name.as_str()))
    }

    #[cfg(test)]
    pub(in crate::control) fn resolve_udp_handoff_group(
        &self,
        backend: &dyn EbpfBackend,
        outbound: u8,
        supplied: u64,
    ) -> anyhow::Result<String> {
        Ok(self
            .capture_udp_group(backend, outbound, supplied)?
            .name()
            .to_owned())
    }

    /// Capture the original slot under the backend read that verified the UDP owner.
    pub(super) fn capture_udp_group(
        &self,
        backend: &dyn EbpfBackend,
        slot: u8,
        generation: u64,
    ) -> anyhow::Result<UdpGroupProof> {
        let manager = self.group_manager.read();
        let routing = self.active_routing_plan.read();
        if generation > backend.routing_policy_generation() {
            return Err(honk_outbound::proxy::PacketRejection::Cancelled.into());
        }
        check_udp_group(
            &manager,
            &routing,
            &self.s1_slot_fences.read(),
            slot,
            generation,
            None,
        )?;
        Ok(UdpGroupProof {
            slot,
            generation,
            plan: Arc::clone(&routing.plan),
        })
    }

    pub(super) fn revalidate_udp_group(
        &self,
        manager: &GroupManager,
        original: &UdpGroupProof,
    ) -> anyhow::Result<()> {
        // The upper bound was checked against the monotone kernel generation at capture.
        let routing = self.active_routing_plan.read();
        let expected_name = (!Arc::ptr_eq(&routing.plan, &original.plan)).then(|| original.name());
        check_udp_group(
            manager,
            &routing,
            &self.s1_slot_fences.read(),
            original.slot,
            original.generation,
            expected_name,
        )
    }

    /// A staged node has no kernel group slot. Only a selected group can bind a user slot.
    #[cfg(any(feature = "ebpf", test))]
    pub(in crate::control) fn staged_udp_outbound(
        &self,
        config: &Config,
        manager: &GroupManager,
        name: &str,
        constraint: OutboundConstraint,
    ) -> anyhow::Result<u8> {
        match constraint {
            OutboundConstraint::Node(_) => return Ok(OutboundIndex::ControlPlaneRouting as u8),
            OutboundConstraint::Unavailable => anyhow::bail!("UDP selection owner is unavailable"),
            OutboundConstraint::Any => match name {
                "direct" => return Ok(OutboundIndex::Direct as u8),
                "block" => return Ok(OutboundIndex::Block as u8),
                "must_rules" => return Ok(OutboundIndex::MustRules as u8),
                "control_plane_routing" => return Ok(OutboundIndex::ControlPlaneRouting as u8),
                _ if config.nodes().any(|node| node.name == name) => {
                    return Ok(self
                        .active_routing_plan
                        .read()
                        .plan
                        .group_index(name)
                        .unwrap_or(OutboundIndex::ControlPlaneRouting as u8));
                }
                _ => {}
            },
            OutboundConstraint::Group => {}
        }
        let slot = self.active_routing_plan.read().plan.group_index(name);
        match (
            slot,
            manager.group(name).is_some() || is_s1_bare_node_in_manager(manager, name),
        ) {
            (Some(index), true) => Ok(index),
            (None, false) if matches!(constraint, OutboundConstraint::Any) => {
                Ok(OutboundIndex::ControlPlaneRouting as u8)
            }
            _ => anyhow::bail!("UDP selection has no committed group owner"),
        }
    }
}
