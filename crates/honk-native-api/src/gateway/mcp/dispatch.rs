use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::header;
use futures::StreamExt as _;
use honk_adapter::mcp_dispatch::{ApiRequest, EventWatch, McpApi};
use honk_adapter::redact_sensitive_lines;
use serde_json::{Value, json};
use tower::ServiceExt as _;

use super::super::security::AnonymousCaller;
use super::super::types::RequestId;
use super::super::{NativeState, Peer, events, handlers};

/// Runs tool requests on the in-process API handlers.
pub(super) struct Embedded {
    pub(super) state: Arc<NativeState>,
    pub(super) id: RequestId,
    pub(super) anonymous: bool,
}

/// Bounds what one tool call, or all replies to one batch, hold in memory.
pub(super) const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

impl McpApi for Embedded {
    async fn call(&self, request: ApiRequest) -> Result<Value, String> {
        let mut builder = axum::http::Request::builder()
            .method(request.method)
            .uri(request.path)
            .header(header::ACCEPT, "application/json");
        let typed = request
            .headers
            .iter()
            .any(|(name, _)| *name == "content-type");
        for (name, value) in request.headers {
            builder = builder.header(name, value);
        }
        let body = if let Some(payload) = request.body {
            if !typed {
                builder = builder.header(header::CONTENT_TYPE, "application/json");
            }
            Body::from(serde_json::to_vec(&payload).map_err(|e| e.to_string())?)
        } else {
            Body::empty()
        };
        let mut req = builder.body(body).map_err(|e| e.to_string())?;
        req.extensions_mut().insert(self.id.clone());
        req.extensions_mut()
            .insert(Peer(IpAddr::V4(Ipv4Addr::LOCALHOST)));
        if self.anonymous {
            req.extensions_mut().insert(AnonymousCaller);
        }

        let app = handlers::routes().with_state(Arc::clone(&self.state));
        let resp = app
            .oneshot(req)
            .await
            .map_err(|e| format!("internal dispatch error: {e}"))?;
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), MAX_RESPONSE_BYTES)
            .await
            .map_err(|e| {
                format!("the response could not be read ({e}); ask for less with limit, filter or detail=summary")
            })?;
        let text = String::from_utf8_lossy(&bytes);
        if !status.is_success() {
            let snippet: String = redact_sensitive_lines(&text).chars().take(600).collect();
            return Err(format!(
                "honk API returned HTTP {}: {}",
                status.as_u16(),
                snippet
            ));
        }
        if text.trim().is_empty() {
            return Ok(json!({ "ok": true, "status": status.as_u16() }));
        }
        serde_json::from_str::<Value>(&text)
            .or_else(|_| Ok(json!({ "raw": redact_sensitive_lines(&text) })))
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
