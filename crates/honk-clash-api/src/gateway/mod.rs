//! Clash-compatible REST API server for zashboard / Metacubexd dashboards.
//!
//! Enabled via `experimental.clash_api.external_controller` and compiled in
//! with the `clash-api` cargo feature (on by default). Implements the
//! sing-box `experimental/clashapi` minimal endpoint set: proxies, rules,
//! connections, configs/mode, delay tests, cache flush, log/traffic
//! websocket streams (with a chunked-HTTP fallback for plain GET clients),
//! `/dns/query`, proxy providers, and optional external UI hosting with
//! automatic dashboard download.

pub mod doh;
pub use honk_core::clash_log as logs;
pub mod ui;

mod config;
mod dns_providers;
mod proxies;
mod stats;

pub use crate::streams::StreamSamplers;
use crate::streams::{self, StreamContext};
use crate::{Auth, auth_middleware, error_response, score, serve_ui};
use axum::{
    Router,
    extract::FromRef,
    middleware,
    routing::{delete, get, post},
};
use honk_config::Config;
#[cfg(all(unix, feature = "ebpf"))]
use honk_core::mode::DatapathFlagsHandle;
use honk_core::mode::SharedModeState;
use honk_group::alive::AliveDialerSet;
use honk_group::group::SharedGroupManager;
use honk_sing_api::proxies::DelayContext;
#[cfg(feature = "v2ray_api")]
use honk_sing_api::{BoundListener, Engine, Listeners};
use std::sync::Arc;

#[cfg(not(feature = "v2ray_api"))]
const V2RAY_API_DISABLED: &str =
    "v2ray_api is not included in this build, rebuild with --features v2ray_api";

pub struct ClashState {
    pub config: Arc<tokio::sync::RwLock<Arc<Config>>>,
    /// Access only while holding `config`; reload publishes both under that lock.
    pub diagnostics: honk_provider::config_diagnostics::SharedDiagnostics,
    pub stats: Arc<honk_core::stats::StatsManager>,
    pub alive_set: Arc<AliveDialerSet>,
    /// Hot-swappable group manager cell; a config reload swaps the inner
    /// manager and this API sees the new groups on the next request.
    pub group_manager: SharedGroupManager,
    pub cache_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    pub connection_tracker: Arc<honk_core::connection_tracker::ConnectionTracker>,
    pub proxy_registry: Arc<honk_outbound::proxy::ProxyRegistry>,
    /// Hot-swappable runtime generation cell; delay measurements resolve
    /// their node's runtime through it so session protocols probe over the
    /// same generation-warm session the data path uses.
    pub runtime_registry: honk_outbound::runtime::SharedRuntimeRegistry,
    /// Shared clash mode + GLOBAL selection (also held by the control
    /// plane, which applies the mode override on the outbound path).
    pub mode_state: SharedModeState,
    /// Cross-platform unified engine core for mode, selector, and reload mutations.
    pub engine: Option<Arc<honk_core::engine::EngineCore>>,
    /// Sole writer for mode/global persistence and datapath policy flags on Unix gateway.
    #[cfg(all(unix, feature = "ebpf"))]
    pub datapath_flags: Option<DatapathFlagsHandle>,
    #[cfg(all(unix, feature = "ebpf"))]
    pub control: Option<honk_core::control::ControlClient>,
    pub reload: honk_core::configuration::ReloadRequester,
    pub ui_download: Arc<tokio::sync::Mutex<Option<ui::UiDownloadTask>>>,
    /// Bearer secret from `experimental.clash_api.secret`; empty = no auth.
    pub secret: String,
    /// Which web pages may use the API.
    pub access: crate::AccessControl,
    /// Shared connection pool (ready-pool hit/miss metrics in `/stats`).
    pub connection_pool: Arc<honk_core::pool::ConnectionPool>,
    /// External UI directory (`experimental.clash_api.external_ui`).
    pub external_ui: String,
    /// Traffic router; the external-UI download routes its fetch through it
    /// like user traffic.
    pub router: Arc<tokio::sync::RwLock<honk_router::Router>>,
    /// Active-level handle for the Clash API tracing layer.
    pub log_handle: logs::ClashLogHandle,
    pub dns_service: honk_dns::DnsService,
    /// Shared lazy samplers for high-fanout websocket/HTTP streams.
    pub stream_samplers: Arc<StreamSamplers>,
}

