//! Cross-platform Native REST API & Streamable HTTP MCP [`Lifecycle`] component
//! backed by [`honk_core::userspace::UserspaceRouter`].
//!
//! Runs identically on Windows, macOS, Android, and Linux userspace without
//! depending on Unix-only eBPF or `ControlPlane` internals.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use async_trait::async_trait;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Extension, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use honk_adapter::{Lifecycle, StartStage, constant_time_eq};
use honk_config::Config;
use honk_config::experimental::{
    McpServiceConfig, NativeApiConfig, is_non_public_ip, parse_native_authority,
    parse_native_origin,
};
use honk_core::userspace::UserspaceRouter;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use serde_json::{Value, json};
use tower_http::cors::{AllowOrigin, CorsLayer};
use uuid::Uuid;

use crate::limits::{CONNECTIONS, PeerSlots, SecretGuesses};

mod config;
mod control;
mod datapath;
mod dns;
mod mcp;
mod read;
mod routing;
#[cfg(test)]
mod tests;

type Reply = Result<Json<Value>, Refusal>;

/// Why a request was refused.
struct Refusal(StatusCode, Value);

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        (self.0, Json(self.1)).into_response()
    }
}

/// What the API reads and controls, shared by its listeners.
struct Engine {
    userspace: Arc<UserspaceRouter>,
    config_path: PathBuf,
    /// False if `config_path` is a merged copy, which an edit would not outlive.
    config_writable: bool,
    /// Held while a reload or an edit reads and applies the file.
    config_lock: Arc<tokio::sync::Mutex<()>>,
    instance: Uuid,
    started: Instant,
}

impl Engine {
    fn generation_id(&self) -> String {
        format!("{}:{}", self.instance, self.userspace.generation())
    }
}

