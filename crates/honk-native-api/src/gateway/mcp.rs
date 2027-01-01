//! Built-in MCP Streamable HTTP endpoint (`POST /mcp`) for `honk-core`.
//!
//! Reuses the in-process Native API handlers without extra network hops,
//! external binaries, or duplicated business logic.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Extension, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, post};
use futures::StreamExt as _;
use honk_mcp::mcp_dispatch::{ApiRequest, EventWatch, McpApi};
use serde_json::Value;
use tower::ServiceExt as _;

use super::security::AnonymousCaller;
use super::types::RequestId;
use super::{NativeState, Peer, body, events, handlers};
use crate::mcp;

pub(super) fn route() -> MethodRouter<Arc<NativeState>> {
    post(handle_post)
        .delete(|| async { StatusCode::OK })
        .options(
            |Extension(id): Extension<RequestId>, request: Request| async move {
                super::security::preflight(&request, &["POST", "DELETE"], &id.0)
                    .unwrap_or_else(IntoResponse::into_response)
            },
        )
        .fallback(|| async {
            let mut resp = StatusCode::METHOD_NOT_ALLOWED.into_response();
            resp.headers_mut().insert(
                header::ALLOW,
                HeaderValue::from_static("POST, DELETE, OPTIONS"),
            );
            resp
        })
}

async fn handle_post(
    State(state): State<Arc<NativeState>>,
    Extension(id): Extension<RequestId>,
    Extension(peer): Extension<Peer>,
    request: Request,
) -> Response {
    let anonymous = request.extensions().get::<AnonymousCaller>().is_some();
    let raw = body::buffered(request.into_body()).await;
    let server = mcp::Server {
        name: "honk",
        version: state.build.version,
        read_only: state.mcp.as_ref().is_some_and(|mcp| mcp.read_only),
        anonymous,
        absent: &[],
    };
    let api = Embedded {
        state,
        id,
        peer,
        anonymous,
    };
    mcp::answer(&server, &api, &raw).await
}

/// Runs tool requests on the in-process API handlers.
struct Embedded {
    state: Arc<NativeState>,
    id: RequestId,
    peer: Peer,
    anonymous: bool,
}

impl McpApi for Embedded {
    async fn call(&self, request: ApiRequest) -> Result<Value, String> {
        let mut req = mcp::http_request(request)?;
        req.extensions_mut().insert(self.id.clone());
        req.extensions_mut().insert(self.peer);
        if self.anonymous {
            req.extensions_mut().insert(AnonymousCaller);
        }

        let app = handlers::routes().with_state(Arc::clone(&self.state));
        let resp = app
            .oneshot(req)
            .await
            .map_err(|e| format!("internal dispatch error: {e}"))?;
        mcp::tool_outcome(resp).await
    }

    async fn watch_events(&self, mut watch: EventWatch) -> Result<Value, String> {
        let (filter, demand) = events::events_filter(watch.kinds.as_deref(), watch.flow_id.take())?;
        let observation = &self.state.observation;
        let admit = || observation.events.subscribe(filter, None, &self.id);
        let mut sub = observation
            .settings
            .subscribe(observation, demand, admit)
            .map_err(|e| format!("failed to subscribe to events: {:?}", e.error.code))?;

        let deadline = tokio::time::Instant::now() + Duration::from_secs(watch.timeout_secs);
        let mut timed_out = false;
        while !watch.is_full() {
            // `timeout_at` polls the stream first, so a busy one would never time out.
            if tokio::time::Instant::now() >= deadline {
                timed_out = true;
                break;
            }
            match tokio::time::timeout_at(deadline, sub.next()).await {
                Ok(Some(Ok(chunk))) => watch.push(&chunk),
                Ok(Some(Err(err))) if watch.is_empty() => {
                    return Err(format!("event stream error: {err}"));
                }
                Ok(Some(Err(_)) | None) => break,
                Err(_) => {
                    timed_out = true;
                    break;
                }
            }
        }
        Ok(watch.finish(timed_out))
    }
}

#[cfg(test)]
#[cfg(all(unix, feature = "ebpf"))]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn embedded_call_forwards_real_peer() {
        let data = tempfile::tempdir().unwrap();
        let db = Arc::new(honk_provider::state::StateDb::open(data.path()).unwrap());
        let auth = Arc::new(crate::gateway::auth::Auth::open(db).unwrap());
        let mut state = crate::gateway::tests::state().await;
        Arc::get_mut(&mut state).unwrap().auth = Some(auth);
        let api = Embedded {
            state,
            id: RequestId("mcp-peer-test".into()),
            peer: Peer("8.8.8.8".parse().unwrap()),
            anonymous: false,
        };
        let err = api
            .call(ApiRequest {
                method: "POST",
                path: "/api/v1/auth/setup".into(),
                body: Some(json!({"username":"admin","password":"correct horse battery"})),
                headers: Vec::new(),
            })
            .await
            .unwrap_err();
        assert!(
            err.contains("HTTP 403"),
            "expected public peer rejection, got {err}"
        );
    }
}
