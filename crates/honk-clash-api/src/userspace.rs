//! Cross-platform Clash/Zashboard REST API [`Lifecycle`] component backed by
//! [`honk_core::userspace::UserspaceRouter`].
//!
//! Runs identically on Windows, macOS, Android, and Linux without pulling in
//! Unix-only eBPF/control-plane modules. Documents, streams and delay tests are
//! the gateway's own.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{FromRef, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use honk_adapter::{Lifecycle, StartStage};
use honk_config::Config;
use honk_config::node::Node;
use honk_core::clash_log::ClashLogHandle;
use honk_group::group::{GroupManager, SelectorNetworks};
use honk_outbound::runtime::OutboundRuntimeRegistry;
use honk_provider::download_route::SharedOutbounds;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::proxies::{
    DelayContext, DelayQuery, GroupDelayView, build_group_proxy_info, build_node_proxy_info,
    build_rule_provider_info, group_delay, health_probe_error, proxy_delay, proxy_providers,
    rule_providers,
};
use crate::sing_api::{Engine, Listeners};
use crate::streams::{self, StreamContext, StreamSamplers};
use crate::{Auth, auth_middleware, error_response, serve_ui};
use honk_core::userspace::UserspaceRouter;

struct ApiState {
    userspace: Arc<UserspaceRouter>,
    /// Dashboard folder; empty = none.
    external_ui: String,
    streams: StreamContext,
}

impl ApiState {
    fn new(
        userspace: Arc<UserspaceRouter>,
        external_ui: String,
        log_handle: ClashLogHandle,
    ) -> Self {
        let streams = StreamContext {
            tracker: Arc::clone(userspace.connection_tracker()),
            stats: None,
            samplers: Arc::new(StreamSamplers::new()),
            log_handle,
        };
        Self {
            userspace,
            external_ui,
            streams,
        }
    }
}

impl FromRef<Arc<ApiState>> for StreamContext {
    fn from_ref(state: &Arc<ApiState>) -> Self {
        state.streams.clone()
    }
}

/// What the `type: "api"` services run on.
fn sing_api_engine(state: &Arc<ApiState>) -> Engine {
    let userspace = Arc::clone(&state.userspace);
    Engine {
        routes: routes().with_state(Arc::clone(state)),
        streams: state.streams.clone(),
        outbounds: Arc::new(move || {
            let (config, router) = userspace.routing_view();
            let (_, groups, runtimes) = userspace.outbound_view();
            SharedOutbounds {
                router: Arc::new(tokio::sync::RwLock::new(router)),
                config: Arc::new(tokio::sync::RwLock::new(config)),
                group_manager: Arc::new(parking_lot::RwLock::new(groups)),
                proxy_registry: Arc::clone(userspace.proxy_registry()),
                runtime_registry: Arc::new(parking_lot::RwLock::new(runtimes)),
            }
        }),
    }
}

/// Cross-platform Clash REST API hosted inside [`honk_core::box_runtime::BoxRuntime`],
/// and the `type: "api"` services.
pub struct UserspaceClashApiComponent {
    /// The configuration the services are started from.
    config: Arc<Config>,
    /// Empty = no Clash API.
    listen: String,
    secret: String,
    access: crate::AccessControl,
    external_ui: String,
    log_handle: ClashLogHandle,
    userspace: Arc<UserspaceRouter>,
    task: parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>,
    sing_api: parking_lot::Mutex<Listeners>,
}

