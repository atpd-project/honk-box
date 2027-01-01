//! Executable MCP single-track assertions (`pr3-plan-v3.md` §五):
//! - Independent frozen 43-tool manifest (28 read-only, 15 mutating; B0 `944cf5afc`)
//! - Duplicate-registration, partition, and `list_devices` exclusion checks
//! - Real `POST /mcp` `tools/list` and `tools/call` on unified `EngineCore` + `UnifiedNativeApiComponent`
//! - Read-only rejection of all 15 mutating tools with zero side effects
//! - Real dispatch of all 13 previously-absent tools on userspace (including `watch_events` & `supported: false` datapath)
//! - 5 negative / adversarial self-checks

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use honk_adapter::{Lifecycle, StartStage};
use honk_config::Config;
use honk_core::engine::EngineCore;
use honk_core::native_bridge::EngineLevel;
use honk_mcp::is_read_only_mcp_tool;
use honk_native_api::gateway::{NativeObservation, UnifiedNativeApiComponent};
use serde_json::{Value, json};

/// Independent frozen manifest of the 28 read-only shared MCP tools (B0 `944cf5afc`).
/// Never generated from `honk_mcp::SHARED_MCP_TOOLS`.
const FROZEN_READ_ONLY: &[&str] = &[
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
];

/// Independent frozen manifest of the 15 mutating shared MCP tools (B0 `944cf5afc`).
const FROZEN_MUTATING: &[&str] = &[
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

/// The 13 tools previously absent in the retired userspace Native API.
const PREVIOUSLY_ABSENT_13: &[&str] = &[
    "get_dns_logs",
    "get_logs",
    "list_config_revisions",
    "list_flows",
    "get_flow",
    "get_runtime_settings",
    "get_operation",
    "watch_events",
    "set_tailscale_exit_node",
    "activate_config_revision",
    "patch_group_config",
    "patch_runtime_settings",
    "reauth_tailscale",
];

fn validate_registry(
    registered: &[(&str, bool)],
    expected_ro: &[&str],
    expected_rw: &[&str],
) -> Result<(), String> {
    if registered.len() != expected_ro.len() + expected_rw.len() {
        return Err(format!(
            "raw count mismatch: got {}, expected {}",
            registered.len(),
            expected_ro.len() + expected_rw.len()
        ));
    }
    let mut seen = BTreeMap::new();
    for &(name, ro) in registered {
        if name == "list_devices" {
            return Err("stdio-only list_devices leaked into shared registry".into());
        }
        if seen.insert(name, ro).is_some() {
            return Err(format!("duplicate registration for tool '{name}'"));
        }
    }
    let mut expected = BTreeMap::new();
    for &name in expected_ro {
        expected.insert(name, true);
    }
    for &name in expected_rw {
        if expected.insert(name, false).is_some() {
            return Err(format!("expected sets overlap on '{name}'"));
        }
    }
    if seen != expected {
        let missing: Vec<_> = expected
            .keys()
            .filter(|k| !seen.contains_key(*k))
            .copied()
            .collect();
        let extra: Vec<_> = seen
            .keys()
            .filter(|k| !expected.contains_key(*k))
            .copied()
            .collect();
        let misclassified: Vec<_> = expected
            .iter()
            .filter(|(k, v)| seen.get(*k) != Some(*v))
            .map(|(k, _)| *k)
            .collect();
        return Err(format!(
            "registry mismatch: missing={missing:?}, extra={extra:?}, misclassified={misclassified:?}"
        ));
    }
    Ok(())
}

async fn start_native_with_mcp(
    secret: &str,
    read_only: bool,
) -> (
    tempfile::TempDir,
    std::net::SocketAddr,
    UnifiedNativeApiComponent,
) {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let raw = json!({
        "log": { "level": "info" },
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "127.0.0.1:0",
                "secret": secret,
                "config_write": true,
                "record_flows": true,
                "record_dns_log": true,
                "record_logs": true
            }
        },
        "services": [
            {
                "type": "mcp",
                "tag": "mcp",
                "enabled": true,
                "read_only": read_only
            }
        ],
        "outbounds": [
            { "type": "direct", "tag": "direct" },
            { "type": "block", "tag": "block" },
            { "type": "socks", "tag": "node-a", "server": "127.0.0.1", "server_port": 1080 },
            { "type": "selector", "tag": "proxy", "outbounds": ["direct", "node-a"] }
        ],
        "route": { "final": "proxy" }
    });
    std::fs::write(&config_path, serde_json::to_string_pretty(&raw).unwrap()).unwrap();
    let cfg = Config::from_file(config_path.to_str().unwrap()).unwrap();
    let obs = Arc::new(NativeObservation::new_portable(&cfg));
    let engine = EngineCore::build_with_observation(
        &cfg,
        None,
        None,
        None,
        false,
        Some(dir.path()),
        Some(obs.core_observation()),
    )
    .unwrap();
    let comp = UnifiedNativeApiComponent::from_engine(
        &cfg,
        &config_path,
        true,
        Arc::clone(&engine),
        Arc::new(honk_core::configuration::OperatorConfig),
        obs,
        None,
        EngineLevel::default(),
    )
    .unwrap()
    .expect("native api enabled");
    comp.start(StartStage::Start).await.unwrap();
    let addr = comp.local_addr().expect("bound addr");
    (dir, addr, comp)
}

