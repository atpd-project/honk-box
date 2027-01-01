use std::fmt::Write as _;

use serde_json::{Map, Value, json};

/// Canonical list of MCP tools shared between the embedded HTTP endpoint
/// (`POST /mcp` in `honk-native-api`) and the `honk-mcp` stdio bridge.
/// `list_devices` is intentionally stdio-only.
pub const SHARED_MCP_TOOLS: &[&str] = &[
    // --- Read-only diagnostic tools ---
    "get_status",
    "get_datapath_diagnostics",
    "get_tailscale_status",
    "list_groups",
    "get_group",
    "list_connections",
    "get_dns_logs",
    "trace_route",
    "get_logs",
    "get_config",
    "validate_config",
    "list_config_revisions",
    "list_providers",
    "list_nodes",
    "get_node",
    "list_rules",
    "list_rule_sets",
    "list_dns_rules",
    "query_dns",
    "list_dns_cache",
    "list_flows",
    "get_flow",
    "get_memory",
    "get_outbounds",
    "get_runtime_settings",
    "get_operation",
    "run_diagnostics",
    "watch_events",
    // --- Mutating control tools ---
    "set_mode",
    "select_group_node",
    "probe_delay",
    "set_tailscale_exit_node",
    "flush_dns_cache",
    "close_connection",
    "close_all_connections",
    "reload_config",
    "update_config_source",
    "patch_config_source",
    "activate_config_revision",
    "patch_group_config",
    "refresh_provider",
    "patch_runtime_settings",
    "reauth_tailscale",
];

/// Fail-closed allowlist of read-only diagnostic MCP tools permitted when
/// `read_only` mode is enabled (`services[type="mcp"].read_only` or `--read-only`).
pub fn is_read_only_mcp_tool(name: &str) -> bool {
    matches!(
        name,
        "get_status"
            | "get_datapath_diagnostics"
            | "get_tailscale_status"
            | "list_groups"
            | "get_group"
            | "list_connections"
            | "get_dns_logs"
            | "trace_route"
            | "get_logs"
            | "get_config"
            | "validate_config"
            | "list_config_revisions"
            | "list_providers"
            | "list_nodes"
            | "get_node"
            | "list_rules"
            | "list_rule_sets"
            | "list_dns_rules"
            | "query_dns"
            | "list_dns_cache"
            | "list_flows"
            | "get_flow"
            | "get_memory"
            | "get_outbounds"
            | "get_runtime_settings"
            | "get_operation"
            | "run_diagnostics"
            | "watch_events"
    )
}

#[derive(Clone, Copy)]
pub struct McpToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
}

fn empty_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

pub fn mcp_tool_annotations(read_only: bool) -> Value {
    json!({
        "readOnlyHint": read_only,
        "destructiveHint": !read_only,
        "idempotentHint": read_only,
        "openWorldHint": false,
    })
}

