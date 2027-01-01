//! Cross-platform [`honk_adapter::Lifecycle`] component running the unified Native API
//! directly over an [`EngineCore`].

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use honk_adapter::{DatapathCapability, Lifecycle, OperatorConfigPort, StartStage};
use honk_config::Config;
use honk_core::engine::{EngineCore, EnginePhase};
use honk_core::native_bridge::EngineLevel;

use super::{
    NativeObservation, NativeServer, NativeState,
    config::ConfigCoordinator,
    store::{DatabaseStartup, SourceStore},
};

/// Portable `--store db` startup handle for [`UnifiedNativeApiComponent`].
pub struct PortableDbStartup(DatabaseStartup);

impl PortableDbStartup {
    pub fn open(
        entry: &Path,
        data_dir: &Path,
        operator: &dyn OperatorConfigPort,
        diagnostics: &mut Vec<honk_config::diagnostic::DetailedDiagnostic>,
    ) -> anyhow::Result<Self> {
        DatabaseStartup::open(entry, data_dir, operator, diagnostics).map(Self)
    }

    pub fn config(&self) -> &Config {
        &self.0.config
    }

    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.0.config
    }

    pub fn entry_path(&self) -> &Path {
        self.0.store.entry()
    }

    pub fn record(&mut self) -> anyhow::Result<()> {
        self.0.record()
    }
}

pub struct UnifiedNativeApiComponent {
    engine: Arc<EngineCore>,
    operator: Arc<dyn OperatorConfigPort>,
    observation: Arc<NativeObservation>,
    listen: SocketAddr,
    config_path: PathBuf,
    own_config: bool,
    db_startup: parking_lot::Mutex<Option<DatabaseStartup>>,
    cli_tun: Option<honk_config::inbound::CliTunOptions>,
    datapath_cap: Option<Arc<dyn DatapathCapability>>,
    engine_level: parking_lot::Mutex<Option<EngineLevel>>,
    bound_addr: parking_lot::Mutex<Option<SocketAddr>>,
    state: tokio::sync::Mutex<Option<Arc<NativeState>>>,
    server: tokio::sync::Mutex<Option<NativeServer>>,
    mcp_server: tokio::sync::Mutex<Option<NativeServer>>,
    coordinator: tokio::sync::Mutex<Option<ConfigCoordinator>>,
}

impl UnifiedNativeApiComponent {
    #[allow(clippy::too_many_arguments)]
    pub fn from_engine(
        cfg: &Config,
        config_path: &Path,
        own_config: bool,
        engine: Arc<EngineCore>,
        operator: Arc<dyn OperatorConfigPort>,
        observation: Arc<NativeObservation>,
        datapath_cap: Option<Arc<dyn DatapathCapability>>,
        engine_level: EngineLevel,
    ) -> anyhow::Result<Option<Self>> {
        let settings = &cfg.experimental.native_api;
        if !settings.enabled {
            return Ok(None);
        }
        let listen: SocketAddr = settings.listen.trim().parse().map_err(|e| {
            anyhow::anyhow!(
                "invalid experimental.native_api.listen '{}': {e}",
                settings.listen
            )
        })?;
        anyhow::ensure!(
            settings.credentialed()
                || (settings.allow_anonymous_loopback && listen.ip().to_canonical().is_loopback()),
            "native API requires a secret or password login; loopback read-only access requires allow_anonymous_loopback=true"
        );
        Ok(Some(Self {
            engine,
            operator,
            observation,
            listen,
            config_path: config_path.to_path_buf(),
            own_config,
            db_startup: parking_lot::Mutex::new(None),
            cli_tun: None,
            datapath_cap,
            engine_level: parking_lot::Mutex::new(Some(engine_level)),
            bound_addr: parking_lot::Mutex::new(None),
            state: tokio::sync::Mutex::new(None),
            server: tokio::sync::Mutex::new(None),
            mcp_server: tokio::sync::Mutex::new(None),
            coordinator: tokio::sync::Mutex::new(None),
        }))
    }

    pub fn with_cli_tun(mut self, cli_tun: Option<honk_config::inbound::CliTunOptions>) -> Self {
        self.cli_tun = cli_tun;
        self
    }

