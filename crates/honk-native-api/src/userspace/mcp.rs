//! The MCP endpoint: the shared tools, run on the REST routes of this engine.

use super::*;
use honk_adapter::mcp_dispatch::{ApiRequest, EventWatch, McpApi};
use tower::ServiceExt as _;

/// Shared tools that need the event, flow, log or revision stores of the gateway engine.
const ABSENT: &[&str] = &[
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

pub(super) async fn handle(State(state): State<Arc<NativeApiState>>, request: Request) -> Response {
    let anonymous = request.extensions().get::<AnonymousCaller>().is_some();
    let mcp_secret = request.extensions().get::<McpSecretCaller>().is_some();
    // Only a caller with a credential can save a configuration.
    let limit = if anonymous {
        1024 * 1024
    } else {
        config::MAX_BODY_BYTES
    };
    let Ok(body) = axum::body::to_bytes(request.into_body(), limit).await else {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32600, "message": "request body too large" }
            })),
        )
            .into_response();
    };
    let server = crate::mcp::Server {
        name: "honk-box",
        read_only: state.mcp_read_only,
        anonymous,
        absent: ABSENT,
    };
    let api = Embedded {
        engine: Arc::clone(&state.engine),
        anonymous,
        mcp_secret,
    };
    crate::mcp::answer(&server, &api, &body).await
}

struct Embedded {
    engine: Arc<Engine>,
    anonymous: bool,
    mcp_secret: bool,
}

impl McpApi for Embedded {
    async fn call(&self, request: ApiRequest) -> Result<Value, String> {
        let mut request = crate::mcp::http_request(request)?;
        if self.anonymous {
            if request.method() != Method::GET {
                return Err("anonymous access is read-only".to_owned());
            }
            request.extensions_mut().insert(AnonymousCaller);
        }
        if self.mcp_secret {
            request.extensions_mut().insert(McpSecretCaller);
        }
        let routes: Router = api_routes().with_state(Arc::clone(&self.engine));
        match routes.oneshot(request).await {
            Ok(response) => crate::mcp::tool_outcome(response).await,
            Err(never) => match never {},
        }
    }

    async fn watch_events(&self, _: EventWatch) -> Result<Value, String> {
        Err("this engine has no event stream".to_owned())
    }
}