pub const SHARED_MCP_TOOL_SPECS: &[McpToolSpec] = &[
    McpToolSpec {
        name: "get_status",
        description: "Get live honk runtime status: lifecycle state, uptime, configuration generation, datapath, traffic, last reload and degradations.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "get_datapath_diagnostics",
        description: "Inspect the datapath: its backend (ebpf, tun or userspace_proxy), eBPF hooks, interfaces, counters and kernel diagnostics, or the TUN adapter, inbound listeners and traffic totals.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "detail": { "type": "string", "enum": ["summary", "deep"], "default": "summary" }
                }
            })
        },
    },
    McpToolSpec {
        name: "get_tailscale_status",
        description: "Inspect embedded Tailscale instances, self IPs, DERP region, peers, and exit node status.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "list_groups",
        description: "List all outbound proxy groups, policy types, selected nodes, and member counts.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "get_group",
        description: "Get detailed members, active selection, and delay status of a specific proxy group.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "group_id": { "type": "string" } },
                "required": ["group_id"]
            })
        },
    },
    McpToolSpec {
        name: "list_connections",
        description: "List active tracked connections with host, destination, process, rule, and proxy chain. The filter searches the newest 1000 connections.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500, "default": 100 },
                    "filter": { "type": "string", "description": "Case-insensitive text to find anywhere in a connection." }
                }
            })
        },
    },
    McpToolSpec {
        name: "get_dns_logs",
        description: "Read recent DNS query logs from honk.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 500 } }
            })
        },
    },
    McpToolSpec {
        name: "trace_route",
        description: "Dry-run honk's routing engine for a given domain/IP, port, protocol, and optional process name. It does not resolve the domain: pass dst_ip to match IP rules.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "domain": { "type": "string" },
                    "dst_ip": { "type": "string" },
                    "dst_port": { "type": "integer", "minimum": 1, "maximum": 65535, "default": 443 },
                    "network": { "type": "string", "enum": ["tcp", "udp"], "default": "tcp" },
                    "pname": { "type": "string" },
                    "detail": { "type": "string", "enum": ["summary", "full"], "default": "summary" }
                }
            })
        },
    },
    McpToolSpec {
        name: "get_logs",
        description: "Fetch recent honk core logs (newest last) from the in-memory ring buffer.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500 },
                    "level": { "type": "string", "enum": ["error", "warn", "info", "debug", "trace"] }
                }
            })
        },
    },
    McpToolSpec {
        name: "get_config",
        description: "Read active config metadata and, with include_source, the primary source text. Credentials and everything after the host in URLs read <redacted>; do not write that placeholder back.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "include_source": { "type": "boolean", "default": false } }
            })
        },
    },
    McpToolSpec {
        name: "validate_config",
        description: "Dry-run validate a JSON configuration string without applying it.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "content": { "type": "string" } },
                "required": ["content"]
            })
        },
    },
    McpToolSpec {
        name: "set_mode",
        description: "Switch honk runtime routing mode (Rule, Global, Direct, or custom) without restarting.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "mode": { "type": "string" } },
                "required": ["mode"]
            })
        },
    },
    McpToolSpec {
        name: "select_group_node",
        description: "Select a member node inside a selector proxy group.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "group_id": { "type": "string" },
                    "member_id": { "type": "string" },
                    "network": { "type": "string", "enum": ["both", "tcp", "udp"], "default": "both" }
                },
                "required": ["group_id", "member_id"]
            })
        },
    },
    McpToolSpec {
        name: "probe_delay",
        description: "Start a latency/connectivity probe for a node or proxy group.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["group", "node"], "default": "group" },
                    "target_id": { "type": "string" },
                    "kind": { "type": "string", "enum": ["http", "tcp_connect", "dns"], "default": "http" }
                },
                "required": ["target_id"]
            })
        },
    },
    McpToolSpec {
        name: "set_tailscale_exit_node",
        description: "Set or clear the Tailscale exit node for a named Tailscale instance (pass null or empty string to clear).",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "exit_node": { "type": ["string", "null"] }
                },
                "required": ["name", "exit_node"]
            })
        },
    },
    McpToolSpec {
        name: "flush_dns_cache",
        description: "Flush honk's DNS cache.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "close_connection",
        description: "Terminate a specific active connection by its connection ID.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "connection_id": { "type": "string" } },
                "required": ["connection_id"]
            })
        },
    },
    McpToolSpec {
        name: "close_all_connections",
        description: "Terminate all active tracked connections.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "reload_config",
        description: "Trigger a hot reload of honk's active configuration.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "update_config_source",
        description: "Validate and atomically replace a config source file (defaults to the primary config.json). Refused when the file changed since if_match was read.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "content": { "type": "string" },
                    "source_id": { "type": "string" },
                    "if_match": { "type": "string", "description": "content_sha256 of the version the new content is based on, from get_config." }
                },
                "required": ["content", "if_match"]
            })
        },
    },
    McpToolSpec {
        name: "patch_config_source",
        description: "Search-and-replace a text snippet directly inside the live config source (defaults to primary config.json) without touching redacted secrets, then validate and atomically save.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "target": { "type": "string" },
                    "replacement": { "type": "string" },
                    "source_id": { "type": "string" },
                    "replace_all": { "type": "boolean", "default": false },
                    "dry_run": { "type": "boolean", "default": false }
                },
                "required": ["target", "replacement"]
            })
        },
    },
    McpToolSpec {
        name: "list_config_revisions",
        description: "List stored configuration revisions available for rollback.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "activate_config_revision",
        description: "Roll back / activate a previously stored configuration revision by revision number.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "number": { "type": "integer", "minimum": 1 } },
                "required": ["number"]
            })
        },
    },
    McpToolSpec {
        name: "patch_group_config",
        description: "Edit one proxy group in its config source with JSON Patch operations, e.g. [{\"op\":\"replace\",\"path\":\"/config/check_url\",\"value\":\"https://...\"}]. Paths: /policy (value {\"kind\":\"urltest\",\"native\":\"urltest\"}), /config/default_member_id, /config/final_outbound, /config/tolerance, /config/idle_timeout, /config/interrupt_connections, /config/check_url. Put a test operation with the value you read before each replace to refuse the edit when it changed.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "group_id": { "type": "string" },
                    "patch": { "type": "array", "items": { "type": "object" } },
                    "dry_run": { "type": "boolean", "default": false }
                },
                "required": ["group_id", "patch"]
            })
        },
    },
    McpToolSpec {
        name: "list_providers",
        description: "List all subscription/inline providers with traffic usage, expiry, and node counts.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 1000 }
                }
            })
        },
    },
    McpToolSpec {
        name: "refresh_provider",
        description: "Trigger an asynchronous refresh of a subscription provider by provider ID.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "provider_id": { "type": "string" } },
                "required": ["provider_id"]
            })
        },
    },
    McpToolSpec {
        name: "list_nodes",
        description: "List outbound nodes with protocol, provider/subscription tag, group membership, and health latency samples.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "group_id": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 1000 },
                    "cursor": { "type": "string" }
                }
            })
        },
    },
    McpToolSpec {
        name: "get_node",
        description: "Get detailed information and health observations for a single outbound node by ID.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "node_id": { "type": "string" } },
                "required": ["node_id"]
            })
        },
    },
    McpToolSpec {
        name: "list_rules",
        description: "List active traffic routing rules.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "list_rule_sets",
        description: "List configured rule sets.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "list_dns_rules",
        description: "List active DNS routing rules.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "query_dns",
        description: "Execute a live DNS query through honk's internal DNS router and inspect upstream routing and answers.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "domain": { "type": "string" },
                    "types": { "type": "array", "items": { "type": "string" }, "description": "Record types such as A or AAAA (default A)." },
                    "detail": { "type": "string", "enum": ["summary", "full"], "default": "full" }
                },
                "required": ["domain"]
            })
        },
    },
    McpToolSpec {
        name: "list_dns_cache",
        description: "Inspect cached DNS entries in honk.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500 },
                    "detail": { "type": "string", "enum": ["summary", "full"], "default": "summary" }
                }
            })
        },
    },
    McpToolSpec {
        name: "list_flows",
        description: "List recent historical/active flows with routing decisions, outbound chain, and byte counters.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 1000 },
                    "cursor": { "type": "string" },
                    "detail": { "type": "string", "enum": ["summary", "full"], "default": "summary" }
                }
            })
        },
    },
    McpToolSpec {
        name: "get_flow",
        description: "Get detailed trace and metadata for a single flow by flow ID.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "flow_id": { "type": "string" } },
                "required": ["flow_id"]
            })
        },
    },
    McpToolSpec {
        name: "get_memory",
        description: "Get live process memory statistics (RSS, PSS, allocator stats).",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "get_outbounds",
        description: "Get live outbound runtime summary and per-outbound statistics.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "get_runtime_settings",
        description: "Read current runtime settings (such as dynamic log level).",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "patch_runtime_settings",
        description: "Update runtime settings dynamically (e.g. {\"log\":{\"level\":\"debug\"}}) without restarting.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "settings": { "type": "object" } },
                "required": ["settings"]
            })
        },
    },
    McpToolSpec {
        name: "get_operation",
        description: "Poll the status and result of an asynchronous honk operation (probe, provider refresh, reload).",
        schema: || {
            json!({
                "type": "object",
                "properties": { "operation_id": { "type": "string" } },
                "required": ["operation_id"]
            })
        },
    },
    McpToolSpec {
        name: "reauth_tailscale",
        description: "Trigger re-authentication for a named embedded Tailscale instance.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "name": { "type": "string" } },
                "required": ["name"]
            })
        },
    },
    McpToolSpec {
        name: "run_diagnostics",
        description: "Run a one-shot self-check covering runtime health, datapath, groups, nodes, rules, rule sets, DNS rules, Tailscale, and optional live DNS probe. Each check is pass, warn, fail, or unknown when the server does not report the value.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "probe_domain": { "type": "string", "description": "Optional domain to resolve through honk's internal DNS router during the check." }
                }
            })
        },
    },
    McpToolSpec {
        name: "watch_events",
        description: "Bounded long-poll for recent/live honk runtime events (stops on timeout or max_events; never streams indefinitely).",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "kinds": {
                        "type": "array",
                        "items": {
                            "type": "string",
                            "enum": ["stream.ready", "runtime.updated", "flow.updated", "flow.gap", "operation.updated", "generation.changed"]
                        },
                        "description": "Optional event kind filter list."
                    },
                    "flow_id": { "type": "string", "description": "Optional flow ID filter." },
                    "timeout_secs": { "type": "integer", "minimum": 1, "maximum": 30, "default": 5 },
                    "max_events": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                }
            })
        },
    },
];

