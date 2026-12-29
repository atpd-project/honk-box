#![recursion_limit = "256"]
#![cfg_attr(not(all(unix, feature = "ebpf")), allow(dead_code))]

//! Native control-plane HTTP API and Streamable HTTP MCP endpoint layered
//! above `honk-core`.

#[cfg(all(feature = "ebpf", not(any(target_os = "linux", target_os = "android"))))]
compile_error!(
    "feature 'ebpf' is not supported on this target (supported: linux, android); remove --features ebpf or build for linux/android"
);

mod dns_rule_text;
pub mod gateway;
mod geodata;
mod limits;
#[cfg(feature = "mcp")]
mod mcp;

pub use gateway::UnifiedNativeApiComponent;

use serde_json::{Value, json};

/// `GET /api/v1/version` of both engines.
fn version() -> Value {
    let optional = |value: &str| (!value.is_empty()).then(|| Value::from(value));
    json!({
        "api": {"name": "daeuniverse/native", "major": 1, "status": "draft"},
        "engine": {"name": "honk", "version": honk_core::VERSION},
        // No build timestamp: the binary carries none, and inventing one would mislead.
        "build": {"revision": optional(honk_core::REVISION), "target": optional(honk_core::TARGET), "built_at": null},
    })
}

/// The login URL lets whoever opens it bind this device to a tailnet; the rest maps that tailnet.
fn withhold_tailnet(instance: &mut Value) {
    if instance["auth_url"].is_string() {
        instance["auth_url"] = "<redacted>".into();
    }
    instance["observed_endpoints"] = json!([]);
    instance["peers"] = json!([]);
}
