use serde_json::{Value, json};

use crate::is_read_only_mcp_tool;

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
        description: "Get live honk runtime status: version, uptime, active mode, memory, traffic, and health.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "get_datapath_diagnostics",
        description: "Inspect eBPF datapath health, hooks, interfaces, counters, and kernel diagnostics.",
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
        description: "List active tracked connections with host, destination, UID/process, rule, and proxy chain.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500 },
                    "filter": { "type": "string" }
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
        description: "Dry-run honk's routing engine for a given domain/IP, port, protocol, and optional process name.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "domain": { "type": "string" },
                    "dst_ip": { "type": "string" },
                    "dst_port": { "type": "integer", "minimum": 1, "maximum": 65535, "default": 443 },
                    "network": { "type": "string", "enum": ["tcp", "udp"], "default": "tcp" },
                    "pname": { "type": "string" },
                    "resolve": { "type": "string", "enum": ["none", "live"], "default": "none" },
                    "detail": { "type": "string", "enum": ["summary", "full"], "default": "full" }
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
                    "network": { "type": "string", "enum": ["all", "tcp", "udp"], "default": "all" }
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
                "required": ["name"]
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
        description: "Validate and atomically replace a config source file (defaults to the primary config.json). Automatically supplies If-Match from the current revision if omitted.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "content": { "type": "string" },
                    "source_id": { "type": "string" },
                    "if_match": { "type": "string" }
                },
                "required": ["content"]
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
        description: "Patch runtime/source settings of a single proxy group (e.g. policy, check_url, interrupt_connections, tolerance).",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "group_id": { "type": "string" },
                    "patch": { "type": "object" },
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
        description: "List configured rule sets and their status.",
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
                    "types": { "type": "array", "items": { "type": "string" } },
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
        name: "suspend",
        description: "Suspend honk traffic interception temporarily without exiting the daemon.",
        schema: empty_schema,
    },
    McpToolSpec {
        name: "resume",
        description: "Resume honk traffic interception after a suspend.",
        schema: empty_schema,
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
        description: "Run a one-shot pass/warn/fail self-check covering runtime health, datapath, groups, nodes, rules, DNS rules, Tailscale, and optional live DNS probe.",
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

pub fn shared_tool_specs_json(with_device: bool) -> Vec<Value> {
    SHARED_MCP_TOOL_SPECS
        .iter()
        .map(|spec| {
            let mut schema = (spec.schema)();
            if with_device
                && let Some(props) = schema.get_mut("properties").and_then(Value::as_object_mut)
            {
                props.insert(
                    "device".into(),
                    json!({
                        "type": "string",
                        "description": "Optional device profile name from config.toml (uses default device when omitted)."
                    }),
                );
            }
            json!({
                "name": spec.name,
                "description": spec.description,
                "inputSchema": schema,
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
        description: "Live honk runtime status, version, mode, memory, and traffic summary.",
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
        description: "Configured rule sets and their status.",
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
                    "Run run_diagnostics(probe_domain=\"{d}\"), get_datapath_diagnostics, and trace_route(domain=\"{d}\"). Summarize any warn/fail checks and propose concrete next steps."
                ),
                None => "Run run_diagnostics, get_datapath_diagnostics, and list_groups. Summarize any warn/fail checks, unhealthy groups, and recent error logs from get_logs(level=\"warn\").".to_owned(),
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
                "Call query_dns(domain=\"{domain}\") and trace_route(domain=\"{domain}\", dst_port={dst_port}, network=\"{network}\", resolve=\"live\"). Explain the matched DNS rule, traffic rule, target group, and final outbound."
            )
        }
        "review_config_health" => "Read honk://config, honk://groups, honk://rules, honk://rule-sets, and honk://dns/rules. Check for empty rule lists, unused or unhealthy groups, and recent warnings via get_logs(level=\"warn\").".to_owned(),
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

pub fn evaluate_diagnostics(inputs: DiagnosticsInputs) -> Value {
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

    let runtime = match inputs.runtime {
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
            record("runtime", "fail", e);
            None
        }
    };

    let datapath = match inputs.datapath {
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
            record("datapath", "warn", e);
            None
        }
    };

    match inputs.groups {
        Ok(v) => {
            let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
            let status_str = if count > 0 { "pass" } else { "warn" };
            record("groups", status_str, format!("count={count}"));
        }
        Err(e) => record("groups", "fail", e),
    }

    match inputs.nodes {
        Ok(v) => {
            let items = v
                .get("items")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let count = items.len();
            let mut healthy = 0usize;
            let mut degraded = 0usize;
            let mut unknown = 0usize;
            for node in items {
                let health = node
                    .get("health")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                if health.iter().any(|h| {
                    h.get("state")
                        .and_then(Value::as_str)
                        .is_some_and(|s| s.eq_ignore_ascii_case("healthy"))
                }) {
                    healthy += 1;
                } else if health.iter().any(|h| {
                    h.get("state").and_then(Value::as_str).is_some_and(|s| {
                        s.eq_ignore_ascii_case("degraded")
                            || s.eq_ignore_ascii_case("unhealthy")
                            || s.eq_ignore_ascii_case("failed")
                    })
                }) {
                    degraded += 1;
                } else {
                    unknown += 1;
                }
            }
            let status_str = if count == 0 {
                "warn"
            } else if healthy == 0 && degraded > 0 {
                "fail"
            } else if degraded > 0 {
                "warn"
            } else {
                "pass"
            };
            record(
                "nodes",
                status_str,
                format!(
                    "sampled_count={count} healthy={healthy} degraded={degraded} unknown={unknown}"
                ),
            );
        }
        Err(e) => record("nodes", "fail", e),
    }

    match inputs.rules {
        Ok(v) => {
            let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
            let status_str = if count > 0 { "pass" } else { "warn" };
            record("rules", status_str, format!("count={count}"));
        }
        Err(e) => record("rules", "fail", e),
    }

    match inputs.rule_sets {
        Ok(v) => {
            let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
            let status_str = if count > 0 { "pass" } else { "warn" };
            record("rule_sets", status_str, format!("count={count}"));
        }
        Err(e) => record("rule_sets", "warn", e),
    }

    match inputs.dns_rules {
        Ok(v) => {
            let count = v.get("items").and_then(Value::as_array).map_or(0, Vec::len);
            let status_str = if count > 0 { "pass" } else { "warn" };
            record("dns_rules", status_str, format!("count={count}"));
        }
        Err(e) => record("dns_rules", "fail", e),
    }

    match inputs.tailscale {
        Ok(v) => {
            let count = v
                .get("instances")
                .or_else(|| v.get("items"))
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            record("tailscale", "pass", format!("instances={count}"));
        }
        Err(e) => record("tailscale", "warn", e),
    }

    if let Some((domain, result)) = inputs.dns_probe {
        match result {
            Ok(_) => record("dns_probe", "pass", format!("resolved {domain}")),
            Err(e) => record("dns_probe", "fail", e),
        }
    }

    let overall = if fail > 0 {
        "fail"
    } else if warn > 0 {
        "warn"
    } else {
        "pass"
    };
    json!({
        "overall": overall,
        "summary": { "pass": pass, "warn": warn, "fail": fail },
        "checks": checks,
        "runtime": runtime,
        "datapath": datapath,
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

    #[test]
    fn evaluate_diagnostics_checks_node_health_and_empty_rule_sets() {
        let out = evaluate_diagnostics(DiagnosticsInputs {
            runtime: Ok(json!({ "version": "0.1.0", "mode": "Rule" })),
            datapath: Ok(json!({ "healthy": true, "status": "healthy" })),
            groups: Ok(json!({ "items": [{ "id": "g1" }] })),
            nodes: Ok(json!({
                "items": [
                    { "id": "n1", "health": [{ "state": "healthy" }] },
                    { "id": "n2", "health": [{ "state": "degraded" }] },
                    { "id": "n3", "health": [] }
                ]
            })),
            rules: Ok(json!({ "items": [{ "id": "r1" }] })),
            rule_sets: Ok(json!({ "items": [] })),
            dns_rules: Ok(json!({ "items": [{ "id": "d1" }] })),
            tailscale: Ok(json!({ "instances": [] })),
            dns_probe: None,
        });
        assert_eq!(out["overall"], "warn");
        let checks = out["checks"].as_array().unwrap();
        let nodes = checks.iter().find(|c| c["name"] == "nodes").unwrap();
        assert_eq!(nodes["status"], "warn");
        assert!(
            nodes["detail"]
                .as_str()
                .unwrap()
                .contains("healthy=1 degraded=1 unknown=1")
        );
        let rule_sets = checks.iter().find(|c| c["name"] == "rule_sets").unwrap();
        assert_eq!(rule_sets["status"], "warn");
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
