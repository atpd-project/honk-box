//! Cross-platform Native REST API & Streamable HTTP MCP [`Lifecycle`] component
//! backed by [`honk_core::userspace::UserspaceRouter`].
//!
//! Runs identically on Windows, macOS, Android, and Linux userspace without
//! depending on Unix-only eBPF or `ControlPlane` internals.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, Extension, Path, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use honk_adapter::redact::redact_url;
use honk_adapter::{Lifecycle, StartStage, constant_time_eq};
use honk_config::Config;
use honk_config::experimental::{
    McpServiceConfig, NativeApiConfig, is_non_public_ip, parse_native_authority,
    parse_native_origin,
};
use honk_group::group::{SelectionNetwork, SelectorNetworks};
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use serde::Deserialize;
use serde_json::{Value, json};
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::limits::{CONNECTIONS, PeerSlots, SecretGuesses};
use honk_core::connection_tracker::CloseOutcome;
use honk_core::userspace::UserspaceRouter;

struct NativeApiState {
    guesses: SecretGuesses,
    userspace: Arc<UserspaceRouter>,
    config_path: PathBuf,
    native: NativeApiConfig,
    /// The listener admits callers without a credential.
    anonymous: bool,
    deny_public: bool,
    allow_tailscale: bool,
    mcp_path: String,
    /// Opens the MCP path only.
    mcp_secret: String,
    mcp_enabled: bool,
    mcp_read_only: bool,
}

/// Cross-platform Native API + optional Streamable HTTP MCP [`Lifecycle`] component.
pub struct UserspaceNativeApiComponent {
    listeners: Vec<(SocketAddr, Arc<NativeApiState>)>,
    tasks: parking_lot::Mutex<Vec<tokio::task::JoinHandle<()>>>,
}

impl UserspaceNativeApiComponent {
    /// `config_path` is the file this process runs; `/api/v1/reload` accepts no other.
    pub fn from_config(
        cfg: &Config,
        config_path: &std::path::Path,
        userspace: Arc<UserspaceRouter>,
    ) -> Option<Self> {
        let native = &cfg.experimental.native_api;
        let mcp = cfg.mcp().filter(|m| m.enabled);
        if !native.enabled && mcp.is_none() {
            return None;
        }
        let address = |listen: &str| -> Option<SocketAddr> {
            match listen.trim() {
                "" => Some(SocketAddr::from(([127, 0, 0, 1], 9080))),
                listen => listen.parse().ok(),
            }
        };
        let mut listeners = Vec::new();
        let mut own_mcp = mcp;
        if native.enabled {
            let listen = address(&native.listen)?;
            let mounted =
                mcp.filter(|m| m.listen.trim().is_empty() || address(&m.listen) == Some(listen));
            if mounted.is_some() {
                own_mcp = None;
            }
            let state =
                NativeApiState::new(native.clone(), mounted, listen, config_path, &userspace);
            listeners.push((listen, Arc::new(state)));
        }
        if let Some(mcp) = own_mcp {
            let listen = address(&mcp.listen)?;
            // Keeps the native credential, but none of the native routes or anonymous settings.
            let native = NativeApiConfig {
                enabled: false,
                ..native.clone()
            };
            let state = NativeApiState::new(native, Some(mcp), listen, config_path, &userspace);
            listeners.push((listen, Arc::new(state)));
        }
        Some(Self {
            listeners,
            tasks: parking_lot::Mutex::new(Vec::new()),
        })
    }
}

impl NativeApiState {
    fn new(
        native: NativeApiConfig,
        mcp: Option<&McpServiceConfig>,
        listen: SocketAddr,
        config_path: &std::path::Path,
        userspace: &Arc<UserspaceRouter>,
    ) -> Self {
        let mcp_secret = mcp.map(|m| m.secret.clone()).unwrap_or_default();
        // This engine starts without config validation, so a loopback listener that sets no
        // credential at all stays open to local programs.
        let loopback = listen.ip().is_loopback();
        let explicit = native.allow_anonymous
            || native.deny_public
            || (native.allow_anonymous_loopback && loopback);
        let implicit = loopback && mcp_secret.is_empty();
        let anonymous = !native.credentialed() && (implicit || (native.enabled && explicit));
        // The listener belongs to the native API, or to the MCP service when that runs alone.
        let (deny_public, allow_tailscale) = match mcp {
            Some(mcp) if !native.enabled => (mcp.deny_public, mcp.allow_tailscale),
            _ => (native.deny_public, native.allow_tailscale),
        };
        let mcp_path = mcp
            .map(|m| {
                let p = m.path.trim();
                if p.is_empty() {
                    "/mcp".to_owned()
                } else if p.starts_with('/') {
                    p.to_owned()
                } else {
                    format!("/{p}")
                }
            })
            .unwrap_or_else(|| "/mcp".to_owned());
        Self {
            guesses: SecretGuesses::default(),
            userspace: Arc::clone(userspace),
            config_path: config_path.to_path_buf(),
            native,
            anonymous,
            deny_public,
            allow_tailscale,
            mcp_path,
            mcp_secret,
            mcp_enabled: mcp.is_some(),
            mcp_read_only: mcp.is_some_and(|m| m.read_only),
        }
    }
}