pub fn list_devices_tool_json() -> Value {
    json!({
        "name": "list_devices",
        "description": "List configured honk/Hurge devices (names and URLs; secrets are never returned).",
        "inputSchema": { "type": "object", "properties": {} },
        "annotations": mcp_tool_annotations(true),
    })
}

fn input_schema(spec: &McpToolSpec, with_device: bool) -> Value {
    let mut schema = (spec.schema)();
    schema["additionalProperties"] = json!(false);
    if with_device {
        schema["properties"]["device"] = json!({
            "type": "string",
            "description": "Optional device profile name from config.toml (uses default device when omitted)."
        });
    }
    schema
}

/// Checks a call against the tool's published schema, so a misspelled or mistyped argument is
/// refused instead of being treated as absent. Values above a `maximum` are left to the caller.
pub fn validate_args(name: &str, args: &Value, with_device: bool) -> Result<(), String> {
    let spec = SHARED_MCP_TOOL_SPECS
        .iter()
        .find(|spec| spec.name == name)
        .ok_or_else(|| format!("unknown tool '{name}'"))?;
    let schema = input_schema(spec, with_device);
    let empty = Map::new();
    let args = match args {
        Value::Null => &empty,
        Value::Object(args) => args,
        _ => return Err("tool arguments must be an object".into()),
    };
    for (key, value) in args {
        let property = schema["properties"]
            .get(key)
            .ok_or_else(|| format!("unknown argument '{key}' for tool '{name}'"))?;
        validate_value(key, value, property)?;
    }
    for key in schema["required"].as_array().into_iter().flatten() {
        let key = key.as_str().unwrap_or_default();
        if !args.contains_key(key) {
            return Err(format!("missing required argument '{key}'"));
        }
    }
    Ok(())
}

fn validate_value(key: &str, value: &Value, schema: &Value) -> Result<(), String> {
    let expected = &schema["type"];
    let is = |kind: &Value| match kind.as_str() {
        Some("string") => value.is_string(),
        Some("integer") => value.is_i64() || value.is_u64(),
        Some("boolean") => value.is_boolean(),
        Some("array") => value.is_array(),
        Some("object") => value.is_object(),
        Some("null") => value.is_null(),
        _ => false,
    };
    if !is(expected)
        && !expected
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(is))
    {
        return Err(format!("argument '{key}' must be of type {expected}"));
    }
    if let Some(allowed) = schema["enum"].as_array()
        && !allowed.contains(value)
    {
        return Err(format!(
            "argument '{key}' must be one of {}",
            schema["enum"]
        ));
    }
    if let (Some(minimum), Some(number)) = (schema["minimum"].as_i64(), value.as_i64())
        && number < minimum
    {
        return Err(format!("argument '{key}' must be at least {minimum}"));
    }
    if let (Some(items), Some(values)) = (schema.get("items"), value.as_array()) {
        for value in values {
            validate_value(key, value, items)?;
        }
    }
    Ok(())
}

/// The `If-Match` value for a write, refusing to write when the version read is unknown.
pub fn if_match(revision: Option<&str>) -> Result<String, String> {
    revision
        .map(|revision| revision.trim().trim_matches('"'))
        .filter(|revision| !revision.is_empty())
        .map(|revision| format!("\"{revision}\""))
        .ok_or_else(|| "the current revision is unknown, so nothing was written".to_owned())
}

