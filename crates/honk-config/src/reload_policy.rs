//! What a reload changes for flows that are already open, for the gateway and userspace.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::Config;
use crate::node::Group;

/// The log file the process opened at startup and the CLI override, which
/// takes precedence over any candidate's `global.log_file`.
#[derive(Clone, Debug, Default)]
pub struct LogFiles {
    pub cli_override: Option<PathBuf>,
    pub effective: Option<PathBuf>,
}

/// Settings this process turned off at startup because the host cannot honour
/// them. Reload candidates get the same downgrade, so a value the process could
/// never apply neither reads as a restart-only change nor reaches the active
/// configuration.
#[derive(Clone, Debug, Default)]
pub struct StartupDowngrades {
    nfqueue: Arc<AtomicBool>,
    userspace_only: Arc<AtomicBool>,
}

impl StartupDowngrades {
    pub fn record_nfqueue_unavailable(&self) {
        self.nfqueue.store(true, Ordering::Relaxed);
    }

    /// The process started without an `ebpf` inbound, so it has no datapath to give one.
    pub fn record_userspace_only(&self) {
        self.userspace_only.store(true, Ordering::Relaxed);
    }

    pub fn userspace_only(&self) -> bool {
        self.userspace_only.load(Ordering::Relaxed)
    }

    pub fn nfqueue_unavailable(&self) -> bool {
        self.nfqueue.load(Ordering::Relaxed)
    }

    pub fn apply(&self, config: &mut Config) {
        if self.nfqueue_unavailable()
            && let Some(ebpf) = config
                .inbounds
                .iter_mut()
                .find_map(crate::inbound::InboundConfig::as_ebpf_mut)
        {
            ebpf.nfqueue_enable = false;
        }
    }
}

/// A restart-only setting that differs, with a safe message naming it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestartField {
    pub path: &'static str,
    pub message: &'static str,
}

fn non_control_services(cfg: &Config) -> Vec<&crate::experimental::SystemServiceConfig> {
    cfg.services
        .iter()
        .filter(|svc| {
            !matches!(
                svc,
                crate::experimental::SystemServiceConfig::Api(_)
                    | crate::experimental::SystemServiceConfig::Mcp(_)
            )
        })
        .collect()
}

/// Process-scoped settings shared by both the Unix gateway and standalone engines:
/// `inbounds.tun`, `certificate_providers`, non-`api`/non-`mcp` `services`, and `tailscale`.
pub fn shared_restart_required_fields(current: &Config, candidate: &Config) -> Vec<RestartField> {
    let mut changed = Vec::new();
    fn tuns(cfg: &Config) -> Vec<&crate::inbound::TunInboundConfig> {
        cfg.inbounds
            .iter()
            .filter_map(crate::inbound::InboundConfig::as_tun)
            .collect()
    }
    if tuns(current) != tuns(candidate) {
        changed.push(RestartField {
            path: "inbounds.tun",
            message: "Changing inbounds.tun requires restarting honk",
        });
    }
    if current.certificate_providers != candidate.certificate_providers {
        changed.push(RestartField {
            path: "certificate_providers",
            message: "Changing certificate_providers requires restarting honk",
        });
    }
    if non_control_services(current) != non_control_services(candidate) {
        changed.push(RestartField {
            path: "services",
            message: "Changing services requires restarting honk",
        });
    }
    if current.tailscales().ne(candidate.tailscales()) {
        changed.push(RestartField {
            path: "tailscale",
            message: "Changing tailscale requires restarting honk",
        });
    }
    changed
}

/// Unified cross-platform restart-required check for callers outside the Unix gateway
/// datapath policy (`control::reload::restart_required_fields`).
pub fn restart_required_fields(current: &Config, candidate: &Config) -> Vec<RestartField> {
    let mut changed = shared_restart_required_fields(current, candidate);
    let old_ebpfs: Vec<_> = current
        .inbounds
        .iter()
        .filter_map(crate::inbound::InboundConfig::as_ebpf)
        .collect();
    let new_ebpfs: Vec<_> = candidate
        .inbounds
        .iter()
        .filter_map(crate::inbound::InboundConfig::as_ebpf)
        .collect();
    let ebpf_changed = old_ebpfs.len() != new_ebpfs.len()
        || old_ebpfs.len() > 1
        || old_ebpfs
            .iter()
            .zip(new_ebpfs.iter())
            .any(|(a, b)| !a.structural_eq(b));
    if ebpf_changed {
        changed.push(RestartField {
            path: "inbounds.ebpf",
            message: "Changing ebpf inbounds requires restarting honk",
        });
    }
    changed
}

