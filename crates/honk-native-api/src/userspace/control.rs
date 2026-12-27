//! Changes to the running engine that leave its configuration file alone.

use std::collections::HashMap;

use super::*;
use axum::body::Bytes;
use axum::extract::{Path, Query};
use honk_config::group::GroupPolicy;
use honk_config::node::Node;
use honk_core::box_runtime::SubscriptionRefreshComponent;
use honk_core::connection_tracker::CloseOutcome;
use honk_group::alive::{IpVersion, ProbeDomain};
use honk_group::group::{SelectorError, SelectorNetworks};
use honk_group::urltest::urltest_group_with_feedback;
use serde::Deserialize;

/// The node with this id or name.
pub(super) fn find_node<'a>(config: &'a Config, id: &str) -> Option<&'a Node> {
    let by_id = Uuid::parse_str(id)
        .ok()
        .and_then(|id| config.nodes().find(|node| node.id == id));
    by_id.or_else(|| config.nodes().find(|node| node.name == id))
}

#[derive(Deserialize)]
struct ModeBody {
    mode: String,
}

pub(super) async fn set_mode(State(engine): State<Arc<Engine>>, raw: Bytes) -> Reply {
    let ModeBody { mode } = body(&raw)?;
    if !engine.userspace.set_mode(&mode) {
        let modes = engine.userspace.mode_state().read().modes().join(", ");
        return Err(refuse(
            StatusCode::UNPROCESSABLE_ENTITY,
            &format!("unknown mode; the modes are {modes}"),
        ));
    }
    let mode = engine.userspace.mode_state().read().mode.clone();
    Ok(Json(json!({ "mode": mode })))
}

fn select(
    engine: &Engine,
    group: &str,
    member: &str,
    networks: SelectorNetworks,
) -> Result<(), Refusal> {
    engine
        .userspace
        .groups()
        .set_selector_choice(group, member, networks)
        .map(drop)
        .map_err(|error| {
            let status = match error {
                SelectorError::GroupNotFound => StatusCode::NOT_FOUND,
                _ => StatusCode::BAD_REQUEST,
            };
            refuse(status, &error.to_string())
        })
}

#[derive(Deserialize)]
struct SelectBody {
    node: String,
}

pub(super) async fn select_node(
    State(engine): State<Arc<Engine>>,
    Path(name): Path<String>,
    raw: Bytes,
) -> Result<StatusCode, Refusal> {
    let SelectBody { node } = body(&raw)?;
    select(&engine, &name, &node, SelectorNetworks::Both)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Networks {
    #[default]
    Both,
    Tcp,
    Udp,
}

#[derive(Deserialize)]
struct SelectionBody {
    member_id: String,
    #[serde(default)]
    network: Networks,
}

pub(super) async fn select_member(
    State(engine): State<Arc<Engine>>,
    Path(name): Path<String>,
    raw: Bytes,
) -> Reply {
    let SelectionBody { member_id, network } = body(&raw)?;
    let config = engine.userspace.config();
    let member = Uuid::parse_str(&member_id)
        .ok()
        .and_then(|_| find_node(&config, &member_id))
        .map_or(member_id.as_str(), |node| node.name.as_str());
    let networks = match network {
        Networks::Both => SelectorNetworks::Both,
        Networks::Tcp => SelectorNetworks::Tcp,
        Networks::Udp => SelectorNetworks::Udp,
    };
    select(&engine, &name, member, networks)?;
    Ok(Json(json!({ "group_id": name, "selected": member })))
}

pub(super) async fn close_connection(
    State(engine): State<Arc<Engine>>,
    Path(id): Path<String>,
) -> Result<StatusCode, Refusal> {
    match engine.userspace.connection_tracker().close_id(&id).await {
        CloseOutcome::Closed | CloseOutcome::Gone => Ok(StatusCode::NO_CONTENT),
        CloseOutcome::NotClosable => {
            Err(refuse(StatusCode::CONFLICT, "connection is not closable"))
        }
        CloseOutcome::Failed => Err(refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "connection close was not confirmed",
        )),
    }
}

pub(super) async fn close_connections(
    State(engine): State<Arc<Engine>>,
    Query(params): Query<HashMap<String, String>>,
) -> Reply {
    if params.len() != 1 || params.get("all").map(String::as_str) != Some("true") {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "closing every connection needs all=true",
        ));
    }
    let tracker = engine.userspace.connection_tracker();
    match tracker.close_matching(None, None, usize::MAX).await {
        Ok(summary) if !summary.failed => Ok(Json(
            json!({ "closed": summary.closed, "skipped": summary.skipped }),
        )),
        _ => Err(refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "not every connection close was confirmed",
        )),
    }
}