impl UserspaceClashApiComponent {
    pub fn from_config(
        cfg: &Config,
        userspace: Arc<UserspaceRouter>,
        log_handle: ClashLogHandle,
    ) -> Option<Self> {
        let listen = cfg.experimental.clash_api.external_controller.trim();
        if listen.is_empty() && cfg.api_services().next().is_none() {
            return None;
        }
        let settings = &cfg.experimental.clash_api;
        let external_ui = match settings.external_ui.as_str() {
            "" => String::new(),
            path => match cfg.runtime().data_dir.trim() {
                "" => honk_config::paths::resolve_dependency_path(path),
                data_dir => {
                    honk_config::paths::resolve_dependency_path_from(path, data_dir.as_ref())
                }
            }
            .to_string_lossy()
            .into_owned(),
        };
        Some(Self {
            config: Arc::new(cfg.clone()),
            listen: match listen.strip_prefix(':') {
                Some(port) => format!("0.0.0.0:{port}"),
                None => listen.to_owned(),
            },
            secret: settings.secret.clone(),
            access: crate::AccessControl::new(settings),
            external_ui,
            log_handle,
            userspace,
            task: parking_lot::Mutex::new(None),
            sing_api: parking_lot::Mutex::default(),
        })
    }

    async fn start_clash_api(&self, state: Arc<ApiState>) -> anyhow::Result<()> {
        let addr: SocketAddr = self.listen.parse().map_err(|e| {
            anyhow::anyhow!(
                "invalid clash_api external_controller '{}': {e}",
                self.listen
            )
        })?;
        // This start path does not run configuration validation.
        anyhow::ensure!(
            !self.secret.is_empty() || addr.ip().is_loopback(),
            "the Clash API on a non-loopback address requires a secret; set experimental.clash_api.secret, or bind external_controller to 127.0.0.1"
        );
        let listener = tokio::net::TcpListener::bind(addr).await?;
        self.userspace.connection_tracker().enable();
        if !self.external_ui.is_empty()
            && std::fs::read_dir(&self.external_ui).map_or(true, |mut files| files.next().is_none())
        {
            tracing::warn!(
                folder = self.external_ui,
                "external_ui has no dashboard, and this engine does not download one; unpack it there"
            );
        }
        let app = build_router(
            state,
            Auth {
                secret: self.secret.clone(),
                access: self.access.clone(),
            },
        );
        tracing::info!(listen = %addr, "userspace Clash API listening");
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        *self.task.lock() = Some(handle);
        Ok(())
    }
}

#[async_trait]
impl Lifecycle for UserspaceClashApiComponent {
    fn name(&self) -> &str {
        "userspace-clash-api"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage != StartStage::PostStart {
            return Ok(());
        }
        let state = Arc::new(ApiState::new(
            Arc::clone(&self.userspace),
            self.external_ui.clone(),
            self.log_handle.clone(),
        ));
        let listeners = Listeners::start(&self.config, &sing_api_engine(&state)).await?;
        *self.sing_api.lock() = listeners;
        if !self.listen.is_empty() {
            self.start_clash_api(state).await?;
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        *self.sing_api.lock() = Listeners::default();
        if let Some(handle) = self.task.lock().take() {
            handle.abort();
        }
        self.userspace.connection_tracker().disable_api();
        Ok(())
    }
}

fn routes() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/", get(hello))
        .route("/version", get(version))
        .route(
            "/configs",
            get(get_configs).patch(patch_configs).put(put_configs),
        )
        .route("/proxies", get(get_proxies))
        .route("/proxies/{name}", get(get_proxy).put(put_proxy))
        .route("/proxies/{name}/delay", get(get_proxy_delay))
        .route("/group", get(get_groups))
        .route("/group/{name}", get(get_group))
        .route("/group/{name}/delay", get(get_group_delay))
        .route("/rules", get(get_rules))
        .route(
            "/connections",
            get(streams::get_connections).delete(streams::delete_connections),
        )
        .route("/connections/{id}", delete(streams::delete_connection))
        .route("/traffic", get(streams::get_traffic))
        .route("/memory", get(streams::get_memory))
        .route("/logs", get(streams::get_logs))
        .route("/providers/proxies", get(get_proxy_providers))
        .route("/providers/rules", get(get_rule_providers))
        .route("/providers/rules/{name}", get(get_rule_provider))
}

