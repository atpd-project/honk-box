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

use self::dispatch::{Embedded, MAX_RESPONSE_BYTES};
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
        let mut replies = BatchReplies::new(MAX_RESPONSE_BYTES);
        for item in batch {
            if replies.full {
                if let Some(id) = item.get("id") {
                    replies.push(id, None);
                }
            } else if let Some(reply) = handle_rpc(&state, &id, anonymous, item).await {
                replies.push(&reply["id"], Some(&reply));
            }
        }
        return match replies.finish() {
            None => StatusCode::ACCEPTED.into_response(),
            Some(body) => ([(header::CONTENT_TYPE, "application/json")], body).into_response(),
        };
    }

    match handle_rpc(&state, &id, anonymous, &payload).await {
        Some(reply) => (StatusCode::OK, Json(reply)).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// The array of replies to a batch. The first reply that does not fit and all after it become errors.
struct BatchReplies {
    body: String,
    limit: usize,
    full: bool,
}

impl BatchReplies {
    fn new(limit: usize) -> Self {
        Self {
            body: String::new(),
            limit,
            full: false,
        }
    }

    fn push(&mut self, id: &Value, reply: Option<&Value>) {
        let reply = reply
            .map(Value::to_string)
            .filter(|reply| self.body.len() + reply.len() <= self.limit)
            .unwrap_or_else(|| {
                self.full = true;
                let message =
                    "the replies to this batch are too large; send fewer requests at once";
                json_rpc_error(id.clone(), -32000, message).to_string()
            });
        self.body.push(if self.body.is_empty() { '[' } else { ',' });
        self.body.push_str(&reply);
    }

    fn finish(mut self) -> Option<String> {
        if self.body.is_empty() {
            return None;
        }
        self.body.push(']');
        Some(self.body)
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
                                && !(anonymous && needs_credential(name, &Value::Null))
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
            let outcome = if anonymous && needs_credential(tool_name, &arguments) {
                Err(format!(
                    "tool '{tool_name}' needs a credential; set services[type=mcp].secret or experimental.native_api.secret"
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

/// Read-only tools that query upstreams, read local `rule_set` files via
/// offline validation, or use up a request quota every caller shares. The API refuses the same requests to anonymous callers.
fn needs_credential(tool: &str, arguments: &Value) -> bool {
    matches!(tool, "query_dns" | "trace_route" | "validate_config")
        || (tool == "run_diagnostics" && !arguments["probe_domain"].is_null())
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
    fn a_batch_stops_at_its_size_limit() {
        let reply = |id: u32| json!({"jsonrpc":"2.0","id":id,"result":"x".repeat(100)});
        let mut replies = BatchReplies::new(200);
        assert!(!replies.full);
        replies.push(&json!(1), Some(&reply(1)));
        assert!(!replies.full);
        replies.push(&json!(2), Some(&reply(2)));
        assert!(replies.full);
        replies.push(&json!(3), None);
        let body: Value = serde_json::from_str(&replies.finish().unwrap()).unwrap();
        assert_eq!(body[0], reply(1));
        assert_eq!(
            (&body[1]["id"], &body[1]["error"]["code"]),
            (&json!(2), &json!(-32000))
        );
        assert_eq!(
            (&body[2]["id"], &body[2]["error"]["code"]),
            (&json!(3), &json!(-32000))
        );
        assert_eq!(BatchReplies::new(200).finish(), None);
    }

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