/// The `sources` that validate an edit of `source`: the API reads the first entry as the main file.
pub fn candidate_sources(config: &Value, source: &Value, content: &str) -> Value {
    let edited = json!({ "id": source["id"], "content": content });
    let main = config["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| row["kind"] == "main" && row["id"] != source["id"]);
    match main {
        Some(main) => json!([{ "id": main["id"], "content": main["content"] }, edited]),
        None => json!([edited]),
    }
}

pub fn logs_path(args: &Value) -> String {
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(100)
        .clamp(1, 500);
    let mut path = format!("/api/v1/x-honk/logs?limit={limit}");
    if let Some(level) = args.get("level").and_then(Value::as_str) {
        let _ = write!(path, "&level={level}");
    }
    path
}

/// Keeps the connections that contain `filter`, at most `limit` of them across networks.
pub fn filter_connections(data: &mut Value, filter: Option<&str>, limit: usize) {
    let needle = filter.unwrap_or_default().trim().to_ascii_lowercase();
    let mut left = limit;
    let mut cut = false;
    for key in ["tcp", "udp", "connections"] {
        if let Some(rows) = data.get_mut(key).and_then(Value::as_array_mut) {
            rows.retain(|row| {
                let mut values = row.as_object().into_iter().flat_map(Map::values);
                values.any(|value| value.to_string().to_ascii_lowercase().contains(&needle))
            });
            cut |= rows.len() > left;
            rows.truncate(left);
            left -= rows.len();
        }
    }
    if cut {
        data["truncated"] = json!(true);
    }
}

pub fn shared_tool_specs_json(with_device: bool) -> Vec<Value> {
    SHARED_MCP_TOOL_SPECS
        .iter()
        .map(|spec| {
            json!({
                "name": spec.name,
                "description": spec.description,
                "inputSchema": input_schema(spec, with_device),
                "annotations": mcp_tool_annotations(is_read_only_mcp_tool(spec.name)),
            })
        })
        .collect()
}

#[derive(Clone, Copy)]
pub struct McpResourceSpec {
    pub uri: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub api_path: &'static str,
}

pub const SHARED_MCP_RESOURCES: &[McpResourceSpec] = &[
    McpResourceSpec {
        uri: "honk://runtime",
        name: "Runtime status",
        description: "Live honk runtime status, datapath, traffic and degradations.",
        api_path: "/api/v1/runtime",
    },
    McpResourceSpec {
        uri: "honk://config",
        name: "Active config metadata",
        description: "Metadata for active configuration sources and revisions.",
        api_path: "/api/v1/config",
    },
    McpResourceSpec {
        uri: "honk://groups",
        name: "Outbound proxy groups",
        description: "All configured proxy groups, policies, selections, and members.",
        api_path: "/api/v1/groups",
    },
    McpResourceSpec {
        uri: "honk://rules",
        name: "Traffic routing rules",
        description: "Active traffic routing rules.",
        api_path: "/api/v1/rules",
    },
    McpResourceSpec {
        uri: "honk://rule-sets",
        name: "Configured rule sets",
        description: "Configured rule sets.",
        api_path: "/api/v1/rule-sets",
    },
    McpResourceSpec {
        uri: "honk://dns/rules",
        name: "DNS routing rules",
        description: "Active DNS routing rules.",
        api_path: "/api/v1/dns/rules",
    },
];

pub fn shared_resources_json() -> Vec<Value> {
    SHARED_MCP_RESOURCES
        .iter()
        .map(|spec| {
            json!({
                "uri": spec.uri,
                "name": spec.name,
                "description": spec.description,
                "mimeType": "application/json",
            })
        })
        .collect()
}

pub fn resource_api_path(uri: &str) -> Option<&'static str> {
    SHARED_MCP_RESOURCES
        .iter()
        .find(|spec| spec.uri == uri)
        .map(|spec| spec.api_path)
}

#[derive(Clone, Copy)]
pub struct McpPromptSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub arguments: fn() -> Value,
}

pub const SHARED_MCP_PROMPTS: &[McpPromptSpec] = &[
    McpPromptSpec {
        name: "diagnose_connectivity",
        description: "Run a structured connectivity self-check and summarize root causes.",
        arguments: || {
            json!([
                {
                    "name": "domain",
                    "description": "Optional domain to probe via honk DNS and routing trace.",
                    "required": false
                }
            ])
        },
    },
    McpPromptSpec {
        name: "explain_domain_routing",
        description: "Trace how honk routes a domain (DNS + rule match + outbound chain).",
        arguments: || {
            json!([
                {
                    "name": "domain",
                    "description": "Domain name to trace.",
                    "required": true
                },
                {
                    "name": "dst_port",
                    "description": "Destination port (default 443).",
                    "required": false
                },
                {
                    "name": "network",
                    "description": "Network protocol: tcp or udp (default tcp).",
                    "required": false
                }
            ])
        },
    },
    McpPromptSpec {
        name: "review_config_health",
        description: "Inspect active config metadata, rules, rule sets, groups, and recent warnings.",
        arguments: || json!([]),
    },
];

pub fn shared_prompts_json() -> Vec<Value> {
    SHARED_MCP_PROMPTS
        .iter()
        .map(|spec| {
            json!({
                "name": spec.name,
                "description": spec.description,
                "arguments": (spec.arguments)(),
            })
        })
        .collect()
}

pub fn build_prompt_messages(name: &str, args: &Value) -> Result<Value, String> {
    let prompt_text = match name {
        "diagnose_connectivity" => {
            let domain = args
                .get("domain")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            match domain {
                Some(d) => format!(
                    "Run run_diagnostics(probe_domain=\"{d}\"), get_datapath_diagnostics, and trace_route(domain=\"{d}\"). Summarize any warn/fail/unknown checks and propose concrete next steps."
                ),
                None => "Run run_diagnostics, get_datapath_diagnostics, and list_groups. Summarize any warn/fail/unknown checks, unhealthy groups, and recent error logs from get_logs(level=\"warn\") where that tool is available.".to_owned(),
            }
        }
        "explain_domain_routing" => {
            let domain = args
                .get("domain")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument 'domain'".to_owned())?;
            let dst_port = args.get("dst_port").and_then(Value::as_u64).unwrap_or(443);
            let network = args
                .get("network")
                .and_then(Value::as_str)
                .filter(|s| *s == "tcp" || *s == "udp")
                .unwrap_or("tcp");
            format!(
                "Call query_dns(domain=\"{domain}\"), then trace_route(domain=\"{domain}\", dst_ip=<an address it returned>, dst_port={dst_port}, network=\"{network}\"). Explain the matched DNS rule, traffic rule, target group, and final outbound."
            )
        }
        "review_config_health" => "Read honk://config, honk://groups, honk://rules, honk://rule-sets, and honk://dns/rules. Check for empty rule lists, unused or unhealthy groups, and recent warnings via get_logs(level=\"warn\") where that tool is available.".to_owned(),
        other => return Err(format!("unknown prompt '{other}'")),
    };

    Ok(json!({
        "description": SHARED_MCP_PROMPTS
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.description)
            .unwrap_or(""),
        "messages": [
            {
                "role": "user",
                "content": {
                    "type": "text",
                    "text": prompt_text,
                }
            }
        ]
    }))
}

pub struct DiagnosticsInputs {
    pub runtime: Result<Value, String>,
    pub datapath: Result<Value, String>,
    pub groups: Result<Value, String>,
    pub nodes: Result<Value, String>,
    pub rules: Result<Value, String>,
    pub rule_sets: Result<Value, String>,
    pub dns_rules: Result<Value, String>,
    pub tailscale: Result<Value, String>,
    pub dns_probe: Option<(String, Result<Value, String>)>,
}