fn build_router(state: Arc<ApiState>, auth: Auth) -> Router {
    let cors = auth.access.cors(!auth.secret.is_empty());
    let app = routes().route_layer(middleware::from_fn_with_state(
        Arc::new(auth),
        auth_middleware,
    ));
    let app = match state.external_ui.as_str() {
        "" => app,
        dir => serve_ui(app, dir),
    };
    app.layer(cors).with_state(state)
}

async fn hello(State(s): State<Arc<ApiState>>, headers: HeaderMap) -> Response {
    crate::hello(!s.external_ui.is_empty(), &headers)
}

async fn version() -> impl IntoResponse {
    axum::Json(json!({
        "version": format!("honk {}", honk_core::VERSION),
        "premium": true,
        "meta": true,
    }))
}

async fn get_configs(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let config = s.userspace.config();
    let (mode, modes) = {
        let state = s.userspace.mode_state().read();
        (state.mode.clone(), state.modes().to_vec())
    };
    axum::Json(json!({
        "mode": mode,
        "mode-list": modes,
        "modes": modes,
        "port": 0,
        "socks-port": 0,
        "mixed-port": 0,
        "redir-port": 0,
        "tproxy-port": 0,
        "allow-lan": true,
        "ipv6": false,
        "bind-address": "*",
        "log-level": config.log.effective_level(),
        "tun": {"enable": false},
    }))
}

#[derive(Deserialize)]
struct PatchConfigBody {
    mode: Option<String>,
}

async fn patch_configs(State(s): State<Arc<ApiState>>, body: Bytes) -> Response {
    let Ok(parsed) = serde_json::from_slice::<PatchConfigBody>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "message": "invalid JSON body" })),
        )
            .into_response();
    };
    if let Some(mode) = parsed.mode
        && s.userspace.set_mode(&mode).await.is_err()
    {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "message": format!("unsupported mode '{mode}'") })),
        )
            .into_response();
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
struct PutConfigBody {
    path: Option<String>,
}

async fn put_configs(State(s): State<Arc<ApiState>>, body: Bytes) -> Response {
    let Ok(parsed) = serde_json::from_slice::<PutConfigBody>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "message": "invalid JSON body" })),
        )
            .into_response();
    };
    let Some(path) = parsed.path.as_deref().filter(|p| !p.trim().is_empty()) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "message": "missing 'path' for config reload" })),
        )
            .into_response();
    };
    let cfg = match Config::from_file(path) {
        Ok(cfg) => cfg,
        Err(err) => {
            tracing::debug!(error = %err, "userspace clash PUT /configs parse failed");
            return (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({ "message": "failed to parse config" })),
            )
                .into_response();
        }
    };
    match s.userspace.reload(&cfg).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => {
            tracing::debug!(error = %err, "userspace clash PUT /configs reload failed");
            (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({ "message": format!("config reload rejected: {err}") })),
            )
                .into_response()
        }
    }
}

/// One state of the engine; a reload in between cannot mix two.
struct Proxies<'a> {
    userspace: &'a UserspaceRouter,
    config: Arc<Config>,
    groups: Arc<GroupManager>,
    runtimes: Arc<OutboundRuntimeRegistry>,
    nodes: Vec<Node>,
}

impl<'a> Proxies<'a> {
    fn new(userspace: &'a UserspaceRouter) -> Self {
        let (config, groups, runtimes) = userspace.outbound_view();
        Self {
            userspace,
            nodes: config.nodes_vec(),
            config,
            groups,
            runtimes,
        }
    }

    fn group(&self, name: &str) -> Option<Value> {
        let group = self.config.groups().find(|group| group.name == name)?;
        let alive = self.userspace.alive_set();
        Some(build_group_proxy_info(group, &self.groups, alive))
    }

