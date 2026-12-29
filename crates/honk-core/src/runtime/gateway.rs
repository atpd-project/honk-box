/// Build-time release tag or Git description; package version without Git metadata.
pub const VERSION: &str = env!("HONK_VERSION");
/// The commit this binary was built from; empty when the build had no Git checkout.
pub const REVISION: &str = env!("HONK_REVISION");
/// The target triple this binary was built for.
pub const TARGET: &str = env!("HONK_TARGET");

pub use honk_platform::configure_process_environment;

use crate::box_runtime;
#[cfg(feature = "clash_api")]
use crate::clash_log;
use crate::configuration;
pub use crate::configuration::load_operator_config;
pub use crate::configuration::{admit_operator_config, load_operator_config_captured};
pub(crate) use crate::logging::RotatingLogFile;
pub use crate::logging::console_log_layer;
use crate::logging::{
    LOG_FILE_LIMIT, LocalTime, QUIET_LOG_TARGETS, console_ansi, resolved_log_file_path,
};
#[cfg(feature = "clash_api")]
use crate::mode;
use crate::native_bridge;
use crate::rule_set_remote;
use honk_config::Config;
use honk_config::diagnostic::{DetailedDiagnostic, report_detailed_diagnostics};
use honk_config::error::DetailedConfigError;
#[cfg(feature = "ebpf")]
use honk_ebpf_runtime::{DEFAULT_BPF_OBJECT, daens};
use honk_ebpf_runtime::{degradations, ebpf};
use honk_outbound::proxy;
use honk_platform as platform;
pub(crate) use honk_provider::state::startup::{
    DeferredClaimSpec, claim_state, claim_state_with_spec, spawn_open_state_db,
};
use honk_provider::{config_diagnostics, subscription};
use honk_router as routing;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{error, info, warn};

use super::cli::{Cli, ConfigStore};
use super::ebpf_component::GatewayEbpfFactory;
#[cfg(all(target_os = "android", feature = "ebpf"))]
use super::process::detect_default_interface;
#[cfg(feature = "ebpf")]
use super::process::raise_memlock_rlimit;
use super::process::{instance_lock, lock_data_dir, raise_nofile_rlimit, total_memory_bytes};
use crate::box_runtime::CompiledFeatures;

/// Returns whether NFQUEUE was requested but disabled because it is unavailable.
pub(crate) fn prepare_nfqueue_startup(config: &mut Config, mock_mode: bool) -> bool {
    if !config.ebpf_inbound().nfqueue_enable {
        return false;
    }
    let reason = if platform::is_android_host() {
        Some("rooted Android supports device-local interception without NFQUEUE".to_string())
    } else if mock_mode {
        Some("the mock eBPF backend was selected".to_string())
    } else {
        #[cfg(not(feature = "ebpf"))]
        {
            Some("honk-core was built without the ebpf feature".to_string())
        }
        #[cfg(feature = "ebpf")]
        {
            honk_nfqueue::preflight()
                .err()
                .map(|error| error.to_string())
        }
    };
    if let Some(reason) = reason {
        warn!(requested = true, %reason, "NFQUEUE is unavailable at startup; continuing with NFQUEUE staging disabled");
        if let Some(ebpf) = config
            .inbounds
            .iter_mut()
            .find_map(honk_config::inbound::InboundConfig::as_ebpf_mut)
        {
            ebpf.nfqueue_enable = false;
        }
        return true;
    }
    false
}

fn probe_runtime_data_dir(path: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(path)?;
    if !std::fs::metadata(path)?.is_dir() {
        return Err(std::io::Error::other(
            "runtime data path is not a directory",
        ));
    }
    platform::secure_fs::probe_writable_dir(path)
}

pub(crate) fn prepare_runtime_data_dir_with_fallback(
    requested: &std::path::Path,
    fallback: impl FnOnce() -> std::io::Result<PathBuf>,
) -> anyhow::Result<(PathBuf, Option<std::io::Error>)> {
    let requested_error = match probe_runtime_data_dir(requested) {
        Ok(()) => return Ok((requested.to_path_buf(), None)),
        Err(error) => error,
    };
    let fallback = fallback().map_err(|e| {
        anyhow::anyhow!("runtime data directory {} is unusable: {requested_error}; determine fallback working directory: {e}", requested.display())
    })?;
    probe_runtime_data_dir(&fallback).map_err(|e| {
        anyhow::anyhow!("runtime data directory {} is unusable: {requested_error}; fallback {} is unusable: {e}", requested.display(), fallback.display())
    })?;
    Ok((fallback, Some(requested_error)))
}

pub(crate) fn prepare_runtime_data_dir(
    requested: &std::path::Path,
) -> anyhow::Result<(PathBuf, Option<std::io::Error>)> {
    prepare_runtime_data_dir_with_fallback(requested, std::env::current_dir)
}

fn report_startup_failure(diagnostics: &[DetailedDiagnostic]) {
    for d in diagnostics.iter().filter(|d| !d.terminal) {
        eprintln!(
            "{:?} code={} setting={} value={}: {}",
            d.severity, d.code, d.setting, d.value, d.message
        );
    }
}

/// Render one runtime admission rejection at the process reporting boundary.
pub(crate) fn report_runtime_admission_error(error: &DetailedConfigError) {
    let d = error.diagnostic.as_ref();
    warn!(code = d.code, setting = %d.setting, value = %d.value, "runtime configuration rejected: {}", d.message);
}

type PhaseNotifier = (
    Option<tokio::sync::watch::Sender<crate::control::EnginePhase>>,
    Option<Arc<crate::observe::Observation>>,
);

fn publish_failed_phase(notifier: &PhaseNotifier) {
    if let Some(sender) = &notifier.0 {
        sender.send_replace(crate::control::EnginePhase::Failed);
    }
    if let Some(native) = &notifier.1 {
        native
            .events
            .publish("runtime.updated", serde_json::json!({}), None);
    }
}

#[derive(Clone)]
struct NativeShutdown {
    bridge: Arc<dyn native_bridge::NativeApiBridge>,
    done: Arc<std::sync::atomic::AtomicBool>,
    notifier: PhaseNotifier,
}
impl NativeShutdown {
    async fn shutdown(&self, failed: bool) {
        if !self.done.swap(true, std::sync::atomic::Ordering::AcqRel) {
            if failed {
                publish_failed_phase(&self.notifier);
            }
            self.bridge.shutdown(failed).await;
        }
    }
}