    pub fn with_db(mut self, db: PortableDbStartup) -> Self {
        *self.db_startup.get_mut() = Some(db.0);
        self
    }

    /// Queues a reload from the store this instance runs from; `false` if it was refused.
    #[cfg(unix)]
    pub fn request_sighup(&self) -> bool {
        self.observation.configuration.request_sighup(None).is_ok()
    }

    pub fn local_addr(&self) -> Option<SocketAddr> {
        *self.bound_addr.lock()
    }

    pub async fn state(&self) -> Option<Arc<NativeState>> {
        self.state.lock().await.clone()
    }
}

#[async_trait::async_trait]
impl Lifecycle for UnifiedNativeApiComponent {
    fn name(&self) -> &str {
        "native-api"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage != StartStage::Start {
            return Ok(());
        }
        #[cfg(not(feature = "mcp"))]
        anyhow::ensure!(
            !self
                .engine
                .view()
                .config
                .mcp()
                .is_some_and(|mcp| mcp.enabled),
            "mcp is not included in this build, rebuild with --features mcp"
        );
        let listener = tokio::net::TcpListener::bind(self.listen).await?;
        let listen = listener.local_addr()?;
        #[cfg(feature = "mcp")]
        let mcp_bound = {
            let mcp = {
                let cfg = Arc::clone(&self.engine.view().config);
                cfg.mcp()
                    .filter(|mcp| mcp.enabled && !mcp.listen.is_empty())
                    .cloned()
            };
            match mcp {
                Some(mcp) => {
                    let l = tokio::net::TcpListener::bind(&mcp.listen)
                        .await
                        .map_err(|_| anyhow::anyhow!("standalone MCP listener bind failed"))?;
                    Some((l, mcp))
                }
                None => None,
            }
        };
        let started_at = SystemTime::now();
        let started = Instant::now();
        let state = Arc::new(
            NativeState::from_engine(
                Arc::clone(&self.engine),
                Arc::clone(&self.observation),
                listen,
                started_at,
                started,
                self.datapath_cap.clone(),
            )
            .await?,
        );
        self.engine.set_phase(EnginePhase::Running);
        let (store, initial) = if let Some(db) = self.db_startup.lock().take() {
            (SourceStore::Db(db.store), Some(db.sources))
        } else {
            let store = SourceStore::File(self.config_path.clone().into());
            let initial = if self.own_config {
                self.operator
                    .load_captured(&self.config_path, &mut Vec::new())
                    .ok()
                    .and_then(|(_, sources)| sources)
            } else {
                None
            };
            (store, initial)
        };
        let data_dir = self.engine.view().config.runtime().data_dir.clone();
        let subs = self.engine.supervisor_handle();
        if let Some(handle) = &subs {
            self.observation.providers.attach(handle.clone());
        }
        let coordinator = self
            .observation
            .configuration
            .start_for_engine(
                store,
                initial,
                PathBuf::from(data_dir),
                &self.engine,
                Arc::clone(&self.operator),
                subs,
                self.cli_tun.clone(),
            )
            .await;
        let engine_level = self.engine_level.lock().take().unwrap_or_default();
        self.observation.logs.attach_engine_level(engine_level);
        let server = NativeServer::start(listener, Arc::clone(&state));
        #[cfg(feature = "mcp")]
        let mcp_server = match mcp_bound {
            Some((mcp_listener, mcp_cfg)) => Some(NativeServer::start_mcp(
                mcp_listener,
                Arc::clone(&state),
                &mcp_cfg,
            )?),
            None => None,
        };
        #[cfg(not(feature = "mcp"))]
        let mcp_server = None;
        *self.bound_addr.lock() = Some(listen);
        *self.state.lock().await = Some(state);
        *self.coordinator.lock().await = Some(coordinator);
        *self.server.lock().await = Some(server);
        *self.mcp_server.lock().await = mcp_server;
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.engine.set_phase(EnginePhase::Draining);
        if let Some(coordinator) = self.coordinator.lock().await.take() {
            coordinator.shutdown().await;
        }
        if let Some(mcp) = self.mcp_server.lock().await.take() {
            mcp.shutdown().await;
        }
        if let Some(server) = self.server.lock().await.take() {
            server.shutdown().await;
        }
        Ok(())
    }
}
