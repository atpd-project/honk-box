//! Bring-up and teardown of the native API for one `run`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use tracing::info;

use super::config::ConfigService;
use super::config_write;
use super::logs::{EngineLevel, LogBinding};
use super::observation::NativeObservation;
use super::store::{DatabaseStartup, SourceStore};
use super::{NativeServer, NativeState};
use honk_adapter::{ActivationPort, OperatorConfigPort};
use honk_config::accepted::SourceUpdate;
use honk_core::control::ControlPlane;
use honk_provider::subscription::SubscriptionSupervisorHandle;

/// The native listener and, once started, the configuration coordinator.
pub(crate) struct NativeRuntime {
    server: NativeServer,
    mcp_server: Option<NativeServer>,
    observation: Arc<NativeObservation>,
    /// The coordinator's shutdown; its type is private to `config`.
    stop_configuration: Option<Pin<Box<dyn Future<Output = ()> + Send>>>,
}

impl NativeRuntime {
    /// Binds the native listener and serves it.
    pub(crate) async fn start(
        control_plane: &mut ControlPlane,
        observation: Arc<NativeObservation>,
        started_at: SystemTime,
        started: Instant,
        engine_level: EngineLevel,
        log_binding: &LogBinding,
    ) -> anyhow::Result<Self> {
        let (listen, mcp) = {
            let config = control_plane.core().config_handle();
            let config = config.read().await;
            #[cfg(not(feature = "mcp"))]
            anyhow::ensure!(
                !config.mcp().is_some_and(|m| m.enabled),
                "mcp is not included in this build, rebuild with --features mcp"
            );
            let mcp = config.mcp().filter(|m| m.enabled && !m.listen.is_empty());
            (config.experimental.native_api.listen.clone(), mcp.cloned())
        };
        let listener = tokio::net::TcpListener::bind(&listen)
            .await
            .map_err(|_| anyhow::anyhow!("native API listener bind failed"))?;
        let listen = listener.local_addr()?;
        // Bound before anything is served, so a failure leaves no listener behind.
        #[cfg(feature = "mcp")]
        let mcp = match mcp {
            Some(mcp) => {
                let listener = tokio::net::TcpListener::bind(&mcp.listen)
                    .await
                    .map_err(|_| anyhow::anyhow!("standalone MCP listener bind failed"))?;
                Some((listener, mcp))
            }
            None => None,
        };
        #[cfg(not(feature = "mcp"))]
        let _ = mcp;
        let state = NativeState::with_observation(
            control_plane,
            Arc::clone(&observation),
            listen,
            started_at,
            started,
        )
        .await?;
        let logs = &observation.logs;
        logs.attach_engine_level(engine_level);
        log_binding.bind(Arc::downgrade(logs));
        let state = Arc::new(state);
        let server = NativeServer::start(listener, Arc::clone(&state));
        #[cfg(feature = "mcp")]
        let mcp_server = if let Some((mcp_listener, mcp_cfg)) = mcp {
            let mcp_addr = mcp_listener.local_addr()?;
            let srv = NativeServer::start_mcp(mcp_listener, Arc::clone(&state), &mcp_cfg)?;
            info!(
                target: "honk_core",
                listen = %mcp_addr,
                path = %mcp_cfg.path,
                read_only = mcp_cfg.read_only,
                message = "standalone MCP listener ready"
            );
            Some(srv)
        } else {
            None
        };
        #[cfg(not(feature = "mcp"))]
        let mcp_server = None;
        info!(target: "honk_core", %listen, message = "native API listener ready");
        Ok(Self {
            server,
            mcp_server,
            observation,
            stop_configuration: None,
        })
    }