/// A route the server does not have says nothing about its health.
fn request_failed(status: &'static str, error: String) -> (&'static str, String) {
    if error.starts_with("honk API returned HTTP 404") {
        ("unknown", error)
    } else {
        (status, error)
    }
}

/// Counts the entries of an API list, leaving out the fallback the rule lists always end with.
fn count(list: &Value) -> Option<usize> {
    let list = list.as_array()?;
    Some(list.iter().filter(|row| row["kind"] != "fallback").count())
}

fn counted(count: Option<usize>, empty: &'static str) -> (&'static str, String) {
    match count {
        Some(0) => (empty, "count=0".into()),
        Some(count) => ("pass", format!("count={count}")),
        None => ("unknown", "the server reported no list".into()),
    }
}

fn check_runtime(value: &Value) -> (&'static str, String) {
    let state = value["lifecycle"]["state"].as_str().unwrap_or("missing");
    let degradations = value["degradations"].as_array();
    let status = match (state, degradations.map(Vec::len)) {
        ("failed", _) => "fail",
        ("starting" | "degraded" | "suspended" | "draining", _) => "warn",
        ("running" | "reloading", Some(0)) => "pass",
        ("running" | "reloading", Some(_)) => "warn",
        _ => "unknown",
    };
    let components: Vec<&str> = degradations
        .into_iter()
        .flatten()
        .filter_map(|row| row["component"].as_str())
        .collect();
    (status, format!("state={state} degraded={components:?}"))
}

