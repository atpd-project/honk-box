//! Cross-platform Clash/Zashboard REST API [`Lifecycle`] component backed by
//! [`honk_core::userspace::UserspaceRouter`].
//!
//! Runs identically on Windows, macOS, Android, and Linux without pulling in
//! Unix-only eBPF/control-plane modules.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use honk_adapter::{Lifecycle, StartStage, constant_time_eq};
use honk_config::Config;
use honk_group::group::{SelectionNetwork, SelectorNetworks};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{clash_group_type, clash_protocol_type, connection_addr_parts};
use honk_core::connection_tracker::CloseOutcome;
use honk_core::userspace::UserspaceRouter;

struct ApiState {
    userspace: Arc<UserspaceRouter>,
    secret: String,
    access: crate::AccessControl,
    last_traffic: parking_lot::Mutex<Option<(u64, u64)>>,
}

/// Cross-platform Clash REST API hosted inside [`honk_core::box_runtime::BoxRuntime`].
pub struct UserspaceClashApiComponent {
    listen: String,
    secret: String,
    access: crate::AccessControl,
    userspace: Arc<UserspaceRouter>,
    task: parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl UserspaceClashApiComponent {
    pub fn from_config(cfg: &Config, userspace: Arc<UserspaceRouter>) -> Option<Self> {
        let listen = cfg.experimental.clash_api.external_controller.trim();
        if listen.is_empty() {
            return None;
        }
        Some(Self {
            listen: listen.to_owned(),
            secret: cfg.experimental.clash_api.secret.clone(),
            access: crate::AccessControl::new(&cfg.experimental.clash_api),
            userspace,
            task: parking_lot::Mutex::new(None),
        })
    }

    pub fn new(listen: String, secret: String, userspace: Arc<UserspaceRouter>) -> Self {
        Self {
            listen,
            secret,
            access: crate::AccessControl::default(),
            userspace,
            task: parking_lot::Mutex::new(None),
        }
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
        let state = Arc::new(ApiState {
            userspace: Arc::clone(&self.userspace),
            secret: self.secret.clone(),
            access: self.access.clone(),
            last_traffic: parking_lot::Mutex::new(None),
        });
        let app = build_router(state);
        tracing::info!(listen = %addr, "userspace Clash API listening");
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        *self.task.lock() = Some(handle);
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        if let Some(handle) = self.task.lock().take() {
            handle.abort();
            self.userspace.connection_tracker().disable_api();
        }
        Ok(())
    }
}

async fn auth_middleware(State(state): State<Arc<ApiState>>, req: Request, next: Next) -> Response {
    if let Some(reason) = state
        .access
        .refusal(req.headers(), !state.secret.is_empty())
    {
        return (
            StatusCode::FORBIDDEN,
            axum::Json(json!({ "message": reason })),
        )
            .into_response();
    }
    if state.secret.is_empty() || req.method() == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }
    let expected = format!("Bearer {}", state.secret);
    let provided = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        next.run(req).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "message": "Unauthorized" })),
        )
            .into_response()
    }
}

fn build_router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/", get(hello))
        .route("/version", get(version))
        .route(
            "/configs",
            get(get_configs).patch(patch_configs).put(put_configs),
        )
        .route("/proxies", get(get_proxies))
        .route("/proxies/{name}", get(get_proxy).put(put_proxy))
        .route("/group", get(get_groups))
        .route("/group/{name}", get(get_group))
        .route("/rules", get(get_rules))
        .route(
            "/connections",
            get(get_connections).delete(delete_connections),
        )
        .route("/connections/{id}", delete(delete_connection))
        .route("/traffic", get(get_traffic))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            auth_middleware,
        ))
        .layer(state.access.cors(!state.secret.is_empty()))
        .with_state(state)
}

async fn hello() -> impl IntoResponse {
    axum::Json(json!({ "hello": "clash" }))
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
        && !s.userspace.mode_state().write().set_mode_str(&mode)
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
    match s.userspace.reload(&cfg) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => {
            tracing::debug!(error = %err, "userspace clash PUT /configs reload failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(json!({ "message": "config reload failed" })),
            )
                .into_response()
        }
    }
}