    /// Attaches the provider view and starts the configuration coordinator.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn start_configuration(
        &mut self,
        control_plane: &mut ControlPlane,
        database: Option<DatabaseStartup>,
        sources: Option<SourceUpdate>,
        config_path: &Path,
        activation: Box<dyn ActivationPort>,
        operator: Arc<dyn OperatorConfigPort>,
        subscriptions: SubscriptionSupervisorHandle,
        cli_tun: Option<honk_config::inbound::CliTunOptions>,
    ) -> Arc<ConfigService> {
        let observation = &self.observation;
        observation.providers.attach(subscriptions.clone());
        let service = Arc::clone(&observation.configuration);
        remove_stale_temporaries(sources.as_ref(), config_path);
        let store = match database {
            Some(database) => SourceStore::Db(database.store),
            None => SourceStore::File(
                sources
                    .as_ref()
                    .and_then(|sources| sources.sources.first())
                    .map_or_else(|| config_path.to_path_buf(), |source| source.path.clone())
                    .into(),
            ),
        };
        let owner = service
            .start(
                store,
                sources,
                honk_config::paths::data_dir().to_path_buf(),
                control_plane.core().config_handle(),
                control_plane.log_files(),
                control_plane.startup_downgrades(),
                control_plane.core().diagnostics(),
                activation,
                operator,
                Some(subscriptions),
                cli_tun,
            )
            .await;
        self.stop_configuration = Some(Box::pin(owner.shutdown()));
        service
    }

    /// Stops the coordinator, publishes a failed run, then stops the listener.
    pub(crate) async fn shutdown(native: Option<Self>) {
        let (server, mcp_server, stop_configuration) = match native {
            Some(native) => (
                Some(native.server),
                native.mcp_server,
                native.stop_configuration,
            ),
            None => (None, None, None),
        };
        if let Some(stop) = stop_configuration {
            stop.await;
        }
        if let Some(mcp_server) = mcp_server {
            mcp_server.shutdown().await;
        }
        if let Some(server) = server {
            server.shutdown().await;
        }
    }
}

/// Sweeps every directory a configuration write stages into; runs before the
/// coordinator exists, so no temporary file of this process can be caught.
fn remove_stale_temporaries(sources: Option<&SourceUpdate>, config_path: &Path) {
    let files = sources.into_iter().flat_map(|sources| {
        let dependencies = sources
            .dependencies
            .iter()
            .map(|dependency| &dependency.path);
        sources
            .sources
            .iter()
            .map(|source| &source.path)
            .chain(dependencies)
    });
    let directories: BTreeSet<_> = files
        .map(PathBuf::as_path)
        .chain([config_path])
        .filter_map(Path::parent)
        .chain([honk_config::paths::data_dir()])
        .collect();
    for directory in directories {
        for path in config_write::remove_stale_temporaries(directory) {
            info!(target: "honk_core", path = %path.display(), message = "removed stale configuration write temporary file");
        }
    }
}

/// Default Unix gateway implementation of [`honk_core::native_bridge::NativeApiBridge`].
pub struct GatewayNativeApiBridge {
    operator: Arc<dyn OperatorConfigPort>,
    database: parking_lot::Mutex<Option<DatabaseStartup>>,
    log_binding: parking_lot::Mutex<Option<LogBinding>>,
    observation: parking_lot::Mutex<Option<Arc<NativeObservation>>>,
    runtime: tokio::sync::Mutex<Option<NativeRuntime>>,
}

