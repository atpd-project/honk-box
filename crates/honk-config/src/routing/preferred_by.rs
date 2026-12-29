//! `preferred_by` route conditions: the addresses a VPN endpoint carries.

use super::{LogicalMode, RoutingCondition};
use crate::Config;
use crate::endpoint::EndpointConfig;

/// The ranges every tailnet assigns its nodes from.
const TAILNET: [&str; 2] = ["100.64.0.0/10", "fd7a:115c:a1e0::/48"];

/// Rewrites `preferred_by` to the addresses of the endpoints it names, so the
/// router and the eBPF policy need no notion of it. A name whose addresses the
/// configuration does not tell stays in place for validation to refuse.
pub(crate) fn resolve(config: &mut Config) {
    let endpoints = &config.endpoints;
    let addresses = |names: &[String]| {
        let mut addresses = Vec::new();
        for name in names {
            let carried = endpoints
                .iter()
                .find_map(|endpoint| carried_addresses(endpoint, name))?;
            addresses.extend(carried);
        }
        Some(addresses)
    };
    let routing = &mut config.routing;
    for rule in &mut routing.rules {
        resolve_condition(&mut rule.condition, &addresses);
    }
    for rule in &mut routing.sniff_rules {
        resolve_condition(&mut rule.condition, &addresses);
    }
}

fn resolve_condition(
    condition: &mut RoutingCondition,
    addresses: &impl Fn(&[String]) -> Option<Vec<String>>,
) {
    for child in &mut condition.logical_rules {
        resolve_condition(child, addresses);
    }
    if condition.preferred_by.is_empty() {
        return;
    }
    let Some(addresses) = addresses(&condition.preferred_by) else {
        return;
    };
    condition.preferred_by.clear();
    if condition.ip.is_empty() {
        condition.ip = addresses;
        return;
    }
    // Both address lists must match, and one list only holds alternatives.
    let invert = std::mem::take(&mut condition.invert);
    let own = std::mem::take(condition);
    *condition = RoutingCondition {
        logical_mode: Some(LogicalMode::And),
        logical_rules: vec![
            own,
            RoutingCondition {
                ip: addresses,
                ..RoutingCondition::default()
            },
        ],
        invert,
        ..RoutingCondition::default()
    };
}

fn carried_addresses(endpoint: &EndpointConfig, name: &str) -> Option<Vec<String>> {
    let addresses: Vec<String> = match endpoint {
        EndpointConfig::WireGuard(wireguard) if wireguard.tag == name => wireguard
            .peers
            .iter()
            .flat_map(|peer| peer.allowed_ips.iter().cloned())
            .collect(),
        EndpointConfig::Tailscale(tailscale)
            if tailscale.name == name && !tailscale.accept_routes =>
        {
            TAILNET.map(str::to_owned).into()
        }
        _ => return None,
    };
    (!addresses.is_empty()).then_some(addresses)
}
