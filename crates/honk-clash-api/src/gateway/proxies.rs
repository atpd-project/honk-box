use super::{ClashState, error_response};
use crate::proxies::{
    DelayContext, DelayQuery, GroupDelayView, build_group_proxy_info, build_node_proxy_info,
    group_delay, health_probe_error, proxy_delay,
};
use axum::{
    extract::{FromRef, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use bytes::Bytes;
use honk_config::Config;
use std::sync::Arc;

/// Build the synthetic GLOBAL selector from concrete configured groups and
/// nodes. Every `all` member resolves to a top-level proxy document.
fn build_global_proxy_info(config: &Config, global_selection: &str) -> serde_json::Value {
    let mut all: Vec<String> = Vec::new();
    let mut push_unique = |name: &str| {
        if name != "Direct" && name != "Block" && !all.iter().any(|n| n == name) {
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

/// GET /group — list all configured proxy groups (sing-box/mihomo parity).
pub(super) async fn get_groups(State(s): State<Arc<ClashState>>) -> Json<serde_json::Value> {
    let config = s.config.read().await;
    let group_manager = s.group_manager.read().clone();
    let proxies: Vec<serde_json::Value> = config
        .groups()
        .map(|group| build_group_proxy_info(group, &group_manager, &s.alive_set))
        .collect();
    Json(serde_json::json!({ "proxies": proxies }))
}

/// GET /group/{name} — inspect one proxy group (sing-box/mihomo parity).
pub(super) async fn get_group(
    State(s): State<Arc<ClashState>>,
    Path(name): Path<String>,
) -> Response {
    let config = s.config.read().await;
    let group_manager = s.group_manager.read().clone();
    if let Some(group) = config.groups().find(|g| g.name == name) {
        return Json(build_group_proxy_info(group, &group_manager, &s.alive_set)).into_response();
    }
    error_response(StatusCode::NOT_FOUND, "group not found")
}

pub(super) async fn get_proxies(State(s): State<Arc<ClashState>>) -> Json<serde_json::Value> {
    let config = s.config.read().await;
    let global_selection = s.mode_state.read().global_selection().to_owned();
    let group_manager = s.group_manager.read().clone();
    let mut proxies = serde_json::Map::new();

    // Emit every node as a top-level proxy — including group members. Clash
    // dashboards resolve group members through these entries to display node
    // names and per-node delay history (real Clash behaves the same way).
    let registry = s.runtime_registry.read();
    let nodes = config.nodes_vec();
    for node in &nodes {
        proxies.insert(
            node.name.clone(),
            build_node_proxy_info(node, &nodes, &s.alive_set, &registry),
        );
    }
    drop(registry);

    for group in config.groups() {
        proxies.insert(
            group.name.clone(),
            build_group_proxy_info(group, &group_manager, &s.alive_set),
        );
    }

    proxies.insert(
        "GLOBAL".to_string(),
        build_global_proxy_info(&config, &global_selection),
    );

    Json(serde_json::json!({"proxies": proxies}))
}

pub(super) async fn get_proxy(
    State(s): State<Arc<ClashState>>,
    Path(name): Path<String>,
) -> Response {
    let config = s.config.read().await;
    let group_manager = s.group_manager.read().clone();

    if name == "GLOBAL" {
        let global_selection = s.mode_state.read().global_selection().to_owned();
        return Json(build_global_proxy_info(&config, &global_selection)).into_response();
    }

    if let Some(group) = config.groups().find(|g| g.name == name) {
        return Json(build_group_proxy_info(group, &group_manager, &s.alive_set)).into_response();
    }

    if let Some(node) = config.nodes().find(|n| n.name == name) {
        let nodes = config.nodes_vec();
        return Json(build_node_proxy_info(
            node,
            &nodes,
            &s.alive_set,
            &s.runtime_registry.read(),
        ))
        .into_response();
    }

    error_response(StatusCode::NOT_FOUND, "proxy not found")
}

/// Body for `/proxies/{name}` PUT: `{"name": "target_node"}`.
#[derive(Debug, serde::Deserialize)]
struct PutProxyBody {
    name: String,
}

pub(super) async fn put_proxy(
    State(s): State<Arc<ClashState>>,
    Path(group_name): Path<String>,
    body: Bytes,
) -> Response {
    // Dashboards (metacubexd/zashboard) PUT the selection without a JSON
    // Content-Type; accept any content type (mihomo parity) and fail only
    // on a genuinely malformed body.
    let body: PutProxyBody = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(e) => return error_response(StatusCode::BAD_REQUEST, &format!("invalid body: {e}")),
    };
    // GLOBAL is a synthetic selector backed by the shared mode state.
    if group_name == "GLOBAL" {
        if let Some(engine) = &s.engine {
            return match engine.set_clash_global_selection(body.name).await {
                Ok(_) => StatusCode::NO_CONTENT.into_response(),
                Err(honk_core::mode::ModeMutationError::Unsupported(_)) => {
                    error_response(StatusCode::BAD_REQUEST, "unknown proxy name")
                }
                Err(_) => error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "GLOBAL selection transition could not be confirmed",
                ),
            };
        }
        #[cfg(all(unix, feature = "ebpf"))]
        {
            let is_native = s
                .datapath_flags
                .as_ref()
                .is_some_and(|flags| flags.snapshot().is_native());
            if !is_native {
                let config = s.config.read().await;
                let valid = config.groups().any(|g| g.name == body.name)
                    || config.nodes().any(|n| n.name == body.name);
                drop(config);
                if !valid {
                    return error_response(StatusCode::BAD_REQUEST, "unknown proxy name");
                }
            }
            if let Some(control) = &s.control {
                return match control
                    .mode(honk_core::engine::ModeRequest::ClashSelection(body.name))
                    .await
                {
                    Ok(_) => StatusCode::NO_CONTENT.into_response(),
                    Err(honk_core::engine::ControlError::Unsupported) => {
                        error_response(StatusCode::BAD_REQUEST, "unknown proxy name")
                    }
                    Err(_) => error_response(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "GLOBAL selection transition could not be confirmed",
                    ),
                };
            }
            if is_native {
                return error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "control owner is unavailable",
                );
            }
            if let Some(datapath_flags) = &s.datapath_flags {
                if let Err(error) = datapath_flags.set_global_selection(body.name.clone()).await {
                    tracing::error!(
                        %error,
                        selection = %body.name,
                        "failed to update GLOBAL selection"
                    );
                    return error_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "failed to update GLOBAL selection",
                    );
                }
                return StatusCode::NO_CONTENT.into_response();
            }
        }
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "control owner is unavailable",
        );
    }

    let select_res = if let Some(engine) = &s.engine {
        engine
            .apply_selector(honk_core::engine::SelectionRequest::Name {
                group: group_name,
                member: body.name,
            })
            .await
    } else {
        #[cfg(all(unix, feature = "ebpf"))]
        if let Some(control) = &s.control {
            control
                .select(honk_core::engine::SelectionRequest::Name {
                    group: group_name,
                    member: body.name,
                })
                .await
        } else {
            Err(honk_core::engine::ControlError::Unavailable)
        }
        #[cfg(not(all(unix, feature = "ebpf")))]
        Err(honk_core::engine::ControlError::Unavailable)
    };
    match select_res {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(honk_core::engine::ControlError::NotFound) => {
            error_response(StatusCode::NOT_FOUND, "group not found")
        }
        Err(honk_core::engine::ControlError::Unsupported) => {
            error_response(StatusCode::BAD_REQUEST, "selection is unsupported")
        }
        Err(_) => error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "selection transition could not be confirmed",
        ),
    }
}