fn proxy_entry(userspace: &UserspaceRouter, name: &str) -> Option<Value> {
    if name == "GLOBAL" {
        let mode = userspace.mode_state().read();
        let mut all: Vec<String> = vec!["DIRECT".to_owned(), "REJECT".to_owned()];
        all.extend(userspace.group_names().iter().cloned());
        all.extend(userspace.nodes().keys().cloned());
        return Some(json!({
            "name": "GLOBAL",
            "type": "Selector",
            "now": mode.global_selection(),
            "all": all,
            "alive": true,
            "udp": true,
            "history": [],
        }));
    }
    if name.eq_ignore_ascii_case("DIRECT") {
        return Some(json!({
            "name": name,
            "type": "Direct",
            "alive": true,
            "udp": true,
            "history": [],
        }));
    }
    if name.eq_ignore_ascii_case("REJECT") || name == "block" {
        return Some(json!({
            "name": name,
            "type": "Reject",
            "alive": true,
            "udp": true,
            "history": [],
        }));
    }
    if let Some(policy) = userspace.groups().get_group_policy(name) {
        let all = userspace.groups().node_names_in_group(name);
        let now = userspace
            .groups()
            .get_selector_choice(name, SelectionNetwork::Tcp)
            .or_else(|| all.first().cloned())
            .unwrap_or_default();
        return Some(json!({
            "name": name,
            "type": clash_group_type(policy),
            "now": now,
            "all": all,
            "alive": true,
            "udp": true,
            "history": [],
        }));
    }
    if let Some(node) = userspace.nodes().get(name) {
        return Some(json!({
            "name": node.name,
            "type": clash_protocol_type(node.protocol()),
            "alive": true,
            "udp": true,
            "history": [],
        }));
    }
    if let Some(ep) = userspace.endpoints().get(name) {
        return Some(json!({
            "name": ep.tag(),
            "type": "Endpoint",
            "alive": true,
            "udp": true,
            "history": [],
        }));
    }
    None
}

async fn get_groups(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let proxies: Vec<Value> = s
        .userspace
        .group_names()
        .iter()
        .filter_map(|group| proxy_entry(&s.userspace, group))
        .collect();
    axum::Json(json!({ "proxies": proxies }))
}

async fn get_group(State(s): State<Arc<ApiState>>, Path(name): Path<String>) -> Response {
    if s.userspace.groups().get_group_policy(&name).is_some()
        && let Some(entry) = proxy_entry(&s.userspace, &name)
    {
        return axum::Json(entry).into_response();
    }
    (
        StatusCode::NOT_FOUND,
        axum::Json(json!({ "message": "group not found" })),
    )
        .into_response()
}

async fn get_proxies(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let mut map = BTreeMap::new();
    // Groups list the built-ins as `direct` and `block`.
    for builtin in ["GLOBAL", "DIRECT", "REJECT", "direct", "block"] {
        if let Some(v) = proxy_entry(&s.userspace, builtin) {
            map.insert(builtin.to_owned(), v);
        }
    }
    for group in s.userspace.group_names() {
        if let Some(v) = proxy_entry(&s.userspace, &group) {
            map.insert(group, v);
        }
    }
    let nodes = s.userspace.nodes();
    for name in nodes.keys() {
        if let Some(v) = proxy_entry(&s.userspace, name) {
            map.insert(name.clone(), v);
        }
    }
    axum::Json(json!({ "proxies": map }))
}

async fn get_proxy(State(s): State<Arc<ApiState>>, Path(name): Path<String>) -> Response {
    match proxy_entry(&s.userspace, &name) {
        Some(v) => axum::Json(v).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            axum::Json(json!({ "message": "proxy not found" })),
        )
            .into_response(),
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
        if proxy_entry(&s.userspace, &parsed.name).is_none() || parsed.name == "GLOBAL" {
            return (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({ "message": "proxy not found" })),
            )
                .into_response();
        }
        s.userspace
            .mode_state()
            .write()
            .set_global_name(parsed.name);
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

async fn get_connections(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let tracker = s.userspace.connection_tracker();
    let (closed_up, closed_down) = tracker.closed_totals();
    let snapshots = tracker.snapshot();
    let mut active_up = 0u64;
    let mut active_down = 0u64;
    let connections: Vec<Value> = snapshots
        .into_iter()
        .map(|c| {
            active_up += c.upload;
            active_down += c.download;
            let (src_ip, src_port) = connection_addr_parts(&c.source);
            let (dst_ip, dst_port) = connection_addr_parts(&c.destination);
            let start = std::time::SystemTime::now()
                .checked_sub(c.start_time.elapsed())
                .map(|time| {
                    jiff::Timestamp::try_from(time)
                        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
                        .to_string()
                })
                .unwrap_or_default();
            json!({
                "id": c.id,
                "upload": c.upload,
                "download": c.download,
                "start": start,
                "chains": c.chains,
                "rule": c.rule,
                "rulePayload": c.rule_payload,
                "metadata": {
                    "network": c.network,
                    "type": c.network,
                    "sourceIP": src_ip,
                    "destinationIP": dst_ip,
                    "sourcePort": src_port,
                    "destinationPort": dst_port,
                    "host": c.domain.unwrap_or_default(),
                    "dnsMode": "normal",
                    "process": c.process.unwrap_or_default(),
                    "processPath": c.process_path.unwrap_or_default(),
                }
            })
        })
        .collect();
    axum::Json(json!({
        "uploadTotal": closed_up + active_up,
        "downloadTotal": closed_down + active_down,
        "connections": connections,
    }))
}

