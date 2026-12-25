//! What a configuration must pass before a reload replaces the running one.

use honk_config::routing::RoutingOutbound;
use honk_config::subscription::Subscription;
use honk_config::{Config, DetailedConfigError};

use super::Sources;

/// Applies the validation of `honk-box check` to `cfg`. `merged` is `cfg` with the
/// nodes that the subscriptions of `running` delivered so far.
pub(super) fn check(cfg: &Config, merged: &Config, running: &Sources) -> anyhow::Result<()> {
    // A subscription that is new, changed or not fetched yet may still define a name.
    let unchanged = |sub: &Subscription| {
        running.config.subscriptions.iter().any(|old| {
            // Each load gives a subscription a new id and creation time.
            let mut new = sub.clone();
            (new.id, new.created_at) = (old.id, old.created_at);
            new == *old
        })
    };
    let awaiting = cfg
        .subscriptions
        .iter()
        .any(|sub| sub.enabled && !(running.subscribed.contains_key(&sub.name) && unchanged(sub)));
    if !awaiting {
        check_route_outbounds(merged)?;
    }
    // `check` lets routing name only groups, as the gateway needs. This engine also
    // routes to nodes and endpoints, so its own check above covers routing.
    let mut cfg = cfg.clone();
    for rule in &mut cfg.routing.rules {
        rule.outbound = RoutingOutbound::Simple("direct".into());
    }
    cfg.routing.default_outbound = "direct".into();
    if let Some(warning) = cfg
        .check_references()
        .map_err(DetailedConfigError::into_legacy)?
    {
        tracing::warn!(code = warning.code, setting = %warning.setting, "{}", warning.message);
    }
    Ok(())
}

/// Fails if a routing setting names no outbound, group or endpoint of `cfg`.
fn check_route_outbounds(cfg: &Config) -> anyhow::Result<()> {
    let rules = cfg.routing.rules.iter().enumerate().map(|(index, rule)| {
        let setting = format!("route.rules[{}].outbound", index + 1);
        (setting, rule.outbound.as_str())
    });
    let last = cfg.routing.default_outbound.as_str();
    for (setting, name) in rules.chain([("route.final".to_owned(), last)]) {
        let name = name.trim();
        let declared = ["", "direct", "must_direct", "block"]
            .iter()
            .any(|builtin| name.eq_ignore_ascii_case(builtin))
            || cfg.nodes().any(|node| node.name == name)
            || cfg.groups().any(|group| group.name == name)
            || cfg.endpoints.iter().any(|endpoint| endpoint.tag() == name);
        anyhow::ensure!(
            declared,
            "{setting} '{name}' references an undeclared outbound, group, or endpoint"
        );
    }
    Ok(())
}