impl GatewayNativeApiBridge {
    pub fn new(operator: Arc<dyn OperatorConfigPort>) -> Self {
        Self {
            operator,
            database: Default::default(),
            log_binding: Default::default(),
            observation: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl honk_core::native_bridge::NativeApiBridge for GatewayNativeApiBridge {
    fn open_db(
        &self,
        entry: &Path,
        data_dir: &Path,
        diagnostics: &mut Vec<honk_config::diagnostic::DetailedDiagnostic>,
    ) -> anyhow::Result<honk_core::native_bridge::NativeDbStartup> {
        let startup = DatabaseStartup::open(entry, data_dir, &*self.operator, diagnostics)?;
        let result = honk_core::native_bridge::NativeDbStartup {
            config: startup.config.clone(),
            sources: startup.sources.clone(),
            state: startup.store.state(),
            entry: startup.store.entry().to_path_buf(),
        };
        *self.database.lock() = Some(startup);
        Ok(result)
    }

    fn record_db(&self) -> anyhow::Result<()> {
        if let Some(database) = self.database.lock().as_mut() {
            database.record()?;
        }
        Ok(())
    }

    fn export_db(&self, data_dir: &Path, with_secrets: bool) -> anyhow::Result<String> {
        super::store::db::export(data_dir, with_secrets)
            .map_err(|error| anyhow::anyhow!("configuration db: {error}"))
    }

    fn export_db_to(&self, data_dir: &Path, out: &Path, with_secrets: bool) -> anyhow::Result<()> {
        super::store::db::export_to(data_dir, out, with_secrets)
    }

    fn tracing_layer(
        &self,
    ) -> Box<dyn tracing_subscriber::Layer<tracing_subscriber::Registry> + Send + Sync> {
        use tracing_subscriber::Layer as _;
        let (layer, binding) = super::logs::tracing_layer();
        *self.log_binding.lock() = Some(binding);
        layer.boxed()
    }

    async fn attach_observation(&self, control_plane: &mut ControlPlane) {
        let obs = NativeObservation::attach(control_plane).await;
        *self.observation.lock() = Some(obs);
    }

    async fn start_listener(
        &self,
        control_plane: &mut ControlPlane,
        started_at: SystemTime,
        started: Instant,
        engine_level: EngineLevel,
    ) -> anyhow::Result<()> {
        let observation =
            self.observation.lock().take().ok_or_else(|| {
                anyhow::anyhow!("native observation was not attached before start")
            })?;
        let log_binding =
            self.log_binding.lock().clone().ok_or_else(|| {
                anyhow::anyhow!("native log layer was not initialized before start")
            })?;
        let runtime = NativeRuntime::start(
            control_plane,
            observation,
            started_at,
            started,
            engine_level,
            &log_binding,
        )
        .await?;
        *self.runtime.lock().await = Some(runtime);
        Ok(())
    }

    async fn start_configuration(
        &self,
        control_plane: &mut ControlPlane,
        sources: Option<SourceUpdate>,
        config_path: &Path,
        activation: Box<dyn ActivationPort>,
        subscriptions: SubscriptionSupervisorHandle,
        cli_tun: Option<honk_config::inbound::CliTunOptions>,
    ) -> honk_core::native_bridge::NativeSighupHandle {
        let database = self.database.lock().take();
        let mut guard = self.runtime.lock().await;
        let service = if let Some(runtime) = guard.as_mut() {
            Some(
                runtime
                    .start_configuration(
                        control_plane,
                        database,
                        sources,
                        config_path,
                        activation,
                        Arc::clone(&self.operator),
                        subscriptions,
                        cli_tun,
                    )
                    .await,
            )
        } else {
            None
        };
        drop(guard);
        honk_core::native_bridge::NativeSighupHandle::new(move |answer| match &service {
            Some(service) => service.request_sighup(answer).map_err(|_| ()),
            None => Err(()),
        })
    }

    async fn shutdown(&self, _failed: bool) {
        let runtime = self.runtime.lock().await.take();
        NativeRuntime::shutdown(runtime).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "mcp")]
    #[tokio::test]
    async fn a_failed_mcp_bind_leaves_no_native_listener() {
        let taken = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let free = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let native = free.local_addr().unwrap();
        drop(free);

        let mut cfg = honk_config::Config::default();
        cfg.ebpf_inbound_mut().nfqueue_enable = false;
        cfg.experimental.native_api.enabled = true;
        cfg.experimental.native_api.allow_anonymous_loopback = true;
        cfg.experimental.native_api.listen = native.to_string();
        cfg.set_mcp(Some(honk_config::experimental::McpServiceConfig {
            enabled: true,
            listen: taken.local_addr().unwrap().to_string(),
            ..Default::default()
        }));
        cfg.ensure_builtin_nodes();
        let resolver = honk_dns::DnsResolver::new(&cfg.dns).unwrap();
        let forwarder = resolver.forwarder();
        let mut control = ControlPlane::new(
            cfg,
            Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
            honk_router::Router::new(&[], "direct").unwrap(),
            Arc::new(honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap()),
            resolver,
            forwarder,
        )
        .unwrap();
        let observation = NativeObservation::attach(&mut control).await;
        let (_layer, binding) = super::super::logs::tracing_layer::<tracing_subscriber::Registry>();

        let result = NativeRuntime::start(
            &mut control,
            observation,
            SystemTime::now(),
            Instant::now(),
            EngineLevel::default(),
            &binding,
        )
        .await;
        assert!(result.is_err());
        tokio::net::TcpListener::bind(native)
            .await
            .expect("the native address is free again");
    }
}
