use super::{ClashState, doh, error_response};
use crate::proxies::{build_rule_provider_info, proxy_providers, rule_providers};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use std::sync::Arc;

/// Query params for `/dns/query`: `?name=<domain>&type=<A|AAAA|...>`.
#[derive(Debug, serde::Deserialize)]
pub(super) struct DnsQueryParams {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, rename = "type")]
    qtype: Option<String>,
}

/// GET /dns/query — resolve a name through the control plane's DNS
/// forwarder and return a DoH-style JSON document:
/// `{"Status":0,"Question":[...],"Answer":[{"name","type","TTL","data"}]}`.
/// NXDOMAIN maps to Status 3, upstream failures to Status 2 (SERVFAIL);
/// a missing `name` is a 400.
pub(super) async fn get_dns_query(
    State(s): State<Arc<ClashState>>,
    Query(q): Query<DnsQueryParams>,
) -> Response {
    let Some(name) = q.name.filter(|n| !n.trim().is_empty()) else {
        return error_response(StatusCode::BAD_REQUEST, "missing name parameter");
    };
    let name = name.trim().trim_end_matches('.').to_string();
    let qtype = match q.qtype.as_deref() {
        None => 1, // default: A
        Some(t) => match doh::parse_qtype(t) {
            Some(v) => v,
            None => {
                return error_response(StatusCode::BAD_REQUEST, "invalid type parameter");
            }
        },
    };

    let query = honk_dns::forwarder::build_dns_query(&name, qtype);
    let result = s
        .dns_service
        .resolve(&query, honk_dns::query::IngressProfile::Api)
        .await;
    match result {
        Ok(resp) => Json(doh::response_json(&name, qtype, &resp)).into_response(),
        // Upstream error or negative-cache hit: report SERVFAIL-style.
        Err(e) => {
            tracing::debug!("/dns/query {} type {} failed: {:#}", name, qtype, e);
            Json(serde_json::json!({
                "Status": 2,
                "Question": [{"name": name, "type": qtype}],
                "Answer": [],
            }))
            .into_response()
        }
    }
}

pub(super) async fn flush_dns(State(s): State<Arc<ClashState>>) -> StatusCode {
    match s.dns_service.flush_cache().await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => {
            let Some(db) = s.cache_db.clone() else {
                return StatusCode::NO_CONTENT;
            };
            match tokio::task::spawn_blocking(move || db.flush_dns()).await {
                Ok(Ok(())) => StatusCode::NO_CONTENT,
                _ => StatusCode::SERVICE_UNAVAILABLE,
            }
        }
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

pub(super) async fn get_proxy_providers(
    State(s): State<Arc<ClashState>>,
) -> Json<serde_json::Value> {
    let config = s.config.read().await;
    let gm = s.group_manager.read().clone();
    let registry = s.runtime_registry.read();
    Json(proxy_providers(&config, &gm, &s.alive_set, &registry))
}

pub(super) async fn get_rule_providers(
    State(state): State<Arc<ClashState>>,
) -> Json<serde_json::Value> {
    let config = state.config.read().await;
    Json(rule_providers(&config))
}

pub(super) async fn get_rule_provider(
    State(state): State<Arc<ClashState>>,
    Path(name): Path<String>,
) -> Response {
    let cfg = state.config.read().await;
    if let Some(rs) = cfg.routing.rule_set.iter().find(|rs| rs.tag == name) {
        return Json(build_rule_provider_info(rs)).into_response();
    }
    error_response(StatusCode::NOT_FOUND, "rule provider not found")
}

pub(super) async fn refresh_rule_provider(
    State(state): State<Arc<ClashState>>,
    Path(name): Path<String>,
) -> Response {
    let cfg = Arc::clone(&*state.config.read().await);
    if !cfg.routing.rule_set.iter().any(|rs| rs.tag == name) {
        return error_response(StatusCode::NOT_FOUND, "rule provider not found");
    }
    match honk_provider::rule_set_remote::refresh_remote_rule_set(&cfg, &name).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => {
            tracing::debug!(provider = %name, error = %err, "rule provider refresh failed");
            error_response(StatusCode::BAD_GATEWAY, "rule provider refresh failed")
        }
    }
}