/// Gives groups of `candidate` the ids they have in `current`, and keeps parse times.
pub fn normalize_reload_metadata(current: &Config, candidate: &mut Config) {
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
    let current_groups: Vec<&crate::group::Group> = current.groups().collect();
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
pub fn groups_changed(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_required_fields_detects_ebpf_inbound_modifications() {
        let mut current = Config::default();
        current.ebpf_inbound_mut().tproxy_port = 12345;
        let unchanged = current.clone();
        assert!(restart_required_fields(&current, &unchanged).is_empty());

        let mut modified = current.clone();
        modified.ebpf_inbound_mut().tproxy_port = 23456;
        let paths: Vec<_> = restart_required_fields(&current, &modified)
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(paths, vec!["inbounds.ebpf"]);

        let mut added = Config::default();
        added.ebpf_inbound_mut().lan_interface = vec!["eth0".into()];
        let add_paths: Vec<_> = restart_required_fields(&Config::default(), &added)
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(add_paths, vec!["inbounds.ebpf"]);
    }

    #[test]
    fn structural_eq_and_reload_policy_cover_all_ebpf_fields() {
        let base = crate::inbound::EbpfInboundConfig::default();
        let mut dial_only = base.clone();
        dial_only.dial_mode = "ip".into();
        assert!(base.structural_eq(&dial_only));

        let mut base_cfg = Config::default();
        base_cfg
            .inbounds
            .push(crate::inbound::InboundConfig::from_ebpf(
                "ebpf-in".into(),
                base.clone(),
            ));
        let mut dial_cfg = base_cfg.clone();
        dial_cfg.ebpf_inbound_mut().dial_mode = "ip".into();
        assert!(restart_required_fields(&base_cfg, &dial_cfg).is_empty());

        type EbpfMutator = fn(&mut crate::inbound::EbpfInboundConfig);
        let mutations: &[(&str, EbpfMutator)] = &[
            ("tag", |c| c.tag = "ebpf-alt".into()),
            ("tproxy_port", |c| c.tproxy_port += 1),
            ("tproxy_mark", |c| c.tproxy_mark += 1),
            ("routing_mark", |c| c.routing_mark = 0x200),
            ("bypass_mark", |c| c.bypass_mark = vec!["0x400".into()]),
            ("disable_waiting_network", |c| {
                c.disable_waiting_network = !c.disable_waiting_network
            }),
            ("lan_interface", |c| c.lan_interface = vec!["eth0".into()]),
            ("wan_interface", |c| c.wan_interface = vec!["eth1".into()]),
            ("auto_config_kernel_parameter", |c| {
                c.auto_config_kernel_parameter = !c.auto_config_kernel_parameter
            }),
            ("nfqueue_enable", |c| c.nfqueue_enable = !c.nfqueue_enable),
            ("vpn_server_bypass", |c| c.vpn_server_bypass.enabled = true),
        ];
        for (name, mutate) in mutations {
            let mut next = base.clone();
            mutate(&mut next);
            assert!(
                !base.structural_eq(&next),
                "structural_eq must detect change to {name}"
            );
            let mut next_cfg = Config::default();
            next_cfg
                .inbounds
                .push(crate::inbound::InboundConfig::from_ebpf(
                    next.effective_tag().to_owned(),
                    next,
                ));
            let paths: Vec<_> = restart_required_fields(&base_cfg, &next_cfg)
                .into_iter()
                .map(|f| f.path)
                .collect();
            assert_eq!(paths, vec!["inbounds.ebpf"], "field {name}");
        }

        // Adding or removing an all-default ebpf inbound must require restart.
        let empty_cfg = Config::default();
        let add_paths: Vec<_> = restart_required_fields(&empty_cfg, &base_cfg)
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(add_paths, vec!["inbounds.ebpf"]);
        let remove_paths: Vec<_> = restart_required_fields(&base_cfg, &empty_cfg)
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(remove_paths, vec!["inbounds.ebpf"]);
    }
}
