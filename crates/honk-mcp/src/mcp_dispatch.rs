//! Maps MCP tool calls to native API requests, for the embedded endpoint and `honk-mcp` alike.
//! A server supplies only [`McpApi`], which carries the requests out.

use std::future::Future;

use honk_adapter::{drop_config_content, redact_mcp_result, refuse_placeholder};
use serde_json::{Map, Value, json};

use crate::mcp_tools::{
    DiagnosticsInputs, candidate_sources, evaluate_diagnostics, filter_connections, if_match,
    logs_path, summarize_trace_route,
};

/// Percent-encode a single URL path segment using the same control + delimiter
/// set shared by `honk-native-api` and `honk-mcp` (`percent_encoding::CONTROLS`
/// plus ` " # % / < > ? ` { }`).
pub fn encode_path_segment(segment: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(segment.len());
    for b in segment.bytes() {
        if b <= 0x1F
            || b >= 0x7F
            || matches!(
                b,
                b' ' | b'"'
                    | b'#'
                    | b'%'
                    | b'&'
                    | b'+'
                    | b'/'
                    | b'<'
                    | b'='
                    | b'>'
                    | b'?'
                    | b'`'
                    | b'{'
                    | b'}'
            )
        {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        } else {
            out.push(b as char);
        }
    }
    out
}

/// Parsed Server-Sent Events (SSE) frame with borrowed slices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseFrame {
    pub id: Option<String>,
    pub event: Option<String>,
    pub data: String,
}

/// Parse one complete SSE frame (lines separated by `\n`, without trailing blank line).
/// Comment lines starting with `:` and empty frames without `data` return `None`.
pub fn parse_sse_frame(block: &str) -> Option<SseFrame> {
    let mut id = None;
    let mut event = None;
    let mut data_lines = Vec::new();
    for line in block.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, raw_val) = match line.split_once(':') {
            Some((k, v)) => (k, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        match field {
            "id" => id = Some(raw_val.to_owned()),
            "event" => event = Some(raw_val.to_owned()),
            "data" => data_lines.push(raw_val),
            _ => {}
        }
    }
    if data_lines.is_empty() {
        return None;
    }
    Some(SseFrame {
        id,
        event,
        data: data_lines.join("\n"),
    })
}

/// One native API request. A body is JSON unless `headers` holds a `content-type`.
pub struct ApiRequest {
    pub method: &'static str,
    pub path: String,
    pub body: Option<Value>,
    pub headers: Vec<(&'static str, String)>,
}

impl ApiRequest {
    fn new(method: &'static str, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            body: None,
            headers: Vec::new(),
        }
    }

    pub fn get(path: impl Into<String>) -> Self {
        Self::new("GET", path)
    }

    fn post(path: impl Into<String>) -> Self {
        Self::new("POST", path)
    }

    fn put(path: impl Into<String>, body: Value) -> Self {
        Self::new("PUT", path).body(body)
    }

    fn body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

/// How a server reaches the native API.
pub trait McpApi {
    fn call(&self, request: ApiRequest) -> impl Future<Output = Result<Value, String>> + Send;

    /// Feeds the event stream into `watch` until it is full, ends or times out.
    fn watch_events(&self, watch: EventWatch)
    -> impl Future<Output = Result<Value, String>> + Send;
}

/// A bounded read of the event stream.
pub struct EventWatch {
    pub kinds: Option<Vec<String>>,
    pub flow_id: Option<String>,
    pub timeout_secs: u64,
    max_events: usize,
    buf: String,
    events: Vec<Value>,
}

impl EventWatch {
    fn new(args: &Value) -> Self {
        Self {
            kinds: args.get("kinds").and_then(Value::as_array).map(|kinds| {
                kinds
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            }),
            flow_id: trimmed(args, "flow_id").map(str::to_owned),
            timeout_secs: number(args, "timeout_secs").unwrap_or(5).clamp(1, 30),
            max_events: number(args, "max_events").unwrap_or(20).clamp(1, 100) as usize,
            buf: String::new(),
            events: Vec::new(),
        }
    }

    pub fn push(&mut self, chunk: &[u8]) {
        self.buf.push_str(&String::from_utf8_lossy(chunk));
        while !self.is_full()
            && let Some(pos) = self.buf.find("\n\n")
        {
            let frame = parse_sse_frame(&self.buf[..pos]);
            self.buf.drain(..pos + 2);
            if let Some(frame) = frame {
                let data: Value =
                    serde_json::from_str(&frame.data).unwrap_or(Value::String(frame.data));
                self.events
                    .push(json!({ "id": frame.id, "event": frame.event, "data": data }));
            }
        }
    }

