//! Proxy, group and provider documents, and delay tests, for both engines.

use std::ops::Deref;
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use honk_config::Config;
use honk_config::group::GroupPolicy;
use honk_config::node::{Group, Node};
use honk_group::alive::{AliveDialerSet, HealthCheckError, IpVersion, ProbeDomain, ProbeTicket};
use honk_group::group::{GroupManager, SelectionNetwork, SharedGroupManager};
use honk_group::urltest::{urltest_group_with_feedback, urltest_node_in_generation_with_feedback};
use honk_outbound::proxy::ProxyRegistry;
use honk_outbound::runtime::{OutboundRuntimeRegistry, SharedRuntimeRegistry};

use crate::{clash_group_type, clash_protocol_type, error_response, score};

/// What a delay test measures with, whichever engine serves it.
#[derive(Clone)]
pub(crate) struct DelayContext {
    pub(crate) alive_set: Arc<AliveDialerSet>,
    pub(crate) group_manager: SharedGroupManager,
    pub(crate) runtime_registry: SharedRuntimeRegistry,
    pub(crate) proxy_registry: Arc<ProxyRegistry>,
}

/// Build a single proxy info object used by zashboard/Metacubexd for a group.
pub(crate) fn build_group_proxy_info(
    group: &Group,
    group_manager: &GroupManager,
    alive_set: &AliveDialerSet,
) -> serde_json::Value {
    let node_names = group_manager.node_names_in_group(&group.name);
    let verification = (group.policy == GroupPolicy::Score)
        .then(|| score::verification(group_manager, &group.name));
    // An explicit Selector choice or an automatic group's pin wins.
    let now = match (
        group.policy,
        group_manager.get_selector_choice(&group.name, SelectionNetwork::Tcp),
    ) {
        (_, Some(choice)) => choice,
        (GroupPolicy::Selector, None) => group
            .default
            .clone()
            .or_else(|| node_names.first().cloned())
            .unwrap_or_default(),
        (GroupPolicy::URLTest, None) => group_manager
            .get_urltest_selection(&group.name)
            .or_else(|| node_names.first().cloned())
            .unwrap_or_default(),
        // Round-robin has no stable selection to display; show the first.
        (GroupPolicy::LoadBalance, None) => node_names.first().cloned().unwrap_or_default(),
        (GroupPolicy::Fallback, None) => group_manager
            .get_fallback_selection(&group.name)
            .or_else(|| node_names.first().cloned())
            .unwrap_or_default(),
        (GroupPolicy::Score, None) => verification
            .as_ref()
            .and_then(|(selected, _)| selected.clone())
            .or_else(|| {
                group_manager.get_score_selection_for_network(&group.name, SelectionNetwork::Tcp)
            })
            .or_else(|| node_names.first().cloned())
            .unwrap_or_default(),
    };

    let mut history: Vec<serde_json::Value> = Vec::new();
    for name in &node_names {
        // Member tags may name sub-groups; only real nodes carry samples.
        let sample = group_manager
            .node_by_name(name)
            .and_then(|n| alive_set.get_last_real_sample(n.id, ProbeDomain::Tcp, IpVersion::V4));
        if let Some((latency, at)) = sample {
            history.push(delay_history_entry(latency.as_millis() as u64, at));
        }
    }

    let mut info = serde_json::json!({
        "name": group.name,
        "type": clash_group_type(group.policy),
        "udp": true,
        "all": node_names,
        "now": now,
        "history": history,
    });
    if let Some((_, verification)) = verification {
        info["scoreVerification"] = verification;
    }
    info
}