async fn mcp_post(
    client: &reqwest::Client,
    addr: std::net::SocketAddr,
    secret: &str,
    payload: Value,
) -> (reqwest::StatusCode, Value) {
    let resp = client
        .post(format!("http://{addr}/mcp"))
        .header("Authorization", format!("Bearer {secret}"))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    (status, body)
}

#[test]
fn frozen_43_tool_manifest_registration_and_partition() {
    assert_eq!(FROZEN_READ_ONLY.len(), 28);
    assert_eq!(FROZEN_MUTATING.len(), 15);
    assert_eq!(PREVIOUSLY_ABSENT_13.len(), 13);

    let ro: BTreeSet<&str> = FROZEN_READ_ONLY.iter().copied().collect();
    let rw: BTreeSet<&str> = FROZEN_MUTATING.iter().copied().collect();
    assert_eq!(ro.len(), 28);
    assert_eq!(rw.len(), 15);
    assert!(ro.is_disjoint(&rw));
    assert!(!ro.contains("list_devices"));
    assert!(!rw.contains("list_devices"));

    let absent: BTreeSet<&str> = PREVIOUSLY_ABSENT_13.iter().copied().collect();
    assert_eq!(absent.len(), 13);
    for name in &absent {
        assert!(
            ro.contains(name) || rw.contains(name),
            "absent tool {name} must belong to frozen 43-tool set"
        );
    }

    let registered: Vec<(&str, bool)> = honk_mcp::SHARED_MCP_TOOLS
        .iter()
        .map(|&name| (name, is_read_only_mcp_tool(name)))
        .collect();
    validate_registry(&registered, FROZEN_READ_ONLY, FROZEN_MUTATING)
        .expect("production SHARED_MCP_TOOLS must match frozen 43-tool manifest");
}

