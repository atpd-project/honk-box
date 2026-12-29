#![recursion_limit = "256"]

//! Clash/Zashboard-compatible HTTP/WebSocket control-plane API layered above `honk-core`.

#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
mod archive;
#[cfg(feature = "clash_api")]
pub mod gateway;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
mod proxies;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
mod score;
#[cfg(feature = "v2ray_api")]
mod sing_api;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
mod streams;

#[cfg(feature = "clash_api")]
pub use gateway::GatewayClashApiComponent;

#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use std::sync::Arc;

/// Managed [`honk_adapter::Lifecycle`] component for `services: [{ type: "api" }]`
/// without requiring the Clash HTTP/WS listener or `ClashLogHandle`.
#[cfg(feature = "v2ray_api")]
pub fn v2ray_api_component(
    cfg: &honk_config::Config,
    engine: Arc<honk_core::engine::EngineCore>,
) -> anyhow::Result<Option<Arc<dyn honk_adapter::Lifecycle>>> {
    sing_api::component(cfg, engine)
}

#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use axum::Json;
#[cfg(feature = "clash_api")]
use axum::Router;
#[cfg(feature = "clash_api")]
use axum::extract::ws::WebSocketUpgrade;
#[cfg(feature = "clash_api")]
use axum::extract::{FromRequestParts, Request, State};
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use axum::http::Method;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use axum::http::StatusCode;
#[cfg(feature = "clash_api")]
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, header};
#[cfg(feature = "clash_api")]
use axum::middleware::Next;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use axum::response::{IntoResponse, Response};
#[cfg(feature = "clash_api")]
use axum::routing::get;
#[cfg(feature = "clash_api")]
use honk_adapter::constant_time_eq;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use honk_config::group::GroupPolicy;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use honk_config::types::NodeProtocol;
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
use tower_http::cors::{AllowOrigin, CorsLayer};

/// Which web pages may use the API, from `access_control_*`.
#[derive(Clone, Default)]
pub struct AccessControl {
    origins: Vec<String>,
    #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
    private_network: bool,
}

impl AccessControl {
    pub fn new(config: &honk_config::experimental::ClashApiConfig) -> Self {
        Self::from_parts(
            &config.access_control_allow_origin,
            config.access_control_allow_private_network,
        )
    }

    pub(crate) fn from_parts(
        origins: &[String],
        #[cfg_attr(
            not(any(feature = "clash_api", feature = "v2ray_api")),
            allow(unused_variables)
        )]
        private_network: bool,
    ) -> Self {
        Self {
            origins: origins
                .iter()
                .map(|origin| origin.trim().to_ascii_lowercase())
                .collect(),
            #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
            private_network,
        }
    }

    fn allows(&self, origin: &str) -> bool {
        let origin = origin.to_ascii_lowercase();
        self.origins.is_empty()
            || self
                .origins
                .iter()
                .any(|allowed| match allowed.split_once('*') {
                    Some((start, end)) => {
                        origin.len() >= start.len() + end.len()
                            && origin.starts_with(start)
                            && origin.ends_with(end)
                    }
                    None => *allowed == origin,
                })
    }

    /// Without a secret, local pages may use the API whatever the list says.
    #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
    pub(crate) fn cors(&self, has_secret: bool) -> CorsLayer {
        let access = self.clone();
        CorsLayer::new()
            .allow_origin(if self.allows("*") {
                AllowOrigin::any()
            } else {
                AllowOrigin::predicate(move |origin, _| {
                    origin.to_str().is_ok_and(|origin| access.allows(origin))
                        || !has_secret && is_local(origin)
                })
            })
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
            .allow_private_network(self.private_network)
    }

    /// Why a request must be refused before its credential is looked at.
    ///
    /// A listener without a secret is loopback-only, but a web page the user
    /// opens can still send requests to it, directly or through a name rebound
    /// to 127.0.0.1. So the host must be local, and the page local or listed by
    /// its full origin. Browsers do not apply CORS to WebSocket upgrades, so
    /// those are checked here with a secret too.
    pub(crate) fn refusal(&self, headers: &HeaderMap, has_secret: bool) -> Option<&'static str> {
        let host = headers.get(header::HOST);
        let origin = headers.get(header::ORIGIN);
        if !has_secret {
            let listed = |origin: &HeaderValue| {
                origin.to_str().is_ok_and(|origin| {
                    self.origins.iter().any(|allowed| {
                        !allowed.contains('*') && allowed.eq_ignore_ascii_case(origin)
                    })
                })
            };
            let admitted =
                host.is_none_or(is_local) && origin.is_none_or(|o| is_local(o) || listed(o));
            return (!admitted).then_some(FOREIGN_PAGE);
        }
        let upgrade = headers
            .get(header::UPGRADE)
            .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket"));
        let origin = origin.filter(|_| upgrade)?;
        let admitted = origin.to_str().is_ok_and(|origin| {
            let same_host = origin.split_once("://").is_some_and(|(_, page)| {
                host.is_some_and(|host| host.as_bytes().eq_ignore_ascii_case(page.as_bytes()))
            });
            same_host || self.allows(origin)
        });
        (!admitted).then_some(
            "experimental.clash_api.access_control_allow_origin does not list this page's origin",
        )
    }
}