    fn entry(&self, name: &str) -> Option<Value> {
        let builtin = |kind: &str| {
            json!({
                "name": name,
                "type": kind,
                "alive": true,
                "udp": true,
                "history": [],
            })
        };
        if name == "GLOBAL" {
            let mut entry = builtin("Selector");
            let mut all = vec!["DIRECT", "REJECT"];
            all.extend(self.config.groups().map(|group| group.name.as_str()));
            all.extend(self.nodes.iter().map(|node| node.name.as_str()));
            entry["all"] = json!(all);
            entry["now"] = json!(self.userspace.mode_state().read().global_selection());
            return Some(entry);
        }
        if name.eq_ignore_ascii_case("DIRECT") {
            return Some(builtin("Direct"));
        }
        if name.eq_ignore_ascii_case("REJECT") || name == "block" {
            return Some(builtin("Reject"));
        }
        if let Some(group) = self.group(name) {
            return Some(group);
        }
        if let Some(node) = self.nodes.iter().find(|node| node.name == name) {
            let alive = self.userspace.alive_set();
            return Some(build_node_proxy_info(
                node,
                &self.nodes,
                alive,
                &self.runtimes,
            ));
        }
        self.userspace.endpoints().get(name)?;
        Some(builtin("Endpoint"))
    }
}

async fn get_groups(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let proxies = Proxies::new(&s.userspace);
    let groups: Vec<Value> = proxies
        .config
        .groups()
        .filter_map(|group| proxies.group(&group.name))
        .collect();
    axum::Json(json!({ "proxies": groups }))
}

async fn get_group(State(s): State<Arc<ApiState>>, Path(name): Path<String>) -> Response {
    match Proxies::new(&s.userspace).group(&name) {
        Some(group) => axum::Json(group).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "group not found"),
    }
}

async fn get_proxies(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let proxies = Proxies::new(&s.userspace);
    // Groups list the built-ins as `direct` and `block`.
    let map: BTreeMap<&str, Value> = ["GLOBAL", "DIRECT", "REJECT", "direct", "block"]
        .into_iter()
        .chain(proxies.config.groups().map(|group| group.name.as_str()))
        .chain(proxies.nodes.iter().map(|node| node.name.as_str()))
        .filter_map(|name| Some((name, proxies.entry(name)?)))
        .collect();
    axum::Json(json!({ "proxies": map }))
}

async fn get_proxy(State(s): State<Arc<ApiState>>, Path(name): Path<String>) -> Response {
    match Proxies::new(&s.userspace).entry(&name) {
        Some(entry) => axum::Json(entry).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "proxy not found"),
    }
}

/// The test keeps this state: a reload starts new probes of its own.
fn delay_context(userspace: &UserspaceRouter) -> (Arc<Config>, DelayContext) {
    let (config, groups, runtimes) = userspace.outbound_view();
    let context = DelayContext {
        alive_set: Arc::clone(userspace.alive_set()),
        group_manager: Arc::new(parking_lot::RwLock::new(groups)),
        runtime_registry: Arc::new(parking_lot::RwLock::new(runtimes)),
        proxy_registry: Arc::clone(userspace.proxy_registry()),
    };
    (config, context)
}

async fn get_proxy_delay(
    State(s): State<Arc<ApiState>>,
    Path(name): Path<String>,
    Query(query): Query<DelayQuery>,
) -> Response {
    let (config, context) = delay_context(&s.userspace);
    s.userspace
        .alive_set()
        .run_external_probe(move |cancel| async move {
            proxy_delay(context, Box::new(config), name, query, cancel).await
        })
        .await
        .unwrap_or_else(health_probe_error)
}

async fn get_group_delay(
    State(s): State<Arc<ApiState>>,
    Path(name): Path<String>,
    Query(query): Query<DelayQuery>,
) -> Response {
    let (config, context) = delay_context(&s.userspace);
    s.userspace
        .alive_set()
        .run_external_probe(move |cancel| async move {
            group_delay(
                &context,
                &config,
                &name,
                &query,
                cancel,
                GroupDelayView::Members,
            )
            .await
        })
        .await
        .unwrap_or_else(health_probe_error)
}

