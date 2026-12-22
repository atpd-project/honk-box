use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::{Map, Value, json};

use crate::client::{HonkApiClient, encode_path_segment};
use crate::config::McpConfig;
use honk_adapter::redact_sensitive_lines;

#[derive(Clone, Copy)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub mutating: bool,
    pub schema: fn() -> Value,
}

fn with_device(mut properties: Map<String, Value>, required: &[&str]) -> Value {
    properties.insert(
        "device".into(),
        json!({
            "type": "string",
            "description": "Optional device profile name from config.toml (uses default device when omitted)."
        }),
    );
    let mut obj = Map::new();
    obj.insert("type".into(), json!("object"));
    obj.insert("properties".into(), Value::Object(properties));
    if !required.is_empty() {
        obj.insert("required".into(), json!(required));
    }
    Value::Object(obj)
}

fn empty_device_schema() -> Value {
    with_device(Map::new(), &[])
}

pub const TOOLS: &[ToolSpec] = &[
    ToolSpec {
        name: "list_devices",
        description: "List configured honk/Hurge devices (names and URLs; secrets are never returned).",
        mutating: false,
        schema: || json!({ "type": "object", "properties": {} }),
    },
    ToolSpec {
        name: "get_status",
        description: "Get live honk runtime status: version, uptime, active mode, memory, traffic, and health.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "get_datapath_diagnostics",
        description: "Inspect eBPF datapath health, hooks, interfaces, counters, and kernel diagnostics.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "detail".into(),
                json!({
                    "type": "string",
                    "enum": ["summary", "deep"],
                    "default": "summary",
                    "description": "Diagnostic detail level: 'summary' or 'deep'."
                }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "get_tailscale_status",
        description: "Inspect embedded Tailscale instances, self IPs, DERP region, peers, and exit node status.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "list_groups",
        description: "List all outbound proxy groups, their policy types, selected nodes, and member counts.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "get_group",
        description: "Get detailed members, active selection, and health/delay status of a specific proxy group.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "group_id".into(),
                json!({ "type": "string", "description": "Proxy group identifier or name." }),
            );
            with_device(props, &["group_id"])
        },
    },
    ToolSpec {
        name: "list_connections",
        description: "List active tracked connections with host, destination, UID/process, rule, and proxy chain.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 500, "description": "Optional max entries to return." }),
            );
            props.insert(
                "filter".into(),
                json!({ "type": "string", "description": "Optional case-insensitive substring filter on host, process, rule, or chain." }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "get_dns_logs",
        description: "Read recent DNS query logs from honk.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 500 }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "trace_route",
        description: "Dry-run honk's routing engine for a given domain/IP, port, protocol, and optional process name.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert("domain".into(), json!({ "type": "string" }));
            props.insert("dst_ip".into(), json!({ "type": "string" }));
            props.insert(
                "dst_port".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 65535, "default": 443 }),
            );
            props.insert(
                "network".into(),
                json!({ "type": "string", "enum": ["tcp", "udp"], "default": "tcp" }),
            );
            props.insert(
                "pname".into(),
                json!({ "type": "string", "description": "Optional process name." }),
            );
            props.insert(
                "resolve".into(),
                json!({ "type": "string", "enum": ["none", "live"], "default": "none" }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "get_logs",
        description: "Fetch recent honk core logs (optional limit).",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 500 }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "get_config",
        description: "Read active config metadata and optionally redacted config source text (auth_keys, secrets, and subscription tokens are always redacted).",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "include_source".into(),
                json!({ "type": "boolean", "default": false, "description": "Also fetch and redact the main config source content." }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "validate_config",
        description: "Dry-run validate a JSON configuration string against the target honk core without applying it.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "content".into(),
                json!({ "type": "string", "description": "Full JSON configuration text to validate." }),
            );
            with_device(props, &["content"])
        },
    },
    // --- Mutating tools (disabled in --read-only mode) ---
    ToolSpec {
        name: "set_mode",
        description: "Switch honk runtime routing mode (e.g. 'Rule', 'Global', 'Direct', or a custom mode) without restarting.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "mode".into(),
                json!({ "type": "string", "description": "Target mode name: Rule, Global, Direct, or a configured custom mode." }),
            );
            with_device(props, &["mode"])
        },
    },
    ToolSpec {
        name: "select_group_node",
        description: "Select a member node inside a selector proxy group.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("group_id".into(), json!({ "type": "string" }));
            props.insert("member_id".into(), json!({ "type": "string" }));
            props.insert(
                "network".into(),
                json!({ "type": "string", "enum": ["all", "tcp", "udp"], "default": "all" }),
            );
            with_device(props, &["group_id", "member_id"])
        },
    },
    ToolSpec {
        name: "probe_delay",
        description: "Start a latency/connectivity probe for a node or proxy group.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "target_type".into(),
                json!({ "type": "string", "enum": ["group", "node"], "default": "group" }),
            );
            props.insert("target_id".into(), json!({ "type": "string" }));
            props.insert(
                "kind".into(),
                json!({ "type": "string", "enum": ["http", "tcp_connect", "dns"], "default": "http" }),
            );
            with_device(props, &["target_id"])
        },
    },
    ToolSpec {
        name: "set_tailscale_exit_node",
        description: "Set or clear the Tailscale exit node for a named Tailscale instance (pass null or empty string to clear).",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "name".into(),
                json!({ "type": "string", "description": "Tailscale instance name." }),
            );
            props.insert(
                "exit_node".into(),
                json!({ "type": ["string", "null"], "description": "Exit node IP/hostname, or null to disable." }),
            );
            with_device(props, &["name"])
        },
    },
    ToolSpec {
        name: "flush_dns_cache",
        description: "Flush honk's DNS cache.",
        mutating: true,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "close_connection",
        description: "Terminate a specific active connection by its connection ID.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("connection_id".into(), json!({ "type": "string" }));
            with_device(props, &["connection_id"])
        },
    },
    ToolSpec {
        name: "close_all_connections",
        description: "Terminate all active tracked connections.",
        mutating: true,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "reload_config",
        description: "Trigger a hot reload of honk's active configuration.",
        mutating: true,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "update_config_source",
        description: "Validate and atomically replace a config source file (defaults to the primary config.json). Automatically supplies If-Match from the current revision if omitted.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("content".into(), json!({ "type": "string" }));
            props.insert("source_id".into(), json!({ "type": "string" }));
            props.insert("if_match".into(), json!({ "type": "string" }));
            with_device(props, &["content"])
        },
    },
    ToolSpec {
        name: "patch_config_source",
        description: "Search-and-replace a text snippet directly inside the live config source (defaults to primary config.json) without touching redacted secrets, then validate and atomically save.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("target".into(), json!({ "type": "string" }));
            props.insert("replacement".into(), json!({ "type": "string" }));
            props.insert("source_id".into(), json!({ "type": "string" }));
            props.insert(
                "replace_all".into(),
                json!({ "type": "boolean", "default": false }),
            );
            with_device(props, &["target", "replacement"])
        },
    },
    ToolSpec {
        name: "list_config_revisions",
        description: "List stored configuration revisions available for rollback.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "activate_config_revision",
        description: "Roll back / activate a previously stored configuration revision by revision number.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("number".into(), json!({ "type": "integer", "minimum": 1 }));
            with_device(props, &["number"])
        },
    },
    ToolSpec {
        name: "patch_group_config",
        description: "Patch runtime/source settings of a single proxy group (e.g. policy, check_url, interrupt_connections, tolerance).",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("group_id".into(), json!({ "type": "string" }));
            props.insert("patch".into(), json!({ "type": "object" }));
            with_device(props, &["group_id", "patch"])
        },
    },
    ToolSpec {
        name: "list_providers",
        description: "List all subscription/inline providers with traffic usage, expiry, and node counts.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 1000 }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "refresh_provider",
        description: "Trigger an asynchronous refresh of a subscription provider by provider ID.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("provider_id".into(), json!({ "type": "string" }));
            with_device(props, &["provider_id"])
        },
    },
    ToolSpec {
        name: "list_nodes",
        description: "List outbound nodes with protocol, provider/subscription tag, group membership, and health latency samples.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert("group_id".into(), json!({ "type": "string" }));
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 1000 }),
            );
            props.insert("cursor".into(), json!({ "type": "string" }));
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "get_node",
        description: "Get detailed information and health observations for a single outbound node by ID.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert("node_id".into(), json!({ "type": "string" }));
            with_device(props, &["node_id"])
        },
    },
    ToolSpec {
        name: "list_rules",
        description: "List active traffic routing rules.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "list_rule_sets",
        description: "List configured rule sets and their status.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "list_dns_rules",
        description: "List active DNS routing rules.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "query_dns",
        description: "Execute a live DNS query through honk's internal DNS router and inspect upstream routing and answers.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert("domain".into(), json!({ "type": "string" }));
            props.insert(
                "types".into(),
                json!({ "type": "array", "items": { "type": "string" } }),
            );
            props.insert(
                "detail".into(),
                json!({ "type": "string", "enum": ["summary", "full"], "default": "full" }),
            );
            with_device(props, &["domain"])
        },
    },
    ToolSpec {
        name: "list_dns_cache",
        description: "Inspect cached DNS entries in honk.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 500 }),
            );
            props.insert(
                "detail".into(),
                json!({ "type": "string", "enum": ["summary", "full"], "default": "summary" }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "list_flows",
        description: "List recent historical/active flows with routing decisions, outbound chain, and byte counters.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "limit".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 1000 }),
            );
            props.insert("cursor".into(), json!({ "type": "string" }));
            props.insert(
                "detail".into(),
                json!({ "type": "string", "enum": ["summary", "full"], "default": "summary" }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "get_flow",
        description: "Get detailed trace and metadata for a single flow by flow ID.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert("flow_id".into(), json!({ "type": "string" }));
            with_device(props, &["flow_id"])
        },
    },
    ToolSpec {
        name: "get_memory",
        description: "Get live process memory statistics (RSS, PSS, allocator stats).",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "get_outbounds",
        description: "Get live outbound runtime summary and per-outbound statistics.",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "get_runtime_settings",
        description: "Read current runtime settings (such as dynamic log level).",
        mutating: false,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "patch_runtime_settings",
        description: "Update runtime settings dynamically (e.g. {\"log\":{\"level\":\"debug\"}}) without restarting.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("settings".into(), json!({ "type": "object" }));
            with_device(props, &["settings"])
        },
    },
    ToolSpec {
        name: "get_operation",
        description: "Poll the status and result of an asynchronous honk operation (probe, provider refresh, reload).",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert("operation_id".into(), json!({ "type": "string" }));
            with_device(props, &["operation_id"])
        },
    },
    ToolSpec {
        name: "suspend",
        description: "Suspend honk traffic interception temporarily without exiting the daemon.",
        mutating: true,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "resume",
        description: "Resume honk traffic interception after a suspend.",
        mutating: true,
        schema: empty_device_schema,
    },
    ToolSpec {
        name: "reauth_tailscale",
        description: "Trigger re-authentication for a named embedded Tailscale instance.",
        mutating: true,
        schema: || {
            let mut props = Map::new();
            props.insert("name".into(), json!({ "type": "string" }));
            with_device(props, &["name"])
        },
    },
    ToolSpec {
        name: "run_diagnostics",
        description: "Run a one-shot pass/warn/fail self-check covering runtime health, datapath, groups, nodes, rules, DNS rules, Tailscale, and optional live DNS probe.",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "probe_domain".into(),
                json!({
                    "type": "string",
                    "description": "Optional domain to resolve through honk's internal DNS router during the check."
                }),
            );
            with_device(props, &[])
        },
    },
    ToolSpec {
        name: "watch_events",
        description: "Bounded long-poll for recent/live honk runtime events (stops on timeout or max_events; never streams indefinitely).",
        mutating: false,
        schema: || {
            let mut props = Map::new();
            props.insert(
                "kinds".into(),
                json!({
                    "type": "array",
                    "items": {
                        "type": "string",
                        "enum": ["stream.ready", "runtime.updated", "flow.updated", "flow.gap", "operation.updated", "generation.changed"]
                    },
                    "description": "Optional event kind filter list."
                }),
            );
            props.insert(
                "flow_id".into(),
                json!({ "type": "string", "description": "Optional flow ID filter." }),
            );
            props.insert(
                "timeout_secs".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 30, "default": 5 }),
            );
            props.insert(
                "max_events".into(),
                json!({ "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }),
            );
            with_device(props, &[])
        },
    },
];