#[async_trait]
impl Lifecycle for UserspaceNativeApiComponent {
    fn name(&self) -> &str {
        "native_api"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage != StartStage::Started {
            return Ok(());
        }
        // Every address is bound before any is served.
        let mut bound = Vec::with_capacity(self.listeners.len());
        for (listen, state) in &self.listeners {
            bound.push((tokio::net::TcpListener::bind(listen).await?, state));
        }
        for (listener, state) in bound {
            let listen = listener.local_addr()?;
            state.userspace.connection_tracker().enable();
            if state.native.enabled && state.native.secret.is_empty() && !state.anonymous {
                tracing::warn!(
                    %listen,
                    "Native API refuses every request: set experimental.native_api.secret (password_auth is not available in this engine) or allow anonymous access"
                );
            }
            let app = build_router(Arc::clone(state));
            let mcp_enabled = state.mcp_enabled;
            let mcp_path = state.mcp_path.clone();
            let handle = tokio::spawn(async move {
                tracing::info!(
                    %listen,
                    mcp_enabled,
                    mcp_path = %mcp_path,
                    "cross-platform Native API listening"
                );
                serve(listener, app).await;
            });
            self.tasks.lock().push(handle);
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        for (handle, (_, state)) in self.tasks.lock().drain(..).zip(&self.listeners) {
            handle.abort();
            state.userspace.connection_tracker().disable_api();
        }
        Ok(())
    }
}

/// Serves until cancelled, which closes the connections as well.
async fn serve(listener: tokio::net::TcpListener, app: Router) {
    let slots = PeerSlots::default();
    let mut connections = tokio::task::JoinSet::new();
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept(), if connections.len() < CONNECTIONS => accepted,
            Some(_) = connections.join_next(), if !connections.is_empty() => continue,
        };
        let (stream, peer) = match accepted {
            Ok(accepted) => accepted,
            Err(error) => {
                tracing::debug!(%error, "Native API accept failed");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let Some(slot) = slots.acquire(peer.ip().to_canonical()) else {
            tracing::debug!(%peer, "Native API peer connection limit reached");
            continue;
        };
        let _ = stream.set_nodelay(true);
        let service = TowerToHyperService::new(app.clone().layer(Extension(ConnectInfo(peer))));
        connections.spawn(async move {
            let _slot = slot;
            // Also ends a connection that stays idle between two requests.
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(Duration::from_secs(30))
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

fn bearer_matches(req: &Request, secret: &str) -> bool {
    !secret.is_empty()
        && req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .is_some_and(|token| constant_time_eq(token.as_bytes(), secret.as_bytes()))
}

/// A browser sends no credential of its own, so a request that needs none must come from this
/// listener's own page or a configured origin, under a name that DNS cannot rebind.
fn trusted_site(req: &Request, state: &NativeApiState) -> bool {
    let native = &state.native;
    let host = match req.headers().get(header::HOST) {
        Some(host) => Some(host.to_str().unwrap_or_default()),
        None => req.uri().authority().map(|authority| authority.as_str()),
    };
    // HTTP/1.0 and in-process callers name no host; browsers always do.
    let authority = match host {
        Some(host) => match parse_native_authority(host, 80) {
            Some(authority) => Some(authority),
            None => return false,
        },
        None => None,
    };
    if let Some(authority) = &authority {
        let own = authority.0 == "localhost" || authority.0.parse::<std::net::IpAddr>().is_ok();
        let allowed = native
            .allowed_hosts
            .iter()
            .any(|host| parse_native_authority(host, 80).as_ref() == Some(authority));
        let tailscale = state.allow_tailscale
            && (authority.0.ends_with(".ts.net") || !authority.0.contains('.'));
        if !own && !allowed && !tailscale {
            return false;
        }
    }
    let Some(origin) = req.headers().get(header::ORIGIN) else {
        return true;
    };
    let Some(origin) = origin.to_str().ok().and_then(parse_native_origin) else {
        return false;
    };
    authority.is_some_and(|(host, port)| origin == ("http".to_owned(), host, port))
        || native
            .allow_origins
            .iter()
            .any(|allowed| parse_native_origin(allowed).as_ref() == Some(&origin))
}

#[derive(Clone, Copy)]
struct AnonymousCaller;

async fn auth_middleware(
    State(state): State<Arc<NativeApiState>>,
    mut req: Request,
    next: Next,
) -> Response {
    let public_peer = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|peer| !is_non_public_ip(peer.0.ip()));
    if state.deny_public && public_peer {
        return refuse(StatusCode::FORBIDDEN, "forbidden");
    }
    if req.method() == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }
    let peer = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|peer| peer.0.ip());
    let credential = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    let guess = peer.zip(credential);
    if let Some((peer, _)) = guess
        && let Some(after) = state.guesses.blocked(peer)
    {
        return (
            [(header::RETRY_AFTER, after.to_string())],
            refuse(StatusCode::TOO_MANY_REQUESTS, "too many wrong credentials"),
        )
            .into_response();
    }
    let mcp = state.mcp_enabled && req.uri().path() == state.mcp_path;
    if bearer_matches(&req, &state.native.secret)
        || (mcp && bearer_matches(&req, &state.mcp_secret))
    {
        return next.run(req).await;
    }
    if let Some((peer, credential)) = guess {
        state.guesses.failed(peer, credential);
    }
    // Anonymous access never accepts a wrong credential.
    if !state.anonymous
        || req.headers().contains_key(header::AUTHORIZATION)
        || (mcp && !state.mcp_secret.is_empty())
    {
        return refuse(StatusCode::UNAUTHORIZED, "unauthorized");
    }
    if !trusted_site(&req, &state) {
        return refuse(StatusCode::FORBIDDEN, "forbidden");
    }
    req.extensions_mut().insert(AnonymousCaller);
    if !mcp
        && !matches!(
            req.method(),
            &axum::http::Method::GET | &axum::http::Method::HEAD | &axum::http::Method::OPTIONS
        )
    {
        return refuse(StatusCode::FORBIDDEN, "anonymous access is read-only");
    }
    next.run(req).await
}

fn refuse(status: StatusCode, error: &str) -> Response {
    (status, axum::Json(json!({ "error": error }))).into_response()
}

fn build_router(state: Arc<NativeApiState>) -> Router {
    let mut router = Router::new();
    if state.native.enabled {
        router = router
            .route("/api/v1/health", get(get_health))
            .route("/api/v1/runtime", get(get_runtime))
            .route("/api/v1/groups", get(get_groups))
            .route("/api/v1/groups/{name}/select", put(select_group_node))
            .route("/api/v1/connections", get(get_connections))
            .route("/api/v1/connections/{id}", delete(delete_connection))
            .route("/api/v1/rule-sets", get(get_rule_sets))
            .route("/api/v1/rule-sets/{tag}/refresh", post(refresh_rule_set))
            .route("/api/v1/reload", post(post_reload));
    }
    if state.mcp_enabled {
        router = router.route(
            &state.mcp_path,
            post(handle_mcp_post).delete(|| async { StatusCode::OK }),
        );
    }
    router
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            auth_middleware,
        ))
        .layer(cors(&state.native))
        .with_state(state)
}