/// GET /proxies/{name}/delay — live latency measurement (HEAD request
/// through the node / group members). Successful scalar measurements of an
/// unregistered ordinary leaf are display-only. Errors return 503.
pub(super) async fn get_proxy_delay(
    State(s): State<Arc<ClashState>>,
    Path(name): Path<String>,
    Query(query): Query<DelayQuery>,
) -> Response {
    let owner = Arc::clone(&s.alive_set);
    owner
        .run_external_probe(move |cancel| async move {
            let config = s.config.read().await;
            proxy_delay(DelayContext::from_ref(&s), config, name, query, cancel).await
        })
        .await
        .unwrap_or_else(health_probe_error)
}

/// GET /group/{name}/delay — clash-meta group delay test: measures every
/// member concurrently and returns `{"<memberTag>": ms, ...}`; failed
/// members are omitted (sing-box api_meta_group.go semantics). Nested
/// sub-groups are measured through their representative leaf and reported
/// under their own tag.
pub(super) async fn get_group_delay(
    State(s): State<Arc<ClashState>>,
    Path(name): Path<String>,
    Query(query): Query<DelayQuery>,
) -> Response {
    let owner = Arc::clone(&s.alive_set);
    owner
        .run_external_probe(move |cancel| async move {
            let config = s.config.read().await;
            let context = DelayContext::from_ref(&s);
            group_delay(
                &context,
                config,
                &name,
                &query,
                cancel,
                GroupDelayView::Members,
            )
            .await
        })
        .await
        .unwrap_or_else(health_probe_error)
}

pub(super) async fn get_rules(State(s): State<Arc<ClashState>>) -> Json<serde_json::Value> {
    let config = s.config.read().await;
    let rules = config
        .routing
        .rules
        .iter()
        .map(|rule| {
            let display = config.routing.clash_rule_display(rule);
            serde_json::json!({
                "type": display.rule_type(),
                "payload": display.payload(),
                "proxy": rule.outbound.as_str(),
            })
        })
        .collect::<Vec<_>>();

    Json(serde_json::json!({"rules": rules}))
}