pub fn list_tools_json(read_only: bool) -> Vec<Value> {
    TOOLS
        .iter()
        .filter(|spec| !read_only || !spec.mutating)
        .map(|spec| {
            json!({
                "name": spec.name,
                "description": spec.description,
                "inputSchema": (spec.schema)(),
            })
        })
        .collect()
}

pub async fn dispatch_tool(config: &McpConfig, name: &str, args: &Value) -> Result<Value> {
    let Some(spec) = TOOLS.iter().find(|t| t.name == name) else {
        bail!("unknown tool '{name}'");
    };
    if config.read_only && spec.mutating {
        bail!("tool '{name}' is disabled because honk-mcp is running in --read-only mode");
    }

    if name == "list_devices" {
        let devices: Vec<Value> = config
            .devices
            .iter()
            .map(|(dev_name, profile)| {
                json!({
                    "name": dev_name,
                    "url": profile.url,
                    "default": config.default_device.as_deref() == Some(dev_name.as_str()),
                    "has_secret": profile.bearer_secret().is_some(),
                })
            })
            .collect();
        return Ok(json!({
            "read_only": config.read_only,
            "default_device": config.default_device,
            "devices": devices,
        }));
    }

    let device_arg = args.get("device").and_then(Value::as_str);
    let (_device_name, profile) = config.resolve(device_arg)?;
    let client = HonkApiClient::from_profile(profile)?;

    match name {
        "get_status" => client.get_json("/api/v1/runtime").await,
        "get_datapath_diagnostics" => {
            let detail = match args.get("detail").and_then(Value::as_str) {
                Some("deep") => "deep",
                _ => "summary",
            };
            client
                .get_json(&format!(
                    "/api/v1/x-honk/datapath/diagnostics?detail={detail}"
                ))
                .await
        }
        "get_tailscale_status" => client.get_json("/api/v1/x-honk/tailscale").await,
        "list_groups" => client.get_json("/api/v1/groups").await,
        "get_group" => {
            let group_id = required_str(args, "group_id")?;
            client
                .get_json(&format!("/api/v1/groups/{}", encode_path_segment(group_id)))
                .await
        }
        "list_connections" => {
            let mut data = client.get_json("/api/v1/connections").await?;
            let filter = args
                .get("filter")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .map(|n| n.clamp(1, 500) as usize);

            if let Some(items) = data.get_mut("items").and_then(Value::as_array_mut) {
                if let Some(needle) = &filter {
                    items.retain(|item| item.to_string().to_ascii_lowercase().contains(needle));
                }
                if let Some(max) = limit {
                    items.truncate(max);
                }
            }
            Ok(data)
        }
        "get_dns_logs" => {
            let mut path = "/api/v1/dns/log".to_owned();
            if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
                path.push_str(&format!("?limit={}", limit.clamp(1, 500)));
            }
            client.get_json(&path).await
        }
        "trace_route" => {
            let network = args.get("network").and_then(Value::as_str).unwrap_or("tcp");
            let dst_port = args.get("dst_port").and_then(Value::as_u64).unwrap_or(443);
            let resolve = args
                .get("resolve")
                .and_then(Value::as_str)
                .unwrap_or("none");
            let mut input = Map::new();
            input.insert("network".into(), json!(network));
            input.insert("dst_port".into(), json!(dst_port));
            if let Some(domain) = args
                .get("domain")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                input.insert("domain".into(), json!(domain));
            }
            if let Some(dst_ip) = args
                .get("dst_ip")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                input.insert("dst_ip".into(), json!(dst_ip));
            }
            if let Some(pname) = args
                .get("pname")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                input.insert("pname".into(), json!(pname));
            }
            let body = json!({
                "input": Value::Object(input),
                "resolve": resolve,
            });
            client.post_json("/api/v1/routing/trace", Some(&body)).await
        }
        "get_logs" => {
            let mut path = "/api/v1/logs".to_owned();
            if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
                path.push_str(&format!("?limit={}", limit.clamp(1, 500)));
            }
            client.get_json(&path).await
        }
        "get_config" => {
            let mut meta = client.get_json("/api/v1/config").await?;
            let include_source = args
                .get("include_source")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if include_source
                && let Some(source_id) = meta
                    .get("sources")
                    .and_then(Value::as_array)
                    .and_then(|arr| arr.first())
                    .and_then(|s| s.get("id"))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                && let Ok(mut src) = client
                    .get_json(&format!(
                        "/api/v1/config/sources/{}",
                        encode_path_segment(&source_id)
                    ))
                    .await
            {
                if let Some(content) = src.get("content").and_then(Value::as_str) {
                    src["content"] = Value::String(redact_sensitive_lines(content));
                }
                if let Some(obj) = meta.as_object_mut() {
                    obj.insert("primary_source".into(), src);
                }
            }
            Ok(meta)
        }
        "validate_config" => {
            let content = required_str(args, "content")?;
            let body = json!({
                "sources": [{ "content": content }],
                "mode": "full",
            });
            client
                .post_json("/api/v1/config/validate", Some(&body))
                .await
        }
        "set_mode" => {
            let mode = required_str(args, "mode")?;
            client
                .put_json("/api/v1/x-honk/runtime/mode", &json!({ "mode": mode }))
                .await
        }
        "select_group_node" => {
            let group_id = required_str(args, "group_id")?;
            let member_id = required_str(args, "member_id")?;
            let network = args.get("network").and_then(Value::as_str).unwrap_or("all");
            client
                .put_json(
                    &format!("/api/v1/groups/{}/selection", encode_path_segment(group_id)),
                    &json!({ "member_id": member_id, "network": network }),
                )
                .await
        }
        "probe_delay" => {
            let target_type = args
                .get("target_type")
                .and_then(Value::as_str)
                .unwrap_or("group");
            let target_id = required_str(args, "target_id")?;
            let kind = args.get("kind").and_then(Value::as_str).unwrap_or("http");
            let target = if target_type == "node" {
                json!({ "type": "node", "node_id": target_id })
            } else {
                json!({ "type": "group", "group_id": target_id })
            };
            let body = json!({
                "target": target,
                "kind": kind,
                "transport": ["tcp"],
                "ip_version": "any",
                "warmth": "cold",
            });
            client.post_json("/api/v1/probes", Some(&body)).await
        }
        "set_tailscale_exit_node" => {
            let ts_name = required_str(args, "name")?;
            let exit_node = args
                .get("exit_node")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            client
                .put_json(
                    &format!(
                        "/api/v1/x-honk/tailscale/{}/exit-node",
                        encode_path_segment(ts_name)
                    ),
                    &json!({ "exit_node": exit_node }),
                )
                .await
        }
        "flush_dns_cache" => client.post_json("/api/v1/dns/cache/flush", None).await,
        "close_connection" => {
            let conn_id = required_str(args, "connection_id")?;
            client
                .delete_json(&format!(
                    "/api/v1/connections/{}",
                    encode_path_segment(conn_id)
                ))
                .await
        }
        "close_all_connections" => client.delete_json("/api/v1/connections").await,
        "reload_config" => client.post_json("/api/v1/operations/reload", None).await,
        "update_config_source" => {
            let content = required_str(args, "content")?;
            let source_id = resolve_source_id(&client, args).await?;
            let if_match = match args
                .get("if_match")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                Some(v) => v.to_owned(),
                None => {
                    let src = client
                        .get_json(&format!(
                            "/api/v1/config/sources/{}",
                            encode_path_segment(&source_id)
                        ))
                        .await?;
                    src.get("sha256")
                        .and_then(Value::as_str)
                        .map(|sha| format!("\"{sha}\""))
                        .unwrap_or_else(|| "*".to_owned())
                }
            };
            client
                .put_json_with_headers(
                    &format!("/api/v1/config/sources/{}", encode_path_segment(&source_id)),
                    &json!({ "content": content }),
                    &[("if-match", &if_match)],
                )
                .await
        }
        "patch_config_source" => {
            let target = args
                .get("target")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow::anyhow!("missing required string parameter 'target'"))?;
            let replacement = args
                .get("replacement")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    anyhow::anyhow!("missing required string parameter 'replacement'")
                })?;
            let replace_all = args
                .get("replace_all")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let source_id = resolve_source_id(&client, args).await?;
            let src = client
                .get_json(&format!(
                    "/api/v1/config/sources/{}",
                    encode_path_segment(&source_id)
                ))
                .await?;
            let current = src
                .get("content")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow::anyhow!("config source content unavailable"))?;
            let matches = current.matches(target).count();
            if matches == 0 {
                bail!("target text not found in config source");
            }
            if matches > 1 && !replace_all {
                bail!("target text matched {matches} times; narrow target or set replace_all=true");
            }
            let updated = if replace_all {
                current.replace(target, replacement)
            } else {
                current.replacen(target, replacement, 1)
            };
            let if_match = src
                .get("sha256")
                .and_then(Value::as_str)
                .map(|sha| format!("\"{sha}\""))
                .unwrap_or_else(|| "*".to_owned());
            client
                .put_json_with_headers(
                    &format!("/api/v1/config/sources/{}", encode_path_segment(&source_id)),
                    &json!({ "content": updated }),
                    &[("if-match", &if_match)],
                )
                .await
        }
        "list_config_revisions" => client.get_json("/api/v1/x-honk/config/revisions").await,
        "activate_config_revision" => {
            let number = args
                .get("number")
                .and_then(Value::as_u64)
                .filter(|&n| n >= 1)
                .ok_or_else(|| anyhow::anyhow!("missing required integer parameter 'number'"))?;
            client
                .post_json(
                    &format!("/api/v1/x-honk/config/revisions/{number}/activate"),
                    None,
                )
                .await
        }
        "patch_group_config" => {
            let group_id = required_str(args, "group_id")?;
            let patch = args
                .get("patch")
                .filter(|v| v.is_object())
                .ok_or_else(|| anyhow::anyhow!("missing required object parameter 'patch'"))?;
            let group = client
                .get_json(&format!("/api/v1/groups/{}", encode_path_segment(group_id)))
                .await?;
            let if_match = group
                .get("config_revision")
                .and_then(Value::as_str)
                .map(|rev| format!("\"{rev}\""))
                .unwrap_or_else(|| "*".to_owned());
            client
                .patch_json(
                    &format!("/api/v1/groups/{}/config", encode_path_segment(group_id)),
                    patch,
                    &[("if-match", &if_match)],
                )
                .await
        }
        "list_providers" => {
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(200)
                .clamp(1, 1000);
            client
                .get_json(&format!("/api/v1/providers?limit={limit}"))
                .await
        }
        "refresh_provider" => {
            let provider_id = required_str(args, "provider_id")?;
            client
                .post_json(
                    &format!(
                        "/api/v1/providers/{}/refresh",
                        encode_path_segment(provider_id)
                    ),
                    None,
                )
                .await
        }
        "list_nodes" => {
            let mut params = Vec::new();
            if let Some(group_id) = args
                .get("group_id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                params.push(format!("group_id={}", encode_path_segment(group_id)));
            }
            if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
                params.push(format!("limit={}", limit.clamp(1, 1000)));
            }
            if let Some(cursor) = args
                .get("cursor")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                params.push(format!("cursor={}", encode_path_segment(cursor)));
            }
            let path = if params.is_empty() {
                "/api/v1/nodes".to_owned()
            } else {
                format!("/api/v1/nodes?{}", params.join("&"))
            };
            client.get_json(&path).await
        }
        "get_node" => {
            let node_id = required_str(args, "node_id")?;
            client
                .get_json(&format!("/api/v1/nodes/{}", encode_path_segment(node_id)))
                .await
        }
        "list_rules" => client.get_json("/api/v1/rules").await,
        "list_rule_sets" => client.get_json("/api/v1/rule-sets").await,
        "list_dns_rules" => client.get_json("/api/v1/dns/rules").await,
        "query_dns" => {
            let domain = required_str(args, "domain")?;
            let detail = match args.get("detail").and_then(Value::as_str) {
                Some("summary") => "summary",
                _ => "full",
            };
            let mut payload = Map::new();
            payload.insert("domain".into(), json!(domain));
            if let Some(types) = args.get("types").and_then(Value::as_array) {
                payload.insert("types".into(), Value::Array(types.clone()));
            }
            client
                .post_json(
                    &format!("/api/v1/dns/query?detail={detail}"),
                    Some(&Value::Object(payload)),
                )
                .await
        }
        "list_dns_cache" => {
            let detail = match args.get("detail").and_then(Value::as_str) {
                Some("full") => "full",
                _ => "summary",
            };
            let mut path = format!("/api/v1/dns/cache?detail={detail}");
            if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
                use std::fmt::Write as _;
                let _ = write!(path, "&limit={}", limit.clamp(1, 500));
            }
            client.get_json(&path).await
        }
        "list_flows" => {
            let detail = match args.get("detail").and_then(Value::as_str) {
                Some("full") => "full",
                _ => "summary",
            };
            let mut params = vec![format!("detail={detail}")];
            if let Some(limit) = args.get("limit").and_then(Value::as_u64) {
                params.push(format!("limit={}", limit.clamp(1, 1000)));
            }
            if let Some(cursor) = args
                .get("cursor")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                params.push(format!("cursor={}", encode_path_segment(cursor)));
            }
            client
                .get_json(&format!("/api/v1/flows?{}", params.join("&")))
                .await
        }
        "get_flow" => {
            let flow_id = required_str(args, "flow_id")?;
            client
                .get_json(&format!("/api/v1/flows/{}", encode_path_segment(flow_id)))
                .await
        }
        "get_memory" => client.get_json("/api/v1/runtime/memory").await,
        "get_outbounds" => client.get_json("/api/v1/runtime/outbounds").await,
        "get_runtime_settings" => client.get_json("/api/v1/runtime/settings").await,
        "patch_runtime_settings" => {
            let settings = args
                .get("settings")
                .filter(|v| v.is_object())
                .ok_or_else(|| anyhow::anyhow!("missing required object parameter 'settings'"))?;
            client
                .patch_json("/api/v1/runtime/settings", settings, &[])
                .await
        }
        "get_operation" => {
            let op_id = required_str(args, "operation_id")?;
            client
                .get_json(&format!(
                    "/api/v1/operations/{}",
                    encode_path_segment(op_id)
                ))
                .await
        }
        "suspend" => client.post_json("/api/v1/operations/suspend", None).await,
        "resume" => client.post_json("/api/v1/operations/resume", None).await,
        "reauth_tailscale" => {
            let ts_name = required_str(args, "name")?;
            client
                .post_json(
                    &format!(
                        "/api/v1/x-honk/tailscale/{}/reauth",
                        encode_path_segment(ts_name)
                    ),
                    None,
                )
                .await
        }
        "run_diagnostics" => {
            let mut checks = Vec::new();
            let mut pass = 0usize;
            let mut warn = 0usize;
            let mut fail = 0usize;
            let mut record = |name: &str, status: &str, detail: String| {
                match status {
                    "pass" => pass += 1,
                    "warn" => warn += 1,
                    _ => fail += 1,
                }
                checks.push(json!({
                    "name": name,
                    "status": status,
                    "detail": detail,
                }));
            };

            let runtime = match client.get_json("/api/v1/runtime").await {
                Ok(v) => {
                    let mode = v.get("mode").and_then(Value::as_str).unwrap_or("unknown");
                    let version = v
                        .get("version")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown");
                    record("runtime", "pass", format!("version={version} mode={mode}"));
                    Some(v)
                }
                Err(e) => {
                    record("runtime", "fail", e.to_string());
                    None
                }
            };

            let datapath = match client
                .get_json("/api/v1/x-honk/datapath/diagnostics?detail=summary")
                .await
            {
                Ok(v) => {
                    let healthy = v.get("healthy").and_then(Value::as_bool).unwrap_or(true);
                    let status_str = if healthy { "pass" } else { "warn" };
                    let summary = v
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or(if healthy { "healthy" } else { "degraded" });
                    record("datapath", status_str, format!("status={summary}"));
                    Some(v)
                }
                Err(e) => {
                    record("datapath", "warn", e.to_string());
                    None
                }
            };

            match client.get_json("/api/v1/groups").await {
                Ok(v) => {
                    let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
                    let status_str = if count > 0 { "pass" } else { "warn" };
                    record("groups", status_str, format!("count={count}"));
                }
                Err(e) => record("groups", "fail", e.to_string()),
            }

            match client.get_json("/api/v1/nodes?limit=200").await {
                Ok(v) => {
                    let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
                    let status_str = if count > 0 { "pass" } else { "warn" };
                    record("nodes", status_str, format!("sampled_count={count}"));
                }
                Err(e) => record("nodes", "fail", e.to_string()),
            }

            match client.get_json("/api/v1/rules").await {
                Ok(v) => {
                    let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
                    let status_str = if count > 0 { "pass" } else { "warn" };
                    record("rules", status_str, format!("count={count}"));
                }
                Err(e) => record("rules", "fail", e.to_string()),
            }

            match client.get_json("/api/v1/rule-sets").await {
                Ok(v) => {
                    let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
                    record("rule_sets", "pass", format!("count={count}"));
                }
                Err(e) => record("rule_sets", "warn", e.to_string()),
            }

            match client.get_json("/api/v1/dns/rules").await {
                Ok(v) => {
                    let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
                    let status_str = if count > 0 { "pass" } else { "warn" };
                    record("dns_rules", status_str, format!("count={count}"));
                }
                Err(e) => record("dns_rules", "fail", e.to_string()),
            }

            match client.get_json("/api/v1/x-honk/tailscale").await {
                Ok(v) => {
                    let count = v
                        .get("instances")
                        .or_else(|| v.get("items"))
                        .and_then(Value::as_array)
                        .map_or(0, Vec::len);
                    record("tailscale", "pass", format!("instances={count}"));
                }
                Err(e) => record("tailscale", "warn", e.to_string()),
            }

            if let Some(domain) = args
                .get("probe_domain")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let payload = json!({ "domain": domain });
                match client
                    .post_json("/api/v1/dns/query?detail=summary", Some(&payload))
                    .await
                {
                    Ok(_) => record("dns_probe", "pass", format!("resolved {domain}")),
                    Err(e) => record("dns_probe", "fail", e.to_string()),
                }
            }

            let overall = if fail > 0 {
                "fail"
            } else if warn > 0 {
                "warn"
            } else {
                "pass"
            };
            Ok(json!({
                "overall": overall,
                "summary": { "pass": pass, "warn": warn, "fail": fail },
                "checks": checks,
                "runtime": runtime,
                "datapath": datapath,
            }))
        }
        "watch_events" => {
            let mut params = Vec::new();
            if let Some(kinds) = args.get("kinds").and_then(Value::as_array) {
                let list: Vec<&str> = kinds
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                if !list.is_empty() {
                    params.push(format!("kinds={}", list.join(",")));
                }
            }
            if let Some(flow_id) = args
                .get("flow_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                params.push(format!("flow_id={}", encode_path_segment(flow_id)));
            }
            let timeout_secs = args
                .get("timeout_secs")
                .and_then(Value::as_u64)
                .unwrap_or(5)
                .clamp(1, 30);
            let max_events = args
                .get("max_events")
                .and_then(Value::as_u64)
                .unwrap_or(20)
                .clamp(1, 100) as usize;
            let path = if params.is_empty() {
                "/api/v1/events".to_owned()
            } else {
                format!("/api/v1/events?{}", params.join("&"))
            };
            client
                .get_sse_events(&path, Duration::from_secs(timeout_secs), max_events)
                .await
        }
        _ => bail!("unhandled tool '{name}'"),
    }
}