fn check_datapath(value: &Value) -> (&'static str, String) {
    let state = value["state"].as_str().unwrap_or("missing");
    let status = match state {
        "active" => "pass",
        "degraded" | "disabled" => "warn",
        "detached" | "failed" => "fail",
        _ => "unknown",
    };
    let detail = match (value["backend"].as_str(), state) {
        (Some("userspace_proxy"), "active") => "userspace proxy mode (no eBPF)".to_owned(),
        (Some("tun"), "active") => {
            let adapter = value["tun"]["adapter_name"].as_str().unwrap_or("unnamed");
            format!("TUN mode, adapter {adapter} is running (no eBPF)")
        }
        _ => format!("state={state}"),
    };
    let down: Vec<String> = value["inbounds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|inbound| inbound["state"] != "listening")
        .map(|inbound| {
            let kind = inbound["type"].as_str().unwrap_or("inbound");
            let tag = inbound["tag"].as_str().unwrap_or_default();
            let state = inbound["state"].as_str().unwrap_or("unknown");
            if tag.is_empty() {
                format!("{kind} is {state}")
            } else {
                format!("{kind} '{tag}' is {state}")
            }
        })
        .collect();
    if down.is_empty() {
        (status, detail)
    } else {
        (status, format!("{detail}; {}", down.join(", ")))
    }
}

fn check_nodes(value: &Value) -> (&'static str, String) {
    let Some(nodes) = value["nodes"].as_array() else {
        return ("unknown", "the server reported no list".into());
    };
    let any = |node: &Value, state: &str| {
        let health = node["health"].as_array();
        // Traffic uses the data path; a DNS sample says nothing about it.
        let mut data = health
            .into_iter()
            .flatten()
            .filter(|row| row["purpose"] != "dns");
        data.any(|row| row["state"] == state)
    };
    let healthy = nodes.iter().filter(|node| any(node, "healthy")).count();
    let unavailable = nodes
        .iter()
        .filter(|node| !any(node, "healthy") && any(node, "unavailable"))
        .count();
    let unknown = nodes.len() - healthy - unavailable;
    let status = match (healthy, unavailable) {
        _ if nodes.is_empty() => "warn",
        (0, 0) => "unknown",
        (0, _) => "fail",
        (_, 0) if !value["next_cursor"].is_null() => "unknown",
        (_, 0) => "pass",
        _ => "warn",
    };
    (
        status,
        format!(
            "sampled_count={} healthy={healthy} unavailable={unavailable} unknown={unknown}",
            nodes.len()
        ),
    )
}

fn check_tailscale(value: &Value) -> (&'static str, String) {
    let Some(instances) = value["instances"].as_array() else {
        return ("unknown", "the server reported no list".into());
    };
    let mut status = "pass";
    let mut detail = format!("instances={}", instances.len());
    for instance in instances {
        let state = match instance["ready"].as_bool() {
            Some(true)
                if instance["exit_node"].is_string() && instance["exit_node_active"] == false =>
            {
                "exit node offline"
            }
            Some(true) => continue,
            Some(false) if instance["auth_url"].is_string() => "needs login",
            Some(false) => "not ready",
            None => "unknown",
        };
        if state != "unknown" {
            status = "warn";
        } else if status == "pass" {
            status = "unknown";
        }
        let name = instance["name"].as_str().unwrap_or("unnamed");
        let _ = write!(detail, "; {name}: {state}");
    }
    (status, detail)
}

fn check_dns_probe(domain: &str, value: &Value) -> (&'static str, String) {
    let rows = value["results"].as_array().map_or(&[][..], Vec::as_slice);
    // A rejected name also answers NOERROR, without records.
    let empty = |row: &Value| row["answers"].as_array().is_none_or(Vec::is_empty);
    let mut statuses = Vec::with_capacity(rows.len());
    let (mut failed, mut unanswered) = (0, 0);
    for row in rows {
        statuses.push(match row["status"].as_str() {
            Some("NOERROR") if empty(row) => {
                unanswered += 1;
                "NOERROR without records"
            }
            Some("NOERROR") => "NOERROR",
            status => {
                failed += 1;
                status.unwrap_or("missing")
            }
        });
    }
    let status = if rows.is_empty() {
        "unknown"
    } else if failed == rows.len() {
        "fail"
    } else if failed + unanswered > 0 {
        "warn"
    } else {
        "pass"
    };
    (status, format!("{domain}: {statuses:?}"))
}

pub fn evaluate_diagnostics(inputs: DiagnosticsInputs) -> Value {
    let mut checks = Vec::new();
    let mut check = |name: &'static str,
                     result: &Result<Value, String>,
                     failed: &'static str,
                     read: &dyn Fn(&Value) -> (&'static str, String)| {
        let (status, detail) = match result {
            Ok(value) => read(value),
            Err(error) => request_failed(failed, error.clone()),
        };
        checks.push((name, status, detail));
    };
    check("runtime", &inputs.runtime, "fail", &check_runtime);
    check("datapath", &inputs.datapath, "warn", &check_datapath);
    check("groups", &inputs.groups, "fail", &|value| {
        // The userspace server wraps the list.
        counted(count(value).or_else(|| count(&value["groups"])), "warn")
    });
    check("nodes", &inputs.nodes, "fail", &check_nodes);
    check("rules", &inputs.rules, "fail", &|value| {
        counted(count(&value["rules"]), "warn")
    });
    check("rule_sets", &inputs.rule_sets, "warn", &|value| {
        counted(count(&value["rule_sets"]), "pass")
    });
    check("dns_rules", &inputs.dns_rules, "fail", &|value| {
        let request = count(&value["request"]);
        let response = count(&value["response"]);
        counted(request.zip(response).map(|(a, b)| a + b), "warn")
    });
    check("tailscale", &inputs.tailscale, "warn", &check_tailscale);
    if let Some((domain, result)) = &inputs.dns_probe {
        check("dns_probe", result, "fail", &|value| {
            check_dns_probe(domain, value)
        });
    }

    let total = |wanted: &str| {
        checks
            .iter()
            .filter(|(_, status, _)| *status == wanted)
            .count()
    };
    let overall = ["fail", "warn", "unknown"]
        .into_iter()
        .find(|status| total(status) > 0)
        .unwrap_or("pass");
    json!({
        "overall": overall,
        "summary": {
            "pass": total("pass"),
            "warn": total("warn"),
            "fail": total("fail"),
            "unknown": total("unknown"),
        },
        "checks": checks
            .iter()
            .map(|(name, status, detail)| json!({"name": name, "status": status, "detail": detail}))
            .collect::<Vec<_>>(),
        "runtime": inputs.runtime.ok(),
        "datapath": inputs.datapath.ok(),
    })
}

pub fn summarize_trace_route(raw: &Value) -> Value {
    let evaluation = raw
        .get("evaluations")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first());
    let rules = evaluation
        .and_then(|e| e.get("rules"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let matched_rule = rules
        .iter()
        .enumerate()
        .find(|(_, r)| r.get("result").and_then(Value::as_str) == Some("matched"))
        .map(|(idx, r)| {
            let action = evaluation.and_then(|e| e.get("decision")).cloned();
            let outbound = evaluation.and_then(|e| e.get("outbound")).cloned();
            json!({
                "index": idx,
                "rule_id": r.get("rule_id").cloned().unwrap_or(Value::Null),
                "expression": r.get("expression").cloned().unwrap_or(Value::Null),
                "action": action.unwrap_or(Value::Null),
                "outbound": outbound.unwrap_or(Value::Null),
            })
        });
    json!({
        "generation_id": raw.get("generation_id").cloned().unwrap_or(Value::Null),
        "mode": raw.get("mode").cloned().unwrap_or(Value::Null),
        "observed_at": raw.get("observed_at").cloned().unwrap_or(Value::Null),
        "evaluated": rules.len(),
        "decision": evaluation.and_then(|e| e.get("decision")).cloned().unwrap_or(Value::Null),
        "outbound": evaluation.and_then(|e| e.get("outbound")).cloned().unwrap_or(Value::Null),
        "dst_ip": evaluation.and_then(|e| e.get("dst_ip")).cloned().unwrap_or(Value::Null),
        "missing_inputs": evaluation.and_then(|e| e.get("missing_inputs")).cloned().unwrap_or_else(|| json!([])),
        "matched_rule": matched_rule.unwrap_or(Value::Null),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn shared_tool_specs_match_shared_catalog() {
        let actual: BTreeSet<&str> = SHARED_MCP_TOOL_SPECS.iter().map(|t| t.name).collect();
        let expected: BTreeSet<&str> = crate::SHARED_MCP_TOOLS.iter().copied().collect();
        assert_eq!(
            actual, expected,
            "SHARED_MCP_TOOL_SPECS drifted from SHARED_MCP_TOOLS"
        );
    }

    #[test]
    fn shared_tool_schemas_are_well_formed() {
        for spec in SHARED_MCP_TOOL_SPECS {
            assert!(
                !spec.description.trim().is_empty(),
                "tool '{}' has empty description",
                spec.name
            );
            let schema = (spec.schema)();
            assert_eq!(
                schema.get("type").and_then(Value::as_str),
                Some("object"),
                "tool '{}' inputSchema must be an object",
                spec.name
            );
            if let Some(required) = schema.get("required").and_then(Value::as_array) {
                let props = schema
                    .get("properties")
                    .and_then(Value::as_object)
                    .unwrap_or_else(|| {
                        panic!(
                            "tool '{}' declares required fields without properties",
                            spec.name
                        )
                    });
                for field in required {
                    let key = field.as_str().unwrap_or_else(|| {
                        panic!("tool '{}' has non-string required field", spec.name)
                    });
                    assert!(
                        props.contains_key(key),
                        "tool '{}' required field '{}' missing from properties",
                        spec.name,
                        key
                    );
                }
            }
        }
    }

    #[test]
    fn shared_resources_and_prompts_are_well_formed() {
        let resources = shared_resources_json();
        assert_eq!(resources.len(), SHARED_MCP_RESOURCES.len());
        assert_eq!(
            resource_api_path("honk://rule-sets"),
            Some("/api/v1/rule-sets")
        );
        assert_eq!(resource_api_path("honk://unknown"), None);

        let prompts = shared_prompts_json();
        assert_eq!(prompts.len(), SHARED_MCP_PROMPTS.len());
        assert!(build_prompt_messages("diagnose_connectivity", &json!({})).is_ok());
        assert!(
            build_prompt_messages(
                "explain_domain_routing",
                &json!({ "domain": "example.com" })
            )
            .is_ok()
        );
        assert!(build_prompt_messages("explain_domain_routing", &json!({})).is_err());
        assert!(build_prompt_messages("review_config_health", &json!({})).is_ok());
        assert!(build_prompt_messages("missing_prompt", &json!({})).is_err());
    }

    fn healthy() -> DiagnosticsInputs {
        let rule = json!([{ "kind": "rule" }, { "kind": "fallback" }]);
        DiagnosticsInputs {
            runtime: Ok(json!({ "lifecycle": { "state": "running" }, "degradations": [] })),
            datapath: Ok(json!({ "state": "active" })),
            groups: Ok(json!([{ "id": "g1" }])),
            nodes: Ok(
                json!({ "nodes": [{ "health": [{ "state": "healthy" }] }, { "health": [] }] }),
            ),
            rules: Ok(json!({ "rules": rule })),
            rule_sets: Ok(json!({ "rule_sets": [] })),
            dns_rules: Ok(json!({ "request": rule, "response": [{ "kind": "fallback" }] })),
            tailscale: Ok(json!({ "instances": [{ "name": "ts0", "ready": true }] })),
            dns_probe: Some((
                "example.com".into(),
                Ok(json!({ "results": [{ "status": "NOERROR", "answers": [{}] }] })),
            )),
        }
    }

    #[test]
    fn diagnostics_report_what_the_api_says_and_unknown_when_it_says_nothing() {
        let out = evaluate_diagnostics(healthy());
        assert_eq!(out["overall"], "pass", "{out}");
        assert_eq!(out["summary"]["pass"], 9, "{out}");

        fn set(inputs: &mut DiagnosticsInputs, name: &str, value: Result<Value, String>) {
            match name {
                "runtime" => inputs.runtime = value,
                "datapath" => inputs.datapath = value,
                "groups" => inputs.groups = value,
                "nodes" => inputs.nodes = value,
                "rules" => inputs.rules = value,
                "rule_sets" => inputs.rule_sets = value,
                "dns_rules" => inputs.dns_rules = value,
                "tailscale" => inputs.tailscale = value,
                _ => inputs.dns_probe = Some(("example.com".into(), value)),
            }
        }
        let fallback = json!([{ "kind": "fallback" }]);
        let unavailable = json!({ "health": [{ "state": "unavailable" }] });
        let healthy_node = json!({ "health": [{ "state": "healthy" }] });
        for (name, value, expected) in [
            (
                "runtime",
                json!({ "lifecycle": { "state": "failed" } }),
                "fail",
            ),
            (
                "runtime",
                json!({ "lifecycle": { "state": "running" }, "degradations": [{ "component": "dns" }] }),
                "warn",
            ),
            ("datapath", json!({ "state": "degraded" }), "warn"),
            ("datapath", json!({ "state": "detached" }), "fail"),
            ("groups", json!([]), "warn"),
            ("groups", json!({ "groups": [{ "name": "g1" }] }), "pass"),
            ("nodes", json!({ "nodes": [] }), "warn"),
            ("nodes", json!({ "nodes": [unavailable] }), "fail"),
            (
                "nodes",
                json!({ "nodes": [healthy_node, unavailable] }),
                "warn",
            ),
            ("nodes", json!({ "nodes": [{ "health": [] }] }), "unknown"),
            (
                "nodes",
                json!({ "nodes": [healthy_node], "next_cursor": "more" }),
                "unknown",
            ),
            (
                "nodes",
                json!({ "nodes": [{ "health": [
                    { "purpose": "data", "state": "unavailable" },
                    { "purpose": "dns", "state": "healthy" }
                ] }] }),
                "fail",
            ),
            (
                "tailscale",
                json!({ "instances": [{ "name": "ts0", "ready": true, "exit_node": "a", "exit_node_active": false }] }),
                "warn",
            ),
            ("rules", json!({ "rules": fallback }), "warn"),
            (
                "dns_rules",
                json!({ "request": fallback, "response": fallback }),
                "warn",
            ),
            (
                "tailscale",
                json!({ "instances": [{ "name": "ts0", "ready": false }] }),
                "warn",
            ),
            (
                "dns_probe",
                json!({ "results": [{ "status": "NOERROR", "answers": [] }] }),
                "warn",
            ),
            (
                "dns_probe",
                json!({ "results": [{ "status": "TIMEOUT" }] }),
                "fail",
            ),
            (
                "dns_probe",
                json!({ "results": [{ "status": "NOERROR" }, { "status": "REFUSED" }] }),
                "warn",
            ),
        ] {
            let mut inputs = healthy();
            set(&mut inputs, name, Ok(value));
            let out = evaluate_diagnostics(inputs);
            let checks = out["checks"].as_array().unwrap();
            let check = checks.iter().find(|check| check["name"] == name).unwrap();
            assert_eq!(check["status"], expected, "{check}");
            assert_eq!(out["overall"], expected, "{out}");
        }
        for name in [
            "runtime",
            "datapath",
            "groups",
            "nodes",
            "rules",
            "rule_sets",
            "dns_rules",
            "tailscale",
            "dns_probe",
        ] {
            for (value, expected) in [
                (Ok(json!({ "other": 1 })), "unknown"),
                (Err("honk API returned HTTP 404: {}".to_owned()), "unknown"),
            ] {
                let mut inputs = healthy();
                set(&mut inputs, name, value);
                assert_eq!(evaluate_diagnostics(inputs)["overall"], expected, "{name}");
            }
            let mut inputs = healthy();
            set(&mut inputs, name, Err("connection refused".into()));
            let overall = evaluate_diagnostics(inputs)["overall"].clone();
            assert!(overall == "warn" || overall == "fail", "{name}: {overall}");
        }
    }

    #[test]
    fn a_datapath_without_ebpf_is_judged_by_its_inbounds() {
        let inbound = |state: &str| json!({ "type": "mixed", "tag": "in", "state": state });
        let report = |backend: &str, state: &str, inbound: Value| {
            json!({
                "backend": backend, "state": state, "ebpf": null,
                "tun": { "adapter_name": "honk0" }, "inbounds": [inbound]
            })
        };
        for (value, status, detail) in [
            (
                report("userspace_proxy", "active", inbound("listening")),
                "pass",
                "userspace proxy mode (no eBPF)",
            ),
            (
                report("userspace_proxy", "failed", inbound("stopped")),
                "fail",
                "state=failed; mixed 'in' is stopped",
            ),
            (
                report("tun", "active", inbound("listening")),
                "pass",
                "TUN mode, adapter honk0 is running (no eBPF)",
            ),
            (
                report("tun", "degraded", inbound("not_started")),
                "warn",
                "state=degraded; mixed 'in' is not_started",
            ),
            (
                json!({ "backend": "ebpf", "state": "active" }),
                "pass",
                "state=active",
            ),
        ] {
            assert_eq!(check_datapath(&value), (status, detail.to_owned()));
        }
    }

    #[test]
    fn arguments_outside_the_published_schema_are_refused() {
        for (name, args) in [
            ("get_status", Value::Null),
            ("get_status", json!({})),
            ("get_logs", json!({ "limit": 9999, "level": "warn" })),
            (
                "set_tailscale_exit_node",
                json!({ "name": "ts0", "exit_node": null }),
            ),
            (
                "patch_config_source",
                json!({ "target": "a", "replacement": "", "dry_run": true }),
            ),
        ] {
            assert_eq!(validate_args(name, &args, false), Ok(()), "{name} {args}");
        }
        for (name, args, reason) in [
            ("missing", json!({}), "unknown tool"),
            ("get_status", json!([]), "must be an object"),
            ("get_status", json!({ "device": "a" }), "unknown argument"),
            (
                "set_tailscale_exit_node",
                json!({ "name": "ts0", "exitnode": "a" }),
                "unknown argument",
            ),
            (
                "set_tailscale_exit_node",
                json!({ "name": "ts0" }),
                "missing required argument 'exit_node'",
            ),
            ("get_logs", json!({ "limit": 0 }), "at least 1"),
            ("get_logs", json!({ "level": "loud" }), "one of"),
            ("query_dns", json!({ "domain": "a", "types": [1] }), "type"),
        ] {
            let error = validate_args(name, &args, false).unwrap_err();
            assert!(error.contains(reason), "{name} {args}: {error}");
        }
        assert_eq!(
            validate_args("get_status", &json!({ "device": "a" }), true),
            Ok(())
        );
        // Every write tool: `dry_run` never turns into a real write.
        for spec in SHARED_MCP_TOOL_SPECS
            .iter()
            .filter(|spec| !is_read_only_mcp_tool(spec.name))
        {
            let schema = (spec.schema)();
            let mut args = Map::new();
            for key in schema["required"].as_array().into_iter().flatten() {
                let key = key.as_str().unwrap();
                let value = match schema["properties"][key]["type"].as_str() {
                    Some("integer") => json!(1),
                    Some("object") => json!({}),
                    Some("array") => json!([]),
                    _ => json!("x"),
                };
                args.insert(key.into(), value);
            }
            let valid = Value::Object(args.clone());
            assert_eq!(validate_args(spec.name, &valid, false), Ok(()));
            for value in [json!("true"), json!(1), Value::Null] {
                args.insert("dry_run".into(), value);
                let args = Value::Object(args.clone());
                let error = validate_args(spec.name, &args, false).unwrap_err();
                assert!(error.contains("dry_run"), "{}: {error}", spec.name);
            }
        }
    }

    #[test]
    fn a_write_needs_the_revision_it_is_based_on() {
        assert_eq!(if_match(Some("abc")).unwrap(), "\"abc\"");
        assert_eq!(if_match(Some("\"abc\"")).unwrap(), "\"abc\"");
        assert_eq!(if_match(Some("*")).unwrap(), "\"*\"");
        assert!(if_match(None).is_err());
        assert!(if_match(Some(" ")).is_err());
    }

    #[test]
    fn an_included_source_is_validated_beside_the_main_file() {
        let main = json!({ "id": "m", "kind": "main", "content": "main text" });
        let include = json!({ "id": "i", "kind": "include", "content": "old" });
        let config = json!({ "sources": [main, include] });
        assert_eq!(
            candidate_sources(&config, &main, "new"),
            json!([{ "id": "m", "content": "new" }])
        );
        assert_eq!(
            candidate_sources(&config, &include, "new"),
            json!([{ "id": "m", "content": "main text" }, { "id": "i", "content": "new" }])
        );
    }

    #[test]
    fn connections_are_filtered_in_every_list() {
        let all = json!({
            "tcp": [{ "domain": "A.example" }, { "domain": "b.example" }],
            "udp": [{ "domain": "a.example" }]
        });
        let mut found = all.clone();
        filter_connections(&mut found, Some("a.EXAMPLE"), 500);
        assert_eq!(found["tcp"], json!([{ "domain": "A.example" }]));
        assert_eq!(found["udp"], all["udp"]);
        let mut limited = all;
        filter_connections(&mut limited, None, 1);
        assert_eq!(limited["tcp"].as_array().unwrap().len(), 1);
        assert_eq!(limited["udp"], json!([]));
        assert_eq!(limited["truncated"], true);
        filter_connections(&mut found, Some("domain"), 500);
        assert_eq!(found["tcp"], json!([]), "field names are not searched");
        assert!(found.get("truncated").is_none());
    }

    #[test]
    fn summarize_trace_route_extracts_matched_rule_and_metadata() {
        let raw = json!({
            "mode": "simulation",
            "generation_id": "inst:7",
            "observed_at": "2026-12-22T00:00:00Z",
            "evaluations": [{
                "dst_ip": "1.1.1.1",
                "decision": "matched",
                "outbound": "proxy",
                "missing_inputs": [],
                "rules": [
                    { "rule_id": "inst:7:rule:0", "expression": "domain(a.com)", "result": "not_matched" },
                    { "rule_id": "inst:7:rule:1", "expression": "domain(example.com)", "result": "matched" },
                    { "rule_id": "inst:7:fallback", "expression": "fallback: direct", "result": "skipped" }
                ]
            }],
            "dns": []
        });
        let summary = summarize_trace_route(&raw);
        assert_eq!(summary["generation_id"], "inst:7");
        assert_eq!(summary["evaluated"], 3);
        assert_eq!(summary["matched_rule"]["index"], 1);
        assert_eq!(summary["matched_rule"]["expression"], "domain(example.com)");
        assert_eq!(summary["matched_rule"]["action"], "matched");
        assert_eq!(summary["matched_rule"]["outbound"], "proxy");
    }
}