fn is_local(value: &HeaderValue) -> bool {
    let Some(host) = value
        .to_str()
        .ok()
        .and_then(|value| value.parse::<axum::http::Uri>().ok())
        .and_then(|uri| uri.host().map(str::to_owned))
    else {
        return false;
    };
    host.eq_ignore_ascii_case("localhost")
        || host
            .trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

const FOREIGN_PAGE: &str = "the Clash API without a secret answers only this machine; to use it from another site, set experimental.clash_api.secret or list the site in access_control_allow_origin";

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

/// JSON error body in the clash `{"message": ...}` shape.
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
pub(crate) fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({"message": message}))).into_response()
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

/// Map a node protocol to a Clash-compatible type name.
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
pub(crate) fn clash_protocol_type(protocol: NodeProtocol) -> &'static str {
    match protocol {
        NodeProtocol::SS => "Shadowsocks",
        NodeProtocol::Trojan => "Trojan",
        NodeProtocol::VMess => "Vmess",
        NodeProtocol::VLess => "Vless",
        NodeProtocol::Socks5 => "Socks5",
        NodeProtocol::Hysteria2 => "Hysteria2",
        NodeProtocol::Tuic => "Tuic",
        NodeProtocol::AnyTLS => "AnyTLS",
        NodeProtocol::Snell => "Snell",
        NodeProtocol::Http => "Http",
        NodeProtocol::Naive => "Naive",
        NodeProtocol::TrustTunnel => "TrustTunnel",
        NodeProtocol::ShadowTls => "ShadowTLS",
        NodeProtocol::WireGuard => "WireGuard",
        NodeProtocol::Masque => "MASQUE",
        NodeProtocol::Direct => "Direct",
        NodeProtocol::Block => "Reject",
        NodeProtocol::Chain => "Chain",
        NodeProtocol::Bridge => "Bridge",
        NodeProtocol::Tailscale => "Tailscale",
    }
}

/// Map a GroupPolicy to a Clash-compatible type name.
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
pub(crate) fn clash_group_type(policy: GroupPolicy) -> &'static str {
    match policy {
        GroupPolicy::Selector => "selector",
        GroupPolicy::URLTest => "url_test",
        GroupPolicy::LoadBalance => "load_balance",
        GroupPolicy::Fallback => "fallback",
        GroupPolicy::Score => "url_test",
    }
}

/// Split a tracked `"ip:port"` endpoint string into `(ip, port)`.
#[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
pub(crate) fn connection_addr_parts(raw: &str) -> (String, String) {
    if let Ok(addr) = raw.parse::<std::net::SocketAddr>() {
        return (addr.ip().to_string(), addr.port().to_string());
    }
    if let Ok(ip) = raw.parse::<std::net::IpAddr>() {
        return (ip.to_string(), String::new());
    }
    (String::new(), String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn access(origins: &[&str]) -> AccessControl {
        AccessControl::new(&honk_config::experimental::ClashApiConfig {
            access_control_allow_origin: origins.iter().map(|&o| o.to_owned()).collect(),
            ..Default::default()
        })
    }

    fn headers(host: &str, origin: Option<&str>, upgrade: bool) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, host.parse().unwrap());
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, origin.parse().unwrap());
        }
        if upgrade {
            headers.insert(header::UPGRADE, "WebSocket".parse().unwrap());
        }
        headers
    }

    #[test]
    fn a_listener_without_a_secret_refuses_other_sites() {
        let admitted = |origins: &[&str], host: &str, origin: Option<&str>| {
            access(origins)
                .refusal(&headers(host, origin, false), false)
                .is_none()
        };
        let local = "127.0.0.1:9090";
        let site = Some("https://site.example");
        assert!(access(&[]).refusal(&HeaderMap::new(), false).is_none());
        assert!(admitted(&[], local, None));
        assert!(admitted(&[], "[::1]:9090", Some("http://localhost:3000")));
        assert!(!admitted(&[], local, site));
        assert!(!admitted(&[], local, Some("null")));
        assert!(!admitted(&[], "site.example:9090", None));

        assert!(admitted(&["https://Site.example"], local, site));
        assert!(!admitted(&["https://site.example"], "site.example", site));
        assert!(!admitted(&["https://other.example"], local, site));
        for pattern in ["*", "https://*", "https://*.example"] {
            assert!(!admitted(&[pattern], local, site), "{pattern}");
        }
        assert!(!admitted(&["https://*.a"], local, Some("https://*.a")));
    }

    #[test]
    fn a_secret_leaves_only_websocket_origins_to_check() {
        let admitted = |origins: &[&str], origin: Option<&str>, upgrade: bool| {
            access(origins)
                .refusal(&headers("router.lan:9090", origin, upgrade), true)
                .is_none()
        };
        let listed = ["https://*.panel.example"];
        let site = Some("https://site.example");
        assert!(admitted(&[], site, true));
        assert!(admitted(&listed, None, true));
        assert!(admitted(&listed, Some("https://a.panel.example"), true));
        assert!(admitted(&listed, Some("http://router.lan:9090"), true));
        assert!(admitted(&listed, site, false));
        assert!(!admitted(&listed, site, true));
        assert!(!admitted(&listed, Some("https://panel.example"), true));
    }
}