/// The listener's own page needs no CORS, so only `allow_origins` may read replies.
fn cors(native: &NativeApiConfig) -> CorsLayer {
    let origins: Vec<_> = native
        .allow_origins
        .iter()
        .filter_map(|origin| parse_native_origin(origin))
        .collect();
    CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_origin(AllowOrigin::predicate(move |origin: &HeaderValue, _| {
            origin
                .to_str()
                .ok()
                .and_then(parse_native_origin)
                .is_some_and(|origin| origins.contains(&origin))
        }))
}

async fn get_health() -> impl IntoResponse {
    axum::Json(json!({
        "status": "ok",
        "version": honk_core::VERSION,
        "platform": std::env::consts::OS,
    }))
}

fn runtime_status_json(u: &UserspaceRouter) -> Value {
    let mode = u.mode_state().read().mode.clone();
    let tracker = u.connection_tracker();
    json!({
        "version": honk_core::VERSION,
        "platform": std::env::consts::OS,
        "mode": mode,
        "dns_enabled": u.config().dns.has_upstreams(),
        "groups": u.group_names().len(),
        "nodes": u.nodes().len(),
        "active_connections": tracker.snapshot().len(),
    })
}

async fn get_runtime(State(s): State<Arc<NativeApiState>>) -> impl IntoResponse {
    axum::Json(runtime_status_json(&s.userspace))
}

fn groups_json(u: &UserspaceRouter) -> Value {
    let gm = u.groups();
    let list: Vec<Value> = u
        .group_names()
        .into_iter()
        .map(|name| {
            let all = gm.node_names_in_group(&name);
            let current = gm
                .get_selector_choice(&name, SelectionNetwork::Tcp)
                .or_else(|| all.first().cloned())
                .unwrap_or_default();
            json!({
                "name": name,
                "policy": gm.get_group_policy(&name).map(|p| format!("{p:?}")).unwrap_or_default(),
                "current": current,
                "members": all,
            })
        })
        .collect();
    json!({ "groups": list })
}

