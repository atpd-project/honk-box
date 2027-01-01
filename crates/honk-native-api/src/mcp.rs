//! The MCP Streamable HTTP endpoint (`POST /mcp`) of both engines: JSON-RPC over the
//! in-process Native API handlers, without a second copy of their logic.

use axum::Json;
use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use honk_adapter::redact_sensitive_lines;
use honk_mcp::mcp_dispatch::{self, ApiRequest, McpApi};
use honk_mcp::{is_read_only_mcp_tool, mcp_tools};
use serde_json::{Value, json};

const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";

/// Bounds what one tool call, or all replies to one batch, hold in memory.
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

/// How an engine answers one MCP request.
pub(crate) struct Server {
    pub(crate) name: &'static str,
    pub(crate) version: &'static str,
    /// `services[type=mcp].read_only`.
    pub(crate) read_only: bool,
    /// The caller sent no credential.
    pub(crate) anonymous: bool,
    /// Shared tools this engine has no implementation of.
    pub(crate) absent: &'static [&'static str],
}

/// Answers the JSON-RPC request or batch in `raw`.
pub(crate) async fn answer<A: McpApi>(server: &Server, api: &A, raw: &[u8]) -> Response {
    let payload: Value = match serde_json::from_slice(raw) {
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
            } else if let Some(reply) = handle_rpc(server, api, item).await {
                replies.push(&reply["id"], Some(&reply));
            }
        }
        return match replies.finish() {
            None => StatusCode::ACCEPTED.into_response(),
            Some(body) => ([(header::CONTENT_TYPE, "application/json")], body).into_response(),
        };
    }

    match handle_rpc(server, api, &payload).await {
        Some(reply) => (StatusCode::OK, Json(reply)).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// The HTTP request that carries `request` to an in-process API router.
pub(crate) fn http_request(request: ApiRequest) -> Result<axum::extract::Request, String> {
    let mut builder = axum::http::Request::builder()
        .method(request.method)
        .uri(request.path)
        .header(header::ACCEPT, "application/json");
    let typed = request
        .headers
        .iter()
        .any(|(name, _)| *name == "content-type");
    for (name, value) in request.headers {
        builder = builder.header(name, value);
    }
    let body = if let Some(payload) = request.body {
        if !typed {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
        }
        Body::from(serde_json::to_vec(&payload).map_err(|e| e.to_string())?)
    } else {
        Body::empty()
    };
    builder.body(body).map_err(|e| e.to_string())
}

/// What the API router answered, as a tool result or error.
pub(crate) async fn tool_outcome(resp: Response) -> Result<Value, String> {
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), MAX_RESPONSE_BYTES)
        .await
        .map_err(|e| {
            format!("the response could not be read ({e}); ask for less with limit, filter or detail=summary")
        })?;
    let text = String::from_utf8_lossy(&bytes);
    if !status.is_success() {
        let snippet: String = redact_sensitive_lines(&text).chars().take(600).collect();
        return Err(format!(
            "honk API returned HTTP {}: {}",
            status.as_u16(),
            snippet
        ));
    }
    if text.trim().is_empty() {
        return Ok(json!({ "ok": true, "status": status.as_u16() }));
    }
    serde_json::from_str::<Value>(&text)
        .or_else(|_| Ok(json!({ "raw": redact_sensitive_lines(&text) })))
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

async fn handle_rpc<A: McpApi>(server: &Server, api: &A, req: &Value) -> Option<Value> {
    let Server {
        read_only,
        anonymous,
        ..
    } = *server;
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");

    if id.is_none() || method == "notifications/initialized" || method.starts_with("notifications/")
    {
        return None;
    }
    let id = id.unwrap_or(Value::Null);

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
                        "name": server.name,
                        "version": server.version,
                    }
                }),
            )
        }
        "ping" => json_rpc_result(id, json!({})),
        "tools/list" => {
            let offered = |tool: &Value| {
                tool["name"].as_str().is_some_and(|name| {
                    !server.absent.contains(&name)
                        && (is_read_only_mcp_tool(name) || !(read_only || anonymous))
                        && !(anonymous && needs_credential(name, &Value::Null))
                })
            };
            let mut tools = mcp_tools::shared_tool_specs_json(false);
            tools.retain(offered);
            json_rpc_result(id, json!({ "tools": tools }))
        }
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let outcome = if server.absent.contains(&tool_name) {
                Err(format!(
                    "tool '{tool_name}' is not available in the userspace engine"
                ))
            } else if anonymous && needs_credential(tool_name, &arguments) {
                Err(format!(
                    "tool '{tool_name}' needs a credential; set services[type=mcp].secret or experimental.native_api.secret"
                ))
            } else if (read_only || anonymous) && !is_read_only_mcp_tool(tool_name) {
                Err(if anonymous {
                    format!("tool '{tool_name}' is disabled for anonymous callers")
                } else {
                    format!(
                        "tool '{tool_name}' is disabled because services[type=mcp].read_only is true"
                    )
                })
            } else {
                match mcp_tools::validate_args(tool_name, &arguments, false) {
                    Ok(()) => mcp_dispatch::dispatch(api, tool_name, &arguments).await,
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
        let tools = mcp_tools::shared_tool_specs_json(false);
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
