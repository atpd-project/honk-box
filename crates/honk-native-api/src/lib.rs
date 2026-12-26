#![recursion_limit = "256"]

//! Native control-plane HTTP API, Streamable HTTP MCP endpoint, and optional
//! embedded Doona UI layered above `honk-core`.

mod dns_rule_text;
#[cfg(all(unix, feature = "gateway"))]
pub mod gateway;
mod limits;
mod mcp;
pub mod userspace;
pub use userspace::UserspaceNativeApiComponent;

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

#[cfg(any(feature = "tailscale", all(unix, feature = "gateway")))]
/// The login URL lets whoever opens it bind this device to a tailnet; the rest maps that tailnet.
fn withhold_tailnet(instance: &mut Value) {
    if instance["auth_url"].is_string() {
        instance["auth_url"] = "<redacted>".into();
    }
    instance["observed_endpoints"] = json!([]);
    instance["peers"] = json!([]);
}