/// Build a proxy info object for an individual node.
///
/// Includes the per-node delay history (clash `{time, delay}` shape) so
/// dashboards can render per-node latencies — group members included.
/// `alive` is the TCP health of the address families that have a result,
/// so a single-stack node reads as its one family.
pub(crate) fn build_node_proxy_info(
    node: &Node,
    nodes: &[Node],
    alive: &AliveDialerSet,
    registry: &OutboundRuntimeRegistry,
) -> serde_json::Value {
    let udp = honk_outbound::descriptor::node_carries_udp(node, |id| {
        nodes.iter().find(|candidate| candidate.id == *id)
    });
    let mut info = serde_json::json!({
        "name": node.name,
        "type": clash_protocol_type(node.protocol()),
        "udp": udp,
        "alive": alive.tcp_alive_any_measured(node.id),
        "history": [],
    });
    if let Some((latency, at)) = alive.clash_node_latency(node.id, registry) {
        let ms = latency.as_millis() as u64;
        info["history"] = serde_json::json!([delay_history_entry(ms, at)]);
    }
    info
}

/// A clash-shaped delay history entry: the measurement's own wall-clock
/// time, not the render time (dashboards treat "now" timestamps as fresh).
fn delay_history_entry(ms: u64, at: std::time::SystemTime) -> serde_json::Value {
    serde_json::json!({
        "time": jiff::Timestamp::try_from(at)
            .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
            .to_string(),
        "delay": ms,
    })
}

/// Each group is exposed as a proxy provider holding its members — the
/// minimal provider document dashboards (zashboard/Metacubexd) render. Nested
/// sub-groups appear under their own tag (their representative leaf
/// supplies the delay history), matching the `all` member list.
pub(crate) fn proxy_providers(
    config: &Config,
    gm: &GroupManager,
    alive_set: &AliveDialerSet,
    registry: &OutboundRuntimeRegistry,
) -> serde_json::Value {
    let mut providers = serde_json::Map::new();

    let nodes = config.nodes_vec();
    for group in config.groups() {
        let members = gm.delay_test_members(&group.name);
        // Skip empty groups (e.g. subscription-less groups at startup).
        if members.is_empty() {
            continue;
        }
        let proxies: Vec<serde_json::Value> = members
            .iter()
            .map(|(tag, leaf)| {
                let mut info = build_node_proxy_info(leaf, &nodes, alive_set, registry);
                info["name"] = serde_json::Value::String(tag.clone());
                info
            })
            .collect();
        providers.insert(
            group.name.clone(),
            serde_json::json!({
                "name": group.name,
                "type": "Proxy",
                "vehicleType": "Compatible",
                "updatedAt": null,
                "proxies": proxies,
            }),
        );
    }

    serde_json::json!({"providers": providers})
}

pub(crate) fn build_rule_provider_info(
    rs: &honk_config::routing::RuleSetConfig,
) -> serde_json::Value {
    let vehicle = if rs.kind.eq_ignore_ascii_case("remote") {
        "HTTP"
    } else if rs.kind.eq_ignore_ascii_case("local") {
        "File"
    } else {
        "Inline"
    };
    let updated_at = jiff::Timestamp::now().to_string();
    serde_json::json!({
        "name": rs.tag,
        "type": "Rule",
        "vehicleType": vehicle,
        "behavior": "classical",
        "format": rs.format,
        "ruleCount": rs.rules.len(),
        "updatedAt": updated_at,
    })
}

pub(crate) fn rule_providers(config: &Config) -> serde_json::Value {
    let providers: serde_json::Map<_, _> = config
        .routing
        .rule_set
        .iter()
        .map(|rs| (rs.tag.clone(), build_rule_provider_info(rs)))
        .collect();
    serde_json::json!({"providers": providers})
}