    pub fn is_full(&self) -> bool {
        self.events.len() >= self.max_events
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn finish(self, timed_out: bool) -> Value {
        json!({
            "count": self.events.len(),
            "timed_out": timed_out,
            "timeout_secs": self.timeout_secs,
            "events": self.events,
        })
    }
}

/// Runs a shared tool. The caller has checked `args` with [`crate::mcp_tools::validate_args`]
/// and applied its own read-only setting.
pub async fn dispatch<A: McpApi>(api: &A, name: &str, args: &Value) -> Result<Value, String> {
    let request = match name {
        "get_status" => ApiRequest::get("/api/v1/runtime"),
        "get_datapath_diagnostics" => ApiRequest::get(format!(
            "/api/v1/x-honk/datapath/diagnostics?detail={}",
            detail(args, "deep", "summary")
        )),
        "get_tailscale_status" => ApiRequest::get("/api/v1/x-honk/tailscale"),
        "list_groups" => ApiRequest::get("/api/v1/groups"),
        "get_group" => ApiRequest::get(item(args, "group_id", "/api/v1/groups")?),
        "list_connections" => {
            // The API limits before this filter runs, so read as much as it allows.
            let mut data = api
                .call(ApiRequest::get(
                    "/api/v1/connections?detail=full&limit=1000",
                ))
                .await?;
            let limit = limit(args, 500).unwrap_or(100) as usize;
            filter_connections(&mut data, text(args, "filter"), limit);
            return Ok(data);
        }
        "get_dns_logs" => {
            let limit = limit(args, 500).map(|limit| format!("limit={limit}"));
            ApiRequest::get(with_query("/api/v1/dns/log", limit.as_slice()))
        }
        "trace_route" => {
            let mut input = Map::new();
            input.insert(
                "network".into(),
                json!(text(args, "network").unwrap_or("tcp")),
            );
            input.insert(
                "dst_port".into(),
                json!(number(args, "dst_port").unwrap_or(443)),
            );
            for key in ["domain", "dst_ip", "pname"] {
                if let Some(value) = non_empty(args, key) {
                    input.insert(key.into(), json!(value));
                }
            }
            let trace = api
                .call(ApiRequest::post("/api/v1/routing/trace").body(json!({ "input": input })))
                .await?;
            return Ok(if text(args, "detail") == Some("full") {
                trace
            } else {
                summarize_trace_route(&trace)
            });
        }
        "get_logs" => ApiRequest::get(logs_path(args)),
        "get_config" => {
            let mut meta = api.call(ApiRequest::get("/api/v1/config")).await?;
            drop_config_content(&mut meta);
            if flag(args, "include_source")
                && let Some(source_id) = first_source_id(&meta)
                && let Ok(source) = api.call(ApiRequest::get(source_path(&source_id))).await
                && let Some(meta) = meta.as_object_mut()
            {
                meta.insert("primary_source".into(), source);
            }
            return Ok(meta);
        }
        "validate_config" => ApiRequest::post("/api/v1/config/validate").body(json!({
            "sources": [{ "content": required_str(args, "content")? }],
            "mode": "full",
        })),
        "set_mode" => ApiRequest::put(
            "/api/v1/x-honk/runtime/mode",
            json!({ "mode": required_str(args, "mode")? }),
        ),
        "select_group_node" => ApiRequest::put(
            format!("{}/selection", item(args, "group_id", "/api/v1/groups")?),
            json!({
                "member_id": required_str(args, "member_id")?,
                "network": text(args, "network").unwrap_or("both"),
            }),
        ),
        "probe_delay" => {
            let target_id = required_str(args, "target_id")?;
            let target = if text(args, "target_type") == Some("node") {
                json!({ "type": "node", "node_id": target_id })
            } else {
                json!({ "type": "group", "group_id": target_id })
            };
            ApiRequest::post("/api/v1/probes").body(json!({
                "target": target,
                "kind": text(args, "kind").unwrap_or("http"),
                "transport": ["tcp"],
                "ip_version": "any",
                "warmth": "cold",
            }))
        }
        "set_tailscale_exit_node" => ApiRequest::put(
            format!(
                "{}/exit-node",
                item(args, "name", "/api/v1/x-honk/tailscale")?
            ),
            json!({ "exit_node": trimmed(args, "exit_node") }),
        ),
        "flush_dns_cache" => ApiRequest::post("/api/v1/dns/cache/flush"),
        "close_connection" => ApiRequest::new(
            "DELETE",
            item(args, "connection_id", "/api/v1/connections")?,
        ),
        "close_all_connections" => ApiRequest::new("DELETE", "/api/v1/connections?all=true"),
        "reload_config" => ApiRequest::post("/api/v1/operations/reload"),
        "update_config_source" => {
            required_str(args, "content")?;
            // Saved as sent: the check above returns trimmed text.
            let content = args["content"].as_str().unwrap_or_default();
            refuse_placeholder(content)?;
            let source_id = resolve_source_id(api, args).await?;
            let revision = if_match(Some(required_str(args, "if_match")?))?;
            ApiRequest::put(source_path(&source_id), json!({ "content": content }))
                .header("if-match", revision)
        }
        "patch_config_source" => {
            let target = non_empty(args, "target")
                .ok_or_else(|| "missing required string parameter 'target'".to_owned())?;
            let replacement = text(args, "replacement")
                .ok_or_else(|| "missing required string parameter 'replacement'".to_owned())?;
            refuse_placeholder(replacement)?;
            let replace_all = flag(args, "replace_all");
            let source_id = resolve_source_id(api, args).await?;
            let source = api.call(ApiRequest::get(source_path(&source_id))).await?;
            let current = source
                .get("content")
                .and_then(Value::as_str)
                .ok_or_else(|| "config source content unavailable".to_owned())?;
            let matches = current.matches(target).count();
            if matches == 0 {
                return Err("target text not found in config source".to_owned());
            }
            if matches > 1 && !replace_all {
                return Err(format!(
                    "target text matched {matches} times; narrow target or set replace_all=true"
                ));
            }
            // More than one match is only reached with `replace_all`.
            let updated = current.replace(target, replacement);
            let revision = if_match(source["content_sha256"].as_str())?;
            if flag(args, "dry_run") {
                let config = api.call(ApiRequest::get("/api/v1/config")).await?;
                let validation = api
                    .call(ApiRequest::post("/api/v1/config/validate").body(json!({
                        "sources": candidate_sources(&config, &source, &updated),
                        "mode": "full",
                    })))
                    .await?;
                return Ok(json!({
                    "dry_run": true,
                    "source_id": source_id,
                    "matches": matches,
                    "if_match": revision,
                    "validation": validation,
                }));
            }
            ApiRequest::put(source_path(&source_id), json!({ "content": updated }))
                .header("if-match", revision)
        }
        "list_config_revisions" => ApiRequest::get("/api/v1/x-honk/config/revisions"),
        "activate_config_revision" => {
            let number = number(args, "number")
                .filter(|&number| number >= 1)
                .ok_or_else(|| "missing required integer parameter 'number'".to_owned())?;
            ApiRequest::post(format!("/api/v1/x-honk/config/revisions/{number}/activate"))
        }
        "patch_group_config" => {
            let group_id = required_str(args, "group_id")?;
            let path = item(args, "group_id", "/api/v1/groups")?;
            let patch = args
                .get("patch")
                .filter(|patch| patch.is_array())
                .ok_or_else(|| "missing required array parameter 'patch'".to_owned())?;
            let group = api.call(ApiRequest::get(path.as_str())).await?;
            let revision = if_match(group["config_revision"].as_str())?;
            if flag(args, "dry_run") {
                return Ok(json!({
                    "dry_run": true,
                    "group_id": group_id,
                    "if_match": revision,
                    "patch": patch,
                }));
            }
            ApiRequest::new("PATCH", format!("{path}/config"))
                .body(patch.clone())
                .header("if-match", revision)
                .header("content-type", "application/json-patch+json")
        }
        "list_providers" => ApiRequest::get(format!(
            "/api/v1/providers?limit={}",
            limit(args, 1000).unwrap_or(200)
        )),
        "refresh_provider" => ApiRequest::post(format!(
            "{}/refresh",
            item(args, "provider_id", "/api/v1/providers")?
        )),
        "list_nodes" => {
            let group = non_empty(args, "group_id")
                .map(|group| format!("group_id={}", encode_path_segment(group)));
            paged("/api/v1/nodes", group, args)
        }
        "get_node" => ApiRequest::get(item(args, "node_id", "/api/v1/nodes")?),
        "list_rules" => ApiRequest::get("/api/v1/rules"),
        "list_rule_sets" => ApiRequest::get("/api/v1/rule-sets"),
        "list_dns_rules" => ApiRequest::get("/api/v1/dns/rules"),
        "query_dns" => {
            let mut query = json!({
                "domain": required_str(args, "domain")?,
                "cache_mode": "bypass",
            });
            if let Some(types) = args.get("types").filter(|types| types.is_array()) {
                query["type"] = types.clone();
            }
            ApiRequest::post(format!(
                "/api/v1/dns/query?detail={}",
                detail(args, "summary", "full")
            ))
            .body(query)
        }
        "list_dns_cache" => {
            let mut params = vec![format!("detail={}", detail(args, "full", "summary"))];
            params.extend(limit(args, 500).map(|limit| format!("limit={limit}")));
            ApiRequest::get(with_query("/api/v1/dns/cache", &params))
        }
        "list_flows" => {
            let detail = format!("detail={}", detail(args, "full", "summary"));
            paged("/api/v1/flows", Some(detail), args)
        }
        "get_flow" => ApiRequest::get(item(args, "flow_id", "/api/v1/flows")?),
        "get_memory" => ApiRequest::get("/api/v1/runtime/memory"),
        "get_outbounds" => ApiRequest::get("/api/v1/runtime/outbounds"),
        "get_runtime_settings" => ApiRequest::get("/api/v1/runtime/settings"),
        "patch_runtime_settings" => {
            let settings = args
                .get("settings")
                .filter(|settings| settings.is_object())
                .ok_or_else(|| "missing required object parameter 'settings'".to_owned())?;
            ApiRequest::new("PATCH", "/api/v1/runtime/settings").body(settings.clone())
        }
        "get_operation" => ApiRequest::get(item(args, "operation_id", "/api/v1/operations")?),
        "reauth_tailscale" => ApiRequest::post(format!(
            "{}/reauth",
            item(args, "name", "/api/v1/x-honk/tailscale")?
        )),
        "run_diagnostics" => return Ok(run_diagnostics(api, args).await),
        "watch_events" => return api.watch_events(EventWatch::new(args)).await,
        other => return Err(format!("unknown tool '{other}'")),
    };
    api.call(request).await
}

async fn run_diagnostics<A: McpApi>(api: &A, args: &Value) -> Value {
    let runtime = api.call(ApiRequest::get("/api/v1/runtime")).await;
    let datapath = api
        .call(ApiRequest::get(
            "/api/v1/x-honk/datapath/diagnostics?detail=summary",
        ))
        .await;
    let groups = api.call(ApiRequest::get("/api/v1/groups")).await;
    let nodes = api.call(ApiRequest::get("/api/v1/nodes?limit=1000")).await;
    let rules = api.call(ApiRequest::get("/api/v1/rules")).await;
    let rule_sets = api.call(ApiRequest::get("/api/v1/rule-sets")).await;
    let dns_rules = api.call(ApiRequest::get("/api/v1/dns/rules")).await;
    let tailscale = api.call(ApiRequest::get("/api/v1/x-honk/tailscale")).await;
    let dns_probe = if let Some(domain) = trimmed(args, "probe_domain") {
        let query = ApiRequest::post("/api/v1/dns/query?detail=full").body(json!({
            "domain": domain,
            "cache_mode": "bypass",
        }));
        Some((domain.to_owned(), api.call(query).await))
    } else {
        None
    };
    evaluate_diagnostics(DiagnosticsInputs {
        runtime,
        datapath,
        groups,
        nodes,
        rules,
        rule_sets,
        dns_rules,
        tailscale,
        dns_probe,
    })
}

/// The `tools/call` result, with credentials removed.
pub fn tool_result(outcome: Result<Value, String>) -> Value {
    let mut result = match outcome {
        Ok(result) => result,
        Err(message) => {
            return json!({
                "content": [{ "type": "text", "text": message }],
                "isError": true,
            });
        }
    };
    redact_mcp_result(&mut result);
    let mut payload = json!({
        "content": [{ "type": "text", "text": pretty(&result) }],
        "isError": false,
    });
    if result.is_object() {
        payload["structuredContent"] = result;
    }
    payload
}

/// The `resources/read` result, with configuration text and credentials removed.
pub fn resource_result(uri: &str, mut value: Value) -> Value {
    drop_config_content(&mut value);
    redact_mcp_result(&mut value);
    json!({
        "contents": [{
            "uri": uri,
            "mimeType": "application/json",
            "text": pretty(&value),
        }]
    })
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

async fn resolve_source_id<A: McpApi>(api: &A, args: &Value) -> Result<String, String> {
    if let Some(id) = trimmed(args, "source_id") {
        return Ok(id.to_owned());
    }
    let meta = api.call(ApiRequest::get("/api/v1/config")).await?;
    first_source_id(&meta).ok_or_else(|| "primary config source id not found".to_owned())
}

fn first_source_id(config: &Value) -> Option<String> {
    config["sources"][0]["id"].as_str().map(str::to_owned)
}

fn source_path(id: &str) -> String {
    format!("/api/v1/config/sources/{}", encode_path_segment(id))
}

/// The path of the item that the required argument `key` names.
fn item(args: &Value, key: &str, collection: &str) -> Result<String, String> {
    let id = required_str(args, key)?;
    Ok(format!("{collection}/{}", encode_path_segment(id)))
}

fn paged(path: &str, first: Option<String>, args: &Value) -> ApiRequest {
    let mut params: Vec<String> = first.into_iter().collect();
    params.extend(limit(args, 1000).map(|limit| format!("limit={limit}")));
    params.extend(
        non_empty(args, "cursor").map(|cursor| format!("cursor={}", encode_path_segment(cursor))),
    );
    ApiRequest::get(with_query(path, &params))
}

pub fn with_query(path: &str, params: &[String]) -> String {
    if params.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{}", params.join("&"))
    }
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

fn non_empty<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    text(args, key).filter(|value| !value.is_empty())
}

fn trimmed<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    text(args, key)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn required_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    trimmed(args, key).ok_or_else(|| format!("missing required string parameter '{key}'"))
}

fn flag(args: &Value, key: &str) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(args: &Value, key: &str) -> Option<u64> {
    args.get(key).and_then(Value::as_u64)
}

fn limit(args: &Value, max: u64) -> Option<u64> {
    number(args, "limit").map(|limit| limit.clamp(1, max))
}

fn detail(args: &Value, other: &'static str, default: &'static str) -> &'static str {
    if text(args, "detail") == Some(other) {
        other
    } else {
        default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_watch_joins_split_frames_and_stops_at_the_maximum() {
        let mut watch = EventWatch::new(&json!({ "max_events": 2, "timeout_secs": 99 }));
        watch.push(b"id: 1\nevent: a\ndata: {\"n\"");
        assert!(watch.is_empty());
        watch.push(b":1}\n\n: heartbeat\n\n");
        assert!(!watch.is_full());
        watch.push(b"data: text\n\ndata: extra\n\n");
        assert!(watch.is_full());
        assert_eq!(
            watch.finish(false),
            json!({
                "count": 2,
                "timed_out": false,
                "timeout_secs": 30,
                "events": [
                    { "id": "1", "event": "a", "data": { "n": 1 } },
                    { "id": null, "event": null, "data": "text" },
                ],
            })
        );
    }

    #[test]
    fn query_dns_and_diagnostics_probe_bypass_dns_cache() {
        use std::pin::pin;
        use std::sync::Mutex;
        use std::task::{Context, Poll, Waker};

        struct RecordingApi(Mutex<Vec<(String, Option<Value>)>>);
        impl McpApi for RecordingApi {
            async fn call(&self, request: ApiRequest) -> Result<Value, String> {
                self.0.lock().unwrap().push((request.path, request.body));
                Ok(json!({}))
            }

            async fn watch_events(&self, _watch: EventWatch) -> Result<Value, String> {
                Ok(json!({}))
            }
        }

        fn block_ready<F: Future>(fut: F) -> F::Output {
            let mut fut = pin!(fut);
            let mut cx = Context::from_waker(Waker::noop());
            match fut.as_mut().poll(&mut cx) {
                Poll::Ready(out) => out,
                Poll::Pending => panic!("stub McpApi future should complete immediately"),
            }
        }

        let api = RecordingApi(Mutex::new(Vec::new()));
        block_ready(dispatch(
            &api,
            "query_dns",
            &json!({ "domain": "example.com", "types": ["A"] }),
        ))
        .unwrap();
        block_ready(dispatch(
            &api,
            "run_diagnostics",
            &json!({ "probe_domain": "probe.example" }),
        ))
        .unwrap();

        let recorded = api.0.lock().unwrap();
        let dns_posts: Vec<_> = recorded
            .iter()
            .filter(|(path, _)| path.starts_with("/api/v1/dns/query"))
            .collect();
        assert_eq!(dns_posts.len(), 2);
        for (path, body) in dns_posts {
            let body = body.as_ref().expect("dns query should carry JSON body");
            assert_eq!(body["cache_mode"], "bypass", "path={path} body={body}");
        }
    }
}