async fn get_proxy_providers(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let (config, groups, runtimes) = s.userspace.outbound_view();
    axum::Json(proxy_providers(
        &config,
        &groups,
        s.userspace.alive_set(),
        &runtimes,
    ))
}

async fn get_rule_providers(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    axum::Json(rule_providers(&s.userspace.config()))
}

async fn get_rule_provider(State(s): State<Arc<ApiState>>, Path(name): Path<String>) -> Response {
    let config = s.userspace.config();
    match config.routing.rule_set.iter().find(|rs| rs.tag == name) {
        Some(rs) => axum::Json(build_rule_provider_info(rs)).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "rule provider not found"),
    }
}

#[derive(Deserialize)]
struct PutProxyBody {
    name: String,
}

async fn put_proxy(
    State(s): State<Arc<ApiState>>,
    Path(group_name): Path<String>,
    body: Bytes,
) -> Response {
    let Ok(parsed) = serde_json::from_slice::<PutProxyBody>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "message": "invalid JSON body" })),
        )
            .into_response();
    };
    if group_name == "GLOBAL" {
        if parsed.name == "GLOBAL" || Proxies::new(&s.userspace).entry(&parsed.name).is_none() {
            return (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({ "message": "proxy not found" })),
            )
                .into_response();
        }
        if let Err(err) = s.userspace.set_global_selection(parsed.name).await {
            return (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({ "message": err.to_string() })),
            )
                .into_response();
        }
        return StatusCode::NO_CONTENT.into_response();
    }
    match s.userspace.groups().set_selector_choice(
        &group_name,
        &parsed.name,
        SelectorNetworks::Both,
    ) {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            axum::Json(json!({ "message": "selector update rejected" })),
        )
            .into_response(),
    }
}

async fn get_rules(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let rules: Vec<Value> = s
        .userspace
        .rule_summaries()
        .iter()
        .map(|(ty, payload, proxy)| {
            json!({
                "type": ty,
                "payload": payload,
                "proxy": proxy,
            })
        })
        .collect();
    axum::Json(json!({ "rules": rules }))
}