async fn get_groups(State(s): State<Arc<NativeApiState>>) -> impl IntoResponse {
    axum::Json(groups_json(&s.userspace))
}

#[derive(Deserialize)]
struct SelectBody {
    node: String,
}

async fn select_group_node(
    State(s): State<Arc<NativeApiState>>,
    Path(name): Path<String>,
    body: Bytes,
) -> Response {
    let Ok(parsed) = serde_json::from_slice::<SelectBody>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "error": "invalid JSON body" })),
        )
            .into_response();
    };
    match s
        .userspace
        .groups()
        .set_selector_choice(&name, &parsed.node, SelectorNetworks::Both)
    {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "error": format!("{err:?}") })),
        )
            .into_response(),
    }
}

async fn get_connections(State(s): State<Arc<NativeApiState>>) -> impl IntoResponse {
    let conns: Vec<Value> = s
        .userspace
        .connection_tracker()
        .snapshot()
        .into_iter()
        .map(|c| {
            json!({
                "id": c.id,
                "src": c.source,
                "dst": c.destination,
                "domain": c.domain,
                "proxy": c.proxy,
                "rule": c.rule,
                "upload": c.upload,
                "download": c.download,
            })
        })
        .collect();
    axum::Json(json!({ "connections": conns }))
}

async fn delete_connection(
    State(s): State<Arc<NativeApiState>>,
    Path(id): Path<String>,
) -> Response {
    match s.userspace.connection_tracker().close_id(&id).await {
        CloseOutcome::Closed | CloseOutcome::Gone => StatusCode::NO_CONTENT.into_response(),
        CloseOutcome::NotClosable => refuse(StatusCode::CONFLICT, "connection is not closable"),
        CloseOutcome::Failed => refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "connection close was not confirmed",
        ),
    }
}

async fn get_rule_sets(
    State(s): State<Arc<NativeApiState>>,
    anonymous: Option<Extension<AnonymousCaller>>,
) -> impl IntoResponse {
    // A subscription URL carries its token, and a path names local files.
    let anonymous = anonymous.is_some();
    let cfg = s.userspace.config();
    let items: Vec<Value> = cfg
        .routing
        .rule_set
        .iter()
        .map(|rs| {
            json!({
                "tag": rs.tag,
                "type": rs.kind,
                "format": rs.format,
                "rule_count": rs.rules.len(),
                "url": if anonymous { redact_url(&rs.url) } else { Some(rs.url.clone()) },
                "path": (!anonymous).then_some(&rs.path),
                "update_interval": rs.update_interval,
            })
        })
        .collect();
    axum::Json(json!({ "rule_sets": items }))
}

async fn refresh_rule_set(
    State(s): State<Arc<NativeApiState>>,
    Path(tag): Path<String>,
) -> Response {
    let cfg = s.userspace.config();
    if !cfg.routing.rule_set.iter().any(|rs| rs.tag == tag) {
        return (
            StatusCode::NOT_FOUND,
            axum::Json(json!({ "error": format!("rule_set '{tag}' not found") })),
        )
            .into_response();
    }
    match honk_provider::rule_set_remote::refresh_remote_rule_set(&cfg, &tag).await {
        Ok(refreshed) => (
            StatusCode::OK,
            axum::Json(json!({ "tag": tag, "refreshed": refreshed })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            axum::Json(json!({ "error": format!("rule_set refresh failed: {err}") })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct ReloadBody {
    path: String,
}

async fn post_reload(State(s): State<Arc<NativeApiState>>, body: Bytes) -> Response {
    let Ok(parsed) = serde_json::from_slice::<ReloadBody>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "error": "invalid JSON body" })),
        )
            .into_response();
    };
    let requested = std::fs::canonicalize(&parsed.path).ok();
    if requested.is_none() || requested != std::fs::canonicalize(&s.config_path).ok() {
        return refuse(
            StatusCode::FORBIDDEN,
            "only the configuration file this process was started with can be reloaded",
        );
    }
    let cfg = match Config::from_file(&parsed.path) {
        Ok(cfg) => cfg,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("config parse failed: {err}") })),
            )
                .into_response();
        }
    };
    match s.userspace.reload(&cfg) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "error": format!("reload failed: {err}") })),
        )
            .into_response(),
    }
}