impl FromRef<Arc<ClashState>> for StreamContext {
    fn from_ref(state: &Arc<ClashState>) -> Self {
        Self {
            tracker: Arc::clone(&state.connection_tracker),
            stats: Some(Arc::clone(&state.stats)),
            samplers: Arc::clone(&state.stream_samplers),
            log_handle: Some(state.log_handle.clone()),
        }
    }
}

fn delay_context(state: &ClashState) -> DelayContext {
    DelayContext {
        alive_set: Arc::clone(&state.alive_set),
        group_manager: Arc::clone(&state.group_manager),
        runtime_registry: Arc::clone(&state.runtime_registry),
        proxy_registry: Arc::clone(&state.proxy_registry),
    }
}

/// Managed [`honk_adapter::Lifecycle`] component for the unified Clash API.
pub struct GatewayClashApiComponent {
    state: Arc<ClashState>,
    #[cfg(feature = "v2ray_api")]
    sing_api: Engine,
    /// `None` runs only the `type: "api"` services.
    listen: Option<std::net::SocketAddr>,
    ready_rx: parking_lot::Mutex<Option<tokio::sync::oneshot::Receiver<()>>>,
    stop_tx: parking_lot::Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl GatewayClashApiComponent {
    /// Construct a managed Clash API component directly over an existing [`honk_core::engine::EngineCore`].
    pub fn from_engine(
        cfg: &Config,
        engine: Arc<honk_core::engine::EngineCore>,
        reload: honk_core::configuration::ReloadRequester,
        log_handle: logs::ClashLogHandle,
    ) -> anyhow::Result<Option<Self>> {
        let settings = cfg.experimental.clash_api.clone();
        let listen_raw = settings.external_controller.trim();
        let listen = if listen_raw.is_empty() {
            None
        } else {
            let addr: std::net::SocketAddr = listen_raw.parse().map_err(|e| {
                anyhow::anyhow!(
                    "invalid experimental.clash_api.external_controller '{listen_raw}': {e}"
                )
            })?;
            anyhow::ensure!(
                addr.ip().to_canonical().is_loopback() || !settings.secret.is_empty(),
                "the Clash API on a non-loopback address requires a secret; set experimental.clash_api.secret, or bind external_controller to 127.0.0.1"
            );
            Some(addr)
        };
        #[cfg(not(feature = "v2ray_api"))]
        if cfg.api_services().next().is_some() {
            anyhow::bail!("{V2RAY_API_DISABLED}");
        }
        if listen.is_none() && cfg.api_services().next().is_none() {
            return Ok(None);
        }
        #[cfg(feature = "v2ray_api")]
        let sing_api = Engine::from_core(Arc::clone(&engine)).with_logs(log_handle.clone());
        let stream_samplers = Arc::new(StreamSamplers::new());
        let state = Arc::new(ClashState {
            diagnostics: engine.diagnostics(),
            config: engine.config_handle(),
            stats: engine.stats(),
            alive_set: engine.alive_set(),
            group_manager: engine.group_manager(),
            cache_db: engine.cache_db(),
            connection_tracker: engine.connection_tracker(),
            proxy_registry: engine.proxy_registry(),
            runtime_registry: engine.runtime_registry(),
            mode_state: Arc::clone(engine.mode_controller().shared_state()),
            engine: Some(Arc::clone(&engine)),
            #[cfg(all(unix, feature = "ebpf"))]
            datapath_flags: None,
            #[cfg(all(unix, feature = "ebpf"))]
            control: None,
            reload,
            ui_download: Arc::new(tokio::sync::Mutex::new(None)),
            access: crate::AccessControl::new(&settings),
            secret: settings.secret,
            connection_pool: engine.connection_pool(),
            external_ui: settings.external_ui,
            router: engine.router_handle(),
            log_handle,
            dns_service: engine.dns_service(),
            stream_samplers,
        });
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
        let _ = ready_tx.send(());
        Ok(Some(Self {
            state,
            #[cfg(feature = "v2ray_api")]
            sing_api,
            listen,
            ready_rx: parking_lot::Mutex::new(Some(ready_rx)),
            stop_tx: parking_lot::Mutex::new(None),
            task: tokio::sync::Mutex::new(None),
        }))
    }

    pub fn state(&self) -> &Arc<ClashState> {
        &self.state
    }

    #[cfg(all(unix, feature = "ebpf"))]
    pub fn from_launch(
        launch: honk_core::ClashApiLaunch,
    ) -> anyhow::Result<Arc<dyn honk_adapter::Lifecycle>> {
        #[cfg(not(feature = "v2ray_api"))]
        if launch
            .config
            .try_read()
            .is_ok_and(|config| config.api_services().next().is_some())
        {
            anyhow::bail!("{V2RAY_API_DISABLED}");
        }
        #[cfg(feature = "v2ray_api")]
        let sing_api = Engine::from_core(launch.core).with_logs(launch.log_handle.clone());
        let stream_samplers = Arc::new(StreamSamplers::new());
        let state = Arc::new(ClashState {
            diagnostics: launch.diagnostics,
            config: launch.config,
            stats: launch.stats,
            alive_set: launch.alive_set,
            group_manager: launch.group_manager,
            cache_db: launch.cache_db,
            connection_tracker: launch.connection_tracker,
            proxy_registry: launch.proxy_registry,
            runtime_registry: launch.runtime_registry,
            mode_state: launch.mode_state,
            engine: None,
            datapath_flags: Some(launch.datapath_flags),
            control: launch.control,
            reload: launch.reload,
            ui_download: launch.ui_download,
            access: crate::AccessControl::new(&launch.settings),
            secret: launch.settings.secret,
            connection_pool: launch.connection_pool,
            external_ui: launch.external_ui,
            router: launch.router,
            log_handle: launch.log_handle,
            dns_service: launch.dns_service,
            stream_samplers,
        });
        Ok(Arc::new(Self {
            state,
            #[cfg(feature = "v2ray_api")]
            sing_api,
            listen: launch.listen,
            ready_rx: parking_lot::Mutex::new(Some(launch.ready_rx)),
            stop_tx: parking_lot::Mutex::new(None),
            task: tokio::sync::Mutex::new(None),
        }))
    }
}

#[async_trait::async_trait]
impl honk_adapter::Lifecycle for GatewayClashApiComponent {
    fn name(&self) -> &str {
        "clash-api"
    }