/// Build the synthetic GLOBAL selector from concrete configured groups and
/// nodes. Every `all` member resolves to a top-level proxy document.
pub(crate) fn build_global_proxy_info(
    config: &Config,
    global_selection: &str,
) -> serde_json::Value {
    let mut all: Vec<String> = Vec::new();
    let mut push_unique = |name: &str| {
        if !name.eq_ignore_ascii_case("direct")
            && !name.eq_ignore_ascii_case("block")
            && !all.iter().any(|n| n == name)
        {
            all.push(name.to_string());
        }
    };
    for group in config.groups() {
        push_unique(&group.name);
    }
    for node in config.nodes() {
        push_unique(&node.name);
    }
    let now = all
        .iter()
        .find(|name| name.as_str() == global_selection)
        .or_else(|| all.first())
        .map(String::as_str)
        .unwrap_or("");
    serde_json::json!({
        "name": "GLOBAL",
        "type": "selector",
        "udp": true,
        "all": all,
        "now": now,
        "history": [],
    })
}

/// Build the Clash `/proxies` object map from current config and runtime state.
pub(crate) fn build_proxies_map(
    config: &Config,
    global_selection: &str,
    group_manager: &GroupManager,
    alive_set: &AliveDialerSet,
    runtime_registry: &OutboundRuntimeRegistry,
) -> serde_json::Map<String, serde_json::Value> {
    let mut proxies = serde_json::Map::new();
    let nodes = config.nodes_vec();
    for node in &nodes {
        proxies.insert(
            node.name.clone(),
            build_node_proxy_info(node, &nodes, alive_set, runtime_registry),
        );
    }
    for group in config.groups() {
        proxies.insert(
            group.name.clone(),
            build_group_proxy_info(group, group_manager, alive_set),
        );
    }
    proxies.insert(
        "GLOBAL".to_string(),
        build_global_proxy_info(config, global_selection),
    );
    proxies
}

/// Query params for delay endpoints: `?url=<url>&timeout=<ms>`.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct DelayQuery {
    #[serde(default)]
    url: String,
    #[serde(default)]
    timeout: Option<u64>,
}

/// Maximum delay test timeout (matches sing-box `ParseInt(..., 16)` int16 cap).
const MAX_DELAY_TIMEOUT_MS: u64 = i16::MAX as u64;

impl DelayQuery {
    fn timeout(&self) -> Duration {
        // Zero means "use the urltest default" (the measurement normalizes it).
        self.timeout
            .map(|ms| Duration::from_millis(ms.min(MAX_DELAY_TIMEOUT_MS)))
            .unwrap_or(Duration::ZERO)
    }
}

/// Clamp a measured latency to clash's uint16 delay range.
fn delay_ms(d: Duration) -> u64 {
    (d.as_millis() as u64).min(u16::MAX as u64)
}

pub(crate) fn health_probe_error(error: HealthCheckError) -> Response {
    error_response(StatusCode::SERVICE_UNAVAILABLE, &error.to_string())
}

fn capture_delay_leaves<'a>(
    alive_set: &AliveDialerSet,
    members: &'a [(String, Node)],
) -> Vec<(&'a Node, ProbeTicket)> {
    members
        .iter()
        .map(|(_, leaf)| (leaf, alive_set.probe_ticket(leaf.id)))
        .collect()
}

fn reselect_urltest(s: &DelayContext, captured: &Arc<GroupManager>, name: &str) {
    if captured.get_group_policy(name) != Some(GroupPolicy::URLTest) {
        return;
    }
    // Keep the manager published through selection and its activity update.
    let published = s.group_manager.read();
    if Arc::ptr_eq(&published, captured) {
        let _ = captured.select_node_for_domain(name, ProbeDomain::Tcp, IpVersion::V4);
    }
}

