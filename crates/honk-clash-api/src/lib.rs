#![recursion_limit = "256"]

//! Clash/Zashboard-compatible HTTP/WebSocket control-plane API layered above `honk-core`.

#[cfg(feature = "clash_api")]
pub mod gateway;
#[cfg(feature = "clash_api")]
mod proxies;
#[cfg(feature = "clash_api")]
mod score;
#[cfg(feature = "clash_api")]
mod streams;

#[cfg(feature = "clash_api")]
pub use gateway::GatewayClashApiComponent;
pub use honk_sing_api::access::AccessControl;

#[cfg(feature = "clash_api")]
use axum::extract::ws::WebSocketUpgrade;
#[cfg(feature = "clash_api")]
use axum::extract::{FromRequestParts, Request, State};
#[cfg(feature = "clash_api")]
use axum::http::request::Parts;
#[cfg(feature = "clash_api")]
use axum::http::{HeaderMap, StatusCode, header};
#[cfg(feature = "clash_api")]
use axum::middleware::Next;
#[cfg(feature = "clash_api")]
use axum::response::{IntoResponse, Response};
#[cfg(feature = "clash_api")]
use axum::routing::get;
#[cfg(feature = "clash_api")]
use axum::{Json, Router};
#[cfg(feature = "clash_api")]
use honk_adapter::constant_time_eq;
#[cfg(feature = "clash_api")]
use honk_sing_api::error_response;
#[cfg(feature = "clash_api")]
use std::sync::Arc;

/// Who may use the listener.
#[cfg(feature = "clash_api")]
pub(crate) struct Auth {
    /// Bearer secret from `experimental.clash_api.secret`; empty = no auth.
    pub(crate) secret: String,
    pub(crate) access: AccessControl,
}

/// Optional websocket upgrade: `None` when the request has no valid WS
/// handshake headers (plain GET). Used so endpoints can serve both the
/// JSON document and the WS stream on the same path.
#[cfg(feature = "clash_api")]
pub(crate) struct MaybeWs(pub(crate) Option<WebSocketUpgrade>);

#[cfg(feature = "clash_api")]
impl<S> FromRequestParts<S> for MaybeWs
where
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(
            WebSocketUpgrade::from_request_parts(parts, state)
                .await
                .ok(),
        ))
    }
}

/// When `secret` is configured, every request needs
/// `Authorization: Bearer <secret>` — except websocket upgrades, which may
/// pass `?token=<secret>` because browsers cannot set headers on WS
/// handshakes. The query token is percent-decoded before comparison so
/// secrets containing reserved characters (`+`, `=`, `&`, ...) match.
/// Failures get 401 `{"message":"Unauthorized"}`. A page that
/// [`AccessControl`] does not admit gets 403.
#[cfg(feature = "clash_api")]
pub(crate) async fn auth_middleware(
    State(s): State<Arc<Auth>>,
    req: Request,
    next: Next,
) -> Response {
    if let Some(reason) = s.access.refusal(req.headers(), !s.secret.is_empty()) {
        return error_response(StatusCode::FORBIDDEN, reason);
    }
    if s.secret.is_empty() {
        return next.run(req).await;
    }

    let is_ws_upgrade = req
        .headers()
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false);
    if is_ws_upgrade
        && let Some(token) = req
            .uri()
            .query()
            .and_then(|q| query_param(q, "token"))
            .filter(|t| !t.is_empty())
    {
        let decoded = percent_encoding::percent_decode_str(token).decode_utf8_lossy();
        if constant_time_eq(decoded.as_bytes(), s.secret.as_bytes()) {
            return next.run(req).await;
        }
        return unauthorized();
    }

    let ok = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .is_some_and(|token| constant_time_eq(token.as_bytes(), s.secret.as_bytes()));
    if ok {
        next.run(req).await
    } else {
        unauthorized()
    }
}

#[cfg(feature = "clash_api")]
fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"message": "Unauthorized"})),
    )
        .into_response()
}

/// Extract `key` from a raw `a=1&b=2` query string. The value is returned
/// verbatim (not percent-decoded); callers decode as needed — the WS auth
/// path percent-decodes the token before comparing it to the secret.
#[cfg(feature = "clash_api")]
fn query_param<'q>(query: &'q str, key: &str) -> Option<&'q str> {
    query.split('&').find_map(|pair| {
        pair.split_once('=')
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| v)
    })
}

/// `GET /`: the hello document, or the dashboard for a browser.
#[cfg(feature = "clash_api")]
pub(crate) fn hello(has_ui: bool, headers: &HeaderMap) -> Response {
    let wants_json = [header::ACCEPT, header::CONTENT_TYPE].iter().any(|name| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("application/json"))
    });
    if has_ui && !wants_json {
        // 302 Found, same as a dashboard would follow after login.
        return Response::builder()
            .status(StatusCode::FOUND)
            .header(header::LOCATION, "/ui/")
            .body(axum::body::Body::empty())
            .expect("static redirect response");
    }
    Json(serde_json::json!({"hello": "clash"})).into_response()
}

/// Serves the dashboard in `dir` at `/ui/`, outside authentication like sing-box.
#[cfg(feature = "clash_api")]
pub(crate) fn serve_ui<S: Clone + Send + Sync + 'static>(app: Router<S>, dir: &str) -> Router<S> {
    // 301 Moved Permanently, matching sing-box's RedirectHandler.
    let redirect = || async {
        Response::builder()
            .status(StatusCode::MOVED_PERMANENTLY)
            .header(header::LOCATION, "/ui/")
            .body(axum::body::Body::empty())
            .expect("static redirect response")
    };
    app.route("/ui", get(redirect))
        .nest_service("/ui/", tower_http::services::ServeDir::new(dir))
}

/// Split a tracked `"ip:port"` endpoint string into `(ip, port)`.
#[cfg(feature = "clash_api")]
pub(crate) fn connection_addr_parts(raw: &str) -> (String, String) {
    if let Ok(addr) = raw.parse::<std::net::SocketAddr>() {
        return (addr.ip().to_string(), addr.port().to_string());
    }
    if let Ok(ip) = raw.parse::<std::net::IpAddr>() {
        return (ip.to_string(), String::new());
    }
    (String::new(), String::new())
}