    async fn start(&self, stage: honk_adapter::StartStage) -> anyhow::Result<()> {
        if stage != honk_adapter::StartStage::Start {
            return Ok(());
        }
        let Some(ready_rx) = self.ready_rx.lock().take() else {
            return Ok(());
        };
        let state = Arc::clone(&self.state);
        #[cfg(feature = "v2ray_api")]
        let sing_api = {
            let config = Arc::clone(&*state.config.read().await);
            (Listeners::bind(&config).await?, self.sing_api.clone())
        };
        #[cfg(not(feature = "v2ray_api"))]
        if state.config.read().await.api_services().next().is_some() {
            anyhow::bail!("{V2RAY_API_DISABLED}");
        }
        let listener = match self.listen {
            Some(listen) => Some(bind_listener(listen, &state.connection_tracker).await?),
            None => None,
        };
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
        *self.stop_tx.lock() = Some(stop_tx);
        let handle = tokio::spawn(async move {
            serve_when_ready_with_shutdown(
                state,
                listener,
                #[cfg(feature = "v2ray_api")]
                sing_api,
                ready_rx,
                stop_rx,
            )
            .await;
        });
        *self.task.lock().await = Some(handle);
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        let stop_tx = self.stop_tx.lock().take();
        if let Some(stop_tx) = stop_tx {
            let _ = stop_tx.send(());
        }
        let handle = self.task.lock().await.take();
        if let Some(handle) = handle {
            let _ = handle.await;
        }
        if let Some(mut download) = self.state.ui_download.lock().await.take() {
            let _ = download.stop_and_join().await;
        }
        self.state.connection_tracker.disable_api();
        Ok(())
    }
}

/// Construct a managed [`GatewayClashApiComponent`] from `honk-core` launch handles.
#[cfg(all(unix, feature = "ebpf"))]
pub fn from_launch(
    launch: honk_core::ClashApiLaunch,
) -> anyhow::Result<Arc<dyn honk_adapter::Lifecycle>> {
    GatewayClashApiComponent::from_launch(launch)
}

fn routes() -> Router<Arc<ClashState>> {
    Router::new()
        .route("/", get(config::hello))
        .route("/version", get(config::version))
        .route(
            "/configs",
            get(config::get_configs)
                .put(config::put_configs)
                .patch(config::patch_configs),
        )
        .route("/proxies", get(proxies::get_proxies))
        .route(
            "/proxies/{name}",
            get(proxies::get_proxy).put(proxies::put_proxy),
        )
        .route("/proxies/{name}/delay", get(proxies::get_proxy_delay))
        .route("/group", get(proxies::get_groups))
        .route("/group/{name}", get(proxies::get_group))
        .route("/group/{name}/delay", get(proxies::get_group_delay))
        .route("/rules", get(proxies::get_rules))
        .route(
            "/connections",
            get(streams::get_connections).delete(streams::delete_connections),
        )
        .route("/connections/{id}", delete(streams::delete_connection))
        .route("/traffic", get(streams::get_traffic))
        .route("/memory", get(streams::get_memory))
        .route("/stats", get(stats::get_outbound_stats))
        .route("/logs", get(streams::get_logs))
        .route("/dns/query", get(dns_providers::get_dns_query))
        .route("/cache/dns/flush", post(dns_providers::flush_dns))
        .route("/cache/fakeip/flush", post(dns_providers::flush_dns))
        .route(
            "/providers/proxies",
            get(dns_providers::get_proxy_providers),
        )
        .route("/providers/rules", get(dns_providers::get_rule_providers))
        .route(
            "/providers/rules/{name}",
            get(dns_providers::get_rule_provider).put(dns_providers::refresh_rule_provider),
        )
}

pub fn router(state: Arc<ClashState>) -> Router {
    let mut app = routes().route_layer(middleware::from_fn_with_state(
        Arc::new(Auth {
            secret: state.secret.clone(),
            access: state.access.clone(),
        }),
        auth_middleware,
    ));

    // External UI hosting (outside auth, mirroring sing-box).
    if !state.external_ui.is_empty() {
        // sing-box server_resources.go: download the dashboard in the
        // background when the directory is missing/empty; ServeDir keeps
        // returning 404 until the files land (never blocks startup). The
        // fetch follows the traffic routing decision (direct/block/proxy).
        if let Ok(mut owner) = state.ui_download.try_lock()
            && owner.is_none()
        {
            *owner = Some(ui::spawn_ui_download_if_needed(ui::UiDownloadContext {
                external_ui: state.external_ui.clone(),
                router: Arc::clone(&state.router),
                config: Arc::clone(&state.config),
                group_manager: Arc::clone(&state.group_manager),
                proxy_registry: Arc::clone(&state.proxy_registry),
                runtime_registry: Arc::clone(&state.runtime_registry),
            }));
        }
        app = serve_ui(app, &state.external_ui);
    }

    app.layer(state.access.cors(!state.secret.is_empty()))
        .with_state(state)
}

async fn bind_listener(
    listen: std::net::SocketAddr,
    connection_tracker: &honk_core::connection_tracker::ConnectionTracker,
) -> anyhow::Result<tokio::net::TcpListener> {
    match tokio::net::TcpListener::bind(listen).await {
        Ok(listener) => {
            connection_tracker.enable();
            Ok(listener)
        }
        Err(error) => {
            tracing::error!("clash API failed to bind {}: {}", listen, error);
            Err(anyhow::anyhow!(
                "clash API failed to bind {listen}: {error}"
            ))
        }
    }
}

pub async fn serve(state: Arc<ClashState>, listen: std::net::SocketAddr) {
    let Ok(listener) = bind_listener(listen, &state.connection_tracker).await else {
        return;
    };
    let app = router(Arc::clone(&state));
    tracing::info!("clash API listening on http://{listen}");
    if let Err(error) = axum::serve(listener, app).await {
        tracing::error!("clash API server error: {}", error);
        state.connection_tracker.disable_api();
    }
}

/// Defer binding the Clash API listener until the control plane opens the
/// datapath so readiness probes never race an unready datapath.
pub async fn serve_when_ready(
    state: Arc<ClashState>,
    listen: std::net::SocketAddr,
    ready: tokio::sync::oneshot::Receiver<()>,
) {
    if ready.await.is_ok() {
        serve(state, listen).await;
    }
}

async fn serve_when_ready_with_shutdown(
    state: Arc<ClashState>,
    listener: Option<tokio::net::TcpListener>,
    #[cfg(feature = "v2ray_api")] (sing_api, engine): (Vec<BoundListener>, Engine),
    ready: tokio::sync::oneshot::Receiver<()>,
    mut stop: tokio::sync::oneshot::Receiver<()>,
) {
    tokio::select! {
        res = ready => {
            if res.is_err() {
                state.connection_tracker.disable_api();
                return;
            }
        }
        _ = &mut stop => {
            state.connection_tracker.disable_api();
            return;
        }
    }
    // Kept until the end of this function, which stops them.
    #[cfg(feature = "v2ray_api")]
    let _sing_api = if sing_api.is_empty() {
        None
    } else {
        let config = Arc::clone(&*state.config.read().await);
        Some(Listeners::serve(sing_api, &config, &engine))
    };
    let Some(listener) = listener else {
        let _ = stop.await;
        return;
    };
    let app = router(Arc::clone(&state));
    if let Ok(listen) = listener.local_addr() {
        tracing::info!("clash API listening on http://{listen}");
    }
    if let Err(error) = axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = stop.await;
        })
        .await
    {
        tracing::error!("clash API server error: {}", error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn failed_bind_leaves_connection_tracking_disabled() {
        let occupied = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tracker = honk_core::connection_tracker::ConnectionTracker::new();

        assert!(
            bind_listener(occupied.local_addr().unwrap(), &tracker)
                .await
                .is_err()
        );
        assert!(!tracker.is_enabled());
    }

    #[cfg(feature = "v2ray_api")]
    #[tokio::test]
    async fn the_component_hosts_api_services_beside_the_clash_listener() {
        use honk_adapter::{Lifecycle as _, StartStage};
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        let port = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let data = tempfile::tempdir().unwrap();
        let config = serde_json::json!({
            "services": [{ "type": "api", "listen": "127.0.0.1", "listen_port": port }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": data.path() } }
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        let core = honk_core::engine::EngineCore::build_with_options(
            &config, None, None, None, false, None,
        )
        .unwrap();
        let (reload, _requests) = honk_core::configuration::ReloadRequester::new(None);
        let log_handle = logs::layer::<tracing_subscriber::Registry>().1;
        let component = GatewayClashApiComponent::from_engine(&config, core, reload, log_handle)
            .unwrap()
            .expect("an api service needs the component");
        component.start(StartStage::Start).await.unwrap();

        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap();
        let head = "POST /daemon.StartedService/GetClashModeStatus HTTP/1.0\r\nhost: 127.0.0.1\r\ncontent-type: application/grpc-web+proto\r\ncontent-length: 5\r\n\r\n";
        stream.write_all(head.as_bytes()).await.unwrap();
        stream.write_all(&[0; 5]).await.unwrap();
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).await.unwrap();
        let reply = String::from_utf8_lossy(&reply);
        assert!(
            reply.contains("Rule") && reply.contains("grpc-status: 0"),
            "{reply}"
        );

        component.close().await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .is_ok()
            {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("closing the component closes its api services");
    }
}