async fn delete_connections(State(s): State<Arc<ApiState>>) -> StatusCode {
    let summary = s
        .userspace
        .connection_tracker()
        .close_matching(None, None, usize::MAX)
        .await
        .expect("all current tracked entries fit usize");
    if summary.failed {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::NO_CONTENT
    }
}

async fn delete_connection(State(s): State<Arc<ApiState>>, Path(id): Path<String>) -> StatusCode {
    match s.userspace.connection_tracker().close_id(&id).await {
        CloseOutcome::Closed | CloseOutcome::Gone => StatusCode::NO_CONTENT,
        CloseOutcome::NotClosable => StatusCode::CONFLICT,
        CloseOutcome::Failed => StatusCode::SERVICE_UNAVAILABLE,
    }
}

async fn get_traffic(State(s): State<Arc<ApiState>>) -> impl IntoResponse {
    let (total_up, total_down) = s
        .userspace
        .stats()
        .snapshot()
        .values()
        .fold((0u64, 0u64), |(u, d), st| {
            (u.saturating_add(st.tx_bytes), d.saturating_add(st.rx_bytes))
        });
    let (up, down) = {
        let mut prev = s.last_traffic.lock();
        let delta = match *prev {
            Some((prev_up, prev_down)) => (
                total_up.saturating_sub(prev_up),
                total_down.saturating_sub(prev_down),
            ),
            None => (0, 0),
        };
        *prev = Some((total_up, total_down));
        delta
    };
    let mut resp = axum::Json(json!({
        "up": up,
        "down": down,
    }))
    .into_response();
    resp.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn userspace_clash_api_serves_endpoints_and_enforces_secret() {
        let cfg = Config::default();
        let userspace = Arc::new(UserspaceRouter::from_config(&cfg, None, None).unwrap());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(ApiState {
            userspace,
            secret: "top-secret".to_owned(),
            access: crate::AccessControl::default(),
            last_traffic: parking_lot::Mutex::new(None),
        });
        let app = build_router(state);
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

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

        // 5. GET /traffic returns delta instead of cumulative totals
        let t1 = send(
            addr,
            "GET /traffic HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer top-secret\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(t1.contains("\"up\":0") && t1.contains("\"down\":0"), "{t1}");

        // 6. GET /group and GET /group/{name}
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

        server.abort();
    }

    #[tokio::test]
    async fn a_site_list_keeps_local_pages_without_a_secret() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        let mut config = Config::default();
        config.experimental.clash_api.access_control_allow_origin =
            vec!["https://panel.example".to_owned()];
        let userspace = Arc::new(UserspaceRouter::from_config(&config, None, None).unwrap());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = build_router(Arc::new(ApiState {
            userspace,
            secret: String::new(),
            access: crate::AccessControl::new(&config.experimental.clash_api),
            last_traffic: parking_lot::Mutex::new(None),
        }));
        tokio::spawn(async move { axum::serve(listener, app).await });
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
        ] {
            let userspace =
                Arc::new(UserspaceRouter::from_config(&Config::default(), None, None).unwrap());
            let api = UserspaceClashApiComponent::new(listen.into(), secret.into(), userspace);
            let started = api.start(StartStage::PostStart).await;
            assert_eq!(started.is_ok(), starts, "{listen} {secret:?}: {started:?}");
            api.close().await.unwrap();
        }
    }

    #[test]
    fn built_in_group_members_have_a_proxy_entry() {
        let userspace = UserspaceRouter::from_config(&Config::default(), None, None).unwrap();
        for (name, kind) in [("direct", "Direct"), ("block", "Reject")] {
            let entry = proxy_entry(&userspace, name).unwrap();
            assert_eq!(entry["name"], name);
            assert_eq!(entry["type"], kind);
        }
    }
}