pub(super) async fn refresh_provider(
    State(engine): State<Arc<Engine>>,
    Path(name): Path<String>,
) -> Reply {
    let subscriptions = engine.userspace.subscriptions();
    if !subscriptions.iter().any(|known| known.name == name) {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "no enabled provider has this name",
        ));
    }
    let count = SubscriptionRefreshComponent::refresh_named(&engine.userspace, &name)
        .await
        .map_err(|error| {
            // The error may quote the URL, which carries the subscription's token.
            tracing::warn!(subscription = %name, %error, "subscription refresh failed");
            refuse(
                StatusCode::BAD_GATEWAY,
                "the provider could not be refreshed and keeps its nodes; the log has the cause",
            )
        })?;
    Ok(Json(json!({ "provider_id": name, "node_count": count })))
}

pub(super) async fn refresh_rule_set(
    State(engine): State<Arc<Engine>>,
    Path(tag): Path<String>,
) -> Reply {
    let config = engine.userspace.config();
    if !config.routing.rule_set.iter().any(|rs| rs.tag == tag) {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            &format!("rule_set '{tag}' not found"),
        ));
    }
    match honk_provider::rule_set_remote::refresh_remote_rule_set(&config, &tag).await {
        Ok(refreshed) => Ok(Json(json!({ "tag": tag, "refreshed": refreshed }))),
        Err(error) => Err(refuse(
            StatusCode::BAD_GATEWAY,
            &format!("rule_set refresh failed: {error}"),
        )),
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Target {
    Group { group_id: String },
    Node { node_id: String },
}

/// Fields that only choose among the probes of the gateway engine are ignored.
#[derive(Deserialize)]
struct ProbeBody {
    target: Target,
    #[serde(default)]
    kind: Option<String>,
}

pub(super) async fn probe(State(engine): State<Arc<Engine>>, raw: Bytes) -> Reply {
    let ProbeBody { target, kind } = body(&raw)?;
    if kind.is_some_and(|kind| kind != "http") {
        return Err(refuse(
            StatusCode::UNPROCESSABLE_ENTITY,
            "this engine probes with kind http only",
        ));
    }
    let (config, manager, runtimes) = engine.userspace.outbound_view();
    let (members, group) = match target {
        Target::Group { group_id } => {
            if manager.get_group_policy(&group_id).is_none() {
                return Err(refuse(StatusCode::NOT_FOUND, "group not found"));
            }
            (manager.delay_test_members(&group_id), Some(group_id))
        }
        Target::Node { node_id } => {
            let node = find_node(&config, &node_id)
                .ok_or_else(|| refuse(StatusCode::NOT_FOUND, "node not found"))?;
            (vec![(node.name.clone(), node.clone())], None)
        }
    };
    let url = group
        .as_ref()
        .and_then(|name| manager.group(name)?.check_url.clone())
        .unwrap_or_default();
    let alive = Arc::clone(engine.userspace.alive_set());
    let registry = Arc::clone(engine.userspace.proxy_registry());
    let results = engine
        .userspace
        .alive_set()
        .run_external_probe(move |cancel| async move {
            let leaves: Vec<_> = members
                .iter()
                .map(|(_, node)| (node, alive.probe_ticket(node.id)))
                .collect();
            let published = Arc::new(parking_lot::RwLock::new(Arc::clone(&runtimes)));
            let measured = urltest_group_with_feedback(
                &leaves,
                &runtimes,
                &published,
                &registry,
                &alive,
                &url,
                Duration::ZERO,
                Arc::clone(&manager),
                cancel,
            )
            .await;
            if let Some(name) = &group
                && manager.get_group_policy(name) == Some(GroupPolicy::URLTest)
            {
                // Moves the group to the member that is fastest now.
                let _ = manager.select_node_for_domain(name, ProbeDomain::Tcp, IpVersion::V4);
            }
            members
                .iter()
                .map(|(member, node)| {
                    let result = measured.iter().find(|(name, _)| *name == node.name);
                    let latency = result.and_then(|(_, result)| result.as_ref().ok());
                    let error = match result {
                        Some((_, Ok(_))) => None,
                        Some((_, Err(error))) => Some(error.to_string()),
                        None => Some("not measured".to_owned()),
                    };
                    json!({
                        "member": member,
                        "node_id": node.id,
                        "latency_ms": latency.map(|latency| latency.as_secs_f64() * 1000.0),
                        "error": error,
                    })
                })
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|error| refuse(StatusCode::SERVICE_UNAVAILABLE, &error.to_string()))?;
    Ok(Json(json!({
        "kind": "http",
        "observed_at": timestamp(SystemTime::now()),
        "results": results,
    })))
}

pub(super) async fn get_mode(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let snapshot = engine.userspace.mode_state().read().clone();
    Json(json!({
        "observed_at": timestamp(SystemTime::now()),
        "mode": snapshot.mode,
        "mode_list": snapshot.modes(),
    }))
}

pub(super) async fn geodata(State(engine): State<Arc<Engine>>) -> Json<Value> {
    Json(crate::geodata::assets(&engine.userspace.config()))
}

pub(super) async fn geodata_update(State(engine): State<Arc<Engine>>) -> Json<Value> {
    Json(crate::geodata::update(&engine.userspace.config()).await)
}