/// Cleanup owner before and after `BoxRuntime` owns `[1]`.
struct AbortState {
    cp: Option<crate::control::ControlPlane>,
    ebpf: Option<Arc<GatewayEbpfFactory>>,
    core: Option<Arc<crate::engine::EngineCore>>,
    subscriptions: Option<subscription::SubscriptionSupervisor>,
    #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
    clash_api: Arc<tokio::sync::Mutex<Option<Arc<dyn honk_adapter::Lifecycle>>>>,
    native: Option<NativeShutdown>,
}

impl AbortState {
    async fn fail(
        mut self,
        cp: crate::control::ControlPlane,
        sup: subscription::SubscriptionSupervisor,
        error: anyhow::Error,
    ) -> anyhow::Error {
        self.cp = Some(cp);
        self.subscriptions = Some(sup);
        self.abort(error).await
    }
    async fn abort(mut self, error: anyhow::Error) -> anyhow::Error {
        if let Some(n) = &self.native {
            n.shutdown(true).await;
        }
        #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
        if let Some(c) = self.clash_api.lock().await.take() {
            let _ = c.close().await;
        }
        if let Some(c) = &self.core {
            c.set_datapath_executor(None);
            c.close_inflight_mutations();
            c.wait_inflight_mutations().await;
        }
        if let Some(factory) = &self.ebpf {
            if let Err(err) = factory.drain_and_retire(true).await {
                warn!(%err, "startup eBPF drain_and_retire was incomplete");
            }
        } else if let Some(cp) = self.cp.as_mut()
            && let Err(err) = cp
                .drain_and_retire(None, Some(anyhow::anyhow!("{error:#}")))
                .await
        {
            warn!(%err, "startup ControlPlane drain_and_retire was incomplete");
        }
        if let Some(c) = &self.core {
            c.retire_generations();
        }
        if let Some(factory) = &self.ebpf {
            if let Err(err) = factory.finalize_shutdown().await {
                warn!(%err, "startup ControlPlane finalize_shutdown failed");
            }
        } else if let Some(cp) = self.cp.as_mut()
            && let Err(err) = cp.finalize_shutdown().await
        {
            warn!(%err, "startup ControlPlane finalize_shutdown failed");
        }
        if let Some(sup) = self.subscriptions.take()
            && let Err(err) = sup.shutdown().await
        {
            warn!(%err, "subscription startup state failed to stop");
        }
        if let Some(c) = &self.core {
            c.finalize_persistence().await;
        }
        error
    }
}

async fn prepare_startup_subscriptions(
    config: &mut Config,
    store: Option<subscription::SubscriptionStore>,
    diagnostics: Vec<DetailedDiagnostic>,
    outbound: Option<&str>,
) -> anyhow::Result<(
    subscription::SubscriptionSupervisor,
    config_diagnostics::DiagnosticBuckets,
)> {
    let mut supervisor =
        subscription::SubscriptionSupervisor::prepare(config, store, diagnostics).await?;
    let mut buckets = supervisor.take_startup_diagnostics();
    *config = config
        .clone()
        .assemble(honk_config::resolve_group_filters)
        .map_err(|error| anyhow::anyhow!("invalid assembled configuration: {error}"))?;
    if let Some(target) = outbound {
        super::cli::validate_outbound_override(config, target)?;
    }
    let source = buckets.static_diagnostics.first().map_or_else(
        || honk_config::diagnostic::DiagnosticSources::new(None).root(),
        |d| d.source.clone(),
    );
    config.sync_unresolved_routing_target_warnings(
        &source,
        config.awaiting_subscription_body(),
        &mut buckets.static_diagnostics,
    );
    info!(
        "Loaded {} nodes, {} groups, {} routing rules",
        config.node_count(),
        config.group_count(),
        config.routing.rules.len()
    );
    if let Some(strategy) = config.routing.default_domain_match_strategy.as_deref() {
        warn!(
            strategy,
            "route.default_domain_match_strategy is parsed for compatibility but not yet enforced at runtime (#64)"
        );
    }
    Ok((supervisor, buckets))
}

async fn prepare_control_plane_inputs(
    mut config: Config,
    dns_socket_budget: honk_dns::transport::DnsSocketBudget,
    resource_budget: crate::control::ResourceBudget,
) -> anyhow::Result<crate::control::PreparedControlPlane> {
    honk_dns::ecs::resolve_client_subnet(&mut config.dns).await;
    honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut config).await?;
    tokio::task::spawn_blocking(move || {
        let mut shared = routing::SharedMatchers::default();
        let modes = config.experimental.clash_api.effective_modes();
        let router = routing::Router::from_config_sharing(
            &config.routing_for_router(),
            &modes,
            &mut shared,
        )?;
        info!("Router ready with {} compiled routes", router.route_count());
        let proxy_registry = Arc::new(proxy::ProxyRegistry::default_resolver()?);
        let dns_cache = Arc::new(tokio::sync::Mutex::new(
            honk_dns::cache::DnsCache::new(config.dns.cache.max_size)
                .with_disable_expire(config.dns.disable_expire),
        ));
        let dns_router = Arc::new(honk_dns::routing::DnsRouter::new_sharing(
            &config.dns,
            &modes,
            &mut shared,
        )?);
        drop(shared);
        platform::reclaim_heap_pages();
        let (hosts_sources, dns_policy) =
            crate::engine::build::load_hosts_and_policy(&config).map_err(|(_, e)| e)?;
        let hosts_snapshot = hosts_sources.parse()?;
        let (dns_forwarder, dns_pool) = crate::engine::build::build_dns_stack(
            &config,
            &config.dns,
            config.nodes_vec(),
            config.groups_vec(),
            dns_router,
            &proxy_registry,
            dns_cache,
            &dns_socket_budget,
            hosts_snapshot,
            dns_policy,
        )?;
        crate::control::PreparedControlPlane::prepare(
            config,
            router,
            proxy_registry,
            dns_forwarder,
            dns_pool,
            resource_budget,
        )
    })
    .await
    .map_err(|error| anyhow::anyhow!("control-plane preparation blocking task panicked: {error}"))?
}