struct NativeApiState {
    guesses: SecretGuesses,
    engine: Arc<Engine>,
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
    /// `config_path` is the file this process runs; `/api/v1/reload` accepts no other. The API
    /// edits it only if `config_writable`.
    pub fn from_config(
        cfg: &Config,
        config_path: &std::path::Path,
        config_writable: bool,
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
        // Kept only from now on: `list_nodes` and the diagnostics report it.
        userspace.alive_set().enable_health_history();
        let engine = Arc::new(Engine {
            userspace,
            config_path: config_path.to_path_buf(),
            config_writable,
            config_lock: Arc::default(),
            instance: Uuid::new_v4(),
            started: Instant::now(),
        });
        let mut listeners = Vec::new();
        let mut own_mcp = mcp;
        if native.enabled {
            let listen = address(&native.listen)?;
            let mounted =
                mcp.filter(|m| m.listen.trim().is_empty() || address(&m.listen) == Some(listen));
            if mounted.is_some() {
                own_mcp = None;
            }
            let state = NativeApiState::new(native.clone(), mounted, listen, &engine);
            listeners.push((listen, Arc::new(state)));
        }
        if let Some(mcp) = own_mcp {
            let listen = address(&mcp.listen)?;
            // Keeps the native credential, but none of the native routes or anonymous settings.
            let native = NativeApiConfig {
                enabled: false,
                ..native.clone()
            };
            let state = NativeApiState::new(native, Some(mcp), listen, &engine);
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
        engine: &Arc<Engine>,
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
            engine: Arc::clone(engine),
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
            state.engine.userspace.connection_tracker().enable();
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
            state.engine.userspace.connection_tracker().disable_api();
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

/// The caller holds the MCP secret, which must not lead to the native routes.
#[derive(Clone, Copy)]
struct McpSecretCaller;

/// Discovery caller admitted with a credential (or anonymous access);
/// absent means the public sign-in view only.
#[derive(Clone, Copy)]
struct AdmittedDiscovery;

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
        return refuse(StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    if req.method() == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }
    if req.method() == axum::http::Method::GET && req.uri().path() == "/api" {
        // Like the gateway: a carried-but-invalid credential is 401, never
        // the public view; no credential gets only how to sign in.
        if bearer_matches(&req, &state.native.secret)
            || (!req.headers().contains_key(header::AUTHORIZATION)
                && state.anonymous
                && trusted_site(&req, &state))
        {
            req.extensions_mut().insert(AdmittedDiscovery);
        } else if req.headers().contains_key(header::AUTHORIZATION) {
            return refuse(StatusCode::UNAUTHORIZED, "unauthorized").into_response();
        }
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
    if bearer_matches(&req, &state.native.secret) {
        return next.run(req).await;
    }
    if mcp && bearer_matches(&req, &state.mcp_secret) {
        req.extensions_mut().insert(McpSecretCaller);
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
        return refuse(StatusCode::UNAUTHORIZED, "unauthorized").into_response();
    }
    if !trusted_site(&req, &state) {
        return refuse(StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    req.extensions_mut().insert(AnonymousCaller);
    if !mcp
        && !matches!(
            req.method(),
            &axum::http::Method::GET | &axum::http::Method::HEAD | &axum::http::Method::OPTIONS
        )
    {
        return refuse(StatusCode::FORBIDDEN, "anonymous access is read-only").into_response();
    }
    next.run(req).await
}

fn refuse(status: StatusCode, error: &str) -> Refusal {
    Refusal(status, json!({ "error": error }))
}

fn body<T: serde::de::DeserializeOwned>(raw: &[u8]) -> Result<T, Refusal> {
    serde_json::from_slice(raw).map_err(|error| {
        refuse(
            StatusCode::BAD_REQUEST,
            &format!("invalid JSON body: {error}"),
        )
    })
}

fn timestamp(at: SystemTime) -> String {
    jiff::Timestamp::try_from(at)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

fn build_router(state: Arc<NativeApiState>) -> Router {
    let mut router = Router::new();
    if state.native.enabled {
        router = router
            .route("/api", get(discovery))
            .merge(api_routes().with_state(Arc::clone(&state.engine)));
    }
    if state.mcp_enabled {
        router = router.route(
            &state.mcp_path,
            post(mcp::handle).delete(|| async { StatusCode::OK }),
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
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::IF_MATCH,
        ])
        .allow_origin(AllowOrigin::predicate(move |origin: &HeaderValue, _| {
            origin
                .to_str()
                .ok()
                .and_then(parse_native_origin)
                .is_some_and(|origin| origins.contains(&origin))
        }))
}

/// The REST routes, without the listener's checks: MCP tools run on them as well.
fn api_routes() -> Router<Arc<Engine>> {
    Router::new()
        .route("/api/v1/health", get(read::health))
        .route("/api/v1/version", get(read::version))
        .route("/api/v1/capabilities", get(read::capabilities))
        .route("/api/v1/runtime", get(read::runtime))
        .route("/api/v1/runtime/memory", get(read::memory))
        .route("/api/v1/runtime/outbounds", get(read::outbounds))
        .route("/api/v1/nodes", get(read::nodes))
        .route("/api/v1/nodes/{id}", get(read::node))
        .route("/api/v1/groups", get(read::groups))
        .route("/api/v1/groups/{name}", get(read::group))
        .route("/api/v1/groups/{name}/select", put(control::select_node))
        .route(
            "/api/v1/groups/{name}/selection",
            put(control::select_member),
        )
        .route(
            "/api/v1/connections",
            get(read::connections).delete(control::close_connections),
        )
        .route(
            "/api/v1/connections/{id}",
            delete(control::close_connection),
        )
        .route("/api/v1/providers", get(read::providers))
        .route(
            "/api/v1/providers/{name}/refresh",
            post(control::refresh_provider),
        )
        .route("/api/v1/probes", post(control::probe))
        .route("/api/v1/rules", get(routing::rules))
        .route("/api/v1/routing/trace", post(routing::trace))
        .route("/api/v1/rule-sets", get(read::rule_sets))
        .route(
            "/api/v1/rule-sets/{tag}/refresh",
            post(control::refresh_rule_set),
        )
        .route("/api/v1/dns/rules", get(dns::rules))
        .route("/api/v1/dns/query", post(dns::query))
        .route("/api/v1/dns/cache", get(dns::cache))
        .route("/api/v1/dns/cache/flush", post(dns::flush))
        .route("/api/v1/config", get(config::metadata))
        .route("/api/v1/config/validate", post(config::validate))
        .route(
            "/api/v1/config/sources/{id}",
            get(config::source).put(config::replace_source),
        )
        .route("/api/v1/operations/reload", post(config::reload))
        .route("/api/v1/reload", post(config::reload_path))
        .route(
            "/api/v1/x-honk/runtime/mode",
            get(control::get_mode).put(control::set_mode),
        )
        .route("/api/v1/geodata", get(control::geodata))
        .route("/api/v1/geodata/update", post(control::geodata_update))
        .route("/api/v1/x-honk/tailscale", get(read::tailscale))
        .route(
            "/api/v1/x-honk/datapath/diagnostics",
            get(datapath::diagnostics),
        )
        .layer(DefaultBodyLimit::max(config::MAX_BODY_BYTES))
}

/// Public like the gateway discovery: a dashboard learns the auth mode and
/// links before it holds a credential. Token mode means the configured
/// secret itself is the bearer token, so there is no login round trip.
async fn discovery(
    State(state): State<Arc<NativeApiState>>,
    admitted: Option<Extension<AdmittedDiscovery>>,
) -> Json<Value> {
    if admitted.is_none() {
        return Json(json!({
            "name": "daeuniverse/native",
            "api_major": 1,
            "links": { "auth_setup": null, "auth_login": null },
            "auth": { "mode": "token", "setup_required": false },
        }));
    }
    Json(json!({
        "name": "daeuniverse/native",
        "status": "draft",
        "api_major": 1,
        "base_path": "/api/v1",
        "links": {
            "version": "/api/v1/version",
            "capabilities": "/api/v1/capabilities",
            "config": "/api/v1/config",
            "config_validate": "/api/v1/config/validate",
            "runtime": "/api/v1/runtime",
            "runtime_outbounds": "/api/v1/runtime/outbounds",
            "logs": null,
            "providers": "/api/v1/providers",
            "rules": "/api/v1/rules",
            "geodata": "/api/v1/geodata",
            "auth_setup": null,
            "auth_login": null,
            "auth_logout": null,
            "x-honk": {
                "datapath_diagnostics": "/api/v1/x-honk/datapath/diagnostics",
            },
        },
        "auth": {
            "mode": "token",
            "setup_required": false,
            "anonymous_loopback": state.native.allow_anonymous_loopback,
            "anonymous": state.anonymous,
        },
    }))
}