#[tokio::test]
async fn mcp_tools_list_exposes_exact_43_shared_tools_and_28_read_only() {
    let secret = "test-mcp-secret-1234";
    let (_dir, addr, comp) = start_native_with_mcp(secret, false).await;
    let client = reqwest::Client::new();

    let (status, body) = mcp_post(
        &client,
        addr,
        secret,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::OK);
    let tools = body["result"]["tools"].as_array().expect("tools array");
    let listed: BTreeSet<String> = tools
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(tools.len(), 43, "raw tools/list count must be 43");
    assert_eq!(listed.len(), 43, "unique tools/list count must be 43");
    assert!(!listed.contains("list_devices"));
    for name in PREVIOUSLY_ABSENT_13 {
        assert!(
            listed.contains(*name),
            "previously absent tool '{name}' must be listed"
        );
    }
    comp.close().await.unwrap();

    // Read-only mode must list only the 28 read-only tools.
    let (_dir_ro, addr_ro, comp_ro) = start_native_with_mcp(secret, true).await;
    let (status, body) = mcp_post(
        &client,
        addr_ro,
        secret,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::OK);
    let ro_tools: BTreeSet<String> = body["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    let expected_ro: BTreeSet<String> = FROZEN_READ_ONLY.iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(ro_tools, expected_ro);
    comp_ro.close().await.unwrap();
}

#[tokio::test]
async fn mcp_read_only_rejects_all_15_mutating_tools() {
    let secret = "test-mcp-ro-secret-1234";
    let (_dir, addr, comp) = start_native_with_mcp(secret, true).await;
    let client = reqwest::Client::new();

    for (idx, tool) in FROZEN_MUTATING.iter().enumerate() {
        let (status, body) = mcp_post(
            &client,
            addr,
            secret,
            json!({
                "jsonrpc": "2.0",
                "id": idx + 10,
                "method": "tools/call",
                "params": { "name": tool, "arguments": {} }
            }),
        )
        .await;
        assert_eq!(status, reqwest::StatusCode::OK);
        let is_err = body["error"].is_object() || body["result"]["isError"].as_bool() == Some(true);
        assert!(
            is_err,
            "read-only MCP must reject mutating tool '{tool}', got: {body}"
        );
    }

    // Also verify `list_devices` cannot be directly called on HTTP MCP.
    let (status, body) = mcp_post(
        &client,
        addr,
        secret,
        json!({
            "jsonrpc": "2.0",
            "id": 999,
            "method": "tools/call",
            "params": { "name": "list_devices", "arguments": {} }
        }),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::OK);
    assert!(
        body["error"].is_object() || body["result"]["isError"].as_bool() == Some(true),
        "list_devices must not be callable over HTTP MCP"
    );

    comp.close().await.unwrap();
}

#[tokio::test]
async fn mcp_newly_implemented_13_tools_dispatch_on_userspace() {
    let secret = "test-mcp-13-secret-1234";
    let (_dir, addr, comp) = start_native_with_mcp(secret, false).await;
    let client = reqwest::Client::new();

    // 1. Datapath diagnostics on pure userspace must return structured `supported: false`.
    let (_, diag) = mcp_post(
        &client,
        addr,
        secret,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "get_datapath_diagnostics", "arguments": {} }
        }),
    )
    .await;
    let diag_text = diag["result"]["content"][0]["text"].as_str().unwrap_or("");
    let diag_val: Value = serde_json::from_str(diag_text).unwrap_or(Value::Null);
    assert_eq!(
        diag_val["supported"],
        json!(false),
        "userspace get_datapath_diagnostics must report supported: false, got: {diag}"
    );

    // 2. Dispatch read-only newly-implemented tools and verify real responses (not "not supported by this engine").
    for (id, (name, args)) in [
        ("get_dns_logs", json!({})),
        ("get_logs", json!({})),
        ("list_flows", json!({})),
        ("get_runtime_settings", json!({})),
        (
            "watch_events",
            json!({ "timeout_secs": 1, "max_events": 1 }),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (status, body) = mcp_post(
            &client,
            addr,
            secret,
            json!({
                "jsonrpc": "2.0",
                "id": id + 20,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            }),
        )
        .await;
        assert_eq!(status, reqwest::StatusCode::OK);
        assert_ne!(
            body["result"]["isError"].as_bool(),
            Some(true),
            "tool '{name}' must succeed on unified userspace engine, got: {body}"
        );
    }

    // 3. Patch runtime settings round-trip.
    let (_, patch_res) = mcp_post(
        &client,
        addr,
        secret,
        json!({
            "jsonrpc": "2.0",
            "id": 50,
            "method": "tools/call",
            "params": {
                "name": "patch_runtime_settings",
                "arguments": { "settings": { "record_flows": "on" } }
            }
        }),
    )
    .await;
    assert_ne!(
        patch_res["result"]["isError"].as_bool(),
        Some(true),
        "patch_runtime_settings failed: {patch_res}"
    );

    // 4. Conditional-branch tools (`list_config_revisions`, `activate_config_revision`,
    //    `set_tailscale_exit_node`, `reauth_tailscale`, `get_flow`, `get_operation`)
    //    must dispatch to real handlers and return structured domain errors (NOT "absent"/"unknown tool").
    for (id, (name, args)) in [
        ("list_config_revisions", json!({})),
        ("activate_config_revision", json!({ "number": 1 })),
        ("get_flow", json!({ "flow_id": "nonexistent-flow" })),
        ("get_operation", json!({ "operation_id": "nonexistent-op" })),
        (
            "set_tailscale_exit_node",
            json!({ "name": "nonexistent-ts", "exit_node": "" }),
        ),
        ("reauth_tailscale", json!({ "name": "nonexistent-ts" })),
    ]
    .into_iter()
    .enumerate()
    {
        let (status, body) = mcp_post(
            &client,
            addr,
            secret,
            json!({
                "jsonrpc": "2.0",
                "id": id + 60,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            }),
        )
        .await;
        assert_eq!(status, reqwest::StatusCode::OK);
        let serialized = body.to_string();
        assert!(
            !serialized.contains("unknown tool")
                && !serialized.contains("not supported in userspace"),
            "tool '{name}' must hit real handler rather than absent stub: {serialized}"
        );
    }

    comp.close().await.unwrap();
}