/// Runtime handles passed from `honk-core` into `honk-clash-api`.
#[cfg(feature = "clash_api")]
pub struct ClashApiLaunch {
    pub listen: Option<std::net::SocketAddr>,
    pub ready_rx: tokio::sync::oneshot::Receiver<()>,
    pub diagnostics: config_diagnostics::SharedDiagnostics,
    pub config: Arc<tokio::sync::RwLock<Arc<Config>>>,
    pub stats: Arc<crate::stats::StatsManager>,
    pub alive_set: Arc<honk_group::alive::AliveDialerSet>,
    pub group_manager: honk_group::group::SharedGroupManager,
    pub cache_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    pub connection_tracker: Arc<crate::connection_tracker::ConnectionTracker>,
    pub proxy_registry: Arc<proxy::ProxyRegistry>,
    pub runtime_registry: honk_outbound::runtime::SharedRuntimeRegistry,
    pub mode_state: mode::SharedModeState,
    pub datapath_flags: mode::DatapathFlagsHandle,
    pub control: Option<crate::control::ControlClient>,
    pub reload: configuration::ReloadRequester,
    pub ui_download: Arc<tokio::sync::Mutex<Option<crate::control::ui_download::UiDownloadTask>>>,
    pub settings: honk_config::experimental::ClashApiConfig,
    pub connection_pool: Arc<crate::pool::ConnectionPool>,
    pub external_ui: String,
    pub router: Arc<tokio::sync::RwLock<routing::Router>>,
    pub log_handle: clash_log::ClashLogHandle,
    pub dns_service: honk_dns::DnsService,
}

#[cfg(feature = "clash_api")]
pub type ClashApiFactory =
    Box<dyn FnOnce(ClashApiLaunch) -> anyhow::Result<Arc<dyn honk_adapter::Lifecycle>> + Send>;

#[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
pub type V2rayApiFactory = Box<
    dyn FnOnce(
            &Config,
            Arc<crate::engine::EngineCore>,
        ) -> anyhow::Result<Option<Arc<dyn honk_adapter::Lifecycle>>>
        + Send,
>;

pub async fn run(cli: Cli) -> anyhow::Result<()> {
    Box::pin(run_with_apis(
        cli,
        #[cfg(feature = "clash_api")]
        None,
        #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
        None,
        None,
    ))
    .await
}

pub async fn run_with_clash_api(
    cli: Cli,
    #[cfg(feature = "clash_api")] clash_api_factory: Option<ClashApiFactory>,
) -> anyhow::Result<()> {
    Box::pin(run_with_apis(
        cli,
        #[cfg(feature = "clash_api")]
        clash_api_factory,
        #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
        None,
        None,
    ))
    .await
}

#[cfg(feature = "clash_api")]
fn parse_external_controller(raw: &str) -> anyhow::Result<Option<std::net::SocketAddr>> {
    let controller = raw.trim();
    if controller.is_empty() {
        return Ok(None);
    }
    let listen_str = if controller.starts_with(':') {
        format!("0.0.0.0{controller}")
    } else {
        controller.to_owned()
    };
    listen_str
        .parse::<std::net::SocketAddr>()
        .map(Some)
        .map_err(|error| anyhow::anyhow!("invalid clash_api external_controller '{raw}': {error}"))
}