async fn resolve_source_id(client: &HonkApiClient, args: &Value) -> Result<String> {
    if let Some(id) = args
        .get("source_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(id.to_owned());
    }
    let meta = client.get_json("/api/v1/config").await?;
    meta.get("sources")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|s| s.get("id"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!("primary config source id not found"))
}

fn required_str<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow::anyhow!("missing required string parameter '{key}'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_hides_mutating_tools() {
        let all = list_tools_json(false);
        let ro = list_tools_json(true);
        assert!(all.len() > ro.len());
        assert!(ro.iter().all(|t| t["name"] != "set_mode"));
        assert!(ro.iter().all(|t| t["name"] != "reauth_tailscale"));
        assert!(ro.iter().any(|t| t["name"] == "get_status"));
        assert!(ro.iter().any(|t| t["name"] == "run_diagnostics"));
        assert!(ro.iter().any(|t| t["name"] == "watch_events"));
    }

    #[test]
    fn stdio_tools_match_shared_catalog() {
        use std::collections::BTreeSet;
        let actual: BTreeSet<&str> = TOOLS
            .iter()
            .map(|t| t.name)
            .filter(|&name| name != "list_devices")
            .collect();
        let expected: BTreeSet<&str> = honk_adapter::SHARED_MCP_TOOLS.iter().copied().collect();
        assert_eq!(
            actual, expected,
            "honk-mcp tools drifted from honk_adapter::SHARED_MCP_TOOLS"
        );
    }

    #[tokio::test]
    async fn read_only_blocks_mutating_dispatch() {
        let cfg =
            McpConfig::load(None, Some("http://127.0.0.1:9080".into()), None, None, true).unwrap();
        let err = dispatch_tool(&cfg, "set_mode", &json!({ "mode": "Direct" }))
            .await
            .unwrap_err();
        assert!(err.to_string().contains("--read-only"));
    }

    #[tokio::test]
    async fn list_devices_does_not_leak_secret() {
        let cfg = McpConfig::load(
            None,
            Some("http://100.64.0.10:9080".into()),
            Some("my-secret".into()),
            Some("y700".into()),
            false,
        )
        .unwrap();
        let out = dispatch_tool(&cfg, "list_devices", &json!({}))
            .await
            .unwrap();
        let text = out.to_string();
        assert!(!text.contains("my-secret"));
        assert!(text.contains("y700"));
        assert!(text.contains("100.64.0.10:9080"));
    }

    #[test]
    fn read_only_flags_match_shared_allowlist() {
        for spec in TOOLS {
            if spec.name == "list_devices" {
                assert!(!spec.mutating);
                continue;
            }
            assert_eq!(
                !spec.mutating,
                honk_adapter::is_read_only_mcp_tool(spec.name),
                "tool '{}' mutating flag drifted from honk_adapter::is_read_only_mcp_tool",
                spec.name
            );
        }
    }

    #[test]
    fn stdio_tool_schemas_are_well_formed() {
        for spec in TOOLS {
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
}