pub(crate) async fn proxy_delay(
    s: DelayContext,
    config: impl Deref<Target = Arc<Config>>,
    name: String,
    query: DelayQuery,
    cancel: honk_group::alive::ProbeCancellation,
) -> Response {
    let found_node = config.nodes().find(|n| n.name == name).cloned();
    if let Some(node) = found_node {
        let (group_manager, generation, ticket) = {
            let manager = s.group_manager.read();
            let (generation, ticket) = s.alive_set.clash_node_ticket(&node, &s.runtime_registry);
            (Arc::clone(&manager), generation, ticket)
        };
        drop(config);
        let Some(entry) = s.proxy_registry.find_for(&node) else {
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "no handler for the node protocol",
            );
        };
        let tcp = Arc::clone(&entry.tcp);
        let warmable = entry.warmable.clone();
        let measured = urltest_node_in_generation_with_feedback(
            &generation,
            &node,
            tcp.as_ref(),
            warmable.as_deref(),
            &query.url,
            query.timeout(),
            &group_manager,
            cancel.clone(),
        )
        .await;
        return match measured {
            Ok(measurement) => {
                s.alive_set.record_urltest_latency(
                    &s.runtime_registry,
                    &generation,
                    &ticket,
                    measurement,
                );
                Json(serde_json::json!({"delay": delay_ms(measurement.latency)})).into_response()
            }
            Err(e) => {
                let msg = e.to_string().to_ascii_lowercase();
                if msg.contains("timed out") || msg.contains("timeout") {
                    error_response(StatusCode::GATEWAY_TIMEOUT, "Gateway Timeout")
                } else {
                    error_response(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "An error occurred in the delay test",
                    )
                }
            }
        };
    }

    group_delay(&s, config, &name, &query, cancel, GroupDelayView::Selected).await
}

pub(crate) enum GroupDelayView {
    Selected,
    Members,
}

pub(crate) async fn group_delay(
    s: &DelayContext,
    config: impl Deref<Target = Arc<Config>>,
    name: &str,
    query: &DelayQuery,
    cancel: honk_group::alive::ProbeCancellation,
    view: GroupDelayView,
) -> Response {
    if !config.groups().any(|group| group.name == name) {
        let reason = match view {
            GroupDelayView::Selected => "proxy not found",
            GroupDelayView::Members => "group not found",
        };
        return error_response(StatusCode::NOT_FOUND, reason);
    }
    let members;
    let (group_manager, generation, leaves) = {
        let manager = s.group_manager.read();
        let registry = s.runtime_registry.read();
        members = manager.delay_test_members(name);
        let leaves = capture_delay_leaves(&s.alive_set, &members);
        (Arc::clone(&manager), Arc::clone(&registry), leaves)
    };
    if members.is_empty() && matches!(view, GroupDelayView::Selected) {
        return error_response(StatusCode::SERVICE_UNAVAILABLE, "group has no members");
    }
    drop(config);
    let results = urltest_group_with_feedback(
        &leaves,
        &generation,
        &s.runtime_registry,
        &s.proxy_registry,
        &s.alive_set,
        &query.url,
        query.timeout(),
        Arc::clone(&group_manager),
        cancel.clone(),
    )
    .await;
    if cancel.is_cancelled() {
        return error_response(StatusCode::SERVICE_UNAVAILABLE, "delay test was cancelled");
    }
    reselect_urltest(s, &group_manager, name);
    if matches!(view, GroupDelayView::Selected) {
        // The selected tag may name a subgroup; the latency belongs to its leaf.
        let current = group_manager
            .get_selector_choice(name, SelectionNetwork::Tcp)
            .or_else(|| group_manager.get_urltest_selection(name))
            .or_else(|| group_manager.get_score_selection_for_network(name, SelectionNetwork::Tcp))
            .or_else(|| members.first().map(|(tag, _)| tag.clone()));
        if let Some(current) = current
            && let Some((_, leaf)) = members.iter().find(|(tag, _)| tag == &current)
            && let Some((_, Ok(latency))) = results.iter().find(|(n, _)| n == &leaf.name)
        {
            return Json(serde_json::json!({"delay": delay_ms(*latency)})).into_response();
        }
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "An error occurred in the delay test",
        );
    }
    let mut delays = serde_json::Map::new();
    for (tag, leaf) in members {
        if let Some((_, Ok(latency))) = results.iter().find(|(n, _)| n == &leaf.name) {
            delays.insert(tag, serde_json::json!(delay_ms(*latency)));
        }
    }
    Json(serde_json::Value::Object(delays)).into_response()
}