pub async fn run_with_apis(
    cli: Cli,
    #[cfg(feature = "clash_api")] clash_api_factory: Option<ClashApiFactory>,
    #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))] v2ray_api_factory: Option<
        V2rayApiFactory,
    >,
    native_api_bridge: Option<Box<dyn native_bridge::NativeApiBridge>>,
) -> anyhow::Result<()> {
    let native_api_bridge: Option<Arc<dyn native_bridge::NativeApiBridge>> =
        native_api_bridge.map(Arc::from);
    let (started_at, started) = (std::time::SystemTime::now(), std::time::Instant::now());
    let mut diagnostics = Vec::new();
    let mut native_sources = None;
    anyhow::ensure!(
        !(cli.mock_ebpf && cli.has_explicit_real_ebpf_args()),
        "--mock-ebpf cannot be combined with -b/--bpf-object or --bpf-pin-root"
    );
    let cli_tun = cli.cli_tun_options();
    let (mut _instance_lock, mut _data_dir_lock) = (None, None);
    #[cfg(feature = "ebpf")]
    let mut btf_preload = None;
    let (mut userspace_only, mut mock_mode) = (false, true);
    #[cfg(feature = "clash_api")]
    let mut clash_listen = None;
    let mut db_startup_meta: Option<(Arc<honk_provider::state::StateDb>, PathBuf)> = None;
    let startup = (|| -> anyhow::Result<_> {
        let mut config = if cli.store == ConfigStore::Db {
            _data_dir_lock = lock_data_dir(&cli.data_dir, true)?;
            let bridge = native_api_bridge.as_deref().ok_or_else(|| {
                anyhow::anyhow!("--store db requires a registered native-api bridge")
            })?;
            let entry =
                std::fs::canonicalize(&cli.config).or_else(|_| std::path::absolute(&cli.config))?;
            let s = bridge.open_db(&entry, &cli.data_dir, &mut diagnostics)?;
            native_sources = Some(s.sources);
            db_startup_meta = Some((s.state, s.entry));
            s.config
        } else {
            let (cfg, sources) = load_operator_config_captured(&cli.config, &mut diagnostics)?;
            anyhow::ensure!(
                sources.is_some() || !cfg.experimental.native_api.config_write,
                "native configuration administration requires a dae source file"
            );
            native_sources = sources;
            cfg
        };
        honk_config::inbound::synthesize_cli_tun(&mut config, cli_tun.as_ref())?;
        (userspace_only, mock_mode) = if !config.has_ebpf_inbound() {
            anyhow::ensure!(
                !cli.has_explicit_real_ebpf_args(),
                "-b/--bpf-object and --bpf-pin-root require an ebpf inbound"
            );
            (true, true)
        } else if cli.mock_ebpf {
            (false, true)
        } else {
            anyhow::ensure!(
                cfg!(feature = "ebpf"),
                "ebpf inbound requires honk-core built with the ebpf feature"
            );
            (false, false)
        };
        anyhow::ensure!(
            cli.outbound.is_none() || !config.has_ebpf_inbound(),
            "--outbound is not supported with ebpf inbounds"
        );
        CompiledFeatures::THIS_BUILD.admit(&config)?;
        #[cfg(feature = "clash_api")]
        {
            clash_listen =
                parse_external_controller(&config.experimental.clash_api.external_controller)?;
        }
        platform::validate_android_datapath_config(
            &config,
            cfg!(target_os = "android") && !mock_mode,
        )?;
        _instance_lock = instance_lock(mock_mode)?;
        #[cfg(feature = "ebpf")]
        if !mock_mode {
            btf_preload = Some(ebpf::real::spawn_kernel_btf_load_with_object_and_cache(
                cli.bpf_object.is_none().then_some(DEFAULT_BPF_OBJECT),
                Some(&cli.data_dir),
            ));
        }
        let requested_data_dir = cli.requested_data_dir(&config);
        let (runtime_data_dir, data_dir_creation_error) =
            prepare_runtime_data_dir(&requested_data_dir)?;
        if mock_mode && _data_dir_lock.is_none() {
            _data_dir_lock = lock_data_dir(&runtime_data_dir, false)?;
        }
        anyhow::ensure!(
            cli.store == ConfigStore::File || runtime_data_dir == requested_data_dir,
            "the configuration db needs its data directory {}; refusing to fall back to {}",
            requested_data_dir.display(),
            runtime_data_dir.display()
        );
        anyhow::ensure!(
            !(config.experimental.native_api.enabled
                && config.experimental.native_api.password_auth
                && runtime_data_dir != requested_data_dir),
            "native API password login needs its configured data directory {}; refusing to fall back to {}",
            requested_data_dir.display(),
            runtime_data_dir.display()
        );
        honk_config::paths::set_data_dir(runtime_data_dir).map_err(|req| {
            anyhow::anyhow!(
                "runtime data directory is already {}; cannot switch to {}",
                honk_config::paths::data_dir().display(),
                req.display()
            )
        })?;
        config.ensure_builtin_nodes();
        let default_level = if cli.debug {
            "debug"
        } else {
            config.log.effective_level()
        };
        let env_filter =
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new(format!("{default_level},{QUIET_LOG_TARGETS}"))
            });
        let log_file_path = resolved_log_file_path(&config, cli.log_file.as_deref());
        let (log_file_layer, log_file_level) = if let Some(path) = log_file_path.as_ref() {
            let file = RotatingLogFile::open(path, LOG_FILE_LIMIT)?;
            let (filter, level) = tracing_subscriber::reload::Layer::new(env_filter.clone());
            (
                Some(
                    tracing_subscriber::fmt::layer()
                        .with_timer(LocalTime)
                        .with_ansi(false)
                        .with_writer(std::sync::Mutex::new(file))
                        .with_filter(filter),
                ),
                Some(level),
            )
        } else {
            (None, None)
        };
        Ok((
            config,
            requested_data_dir,
            data_dir_creation_error,
            log_file_path,
            log_file_layer,
            log_file_level,
            env_filter,
        ))
    })();
    let (
        mut config,
        requested_data_dir,
        data_dir_creation_error,
        log_file_path,
        log_file_layer,
        log_file_level,
        env_filter,
    ) = startup.inspect_err(|_| report_startup_failure(&diagnostics))?;

    #[cfg(feature = "clash_api")]
    let (clash_log_layer, clash_log_handle) = clash_log::layer();
    let native_log_layer = native_api_bridge.as_deref().map(|b| b.tracing_layer());
    use tracing_subscriber::prelude::*;
    let (console_filter, console_level) =
        tracing_subscriber::reload::Layer::new(env_filter.clone());
    let registry = tracing_subscriber::registry().with(native_log_layer);
    let registry = registry
        .with(console_log_layer(
            cli.disable_timestamp,
            console_ansi(
                std::io::IsTerminal::is_terminal(&std::io::stdout()),
                std::env::var_os("NO_COLOR").as_deref(),
            ),
            std::io::stdout,
            console_filter,
        ))
        .with(log_file_layer);
    #[cfg(feature = "clash_api")]
    let registry = registry.with(clash_log_layer);
    registry.init();
    let engine_level = {
        let mut engine = native_bridge::EngineLevel::default();
        engine.push(console_level, env_filter.clone());
        if let Some(level) = log_file_level {
            engine.push(level, env_filter);
        }
        engine
    };
    info!(
        "honk-core {} starting (config: {})",
        VERSION,
        cli.config.display()
    );
    if let Some(error) = data_dir_creation_error {
        warn!(requested = %requested_data_dir.display(), fallback = %honk_config::paths::data_dir().display(), %error, "Runtime data directory is unusable; using process working directory");
    }
    report_detailed_diagnostics(&diagnostics);
    let parsed_bypass_marks = config
        .ebpf_inbound()
        .parse_bypass_marks()
        .map_err(anyhow::Error::msg)?;
    let bypass_mark_table = honk_ebpf_common::BypassMarkTable::from_rules(&parsed_bypass_marks)
        .map_err(anyhow::Error::msg)?;
    let degradations = Arc::new(degradations::Degradations::default());
    let _namespaces = honk_transport::netns::install(&config.network_namespaces)?;
    #[cfg(all(feature = "ebpf", not(target_os = "android")))]
    let (mut _dae0_guard, daens_cfg_tx, mut daens_setup_task) = if !mock_mode {
        let (pending, tx, handle) = daens::spawn_startup_daens()?;
        (Some(pending), Some(tx), Some(handle))
    } else {
        (None, None, None)
    };
    #[cfg(all(feature = "ebpf", target_os = "android"))]
    let (mut _dae0_guard, mut daens_setup_task): (
        Option<daens::Dae0Guard>,
        Option<std::thread::JoinHandle<anyhow::Result<()>>>,
    ) = (None, None);
    let db_store_state = db_startup_meta.as_ref().map(|(state, _)| Arc::clone(state));
    let state_db_task = db_store_state
        .is_none()
        .then(|| {
            spawn_open_state_db(
                cli.store == ConfigStore::Db,
                &config,
                honk_config::paths::data_dir().to_path_buf(),
                Arc::clone(&degradations),
            )
        })
        .flatten();
    let legacy_cache = {
        let config_dir = cli.config.parent();
        let config_dir = db_startup_meta
            .as_ref()
            .map_or(config_dir, |(_, e)| e.parent());
        honk_provider::state::import::LegacyCache::locate(None, None, config_dir)
    };
    let effective_nofile = raise_nofile_rlimit().unwrap_or_else(|e| {
        warn!(%e, "Failed to read NOFILE rlimit; using conservative budget");
        1_024
    });
    let mut resource_budget = crate::control::ResourceBudget::for_nofile(effective_nofile);
    if let Some(memory) = total_memory_bytes() {
        resource_budget = resource_budget.with_memory(memory);
    }
    let dns_socket_budget = honk_dns::transport::DnsSocketBudget::new(resource_budget.dns_sockets);
    honk_transport::util::init_bypass_mark(config.ebpf_inbound().effective_so_mark())?;
    crate::install_roots(&config)?;
    honk_transport::util::init_bypass_marks(bypass_mark_table)?;
    #[cfg(feature = "ebpf")]
    platform::network::set_default_interface_probe(|| {
        honk_ebpf_runtime::detect_default_interface()
            .and_then(platform::DefaultInterface::named)
            .or_else(|| platform::detect_default_interface(&[]))
    });
    #[cfg(all(target_os = "android", feature = "ebpf"))]
    honk_transport::util::set_wan_device(detect_default_interface().as_deref());
    #[cfg(feature = "ebpf")]
    let bpf_object_bytes: Option<std::borrow::Cow<'static, [u8]>> = (!mock_mode)
        .then(|| match &cli.bpf_object {
            Some(path) => std::fs::read(path)
                .map(std::borrow::Cow::Owned)
                .map_err(|e| {
                    anyhow::anyhow!("failed to read eBPF object file {}: {e}", path.display())
                }),
            None => Ok(std::borrow::Cow::Borrowed(DEFAULT_BPF_OBJECT)),
        })
        .transpose()?;
    #[cfg(feature = "ebpf")]
    if bpf_object_bytes.is_some() {
        raise_memlock_rlimit();
    }
    #[cfg(all(feature = "ebpf", target_os = "android"))]
    if let Some(object) = bpf_object_bytes.as_deref() {
        ebpf::real::android_preflight(object, config.ebpf_inbound().effective_so_mark())
            .map_err(|e| e.context("Android eBPF phase-0 preflight"))?;
    }
    let bootstrap_server = config.routing.default_domain_resolver_server();
    honk_transport::bootstrap::set_global(honk_transport::bootstrap::BootstrapResolver::parse(
        bootstrap_server,
    ));
    if let Some(bridge) = native_api_bridge.as_deref() {
        bridge.record_db()?;
    }
    let deferred_subscriptions = cfg!(target_os = "android") && !mock_mode;
    let strict_state_db =
        cli.store == ConfigStore::Db || config.experimental.native_api.password_auth;
    let defer_state_claim = db_store_state.is_none()
        && state_db_task.is_some()
        && !strict_state_db
        && (deferred_subscriptions || config.subscriptions.is_empty());
    let (state_db, claimed_subscriptions, deferred_state_claim) = if defer_state_claim {
        (
            None,
            None,
            Some((
                state_db_task.expect("checked"),
                DeferredClaimSpec::from_config(&config),
            )),
        )
    } else {
        let (opened_db, state_reset) = match state_db_task {
            Some(task) => task
                .join()
                .map_err(|_| anyhow::anyhow!("state database loader thread panicked"))??,
            None => (None, false),
        };
        let c = claim_state(
            db_store_state.or(opened_db),
            state_reset,
            &config,
            honk_config::paths::data_dir(),
            subscription::legacy_store_roots(),
            &degradations,
        );
        (c.state_db, c.subscriptions, None)
    };
    let mut subscription_inputs = Some((claimed_subscriptions, diagnostics));
    let mut prepared_subscriptions = if deferred_subscriptions {
        None
    } else {
        let (store, diags) = subscription_inputs.take().unwrap();
        Some(
            prepare_startup_subscriptions(&mut config, store, diags, cli.outbound.as_deref())
                .await?,
        )
    };
    let nfqueue_unavailable = !userspace_only && prepare_nfqueue_startup(&mut config, mock_mode);
    #[cfg(feature = "ebpf")]
    let nfqueue_prebind =
        (!mock_mode && !platform::is_android_host() && config.ebpf_inbound().nfqueue_enable)
            .then(|| {
                std::thread::Builder::new()
                    .name("honk-nfq-prep".into())
                    .spawn(honk_nfqueue::NfqueueService::prepare)
                    .ok()
            })
            .flatten();
    let native_enabled = config.experimental.native_api.enabled;
    #[cfg(feature = "ebpf")]
    let (startup_tproxy_port, startup_tproxy_mark, startup_lan_interface, startup_wan_interface) = (
        config.ebpf_inbound().tproxy_port,
        config.ebpf_inbound().tproxy_mark,
        config.ebpf_inbound().lan_interface.clone(),
        config.ebpf_inbound().wan_interface.clone(),
    );
    #[cfg(all(feature = "ebpf", not(target_os = "android")))]
    if let Some(tx) = daens_cfg_tx {
        let _ = tx.send((startup_tproxy_mark, startup_tproxy_port));
    }
    let mut deferred_config = None;
    let control_plane_prep = if !mock_mode && prepared_subscriptions.is_some() {
        let rt = tokio::runtime::Handle::current();
        let prep = prepare_control_plane_inputs(config, dns_socket_budget.clone(), resource_budget);
        Some(tokio::task::spawn_blocking(move || rt.block_on(prep)))
    } else {
        deferred_config = Some(config);
        None
    };

    #[cfg(feature = "ebpf")]
    let mut interface_handoff = None;
    let ebpf_backend: Box<dyn ebpf::EbpfBackend> = if mock_mode {
        #[cfg(feature = "ebpf")]
        {
            _dae0_guard = None;
        }
        Box::new(ebpf::mock::MockEbpfBackend::new())
    } else {
        #[cfg(feature = "ebpf")]
        {
            let obj = bpf_object_bytes.as_deref().expect("real eBPF object bytes");
            #[cfg(target_os = "android")]
            let (guard, dae0_setup) = {
                let (guard, dae0_setup) = daens::create_dae0_link()?;
                daens_setup_task = Some(std::thread::spawn(move || {
                    daens::setup_daens_namespace(startup_tproxy_mark, startup_tproxy_port)
                }));
                (guard, dae0_setup)
            };
            #[cfg(target_os = "android")]
            {
                _dae0_guard = Some(guard);
            }
            #[cfg(not(target_os = "android"))]
            let dae0_source =
                daens::Dae0Source::Pending(_dae0_guard.as_mut().expect("pending dae0 guard"));
            #[cfg(target_os = "android")]
            let dae0_source = daens::Dae0Source::Ready(&dae0_setup);
            let (backend, handoff) = ebpf::real::start_interfaces_with_btf(
                obj,
                cli.bpf_pin_root_or_default(),
                startup_tproxy_port,
                dae0_source,
                &startup_lan_interface,
                &startup_wan_interface,
                &degradations,
                ebpf::interface::read_topology,
                btf_preload,
                daens_setup_task.take(),
                Some(honk_config::paths::data_dir()),
            )
            .await?;
            interface_handoff = Some(handoff);
            Box::new(backend)
        }
        #[cfg(not(feature = "ebpf"))]
        {
            Box::new(ebpf::mock::MockEbpfBackend::new())
        }
    };
    #[cfg(feature = "ebpf")]
    let mut ebpf_backend = ebpf_backend;
    let (state_db, deferred_subscriptions_store) = if let Some((task, spec)) = deferred_state_claim
    {
        let (opened_db, state_reset) = task
            .join()
            .map_err(|_| anyhow::anyhow!("state database loader thread panicked"))??;
        let c = claim_state_with_spec(
            opened_db,
            state_reset,
            &spec,
            honk_config::paths::data_dir(),
            subscription::legacy_store_roots(),
            &degradations,
        );
        (c.state_db, c.subscriptions)
    } else {
        (state_db, None)
    };
    let (subscription_supervisor, startup_diagnostics) =
        if let Some(mut prepared) = prepared_subscriptions.take() {
            if deferred_subscriptions_store.is_some() {
                prepared.0.set_store(deferred_subscriptions_store);
            }
            prepared
        } else {
            let (store, diags) = subscription_inputs.take().unwrap();
            let cfg = deferred_config.as_mut().expect("deferred startup config");
            let store = deferred_subscriptions_store.or(store);
            prepare_startup_subscriptions(cfg, store, diags, cli.outbound.as_deref()).await?
        };
    #[cfg(feature = "ebpf")]
    if !mock_mode {
        ebpf_backend.attach_dae0_programs()?;
        if let Some(h) = daens_setup_task.take() {
            h.join()
                .map_err(|_| anyhow::anyhow!("daens namespace setup thread panicked"))??;
        }
        ebpf_backend.attach_sk_lookup()?;
        ebpf_backend.attach_dae0peer_ingress()?;
    }
    let prepared_cp = match control_plane_prep {
        Some(h) => h
            .await
            .map_err(|e| anyhow::anyhow!("control-plane preparation panicked: {e}"))??,
        None => {
            prepare_control_plane_inputs(
                deferred_config.expect("startup config"),
                dns_socket_budget,
                resource_budget,
            )
            .await?
        }
    };
    ebpf::record_pname_routing(prepared_cp.router(), ebpf_backend.as_ref(), &degradations);
    let dns_upstream_pool = prepared_cp.dns_upstream_pool();
    let mut control_plane = crate::control::ControlPlane::finish_with_ebpf_and_state(
        prepared_cp,
        ebpf_backend,
        Arc::clone(&degradations),
        state_db.clone(),
        None,
    )?;
    let core = Arc::clone(control_plane.core());
    core.set_outbound_override(cli.outbound.clone());
    core.set_os_resolver(cli.tun.then_some(cli.tun_dns.into()));
    honk_transport::bootstrap::set_node_host_resolver(Some(honk_dns::node_host::resolver(
        &control_plane.dns_service(),
    )));
    if userspace_only {
        control_plane.startup_downgrades().record_userspace_only();
    }
    if nfqueue_unavailable {
        control_plane
            .startup_downgrades()
            .record_nfqueue_unavailable();
    }
    #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
    let clash_api_slot: Arc<tokio::sync::Mutex<Option<Arc<dyn honk_adapter::Lifecycle>>>> =
        Arc::new(tokio::sync::Mutex::new(None));
    let mut abort = AbortState {
        cp: None,
        ebpf: None,
        core: Some(Arc::clone(&core)),
        subscriptions: None,
        #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
        clash_api: Arc::clone(&clash_api_slot),
        native: None,
    };
    macro_rules! fail {
        ($err:expr) => {
            return Err(abort
                .fail(control_plane, subscription_supervisor, $err)
                .await)
        };
    }
    let native_bridge = if native_enabled {
        let Some(bridge) = native_api_bridge.as_ref() else {
            fail!(anyhow::anyhow!(
                "experimental.native_api.enabled is true, but no native-api bridge was registered"
            ));
        };
        bridge.attach_observation(&mut control_plane).await;
        Some(bridge)
    } else {
        None
    };
    control_plane
        .install_startup_diagnostics(startup_diagnostics)
        .await;
    control_plane.set_log_file_override(cli.log_file.clone(), log_file_path);
    #[cfg(feature = "ebpf")]
    control_plane.set_nfqueue_prebind(nfqueue_prebind);
    #[cfg(feature = "ebpf")]
    control_plane.set_iface_watcher(interface_handoff.map(|handoff| {
        ebpf::real::IfaceWatcher::spawn(
            control_plane.ebpf_handle(),
            control_plane.config_handle(),
            control_plane.command_sender(),
            || crate::control::ControlCommand::NetworkChanged,
            Arc::clone(&degradations),
            handoff,
        )
    }));
    dns_upstream_pool.set_group_manager(Some(control_plane.group_manager()));
    dns_upstream_pool.set_traffic_router(Some(control_plane.traffic_router()));
    drop(dns_upstream_pool);
    control_plane
        .init_cache_db(state_db, Some(legacy_cache))
        .await;
    let mode_state = control_plane.mode_state_handle();
    control_plane.set_mode_state(Arc::clone(&mode_state));
    if let Err(error) = control_plane.start_datapath_flags_coordinator() {
        fail!(error);
    }

    let native_shutdown = if let Some(bridge) = native_bridge {
        if let Err(error) = bridge
            .start_listener(&mut control_plane, started_at, started, engine_level)
            .await
        {
            fail!(error);
        }
        let shutdown = NativeShutdown {
            bridge: Arc::clone(bridge),
            done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            notifier: control_plane.phase_notifier(),
        };
        abort.native = Some(shutdown.clone());
        Some(shutdown)
    } else {
        None
    };
    #[cfg_attr(not(feature = "clash_api"), allow(unused_variables))]
    let (reload_requester, mut reload_requests) =
        configuration::ReloadRequester::new((!cli.merged_config).then(|| cli.config.clone()));
    #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
    {
        let cfg = control_plane.config_handle().read().await.clone();
        if cfg.api_services().next().is_some() {
            let Some(factory) = v2ray_api_factory else {
                fail!(anyhow::anyhow!(
                    "services[type=\"api\"] is configured, but no v2ray API constructor was registered"
                ));
            };
            let component = match factory(&cfg, Arc::clone(&core)) {
                Ok(c) => c,
                Err(err) => fail!(err),
            };
            if let Some(component) = component {
                for stage in [
                    honk_adapter::StartStage::Initialize,
                    honk_adapter::StartStage::Start,
                ] {
                    if let Err(err) = component.start(stage).await {
                        *abort.clash_api.lock().await = Some(component);
                        fail!(err);
                    }
                }
                *clash_api_slot.lock().await = Some(component);
            }
        }
    }
    #[cfg(feature = "clash_api")]
    let clash_cfg = control_plane
        .config_handle()
        .read()
        .await
        .experimental
        .clash_api
        .clone();
    #[cfg(feature = "clash_api")]
    let has_api_services = control_plane
        .config_handle()
        .read()
        .await
        .api_services()
        .next()
        .is_some();
    #[cfg(feature = "clash_api")]
    if clash_listen.is_some() || has_api_services {
        let external_ui = if clash_cfg.external_ui.is_empty() {
            String::new()
        } else {
            honk_config::paths::resolve_dependency_path(&clash_cfg.external_ui)
                .to_string_lossy()
                .into_owned()
        };
        let listen = clash_listen;
        if listen.is_some() || has_api_services {
            let Some(factory) = clash_api_factory else {
                fail!(anyhow::anyhow!(
                    "a control API is configured, but no Clash API constructor was registered"
                ));
            };
            let component = match factory(ClashApiLaunch {
                listen,
                ready_rx: control_plane.subscribe_clash_api_ready(),
                diagnostics: core.diagnostics(),
                config: core.config_handle(),
                stats: core.stats(),
                alive_set: core.alive_set(),
                group_manager: core.group_manager(),
                cache_db: core.cache_db(),
                connection_tracker: core.connection_tracker(),
                proxy_registry: core.proxy_registry(),
                runtime_registry: core.runtime_registry(),
                mode_state,
                datapath_flags: control_plane
                    .datapath_flags_handle()
                    .expect("flags started"),
                control: Some(control_plane.control_client()),
                reload: reload_requester.clone(),
                ui_download: control_plane.ui_download_handle(),
                settings: clash_cfg,
                connection_pool: core.connection_pool(),
                external_ui,
                router: core.router_handle(),
                log_handle: clash_log_handle.clone(),
                dns_service: core.dns_service(),
            }) {
                Ok(c) => c,
                Err(err) => fail!(err),
            };
            for stage in [
                honk_adapter::StartStage::Initialize,
                honk_adapter::StartStage::Start,
            ] {
                if let Err(err) = component.start(stage).await {
                    *abort.clash_api.lock().await = Some(component);
                    fail!(err);
                }
            }
            *clash_api_slot.lock().await = Some(component);
        }
    }
    let cmd_tx = control_plane.command_sender();
    let shutdown_intent = control_plane.shutdown_intent();
    let reload_subscription_supervisor = subscription_supervisor.handle();
    control_plane.attach_subscriptions(reload_subscription_supervisor.clone());
    let native_configuration = if let Some(bridge) = native_bridge {
        Some(
            bridge
                .start_configuration(
                    &mut control_plane,
                    native_sources,
                    &cli.config,
                    cmd_tx.clone(),
                    reload_subscription_supervisor.clone(),
                    cli_tun.clone(),
                )
                .await,
        )
    } else {
        None
    };
    // Build unified BoxRuntime in exact [0..=4] registration order (N8, N9).
    let cfg_snapshot = core.view().config.clone();
    let rt = match box_runtime::BoxRuntime::from_config(&cfg_snapshot) {
        Ok(rt) => rt,
        Err(err) => fail!(err),
    };
    let (fatal_tx, mut fatal_rx) = tokio::sync::oneshot::channel();
    let ebpf_factory = Arc::new(GatewayEbpfFactory::new(control_plane, fatal_tx));
    let inbound_router: Arc<dyn honk_inbound::InboundRouter> = core.flow_router();
    let rt = box_runtime::assemble_box_runtime_into(
        rt,
        &cfg_snapshot,
        box_runtime::RuntimeAssembly {
            core: Arc::clone(&core),
            inbound_router,
            ebpf_factory: Some(Arc::clone(&ebpf_factory) as _),
            background: box_runtime::EngineBackgroundComponent::with_prepared_supervisor(
                Arc::clone(&core),
                subscription_supervisor,
            ),
        },
    );
    let box_rt = Arc::new(rt);
    core.attach_box_runtime(&box_rt);
    {
        let factory = Arc::clone(&ebpf_factory);
        let core = Arc::clone(&core);
        #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
        let clash_api_slot = Arc::clone(&clash_api_slot);
        let native_shutdown = native_shutdown.clone();
        box_rt.set_pre_close_drain(move || {
            Box::pin(async move {
                if let Some(n) = &native_shutdown {
                    n.shutdown(true).await;
                }
                #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
                if let Some(component) = clash_api_slot.lock().await.take() {
                    let _ = component.close().await;
                }
                if let Err(err) = factory.drain_and_retire(true).await {
                    warn!(%err, "startup eBPF drain_and_retire was incomplete");
                }
                core.retire_generations();
            })
        });
    }
    if let Err(error) = Box::pin(box_rt.start()).await {
        abort.ebpf = Some(ebpf_factory);
        return Err(Box::pin(abort.abort(error)).await);
    }
    let _rule_set_updater =
        rule_set_remote::spawn_rule_set_updater(core.shared_outbounds(), cmd_tx.clone());
    let (config_path, reload_tx) = (cli.config.clone(), cmd_tx.clone());
    let mut activation =
        configuration::Activation::new(reload_tx.clone(), reload_subscription_supervisor);
    let sighup = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup());
    let sighup_handle = tokio::spawn(async move {
        let Ok(mut sighup) = sighup else {
            warn!("failed to register SIGHUP handler");
            return;
        };
        let mut request_id = 0u64;
        loop {
            let answer = tokio::select! {
                _ = sighup.recv() => None,
                Some(answer) = reload_requests.recv() => Some(answer),
            };
            request_id = request_id.wrapping_add(1).max(1);
            info!("SIGHUP reload request {request_id} received");
            if let Some(service) = &native_configuration {
                if service.request_sighup(answer).is_err() {
                    warn!("SIGHUP reload coordinator is unavailable or busy");
                }
                continue;
            }
            let mut diags = Vec::new();
            let completion = match load_operator_config(
                config_path.to_str().unwrap_or("/etc/honk/config.json"),
                &mut diags,
            )
            .map_err(anyhow::Error::from)
            .and_then(|mut next| {
                honk_config::inbound::synthesize_cli_tun(&mut next, cli_tun.as_ref())?;
                Ok(next)
            }) {
                Ok(mut next) => {
                    report_detailed_diagnostics(&diags);
                    next.ensure_builtin_nodes();
                    activation
                        .activate(configuration::ActivationRequest {
                            candidate: next,
                            diagnostics: diags,
                            sources: None,
                            expected_group_revision: None,
                            deferred_provider: None,
                        })
                        .await
                }
                Err(error) => {
                    warn!("SIGHUP reload request {request_id} rejected: {error}");
                    Err(configuration::ActivationFailure::Rejected)
                }
            };
            if let Some(answer) = answer {
                let _ = answer.send(completion);
            }
            match completion {
                Ok(_) | Err(configuration::ActivationFailure::Rejected) => {}
                Err(configuration::ActivationFailure::Degraded(generation)) => {
                    warn!(generation, "SIGHUP reload committed with degraded datapath")
                }
                Err(configuration::ActivationFailure::Reconciliation(generation)) => {
                    error!(generation, "SIGHUP reload worker reconciliation failed");
                    break;
                }
                Err(failure) => {
                    error!(?failure, "SIGHUP reload request {request_id} failed");
                    let _ = reload_tx
                        .send(crate::control::ControlCommand::Shutdown)
                        .await;
                    break;
                }
            }
        }
    });
    unsafe {
        libc::signal(libc::SIGINT, libc::SIG_DFL);
        libc::signal(libc::SIGTERM, libc::SIG_DFL);
    }
    let mut sigint = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
        .expect("failed to register SIGINT handler");
    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("failed to register SIGTERM handler");
    info!("honk-core is running.");
    let fatal_err = tokio::select! {
        _ = sigint.recv() => { info!("Received SIGINT, shutting down..."); None }
        _ = sigterm.recv() => { info!("Received SIGTERM, shutting down..."); None }
        res = &mut fatal_rx => match res {
            Ok(err) => { error!(error = %format_args!("{err:#}"), "fatal datapath error; shutting down"); Some(err) }
            Err(_) => None,
        },
    };
    shutdown_intent.store(true, std::sync::atomic::Ordering::Release);
    #[cfg(target_os = "linux")]
    let _ = libsystemd::daemon::notify(false, &[libsystemd::daemon::NotifyState::Stopping]);
    sighup_handle.abort();
    let _ = sighup_handle.await;
    const EBPF_DRAIN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(25);
    let shutdown_fut = Box::pin(async {
        if let Some(n) = &native_shutdown {
            n.shutdown(fatal_err.is_some()).await;
        }
        #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
        if let Some(component) = clash_api_slot.lock().await.take() {
            let _ = component.close().await;
        }
        let drain_task = {
            let factory = Arc::clone(&ebpf_factory);
            let fatal = fatal_err.is_some();
            tokio::spawn(async move { factory.drain_and_retire(fatal).await })
        };
        let drain_res = match tokio::time::timeout(EBPF_DRAIN_TIMEOUT, drain_task).await {
            Ok(Ok(res)) => res,
            Ok(Err(join_err)) => Err(anyhow::anyhow!("eBPF drain task panicked: {join_err}")),
            Err(_) => {
                error!(
                    timeout_secs = EBPF_DRAIN_TIMEOUT.as_secs(),
                    "eBPF drain exceeded deadline; leaving drain task running and proceeding to close and finalize persistence"
                );
                Err(anyhow::anyhow!(
                    "eBPF drain exceeded {}s deadline",
                    EBPF_DRAIN_TIMEOUT.as_secs()
                ))
            }
        };
        core.retire_generations();
        let close_res = box_rt.close().await;
        core.finalize_persistence().await;
        (drain_res, close_res)
    });
    let (drain_res, close_res) = tokio::select! {
        biased;
        _ = sigint.recv() => {
            warn!("received second termination signal during shutdown; forcing immediate exit");
            std::process::exit(130);
        }
        _ = sigterm.recv() => {
            warn!("received second termination signal during shutdown; forcing immediate exit");
            std::process::exit(143);
        }
        out = shutdown_fut => out,
    };
    info!("honk-core stopped");
    if let Some(err) = fatal_err {
        return Err(err);
    }
    drain_res.and(close_res)
}
