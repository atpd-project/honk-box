use anyhow::{Result, bail};
use serde_json::{Value, json};

use crate::client::HonkApiClient;
use crate::config::McpConfig;
use honk_adapter::{is_read_only_mcp_tool, mcp_dispatch, mcp_tools};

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
    if name != "list_devices" {
        mcp_tools::validate_args(name, args, true).map_err(anyhow::Error::msg)?;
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

    mcp_dispatch::dispatch(&client, name, args)
        .await
        .map_err(anyhow::Error::msg)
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