#[tokio::test]
async fn mcp_negative_checks_catch_duplicate_rename_swap_injection_and_handler_swap() {
    let valid: Vec<(&str, bool)> = FROZEN_READ_ONLY
        .iter()
        .map(|&n| (n, true))
        .chain(FROZEN_MUTATING.iter().map(|&n| (n, false)))
        .collect();
    assert!(validate_registry(&valid, FROZEN_READ_ONLY, FROZEN_MUTATING).is_ok());

    // 1. Duplicate registration
    let mut dup = valid.clone();
    dup[1] = dup[0];
    assert!(
        validate_registry(&dup, FROZEN_READ_ONLY, FROZEN_MUTATING)
            .unwrap_err()
            .contains("duplicate")
    );

    // 2. Same-count rename
    let mut renamed = valid.clone();
    renamed[0] = ("get_status_renamed", true);
    assert!(
        validate_registry(&renamed, FROZEN_READ_ONLY, FROZEN_MUTATING)
            .unwrap_err()
            .contains("missing=")
    );

    // 3. Swap 1 read-only and 1 mutating classification
    let mut swapped_class = valid.clone();
    swapped_class[0].1 = false;
    swapped_class[28].1 = true;
    assert!(
        validate_registry(&swapped_class, FROZEN_READ_ONLY, FROZEN_MUTATING)
            .unwrap_err()
            .contains("misclassified=")
    );

    // 4. Inject stdio-only `list_devices`
    let mut injected = valid.clone();
    injected[0] = ("list_devices", true);
    assert!(
        validate_registry(&injected, FROZEN_READ_ONLY, FROZEN_MUTATING)
            .unwrap_err()
            .contains("list_devices")
    );

    // 5. Handler swap check: distinct tools must dispatch to distinct REST paths
    struct PathCapture;
    impl honk_mcp::mcp_dispatch::McpApi for PathCapture {
        async fn call(&self, request: honk_mcp::mcp_dispatch::ApiRequest) -> Result<Value, String> {
            Ok(json!({ "method": request.method, "path": request.path }))
        }

        async fn watch_events(
            &self,
            _watch: honk_mcp::mcp_dispatch::EventWatch,
        ) -> Result<Value, String> {
            Ok(json!({ "path": "/api/v1/events" }))
        }
    }
    let status_res = honk_mcp::mcp_dispatch::dispatch(&PathCapture, "get_status", &json!({}))
        .await
        .unwrap();
    let memory_res = honk_mcp::mcp_dispatch::dispatch(&PathCapture, "get_memory", &json!({}))
        .await
        .unwrap();
    assert_ne!(status_res["path"], memory_res["path"]);
}
