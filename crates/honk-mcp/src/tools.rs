use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::{Map, Value, json};

use crate::client::{HonkApiClient, encode_path_segment};
use crate::config::McpConfig;
use honk_adapter::{is_read_only_mcp_tool, mcp_tools, redact_sensitive_lines};

pub fn list_tools_json(read_only: bool) -> Vec<Value> {
    let mut tools = Vec::with_capacity(mcp_tools::SHARED_MCP_TOOL_SPECS.len() + 1);
    tools.push(mcp_tools::list_devices_tool_json());
    tools.extend(mcp_tools::shared_tool_specs_json(true));
    if read_only {
        tools.retain(|t| {
            let name = t.get("name").and_then(Value::as_str).unwrap_or("");
            name == "list_devices" || is_read_only_mcp_tool(name)
        });
    }
    tools
}

pub async fn dispatch_tool(config: &McpConfig, name: &str, args: &Value) -> Result<Value> {
    let known = name == "list_devices"
        || mcp_tools::SHARED_MCP_TOOL_SPECS
            .iter()
            .any(|t| t.name == name);
    if !known {
        bail!("unknown tool '{name}'");
    }
    if config.read_only && name != "list_devices" && !is_read_only_mcp_tool(name) {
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
            let dry_run = args
                .get("dry_run")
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
            if dry_run {
                let validation = client
                    .post_json(
                        "/api/v1/config/validate",
                        Some(&json!({
                            "sources": [{ "content": updated }],
                            "mode": "full",
                        })),
                    )
                    .await?;
                return Ok(json!({
                    "dry_run": true,
                    "source_id": source_id,
                    "matches": matches,
                    "if_match": if_match,
                    "validation": validation,
                }));
            }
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
            let dry_run = args
                .get("dry_run")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let group = client
                .get_json(&format!("/api/v1/groups/{}", encode_path_segment(group_id)))
                .await?;
            let if_match = group
                .get("config_revision")
                .and_then(Value::as_str)
                .map(|rev| format!("\"{rev}\""))
                .unwrap_or_else(|| "*".to_owned());
            if dry_run {
                return Ok(json!({
                    "dry_run": true,
                    "group_id": group_id,
                    "if_match": if_match,
                    "patch": patch,
                }));
            }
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
        assert!(ro.iter().any(|t| t["name"] == "list_rule_sets"));
        assert!(ro.iter().any(|t| t["name"] == "list_devices"));
    }

    #[test]
    fn stdio_tools_include_device_param_and_annotations() {
        let all = list_tools_json(false);
        assert_eq!(all.len(), mcp_tools::SHARED_MCP_TOOL_SPECS.len() + 1);
        for tool in &all {
            let name = tool["name"].as_str().unwrap();
            let ro = name == "list_devices" || is_read_only_mcp_tool(name);
            assert_eq!(tool["annotations"]["readOnlyHint"].as_bool(), Some(ro));
            if name != "list_devices" {
                assert!(
                    tool["inputSchema"]["properties"].get("device").is_some(),
                    "tool '{name}' missing injected device property"
                );
            }
        }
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
}