async fn handle_mcp_post(State(s): State<Arc<NativeApiState>>, request: Request) -> Response {
    let anonymous = request.extensions().get::<AnonymousCaller>().is_some();
    let read_only = anonymous || s.mcp_read_only;
    let body = match axum::body::to_bytes(request.into_body(), 1024 * 1024).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                axum::Json(json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32600, "message": "request body too large" }
                })),
            )
                .into_response();
        }
    };
    let Ok(req) = serde_json::from_slice::<Value>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": "Parse error" }
            })),
        )
            .into_response();
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2025-03-26",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "honk-box", "version": honk_core::VERSION }
        }),
        "notifications/initialized" => return StatusCode::ACCEPTED.into_response(),
        "tools/list" => {
            let mut tools = vec![
                json!({ "name": "get_status", "description": "Get runtime status", "inputSchema": { "type": "object", "properties": {} } }),
                json!({ "name": "list_groups", "description": "List proxy groups", "inputSchema": { "type": "object", "properties": {} } }),
                json!({ "name": "list_connections", "description": "List active connections", "inputSchema": { "type": "object", "properties": {} } }),
            ];
            if !read_only {
                tools.push(json!({
                    "name": "select_group_node",
                    "description": "Select active node for a selector group",
                    "inputSchema": {
                        "type": "object",
                        "properties": { "group": { "type": "string" }, "node": { "type": "string" } },
                        "required": ["group", "node"]
                    }
                }));
            }
            json!({ "tools": tools })
        }
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or(Value::Null);
            let tool = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let payload = match tool {
                "get_status" => runtime_status_json(&s.userspace),
                "list_groups" => groups_json(&s.userspace),
                "list_connections" => json!({
                    "count": s.userspace.connection_tracker().snapshot().len()
                }),
                "select_group_node" if !read_only => {
                    let group = args.get("group").and_then(Value::as_str).unwrap_or("");
                    let node = args.get("node").and_then(Value::as_str).unwrap_or("");
                    match s.userspace.groups().set_selector_choice(
                        group,
                        node,
                        SelectorNetworks::Both,
                    ) {
                        Ok(_) => json!({ "selected": node, "group": group }),
                        Err(err) => json!({ "error": format!("{err:?}") }),
                    }
                }
                _ => {
                    return axum::Json(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": format!("unknown or disallowed tool '{tool}'") }
                    }))
                    .into_response();
                }
            };
            json!({
                "content": [{ "type": "text", "text": payload.to_string() }],
                "isError": payload.get("error").is_some()
            })
        }
        _ => {
            return axum::Json(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("method not found: {method}") }
            }))
            .into_response();
        }
    };
    axum::Json(json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    }))
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt as _;

    #[tokio::test]
    async fn userspace_native_api_serves_health_runtime_and_mcp() {
        let cfg = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": { "final": "direct" },
                "experimental": {
                    "native_api": { "enabled": true, "listen": "127.0.0.1:18080" }
                },
                "services": [{
                    "type": "mcp",
                    "tag": "mcp-ro",
                    "path": "/mcp",
                    "read_only": true
                }]
            }"#,
        )
        .expect("parse config");
        let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/rule-sets")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/rule-sets/missing/refresh")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let mcp_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "get_status", "arguments": {} }
        });
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(mcp_req.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    /// The entry must not just leave the list while the connection stays open.
    #[tokio::test]
    async fn deleting_a_connection_closes_it() {
        use honk_adapter::{InboundMeta, InboundRouter, TargetAddr};
        use tokio::io::AsyncReadExt;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let cfg = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": { "final": "direct" },
                "experimental": {
                    "native_api": { "enabled": true, "listen": "127.0.0.1:18080" }
                }
            }"#,
        )
        .expect("parse config");
        let userspace = Arc::new(UserspaceRouter::from_config(&cfg, None, None).expect("router"));
        let path = std::path::Path::new("running.json");
        let comp = UserspaceNativeApiComponent::from_config(&cfg, path, Arc::clone(&userspace))
            .expect("component");
        let tracker = userspace.connection_tracker();
        tracker.enable();
        let meta = InboundMeta {
            inbound_name: "tun".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        let mut stream = userspace.open_tcp(&meta, &target).await.unwrap();
        let (mut server, _) = listener.accept().await.unwrap();
        let relay = tokio::spawn(async move { stream.read_u8().await });
        let id = tracker.snapshot().remove(0).id;

        let response = delete_connection(State(Arc::clone(&comp.listeners[0].1)), Path(id)).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(relay.await.unwrap().is_err());
        assert_eq!(server.read(&mut [0]).await.unwrap(), 0);
    }

    const NATIVE: &str = "native-only-secret";
    const MCP: &str = "mcp-only-secret";

    fn app(native: Value, mcp_secret: &str) -> Router {
        let cfg = Config::from_json_str(
            &json!({
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": { "final": "direct" },
                "experimental": { "native_api": native },
                "services": [{
                    "type": "mcp", "enabled": true, "path": "/mcp",
                    "listen": if native["enabled"] == true { "" } else { "127.0.0.1:18081" },
                    "secret": mcp_secret
                }]
            })
            .to_string(),
        )
        .expect("parse config");
        let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
        app
    }

    fn apps(cfg: &Config) -> Vec<Router> {
        let userspace = Arc::new(UserspaceRouter::from_config(cfg, None, None).expect("router"));
        let path = std::path::Path::new("running.json");
        UserspaceNativeApiComponent::from_config(cfg, path, userspace)
            .expect("component")
            .listeners
            .iter()
            .map(|(_, state)| build_router(Arc::clone(state)))
            .collect()
    }

    #[tokio::test]
    async fn mcp_with_its_own_address_is_absent_from_the_native_one() {
        let cfg = Config::from_json_str(
            &json!({
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": { "final": "direct" },
                "experimental": { "native_api": {
                    "enabled": true, "listen": "0.0.0.0:18080", "secret": NATIVE
                } },
                "services": [{ "type": "mcp", "listen": "127.0.0.1:18081" }]
            })
            .to_string(),
        )
        .expect("parse config");
        let [native, mcp]: [Router; 2] = apps(&cfg).try_into().expect("two listeners");
        let bearer = format!("Bearer {NATIVE}");
        let headers = [("authorization", bearer.as_str())];
        for (app, path, expected) in [
            (&native, "/mcp", StatusCode::NOT_FOUND),
            (&native, "/api/v1/health", StatusCode::OK),
            (&mcp, "/mcp", StatusCode::OK),
            (&mcp, "/api/v1/health", StatusCode::NOT_FOUND),
        ] {
            assert_eq!(call(app, path, &headers).await.0, expected, "{path}");
        }
    }

    #[tokio::test]
    async fn rule_set_sources_are_hidden_from_anonymous_callers() {
        let load = |secret: &str| {
            let mut cfg = Config::from_json_str(
                &json!({
                    "outbounds": [{ "tag": "direct", "type": "direct" }],
                    "route": { "final": "direct" },
                    "experimental": { "native_api": {
                        "enabled": true, "listen": "127.0.0.1:18080", "secret": secret
                    } }
                })
                .to_string(),
            )
            .expect("parse config");
            cfg.routing
                .rule_set
                .push(honk_config::routing::RuleSetConfig {
                    tag: "ads".into(),
                    // Loads nothing, so the router needs neither source.
                    kind: "inline".into(),
                    url: "https://sub.example/list?token=MARK".into(),
                    path: "/home/MARK/ads.srs".into(),
                    ..Default::default()
                });
            let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
            app
        };
        let (status, body) = call(&load(""), "/api/v1/rule-sets", &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["rule_sets"][0]["tag"], "ads");
        assert!(!body.to_string().contains("MARK"), "{body}");

        let bearer = format!("Bearer {NATIVE}");
        let headers = [("authorization", bearer.as_str())];
        let (_, body) = call(&load(NATIVE), "/api/v1/rule-sets", &headers).await;
        assert!(body.to_string().contains("token=MARK"), "{body}");
    }

    #[tokio::test]
    async fn reload_refuses_any_file_but_the_running_one() {
        let dir = tempfile::tempdir().unwrap();
        let text = json!({
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": { "native_api": {
                "enabled": true, "listen": "127.0.0.1:18080", "secret": NATIVE
            } }
        })
        .to_string();
        let running = dir.path().join("running.json");
        let other = dir.path().join("other.json");
        std::fs::write(&running, &text).unwrap();
        std::fs::write(&other, &text).unwrap();
        let cfg = Config::from_json_str(&text).unwrap();
        let userspace = Arc::new(UserspaceRouter::from_config(&cfg, None, None).unwrap());
        let component =
            UserspaceNativeApiComponent::from_config(&cfg, &running, userspace).unwrap();
        let app = build_router(Arc::clone(&component.listeners[0].1));
        for (path, expected) in [
            (&running, StatusCode::NO_CONTENT),
            (&other, StatusCode::FORBIDDEN),
            (&dir.path().join("missing.json"), StatusCode::FORBIDDEN),
        ] {
            let request = Request::builder()
                .method("POST")
                .uri("/api/v1/reload")
                .header("authorization", format!("Bearer {NATIVE}"))
                .body(axum::body::Body::from(json!({ "path": path }).to_string()))
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), expected, "{}", path.display());
        }
        std::fs::write(
            &running,
            text.replace(r#""final":"direct""#, r#""final":"typo""#),
        )
        .unwrap();
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/reload")
            .header("authorization", format!("Bearer {NATIVE}"))
            .body(axum::body::Body::from(
                json!({ "path": running }).to_string(),
            ))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn only_configured_origins_may_read_replies() {
        let app = app(
            json!({
                "enabled": true, "listen": "127.0.0.1:18080", "secret": NATIVE,
                "allow_origins": ["https://panel.example"]
            }),
            "",
        );
        for (origin, allowed) in [
            ("https://panel.example", true),
            ("https://site.example", false),
        ] {
            let request = Request::builder()
                .method("OPTIONS")
                .uri("/api/v1/health")
                .header("origin", origin)
                .header("access-control-request-method", "GET")
                .body(axum::body::Body::empty())
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            let header = response.headers().get("access-control-allow-origin");
            assert_eq!(header.is_some(), allowed, "{origin}");
        }
    }

    async fn call(app: &Router, path: &str, headers: &[(&str, &str)]) -> (StatusCode, Value) {
        let mut request = Request::builder().uri(path);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let body = if path == "/mcp" {
            request = request.method("POST");
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "select_group_node", "arguments": { "group": "missing", "node": "x" } }
            })
            .to_string()
        } else {
            String::new()
        };
        let request = request.body(axum::body::Body::from(body)).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn each_secret_opens_only_its_own_paths() {
        const API: &str = "/api/v1/health";
        let ok = StatusCode::OK;
        let denied = StatusCode::UNAUTHORIZED;
        let absent = StatusCode::NOT_FOUND;
        let on = |secret: &str| json!({ "enabled": true, "listen": "127.0.0.1:18080", "secret": secret });
        let explicit = json!({ "enabled": true, "listen": "127.0.0.1:18080", "allow_anonymous_loopback": true });
        let lan = json!({ "enabled": true, "listen": "0.0.0.0:18080" });
        let password =
            json!({ "enabled": true, "listen": "127.0.0.1:18080", "password_auth": true });
        // (native API, MCP secret) and the status for (path, no / native / MCP / wrong bearer).
        for (native, mcp, path, expected) in [
            (on(NATIVE), MCP, "/mcp", [denied, ok, ok, denied]),
            (on(NATIVE), MCP, API, [denied, ok, denied, denied]),
            (on(NATIVE), "", "/mcp", [denied, ok, denied, denied]),
            (on(NATIVE), "", API, [denied, ok, denied, denied]),
            (on(""), MCP, "/mcp", [denied, denied, ok, denied]),
            (on(""), MCP, API, [denied, denied, denied, denied]),
            (on(""), "", "/mcp", [ok, denied, denied, denied]),
            (
                json!({ "secret": NATIVE }),
                "",
                "/mcp",
                [denied, ok, denied, denied],
            ),
            (explicit.clone(), MCP, "/mcp", [denied, denied, ok, denied]),
            (explicit.clone(), MCP, API, [ok, denied, denied, denied]),
            (lan.clone(), "", API, [denied, denied, denied, denied]),
            (password.clone(), "", API, [denied, denied, denied, denied]),
            (json!({}), MCP, "/mcp", [denied, denied, ok, denied]),
            (json!({}), MCP, API, [denied, denied, denied, denied]),
            (json!({}), "", API, [absent, denied, denied, denied]),
        ] {
            let app = app(native.clone(), mcp);
            for (token, expected) in ["", NATIVE, MCP, "wrong"].into_iter().zip(expected) {
                let bearer = format!("Bearer {token}");
                let headers: &[(&str, &str)] = if token.is_empty() {
                    &[]
                } else {
                    &[("authorization", &bearer)]
                };
                let (status, _) = call(&app, path, headers).await;
                assert_eq!(
                    status, expected,
                    "{native} mcp={mcp:?} {path} token={token:?}"
                );
            }
        }
    }

    #[tokio::test]
    async fn web_pages_cannot_use_a_listener_that_needs_no_credential() {
        let app = app(
            json!({
                "enabled": true, "listen": "127.0.0.1:18080",
                "allow_origins": ["https://panel.example"], "allowed_hosts": ["honk.example:18080"]
            }),
            "",
        );
        let own = ("host", "127.0.0.1:18080");
        for path in ["/mcp", "/api/v1/health"] {
            for (headers, expected) in [
                (vec![own], StatusCode::OK),
                (
                    vec![own, ("origin", "http://127.0.0.1:18080")],
                    StatusCode::OK,
                ),
                (
                    vec![own, ("origin", "https://panel.example")],
                    StatusCode::OK,
                ),
                (vec![("host", "honk.example:18080")], StatusCode::OK),
                (
                    vec![own, ("origin", "https://site.example")],
                    StatusCode::FORBIDDEN,
                ),
                (
                    vec![own, ("origin", "http://127.0.0.1:8000")],
                    StatusCode::FORBIDDEN,
                ),
                (vec![own, ("origin", "null")], StatusCode::FORBIDDEN),
                (vec![("host", "site.example:18080")], StatusCode::FORBIDDEN),
                (
                    vec![
                        ("host", "site.example:18080"),
                        ("origin", "http://site.example:18080"),
                    ],
                    StatusCode::FORBIDDEN,
                ),
            ] {
                let (status, _) = call(&app, path, &headers).await;
                assert_eq!(status, expected, "{path} {headers:?}");
            }
        }
    }

    #[tokio::test]
    async fn tailscale_names_reach_a_listener_that_allows_tailscale() {
        for (allowed, expected) in [(true, StatusCode::OK), (false, StatusCode::FORBIDDEN)] {
            let app = app(
                json!({ "enabled": true, "listen": "127.0.0.1:18080", "allow_tailscale": allowed }),
                "",
            );
            for host in ["pc.tail1234.ts.net:18080", "pc:18080"] {
                let (status, _) = call(&app, "/api/v1/health", &[("host", host)]).await;
                assert_eq!(status, expected, "{host}");
            }
        }
    }

    #[tokio::test]
    async fn failed_mcp_tools_are_marked_as_errors() {
        let app_authed = app(
            json!({ "enabled": true, "listen": "127.0.0.1:18080", "secret": NATIVE }),
            "",
        );
        let auth_header = format!("Bearer {NATIVE}");
        let (status, reply) = call(&app_authed, "/mcp", &[("authorization", &auth_header)]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["result"]["isError"], true, "{reply}");

        // Anonymous callers cannot invoke write tools via MCP even when mcp.read_only is false.
        let anon_app = app(json!({}), "");
        let (anon_status, anon_reply) = call(&anon_app, "/mcp", &[]).await;
        assert_eq!(anon_status, StatusCode::OK);
        assert_eq!(anon_reply["error"]["code"], -32601, "{anon_reply}");
    }

    #[tokio::test]
    async fn deny_public_refuses_public_peers_even_with_the_secret() {
        let app = app(
            json!({ "enabled": true, "listen": "0.0.0.0:18080", "secret": NATIVE, "deny_public": true }),
            "",
        );
        // `deny_public` defaults to true on an MCP service that runs alone.
        let alone = self::app(json!({}), MCP);
        for (app, path, secret, peer, expected) in [
            (
                &app,
                "/api/v1/health",
                NATIVE,
                "192.168.1.2:5000",
                StatusCode::OK,
            ),
            (
                &app,
                "/api/v1/health",
                NATIVE,
                "203.0.113.9:5000",
                StatusCode::FORBIDDEN,
            ),
            (
                &alone,
                "/missing",
                MCP,
                "192.168.1.2:5000",
                StatusCode::UNAUTHORIZED,
            ),
            (
                &alone,
                "/missing",
                MCP,
                "203.0.113.9:5000",
                StatusCode::FORBIDDEN,
            ),
        ] {
            let request = Request::builder()
                .uri(path)
                .header("authorization", format!("Bearer {secret}"))
                .extension(ConnectInfo(peer.parse::<SocketAddr>().unwrap()))
                .body(axum::body::Body::empty())
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), expected, "{peer}");
        }
    }

    #[tokio::test]
    async fn a_peer_is_limited_in_connections_and_guesses() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
        let cfg = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": { "final": "direct" },
                "experimental": {
                    "native_api": { "enabled": true, "secret": "long-enough-secret" }
                }
            }"#,
        )
        .expect("parse config");
        let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(serve(listener, app));
        let get = async |secret: String| {
            let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
            let request = format!(
                "GET /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nAuthorization: Bearer {secret}\r\n\r\n"
            );
            let _ = stream.write_all(request.as_bytes()).await;
            let mut reply = String::new();
            let _ = stream.read_to_string(&mut reply).await;
            reply.get(9..12).unwrap_or_default().to_owned()
        };

        let mut held = Vec::new();
        for _ in 0..crate::limits::PEER_CONNECTIONS {
            held.push(tokio::net::TcpStream::connect(addr).await.unwrap());
        }
        let mut refused = tokio::net::TcpStream::connect(addr).await.unwrap();
        assert!(!matches!(refused.read(&mut [0; 1]).await, Ok(1..)));
        drop(held);

        // The slots are free once the server has seen the closes.
        let answered = async {
            while get("long-enough-secret".into()).await != "200" {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(5), answered)
            .await
            .expect("a free slot");
        for attempt in 0..20 {
            assert_eq!(get(format!("guess-{attempt}")).await, "401");
        }
        assert_eq!(get("long-enough-secret".into()).await, "429");
        server.abort();
    }
}