#[cfg(test)]
pub(crate) fn test_engine(config: &Config) -> Engine {
    let userspace = Arc::new(UserspaceRouter::from_config(config, None, None).unwrap());
    let log_handle = honk_core::clash_log::layer::<tracing_subscriber::Registry>().1;
    sing_api_engine(&Arc::new(ApiState::new(
        userspace,
        String::new(),
        log_handle,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn log_handle() -> ClashLogHandle {
        honk_core::clash_log::layer::<tracing_subscriber::Registry>().1
    }

    async fn serve_api(config: &Config, secret: &str) -> SocketAddr {
        let userspace = Arc::new(UserspaceRouter::from_config(config, None, None).unwrap());
        serve_router(userspace, config, secret).await
    }

    async fn serve_router(
        userspace: Arc<UserspaceRouter>,
        config: &Config,
        secret: &str,
    ) -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let settings = &config.experimental.clash_api;
        let state = ApiState::new(userspace, settings.external_ui.clone(), log_handle());
        let auth = Auth {
            secret: secret.to_owned(),
            access: crate::AccessControl::new(settings),
        };
        let app = build_router(Arc::new(state), auth);
        tokio::spawn(async move { axum::serve(listener, app).await });
        addr
    }

    /// The status code and body of `PUT /configs` for the file at `path`.
    async fn put_config(addr: SocketAddr, path: &std::path::Path) -> (u16, String) {
        let body = json!({ "path": path }).to_string();
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let request = format!(
            "PUT /configs HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).await.unwrap();
        let status = reply.split(' ').nth(1).unwrap().parse().unwrap();
        (status, reply.split_once("\r\n\r\n").unwrap().1.to_owned())
    }

    async fn get_json(addr: SocketAddr, path: &str) -> Value {
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).await.unwrap();
        assert!(reply.starts_with("HTTP/1.1 200"), "{path}: {reply}");
        serde_json::from_str(reply.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    /// A SOCKS5 node behind which every request gets a 204.
    async fn socks_node() -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let mut greeting = [0; 2];
                    stream.read_exact(&mut greeting).await?;
                    let mut methods = vec![0; greeting[1].into()];
                    stream.read_exact(&mut methods).await?;
                    stream.write_all(&[5, 0]).await?;
                    stream.read_exact(&mut [0; 10]).await?;
                    stream.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
                    let mut buffer = [0; 1024];
                    while stream.read(&mut buffer).await? > 0 {
                        let reply = b"HTTP/1.1 204 No Content\r\ncontent-length: 0\r\n\r\n";
                        stream.write_all(reply).await?;
                    }
                    std::io::Result::Ok(())
                });
            }
        });
        addr
    }

    #[tokio::test]
    async fn a_rejected_reload_keeps_the_proxy_working() {
        use honk_adapter::{InboundMeta, InboundRouter as _, TargetAddr};
        let node = socks_node().await;
        let config = |last: &str| {
            json!({
                "outbounds": [
                    { "type": "socks", "tag": "node", "server": "127.0.0.1", "server_port": node.port() },
                    { "type": "selector", "tag": "group", "outbounds": ["node"] }
                ],
                "route": { "final": last }
            })
            .to_string()
        };
        let running = Config::from_json_str(&config("group")).unwrap();
        let userspace = Arc::new(UserspaceRouter::from_config(&running, None, None).unwrap());
        let addr = serve_router(Arc::clone(&userspace), &running, "").await;
        let open = async || {
            let meta = InboundMeta {
                inbound_name: "mixed".into(),
                inbound_type: "mixed",
                protocol: "socks5",
                auth_user: None,
                src_addr: "127.0.0.1:50000".parse().unwrap(),
            };
            let target = TargetAddr::Ip("192.0.2.1:80".parse().unwrap());
            userspace.open_tcp(&meta, &target).await.unwrap()
        };
        let mut before = open().await;

        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("config.json");
        std::fs::write(&file, config("typo")).unwrap();
        let (status, body) = put_config(addr, &file).await;
        assert_eq!(status, 400, "{body}");
        assert!(body.contains("routing.fallback"), "{body}");

        let mut after = open().await;
        for stream in [&mut before, &mut after] {
            stream.write_all(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();
            let mut status = [0; 12];
            stream.read_exact(&mut status).await.unwrap();
            assert_eq!(&status, b"HTTP/1.1 204");
        }
        std::fs::write(&file, config("node")).unwrap();
        assert_eq!(put_config(addr, &file).await, (204, String::new()));
    }

    #[tokio::test]
    async fn dashboards_can_test_delays_and_list_providers() {
        let node = socks_node().await;
        let config = json!({
            "outbounds": [
                { "type": "socks", "tag": "node", "server": "127.0.0.1", "server_port": node.port() },
                { "type": "selector", "tag": "group", "outbounds": ["node"] }
            ],
            "route": {
                "rules": [{ "rule_set": "sites", "outbound": "group" }],
                "rule_set": [{ "type": "inline", "tag": "sites", "rules": [{ "domain": "a.example" }] }],
                "final": "group"
            }
        });
        let addr = serve_api(&Config::from_json_str(&config.to_string()).unwrap(), "").await;
        let history = async || {
            let proxies = get_json(addr, "/proxies").await;
            proxies["proxies"]["node"]["history"].clone()
        };
        assert_eq!(history().await, json!([]));

        let test = "delay?url=http%3A%2F%2F192.0.2.1%2F&timeout=5000";
        let one = get_json(addr, &format!("/proxies/node/{test}")).await;
        assert!(one["delay"].is_u64(), "{one}");
        let members = get_json(addr, &format!("/group/group/{test}")).await;
        assert!(members["node"].is_u64(), "{members}");
        assert_eq!(history().await.as_array().unwrap().len(), 1);

        let providers = get_json(addr, "/providers/proxies").await;
        assert_eq!(
            providers["providers"]["group"]["proxies"][0]["name"],
            "node"
        );
        let rules = get_json(addr, "/providers/rules").await;
        assert_eq!(rules["providers"]["sites"]["vehicleType"], "Inline");
    }

    #[tokio::test]
    async fn dashboards_can_open_streams_with_a_token() {
        use futures::StreamExt as _;
        let addr = serve_api(&Config::default(), "s+cret").await;
        for path in ["connections", "traffic", "memory"] {
            let url = format!("ws://{addr}/{path}?token=s%2Bcret");
            let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();
            let next = tokio::time::timeout(std::time::Duration::from_secs(5), socket.next());
            let frame = next.await.unwrap().unwrap().unwrap().into_text().unwrap();
            assert!(serde_json::from_str::<Value>(&frame).unwrap().is_object());
        }
        let logs = format!("ws://{addr}/logs?level=info&token=s%2Bcret");
        tokio_tungstenite::connect_async(logs).await.unwrap();
        let wrong = format!("ws://{addr}/traffic?token=wrong");
        tokio_tungstenite::connect_async(wrong).await.unwrap_err();
    }

    #[tokio::test]
    async fn a_dashboard_folder_is_served_without_the_secret() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("index.html"), "[1]").unwrap();
        let mut config = Config::default();
        config.experimental.clash_api.external_ui = folder.path().to_str().unwrap().to_owned();
        let addr = serve_api(&config, "top-secret").await;
        assert_eq!(get_json(addr, "/ui/").await, json!([1]));
    }

    #[tokio::test]
    async fn a_relative_dashboard_folder_is_in_the_data_directory() {
        let data = tempfile::tempdir().unwrap();
        std::fs::create_dir(data.path().join("ui")).unwrap();
        let mut config = Config::default();
        config.runtime_mut().data_dir = data.path().to_str().unwrap().to_owned();
        config.experimental.clash_api.external_controller = "127.0.0.1:0".to_owned();
        config.experimental.clash_api.external_ui = "ui".to_owned();
        let userspace = Arc::new(UserspaceRouter::from_config(&config, None, None).unwrap());
        let api = UserspaceClashApiComponent::from_config(&config, userspace, log_handle());
        assert_eq!(
            std::path::Path::new(&api.unwrap().external_ui),
            data.path().join("ui")
        );
    }

    #[tokio::test]
    async fn userspace_clash_api_serves_endpoints_and_enforces_secret() {
        let addr = serve_api(&Config::default(), "top-secret").await;

        async fn send(addr: SocketAddr, req: &str) -> String {
            let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
            stream.write_all(req.as_bytes()).await.unwrap();
            let mut out = String::new();
            stream.read_to_string(&mut out).await.unwrap();
            out
        }

        // 1. Unauthorized without Bearer token
        let out1 = send(
            addr,
            "GET /version HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(out1.starts_with("HTTP/1.1 401"), "unexpected: {out1}");

        // 2. Authorized GET / and GET /version (gateway/sing-box parity)
        let hello = send(
            addr,
            "GET / HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(hello.contains("\"hello\":\"clash\""), "unexpected: {hello}");

        let out2 = send(
            addr,
            "GET /version HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(out2.starts_with("HTTP/1.1 200"), "unexpected: {out2}");
        assert!(out2.contains("\"meta\":true"), "unexpected: {out2}");
        assert!(out2.contains("\"premium\":true"), "unexpected: {out2}");
        assert!(out2.contains("\"version\":\"honk "), "unexpected: {out2}");

        // 3. GET /configs includes mode-list, modes, and log-level
        let cfgs = send(
            addr,
            "GET /configs HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(cfgs.contains("\"mode-list\""), "unexpected: {cfgs}");
        assert!(cfgs.contains("\"log-level\""), "unexpected: {cfgs}");

        // 4. PUT /proxies/GLOBAL rejects unknown targets and accepts DIRECT
        let bad_global = send(
            addr,
            "PUT /proxies/GLOBAL HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nContent-Type: application/json\r\nContent-Length: 23\r\nConnection: close\r\n\r\n{\"name\":\"does-not-est\"}",
        )
        .await;
        assert!(
            bad_global.starts_with("HTTP/1.1 400"),
            "expected 400 for unknown GLOBAL target: {bad_global}"
        );
        let ok_global = send(
            addr,
            "PUT /proxies/GLOBAL HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nContent-Type: application/json\r\nContent-Length: 17\r\nConnection: close\r\n\r\n{\"name\":\"DIRECT\"}",
        )
        .await;
        assert!(
            ok_global.starts_with("HTTP/1.1 204"),
            "expected 204 for valid GLOBAL target: {ok_global}"
        );

        // 5. GET /group and GET /group/{name}
        let groups = send(
            addr,
            "GET /group HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(groups.starts_with("HTTP/1.1 200"), "unexpected: {groups}");
        assert!(groups.contains("\"proxies\""), "unexpected: {groups}");
        let missing_group = send(
            addr,
            "GET /group/missing HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(
            missing_group.starts_with("HTTP/1.1 404"),
            "unexpected: {missing_group}"
        );
    }

    #[tokio::test]
    async fn a_site_list_keeps_local_pages_without_a_secret() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        let mut config = Config::default();
        config.experimental.clash_api.access_control_allow_origin =
            vec!["https://panel.example".to_owned()];
        let addr = serve_api(&config, "").await;
        for (origin, admitted) in [
            ("http://localhost:3000", true),
            ("https://panel.example", true),
            ("https://site.example", false),
        ] {
            let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
            let request = format!(
                "GET /version HTTP/1.1\r\nHost: {addr}\r\nOrigin: {origin}\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(request.as_bytes()).await.unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).await.unwrap();
            let status = if admitted {
                "HTTP/1.1 200"
            } else {
                "HTTP/1.1 403"
            };
            assert!(reply.starts_with(status), "{origin}: {reply}");
            let header = format!("access-control-allow-origin: {origin}");
            assert_eq!(reply.contains(&header), admitted, "{origin}: {reply}");
        }
    }

    #[tokio::test]
    async fn an_open_listener_requires_a_secret() {
        for (listen, secret, starts) in [
            ("0.0.0.0:0", "", false),
            ("0.0.0.0:0", "top-secret", true),
            ("127.0.0.1:0", "", true),
            (":0", "", false),
            (":0", "top-secret", true),
        ] {
            let mut config = Config::default();
            config.experimental.clash_api.external_controller = listen.to_owned();
            config.experimental.clash_api.secret = secret.to_owned();
            let userspace = Arc::new(UserspaceRouter::from_config(&config, None, None).unwrap());
            let api =
                UserspaceClashApiComponent::from_config(&config, userspace, log_handle()).unwrap();
            let started = api.start(StartStage::PostStart).await;
            assert_eq!(started.is_ok(), starts, "{listen} {secret:?}: {started:?}");
            api.close().await.unwrap();
        }
    }

    #[test]
    fn built_in_group_members_have_a_proxy_entry() {
        let userspace = UserspaceRouter::from_config(&Config::default(), None, None).unwrap();
        for (name, kind) in [("direct", "Direct"), ("block", "Reject")] {
            let entry = Proxies::new(&userspace).entry(name).unwrap();
            assert_eq!(entry["name"], name);
            assert_eq!(entry["type"], kind);
        }
    }
}
