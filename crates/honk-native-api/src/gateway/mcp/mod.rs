//! Built-in MCP Streamable HTTP endpoint (`POST /mcp`) for `honk-core`.
//!
//! Reuses the in-process Native API handlers without extra network hops,
//! external binaries, or duplicated business logic.

mod dispatch;
mod tools;

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, post};
use honk_adapter::mcp_dispatch::{self, ApiRequest, McpApi as _};
use honk_adapter::{is_read_only_mcp_tool, mcp_tools};
use serde_json::{Value, json};

use self::dispatch::Embedded;
use self::tools::list_tools_json;
use super::NativeState;
use super::body;
use super::types::RequestId;

const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";

pub(super) fn route() -> MethodRouter<Arc<NativeState>> {
    post(handle_post)
        .delete(|| async { StatusCode::OK })
        .options(
            |Extension(id): Extension<RequestId>, request: Request| async move {
                super::security::preflight(&request, &["POST", "DELETE"], &id.0)
                    .unwrap_or_else(IntoResponse::into_response)
            },
        )
        .fallback(|| async {
            let mut resp = StatusCode::METHOD_NOT_ALLOWED.into_response();
            resp.headers_mut().insert(
                header::ALLOW,
                HeaderValue::from_static("POST, DELETE, OPTIONS"),
            );
            resp
        })
}

async fn handle_post(
    State(state): State<Arc<NativeState>>,
    Extension(id): Extension<RequestId>,
    request: Request,
) -> Response {
    let anonymous = request
        .extensions()
        .get::<super::security::AnonymousCaller>()
        .is_some();
    let raw = body::buffered(request.into_body()).await;
    let payload: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(err) => {
            return (
                StatusCode::OK,
                Json(json_rpc_error(
                    Value::Null,
                    -32700,
                    &format!("parse error: {err}"),
                )),
            )
                .into_response();
        }
    };

    const MAX_BATCH_SIZE: usize = 16;
    if let Some(batch) = payload.as_array() {
        if batch.len() > MAX_BATCH_SIZE {
            return (
                StatusCode::OK,
                Json(json_rpc_error(
                    Value::Null,
                    -32600,
                    "batch size exceeds maximum of 16 requests",
                )),
            )
                .into_response();
        }
        let mut replies = Vec::with_capacity(batch.len());
        for item in batch {
            if let Some(reply) = handle_rpc(&state, &id, anonymous, item).await {
                replies.push(reply);
            }
        }
        return if replies.is_empty() {
            StatusCode::ACCEPTED.into_response()
        } else {
            (StatusCode::OK, Json(Value::Array(replies))).into_response()
        };
    }

    match handle_rpc(&state, &id, anonymous, &payload).await {
        Some(reply) => (StatusCode::OK, Json(reply)).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

async fn handle_rpc(
    state: &Arc<NativeState>,
    req_id: &RequestId,
    anonymous: bool,
    req: &Value,
) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");

    if id.is_none() || method == "notifications/initialized" || method.starts_with("notifications/")
    {
        return None;
    }
    let id = id.unwrap_or(Value::Null);
    let api = Embedded {
        state: Arc::clone(state),
        id: req_id.clone(),
        anonymous,
    };

    let reply = match method {
        "initialize" => {
            let version = req
                .get("params")
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PROTOCOL_VERSION);
            json_rpc_result(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {
                        "tools": {},
                        "resources": {},
                        "prompts": {}
                    },
                    "serverInfo": {
                        "name": "honk",
                        "version": honk_core::VERSION,
                    }
                }),
            )
        }
        "ping" => json_rpc_result(id, json!({})),
        "tools/list" => {
            let read_only = anonymous || state.mcp.as_ref().is_some_and(|m| m.read_only);
            let tools = if read_only {
                list_tools_json()
                    .into_iter()
                    .filter(|t| {
                        t.get("name").and_then(Value::as_str).is_some_and(|name| {
                            is_read_only_mcp_tool(name)
                                && !(anonymous && sends_dns_query(name, &Value::Null))
                        })
                    })
                    .collect()
            } else {
                list_tools_json()
            };
            json_rpc_result(id, json!({ "tools": tools }))
        }
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let read_only = anonymous || state.mcp.as_ref().is_some_and(|m| m.read_only);
            let outcome = if anonymous && sends_dns_query(tool_name, &arguments) {
                Err(format!(
                    "tool '{tool_name}' sends DNS queries, which needs a credential; set services[type=mcp].secret or experimental.native_api.secret"
                ))
            } else if read_only && !is_read_only_mcp_tool(tool_name) {
                Err(if anonymous {
                    format!("tool '{tool_name}' is disabled for anonymous callers")
                } else {
                    format!(
                        "tool '{tool_name}' is disabled because services[type=mcp].read_only is true"
                    )
                })
            } else {
                match mcp_tools::validate_args(tool_name, &arguments, false) {
                    Ok(()) => mcp_dispatch::dispatch(&api, tool_name, &arguments).await,
                    Err(msg) => Err(msg),
                }
            };
            json_rpc_result(id, mcp_dispatch::tool_result(outcome))
        }
        "resources/list" => json_rpc_result(
            id,
            json!({ "resources": mcp_tools::shared_resources_json() }),
        ),
        "resources/read" => {
            let uri = req
                .get("params")
                .and_then(|p| p.get("uri"))
                .and_then(Value::as_str)
                .unwrap_or("");
            match mcp_tools::resource_api_path(uri) {
                Some(path) => match api.call(ApiRequest::get(path)).await {
                    Ok(value) => json_rpc_result(id, mcp_dispatch::resource_result(uri, value)),
                    Err(msg) => json_rpc_error(id, -32000, &msg),
                },
                None => json_rpc_error(id, -32602, &format!("unknown resource uri: {uri}")),
            }
        }
        "prompts/list" => {
            json_rpc_result(id, json!({ "prompts": mcp_tools::shared_prompts_json() }))
        }
        "prompts/get" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let prompt_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match mcp_tools::build_prompt_messages(prompt_name, &arguments) {
                Ok(result) => json_rpc_result(id, result),
                Err(msg) => json_rpc_error(id, -32602, &msg),
            }
        }
        other => json_rpc_error(id, -32601, &format!("method not found: {other}")),
    };

    Some(reply)
}

/// Read-only tools that query upstreams and fill the DNS cache. The API refuses the same request
/// to anonymous callers.
fn sends_dns_query(tool: &str, arguments: &Value) -> bool {
    tool == "query_dns" || (tool == "run_diagnostics" && !arguments["probe_domain"].is_null())
}

fn json_rpc_result(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

fn json_rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_adapter::redact_sensitive_lines;

    #[test]
    fn tool_list_exposes_core_and_extended_tools() {
        let tools = list_tools_json();
        assert!(tools.len() >= 40);
        assert!(tools.iter().any(|t| t["name"] == "get_status"));
        assert!(tools.iter().any(|t| t["name"] == "patch_config_source"));
        assert!(tools.iter().any(|t| t["name"] == "update_config_source"));
        assert!(tools.iter().any(|t| t["name"] == "query_dns"));
        assert!(tools.iter().any(|t| t["name"] == "reauth_tailscale"));
    }

    #[test]
    fn redacts_auth_keys_and_subscription_tokens() {
        let raw = "auth_key: 'tskey-auth-12345'\nsub: 'https://a.example/subscribe?token=xyz'\nhostname: 'y700'";
        let out = redact_sensitive_lines(raw);
        assert!(!out.contains("tskey-auth-12345"));
        assert!(!out.contains("token=xyz"));
        assert!(out.contains("hostname: 'y700'"));
    }
}
