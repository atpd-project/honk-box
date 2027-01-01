#![recursion_limit = "256"]

//! Unified `honk-box` cross-platform CLI entrypoint.

#[cfg(all(feature = "ebpf", not(any(target_os = "linux", target_os = "android"))))]
compile_error!(
    "feature 'ebpf' is not supported on this target (supported: linux, android); remove --features ebpf or build for linux/android"
);

#[cfg(all(feature = "jemalloc", not(unix)))]
compile_error!(
    "feature 'jemalloc' is not supported on this target (supported: unix); remove --features jemalloc or build for unix"
);

mod cli;
#[cfg(any(windows, test))]
mod dll;
mod launch;
mod process;
mod route;

/// musl's stock malloc is slow under contention, and QUIC servers allocate per
/// packet; route Rust allocations through jemalloc when enabled on Unix.
#[cfg(all(unix, feature = "jemalloc"))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

/// Keep jemalloc's peak anonymous RSS tight across burst-to-idle transitions.
#[cfg(all(feature = "jemalloc", target_os = "linux"))]
#[unsafe(export_name = "_rjem_malloc_conf")]
pub static MALLOC_CONF: &[u8] = b"narenas:2,dirty_decay_ms:250,muzzy_decay_ms:0,tcache_max:4096\0";

/// Returns unused chunk-pool buffers and jemalloc dirty pages to the OS after
/// startup or configuration reload.
pub(crate) fn purge_allocator_pages() {
    honk_tun::trim_pools();
    #[cfg(all(feature = "jemalloc", target_os = "linux"))]
    {
        unsafe extern "C" {
            fn _rjem_mallctl(
                name: *const libc::c_char,
                oldp: *mut libc::c_void,
                oldlenp: *mut libc::size_t,
                newp: *mut libc::c_void,
                newlen: libc::size_t,
            ) -> libc::c_int;
        }
        // SAFETY: `arena.4096.purge` (MALLCTL_ARENAS_ALL) takes no input/output
        // buffers and purges unused dirty pages across all jemalloc arenas.
        unsafe {
            let _ = _rjem_mallctl(
                c"arena.4096.purge".as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            );
        }
    }
}

/// Windows UCRT HeapAlloc adds per-allocation overhead on high-rate QUIC `Bytes`
/// slices and small proxy buffers; mimalloc eliminates CRT heap lock/LFH cost.
#[cfg(windows)]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Keep the gateway's RSS high-water mark accountable at base-page granularity.
#[cfg(all(feature = "jemalloc", target_os = "linux"))]
fn disable_transparent_huge_pages() -> std::io::Result<()> {
    // SAFETY: prctl receives fixed integer arguments and no pointers.
    let result = unsafe {
        libc::prctl(
            libc::PR_SET_THP_DISABLE,
            1 as libc::c_ulong,
            0 as libc::c_ulong,
            0 as libc::c_ulong,
            0 as libc::c_ulong,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(all(unix, feature = "ebpf"))]
fn block_on_worker<F, T>(runtime: &tokio::runtime::Runtime, future: F) -> anyhow::Result<T>
where
    F: std::future::Future<Output = anyhow::Result<T>> + Send + 'static,
    T: Send + 'static,
{
    runtime.block_on(runtime.spawn(future))?
}

fn main() -> anyhow::Result<()> {
    match cli::dispatch_from_env() {
        cli::Dispatch::Handled(res) => res,
        // `merged` lives until the run ends: a reload reads that file again.
        cli::Dispatch::Run(args, merged) => run_daemon(args, merged.is_none()),
    }
}

struct DaemonArgs {
    config_path: std::path::PathBuf,
    store: launch::ConfigStoreArg,
    data_dir: Option<std::path::PathBuf>,
    outbound: Option<String>,
    log_file: Option<std::path::PathBuf>,
    debug: bool,
    disable_timestamp: bool,
    mock_ebpf: bool,
    explicit_real_args: bool,
    tun: bool,
    tun_dns: std::net::Ipv4Addr,
    auto_route: bool,
    cli_tun: Option<honk_config::inbound::CliTunOptions>,
    own_config: bool,
}

#[cfg(all(unix, feature = "ebpf"))]
impl DaemonArgs {
    fn from_core_cli(cli: &honk_core::Cli, own_config: bool) -> Self {
        let data_dir = (cli.data_dir != std::path::Path::new(honk_config::paths::DEFAULT_DATA_DIR))
            .then(|| cli.data_dir.clone());
        let store = match cli.store {
            honk_core::ConfigStore::File => launch::ConfigStoreArg::File,
            honk_core::ConfigStore::Db => launch::ConfigStoreArg::Db,
        };
        Self {
            config_path: cli.config.clone(),
            store,
            data_dir,
            outbound: cli.outbound.clone(),
            log_file: cli.log_file.clone(),
            debug: cli.debug,
            disable_timestamp: cli.disable_timestamp,
            mock_ebpf: cli.mock_ebpf,
            explicit_real_args: cli.has_explicit_real_ebpf_args(),
            tun: cli.tun,
            tun_dns: cli.tun_dns,
            auto_route: cli.auto_route,
            cli_tun: cli.cli_tun_options(),
            own_config,
        }
    }
}

#[cfg(not(all(unix, feature = "ebpf")))]
impl DaemonArgs {
    fn from_daemon_cli(cli: DaemonCli, own_config: bool) -> anyhow::Result<Self> {
        let store = match cli.store {
            ConfigStore::File => launch::ConfigStoreArg::File,
            ConfigStore::Db => launch::ConfigStoreArg::Db,
        };
        let config_path = match cli.config {
            Some(path) => path,
            None if launch::TargetPlatform::current() == launch::TargetPlatform::Unix
                && store == launch::ConfigStoreArg::File =>
            {
                std::path::PathBuf::from("/etc/honk/config.json")
            }
            None => anyhow::bail!("explicit -c/--config <file> is required"),
        };
        let cli_tun = cli.tun.then_some(honk_config::inbound::CliTunOptions {
            name: cli.tun_name,
            ip: cli.tun_ip,
            auto_route: cli.auto_route,
        });
        let explicit_real_args = cli.bpf_object.is_some() || cli.bpf_pin_root.is_some();
        Ok(Self {
            config_path,
            store,
            data_dir: cli.data_dir,
            outbound: cli.outbound,
            log_file: cli.log_file,
            debug: cli.debug,
            disable_timestamp: cli.disable_timestamp,
            mock_ebpf: cli.mock_ebpf,
            explicit_real_args,
            tun: cli.tun,
            tun_dns: cli.tun_dns,
            auto_route: cli.auto_route,
            cli_tun,
            own_config,
        })
    }
}

fn run_daemon(args: Vec<String>, own_config: bool) -> anyhow::Result<()> {
    use anyhow::Context as _;
    use clap::Parser as _;

    launch::validate_raw_daemon_args(&args, launch::TargetPlatform::current())?;
    #[cfg(all(unix, feature = "ebpf"))]
    {
        honk_core::configure_process_environment();
        honk_core::register_allocator_purge(purge_allocator_pages);
    }
    #[cfg(not(all(unix, feature = "ebpf")))]
    {
        honk_platform::configure_process_environment();
    }
    let _timer_resolution = honk_platform::enable_high_resolution_timer();
    #[cfg(all(feature = "jemalloc", target_os = "linux"))]
    disable_transparent_huge_pages()?;

    #[cfg(all(unix, feature = "ebpf"))]
    let (daemon, core_cli) = {
        let mut cli = honk_core::Cli::parse_from(args);
        cli.merged_config = !own_config;
        if cli.command.is_some() {
            let runtime = launch::build_tokio_runtime(false, true)?;
            return block_on_worker(&runtime, async move {
                let bridge = honk_native_api::gateway::GatewayNativeApiBridge::new(
                    std::sync::Arc::new(honk_core::configuration::OperatorConfig),
                );
                honk_core::handle_clash_command_with_native(&cli, Some(&bridge)).await
            });
        }
        let daemon = DaemonArgs::from_core_cli(&cli, own_config);
        (daemon, cli)
    };
    #[cfg(not(all(unix, feature = "ebpf")))]
    let daemon = {
        let cli = DaemonCli::parse_from(args);
        DaemonArgs::from_daemon_cli(cli, own_config)?
    };

    let mut data_dir_lock = None;
    let mut db_startup: Option<honk_native_api::gateway::PortableDbStartup> = None;
    let mut pending_db_open: Option<std::path::PathBuf> = None;

    let mut cfg = match daemon.store {
        launch::ConfigStoreArg::File => {
            let path_str = launch::config_path_str(&daemon.config_path)?;
            let loaded = honk_config::Config::from_file(path_str).with_context(|| {
                format!("failed to parse config '{}'", daemon.config_path.display())
            })?;
            loaded
                .validate()
                .with_context(|| format!("invalid config '{}'", daemon.config_path.display()))?;
            loaded
        }
        launch::ConfigStoreArg::Db => {
            let data_dir = daemon
                .data_dir
                .clone()
                .unwrap_or_else(honk_config::paths::default_data_dir);
            let db_path = data_dir
                .join(honk_provider::state::STATE_DIR)
                .join(honk_provider::state::DB_FILE);
            if db_path.exists() {
                data_dir_lock = Some(honk_platform::secure_fs::acquire_data_dir_instance_lock(
                    &data_dir,
                    std::time::Duration::ZERO,
                )?);
                let entry = std::fs::canonicalize(&daemon.config_path)
                    .or_else(|_| std::path::absolute(&daemon.config_path))?;
                let mut diags = Vec::new();
                let opened = honk_native_api::gateway::PortableDbStartup::open(
                    &entry,
                    &data_dir,
                    &honk_core::configuration::OperatorConfig,
                    &mut diags,
                )?;
                let loaded = opened.config().clone();
                db_startup = Some(opened);
                loaded
            } else {
                // Fresh DB: load and validate `-c` in memory before touching `data_dir`,
                // acquiring locks, or creating `state/honk.db`.
                let path_str = launch::config_path_str(&daemon.config_path)?;
                let loaded = honk_config::Config::from_file(path_str).with_context(|| {
                    format!("failed to parse config '{}'", daemon.config_path.display())
                })?;
                loaded.validate().with_context(|| {
                    format!("invalid config '{}'", daemon.config_path.display())
                })?;
                pending_db_open = Some(data_dir);
                loaded
            }
        }
    };

    honk_config::inbound::synthesize_cli_tun(&mut cfg, daemon.cli_tun.as_ref()).with_context(
        || {
            format!(
                "CLI --tun conflict with config '{}'",
                daemon.config_path.display()
            )
        },
    )?;
    honk_core::box_runtime::admit_compiled_features(&cfg)?;
    let has_ebpf_runtime = cfg!(all(unix, feature = "ebpf"));
    let backend = launch::decide_backend(
        launch::TargetPlatform::current(),
        cfg.has_ebpf_inbound(),
        daemon.mock_ebpf,
        daemon.explicit_real_args,
        has_ebpf_runtime,
        has_ebpf_runtime,
    )?;
    anyhow::ensure!(
        daemon.outbound.is_none() || !cfg.has_ebpf_inbound(),
        "--outbound is not supported with ebpf inbounds"
    );

    match backend {
        launch::DatapathBackend::Userspace => {
            if let Some(data_dir) = pending_db_open {
                data_dir_lock = Some(honk_platform::secure_fs::acquire_data_dir_instance_lock(
                    &data_dir,
                    std::time::Duration::ZERO,
                )?);
                let entry = std::fs::canonicalize(&daemon.config_path)
                    .or_else(|_| std::path::absolute(&daemon.config_path))?;
                let mut diags = Vec::new();
                let opened = honk_native_api::gateway::PortableDbStartup::open(
                    &entry,
                    &data_dir,
                    &honk_core::configuration::OperatorConfig,
                    &mut diags,
                )?;
                // Re-synthesize CLI TUN onto the DB-opened config in case another
                // process initialized the DB between the check and lock acquisition.
                let mut opened_cfg = opened.config().clone();
                honk_config::inbound::synthesize_cli_tun(&mut opened_cfg, daemon.cli_tun.as_ref())
                    .with_context(|| {
                        format!(
                            "CLI --tun conflict with config '{}'",
                            daemon.config_path.display()
                        )
                    })?;
                honk_core::box_runtime::admit_compiled_features(&opened_cfg)?;
                anyhow::ensure!(
                    !opened_cfg.has_ebpf_inbound(),
                    "configuration db was concurrently initialized with an ebpf inbound; restart honk-box"
                );
                cfg = opened_cfg;
                db_startup = Some(opened);
            }
            let runtime = launch::build_tokio_runtime(true, false)?;
            let result =
                runtime.block_on(run_userspace_daemon(daemon, cfg, data_dir_lock, db_startup));
            launch::log_fatal_result(result)
        }
        launch::DatapathBackend::MockEbpf | launch::DatapathBackend::RealEbpf => {
            #[cfg(all(unix, feature = "ebpf"))]
            {
                drop(db_startup);
                drop(data_dir_lock);
                let runtime = launch::build_tokio_runtime(false, true)?;
                let fut = Box::pin(honk_core::run_with_apis(
                    core_cli,
                    #[cfg(feature = "clash_api")]
                    Some(Box::new(honk_clash_api::gateway::from_launch)),
                    #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
                    Some(Box::new(honk_sing_api::component)),
                    Some(Box::new(
                        honk_native_api::gateway::GatewayNativeApiBridge::new(std::sync::Arc::new(
                            honk_core::configuration::OperatorConfig,
                        )),
                    )),
                ));
                block_on_worker(&runtime, async move {
                    let result = fut.await;
                    launch::log_fatal_result(result)
                })
            }
            #[cfg(not(all(unix, feature = "ebpf")))]
            {
                unreachable!("decide_backend only returns eBPF backends when unix+ebpf is enabled")
            }
        }
    }
}

#[cfg(not(all(unix, feature = "ebpf")))]
#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum ConfigStore {
    File,
    Db,
}

#[cfg(not(all(unix, feature = "ebpf")))]
#[derive(clap::Parser)]
#[command(
    name = "honk-box",
    version,
    about = "honk-box unified client / server / endpoint / TUN runner"
)]
struct DaemonCli {
    /// Path to JSON configuration file (`config.json`).
    #[arg(short, long)]
    config: Option<std::path::PathBuf>,
    /// Append operational logs to this path, overriding `global.log_file`.
    #[arg(long, value_name = "PATH")]
    log_file: Option<std::path::PathBuf>,
    /// Path to an external eBPF object file (rejected on non-eBPF builds).
    #[arg(short = 'b', long)]
    bpf_object: Option<std::path::PathBuf>,
    /// BPF pin root directory (rejected on non-eBPF builds).
    #[arg(long)]
    bpf_pin_root: Option<std::path::PathBuf>,
    /// Run in debug mode with verbose logging.
    #[arg(short, long)]
    debug: bool,
    /// Omit timestamps from console log lines; the log file keeps timestamps.
    #[arg(long)]
    disable_timestamp: bool,
    /// Use mock eBPF backend (no-op on Linux without eBPF inbound; rejected on Windows).
    #[arg(long)]
    mock_ebpf: bool,
    /// Configuration store: the `-c` file tree or `<data-dir>/state/honk.db`.
    #[arg(long, value_enum, default_value = "file")]
    store: ConfigStore,
    /// Runtime data directory override; with `--store db` both must match.
    #[arg(long, value_name = "PATH")]
    data_dir: Option<std::path::PathBuf>,
    /// Override default fallback outbound node name (or `direct`).
    #[arg(long)]
    outbound: Option<String>,
    /// Enable L3 TUN adapter (`honk-tun`).
    #[arg(long)]
    tun: bool,
    /// TUN adapter name.
    #[arg(long, default_value = "honk")]
    tun_name: String,
    /// TUN adapter IPv4 address.
    #[arg(long, default_value = "198.18.0.1")]
    tun_ip: std::net::Ipv4Addr,
    /// DNS resolver IPv4 address when `--tun` is enabled.
    #[arg(long, default_value = "1.1.1.1")]
    tun_dns: std::net::Ipv4Addr,
    /// Install default routes (0.0.0.0/1 and 128.0.0.0/1) onto the TUN adapter.
    #[arg(long)]
    auto_route: bool,
}

#[cfg(feature = "clash_api")]
type UserspaceLogHandle = honk_core::clash_log::ClashLogHandle;
#[cfg(not(feature = "clash_api"))]
type UserspaceLogHandle = ();

fn init_userspace_logging(
    debug: bool,
    disable_timestamp: bool,
    log_file: Option<&std::path::Path>,
) -> anyhow::Result<UserspaceLogHandle> {
    use anyhow::Context as _;
    use tracing_subscriber::prelude::*;

    let default_level = if debug { "debug" } else { "info" };
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(default_level));
    let console = if disable_timestamp {
        tracing_subscriber::fmt::layer()
            .without_time()
            .with_filter(env_filter.clone())
            .boxed()
    } else {
        tracing_subscriber::fmt::layer()
            .with_filter(env_filter.clone())
            .boxed()
    };
    let file_layer = log_file
        .map(|path| -> anyhow::Result<_> {
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .with_context(|| format!("open log file '{}'", path.display()))?;
            Ok(tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(std::sync::Mutex::new(file))
                .with_filter(env_filter))
        })
        .transpose()?;
    let subscriber = tracing_subscriber::registry()
        .with(console)
        .with(file_layer);
    #[cfg(feature = "clash_api")]
    let (subscriber, log_handle) = {
        let (layer, handle) = honk_core::clash_log::layer();
        (subscriber.with(layer), handle)
    };
    subscriber.init();
    #[cfg(feature = "clash_api")]
    {
        Ok(log_handle)
    }
    #[cfg(not(feature = "clash_api"))]
    {
        Ok(())
    }
}

fn install_userspace_bootstrap(
    cfg: &honk_config::Config,
) -> anyhow::Result<Option<honk_transport::bootstrap::BootstrapResolver>> {
    use anyhow::Context as _;

    let resolved = honk_core::install_bootstrap_resolver(cfg)
        .context("failed to install route.default_domain_resolver")?;
    if cfg.routing.default_domain_resolver.is_some() {
        anyhow::ensure!(
            resolved.is_some() && honk_transport::bootstrap::global() == resolved,
            "userspace startup failed to install configured bootstrap resolver"
        );
    }
    Ok(resolved)
}

async fn run_userspace_daemon(
    daemon: DaemonArgs,
    mut cfg: honk_config::Config,
    data_dir_lock: Option<honk_platform::secure_fs::FileLock>,
    mut db_startup: Option<honk_native_api::gateway::PortableDbStartup>,
) -> anyhow::Result<()> {
    use std::sync::Arc;

    use anyhow::Context as _;
    use honk_core::box_runtime::{
        EngineBackgroundComponent, RuntimeAssembly, assemble_box_runtime,
    };
    use honk_core::flow_router::ProcessLookupFn;
    use honk_inbound::InboundRouter;
    use tracing::info;

    use crate::process::lookup_process_name;
    use crate::route::{StartupBypassSnapshot, collect_bypass_server_ips};

    // Unhandled SIGHUP kills the process; one received during start-up waits for the loop below.
    #[cfg(unix)]
    let mut sighup = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup())?;

    let log_file_path = daemon
        .log_file
        .as_deref()
        .map(honk_config::paths::resolve_artifact_path)
        .or_else(|| match cfg.log.output.trim() {
            "" => None,
            path => Some(honk_config::paths::resolve_artifact_path(path)),
        });
    #[cfg(feature = "clash_api")]
    let log_handle = init_userspace_logging(
        daemon.debug,
        daemon.disable_timestamp,
        log_file_path.as_deref(),
    )?;
    #[cfg(not(feature = "clash_api"))]
    init_userspace_logging(
        daemon.debug,
        daemon.disable_timestamp,
        log_file_path.as_deref(),
    )?;

    let effective_data_dir = daemon.data_dir.clone().or_else(|| {
        let d = cfg.runtime().data_dir.trim();
        (!d.is_empty()).then(|| std::path::PathBuf::from(d))
    });
    if let Some(dir) = effective_data_dir.as_deref()
        && let Err(req) = honk_config::paths::set_data_dir(dir)
        && honk_config::paths::data_dir() != req.as_path()
    {
        anyhow::bail!(
            "runtime data directory is already {}; cannot switch to {}",
            honk_config::paths::data_dir().display(),
            req.display()
        );
    }

    let (_data_dir_lock, instance_locked) = if let Some(lock) = data_dir_lock {
        (Some(lock), true)
    } else if let Some(dir) = effective_data_dir.as_deref() {
        match honk_platform::secure_fs::acquire_data_dir_instance_lock(
            dir,
            std::time::Duration::ZERO,
        ) {
            Ok(lock) => (Some(lock), true),
            Err(error)
                if error.downcast_ref::<honk_platform::secure_fs::SecureFsError>()
                    == Some(&honk_platform::secure_fs::SecureFsError::WouldBlock) =>
            {
                anyhow::bail!("{error:#}");
            }
            Err(error) => {
                tracing::warn!(
                    error = format_args!("{error:#}"),
                    "failed to acquire userspace instance lock; continuing without persistence"
                );
                (None, false)
            }
        }
    } else {
        (None, false)
    };
    if let Some(db) = db_startup.as_mut() {
        db.record()?;
    }

    honk_core::install_roots(&cfg)?;
    let _namespaces = honk_transport::netns::install(&cfg.network_namespaces)?;
    install_userspace_bootstrap(&cfg)?;
    honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut cfg)
        .await
        .context("failed to prepare remote rule_sets")?;

    let has_tun = cfg
        .inbounds
        .iter()
        .any(|i| i.kind() == honk_config::inbound::InboundType::Tun);
    #[cfg(windows)]
    if has_tun {
        let dll = crate::dll::resolve_wintun_dll_path()?;
        info!(dll = %dll.display(), "using wintun.dll");
        honk_tun::wintun::set_path(dll);
        #[cfg(target_arch = "x86_64")]
        honk_tun::bridge::set_driver(crate::dll::open_windivert);
    }
    let _iface_watch_task = if has_tun {
        let excluded_ifaces =
            honk_config::inbound::effective_tun_excluded_ifaces(&cfg, cfg!(windows));
        honk_platform::network::set_default_interface_probe({
            let excluded = excluded_ifaces.clone();
            move || honk_platform::detect_default_interface(&excluded)
        });
        let iface_monitor = honk_platform::DefaultInterfaceMonitor::start(
            excluded_ifaces,
            std::time::Duration::from_secs(2),
        );
        if let Some(iface) = iface_monitor.current() {
            honk_transport::util::set_wan_device(Some(&iface.name));
        }
        let mut iface_rx = iface_monitor.subscribe();
        Some(tokio::spawn(async move {
            while iface_rx.changed().await.is_ok() {
                let name = iface_rx.borrow().as_ref().map(|i| i.name.clone());
                honk_transport::util::set_wan_device(name.as_deref());
            }
        }))
    } else {
        None
    };

    let native_observation = cfg.experimental.native_api.enabled.then(|| {
        Arc::new(honk_native_api::gateway::NativeObservation::new_portable(
            &cfg,
        ))
    });
    let core = honk_core::engine::EngineCore::build_with_observation(
        &cfg,
        daemon.outbound.as_deref(),
        // Only Windows has a lookup; elsewhere it always returns nothing.
        cfg!(windows).then(|| Arc::new(lookup_process_name) as ProcessLookupFn),
        None,
        instance_locked,
        daemon.config_path.parent(),
        native_observation
            .as_ref()
            .map(|obs| obs.core_observation()),
    )?;
    core.set_os_resolver(daemon.tun.then_some(daemon.tun_dns.into()));
    core.publish_mode();
    let router: Arc<dyn InboundRouter> = core.flow_router();

    let mut box_rt = assemble_box_runtime(
        &cfg,
        RuntimeAssembly {
            core: Arc::clone(&core),
            inbound_router: Arc::clone(&router),
            ebpf_factory: None,
            background: EngineBackgroundComponent::new(Arc::clone(&core)),
        },
    )?;
    #[cfg(feature = "clash_api")]
    let _clash_reload_task = {
        let (reload_requester, mut reload_rx) = honk_core::configuration::ReloadRequester::new(
            daemon.own_config.then(|| daemon.config_path.clone()),
        );
        if let Some(clash_api) = honk_clash_api::gateway::GatewayClashApiComponent::from_engine(
            &cfg,
            Arc::clone(&core),
            reload_requester,
            log_handle,
        )? {
            box_rt.register_component(Arc::new(clash_api));
            let reload_core = Arc::clone(&core);
            let reload_path = daemon.config_path.clone();
            let reload_cli_tun = daemon.cli_tun.clone();
            Some(tokio::spawn(async move {
                while let Some(answer) = reload_rx.recv().await {
                    let outcome = async {
                        let new_cfg = match honk_core::configuration::load_and_prepare_file_reload(
                            &reload_path,
                            reload_cli_tun.as_ref(),
                            true,
                        )
                        .await
                        {
                            Ok(cfg) => cfg,
                            Err(err) => {
                                tracing::warn!(error = %err, "Clash reload rejected");
                                return Err(honk_core::configuration::ActivationFailure::Rejected);
                            }
                        };
                        match reload_core.reload_config(new_cfg, Vec::new()).await {
                            Ok(honk_adapter::ReloadOutcome::CommittedDegraded { generation }) => {
                                Err(honk_core::configuration::ActivationFailure::Degraded(
                                    generation,
                                ))
                            }
                            Ok(other) => Ok(other),
                            Err(_) => Err(honk_core::configuration::ActivationFailure::Rejected),
                        }
                    }
                    .await;
                    let _ = answer.send(outcome);
                }
            }))
        } else {
            None
        }
    };
    #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
    if let Some(v2ray_api) = honk_sing_api::component(&cfg, Arc::clone(&core))? {
        box_rt.register_component(v2ray_api);
    }
    #[cfg(unix)]
    let mut native_reload = None;
    if let Some(obs) = native_observation
        && let Some(native_api) = honk_native_api::gateway::UnifiedNativeApiComponent::from_engine(
            &cfg,
            &daemon.config_path,
            daemon.own_config,
            Arc::clone(&core),
            Arc::new(honk_core::configuration::OperatorConfig),
            obs,
            None,
            honk_core::native_bridge::EngineLevel::default(),
        )?
    {
        let native_api = match db_startup {
            Some(db) => native_api.with_db(db),
            None => native_api,
        };
        let native_api = Arc::new(native_api.with_cli_tun(daemon.cli_tun.clone()));
        #[cfg(unix)]
        {
            native_reload = Some(Arc::clone(&native_api));
        }
        box_rt.register_component(native_api);
    }
    let bypass_snapshot = StartupBypassSnapshot::new();
    if daemon.tun && daemon.auto_route {
        let bypass_ips = bypass_snapshot
            .get_or_collect(|| collect_bypass_server_ips(&cfg))
            .await
            .to_vec();
        honk_inbound::tun::set_startup_bypass_ips(bypass_ips);
    }
    let box_rt = Arc::new(box_rt);
    // The control APIs accept reloads before `start` returns.
    core.attach_box_runtime(&box_rt);
    box_rt.start().await?;
    purge_allocator_pages();

    #[cfg(unix)]
    let (mut sigint, mut sigterm) = (
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?,
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?,
    );

    info!(
        inbounds = cfg.inbounds.len(),
        endpoints = cfg.endpoints.len(),
        tun = daemon.tun,
        "honk-box unified BoxRuntime started; press Ctrl-C to stop"
    );
    #[cfg(unix)]
    {
        loop {
            tokio::select! {
                _ = sigint.recv() => break,
                _ = sigterm.recv() => break,
                _ = sighup.recv() => {
                    if let Some(native_api) = &native_reload {
                        if !native_api.request_sighup() {
                            tracing::warn!("SIGHUP reload refused: the configuration service is unavailable or busy");
                        }
                        continue;
                    }
                    if daemon.store == launch::ConfigStoreArg::Db {
                        tracing::warn!("SIGHUP reload refused: the configuration db needs the native API");
                        continue;
                    }
                    match honk_core::configuration::load_and_prepare_file_reload(
                        &daemon.config_path,
                        daemon.cli_tun.as_ref(),
                        false,
                    )
                    .await
                    {
                        Ok(new_cfg) => match core.reload_config(new_cfg, Vec::new()).await {
                            Ok(outcome) if outcome.accepted() => {
                                purge_allocator_pages();
                                info!(
                                    config = %daemon.config_path.display(),
                                    "SIGHUP configuration reloaded"
                                );
                            }
                            Ok(_) => {
                                tracing::warn!("SIGHUP reload rejected; keeping active config")
                            }
                            Err(err) => {
                                tracing::warn!(error = %err, "SIGHUP reload rejected; keeping active config")
                            }
                        },
                        Err(err) => tracing::warn!(error = %err, "SIGHUP reload rejected"),
                    }
                }
            }
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await?;
    info!("Shutting down honk-box...");

    if let Err(error) = box_rt.close().await {
        tracing::warn!(%error, "shutdown was incomplete");
    }
    Ok(())
}

#[cfg(test)]
mod runtime_tests {
    use crate::launch::parse_worker_threads;

    #[test]
    fn worker_threads_respects_override_and_platform_default() {
        assert_eq!(parse_worker_threads(Some("4")), Some(4));
        assert_eq!(parse_worker_threads(Some("1")), Some(1));
        assert_eq!(parse_worker_threads(None), None);
        assert_eq!(parse_worker_threads(Some("0")), None);
        assert_eq!(parse_worker_threads(Some("bad")), None);
    }

    #[test]
    fn top_level_future_runs_on_a_runtime_worker() {
        let caller = std::thread::current().id();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();

        let worker = runtime
            .block_on(runtime.spawn(async { Ok::<_, anyhow::Error>(std::thread::current().id()) }))
            .unwrap()
            .unwrap();

        assert_ne!(caller, worker);
    }

    #[test]
    fn explicit_runtime_keeps_time_and_io_enabled() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();

        runtime.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let client = tokio::spawn(async move { tokio::net::TcpStream::connect(address).await });
            let (_, peer) = listener.accept().await.unwrap();
            assert_eq!(peer.ip(), address.ip());
            client.await.unwrap().unwrap();
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        });
    }

    #[test]
    fn userspace_startup_installs_global_bootstrap_resolver_from_tag_and_literal() {
        struct ResetGlobal;
        impl Drop for ResetGlobal {
            fn drop(&mut self) {
                honk_transport::bootstrap::set_global(None);
            }
        }
        let _reset = ResetGlobal;
        honk_transport::bootstrap::set_global(None);

        let tag_cfg = honk_config::Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [{ "type": "udp", "tag": "bootstrap", "server": "223.5.5.5", "server_port": 53 }]
                },
                "route": { "default_domain_resolver": "bootstrap" }
            }"#,
        )
        .unwrap();
        let installed = super::install_userspace_bootstrap(&tag_cfg)
            .unwrap()
            .expect("tag bootstrap must install resolver");
        assert_eq!(installed.server(), "223.5.5.5:53".parse().unwrap());
        assert!(!installed.uses_tcp());
        assert_eq!(honk_transport::bootstrap::global(), Some(installed));

        let ipv6_cfg = honk_config::Config::from_json_str(
            r#"{ "route": { "default_domain_resolver": "tcp://[2001:4860:4860::8888]:5353" } }"#,
        )
        .unwrap();
        let installed_v6 = super::install_userspace_bootstrap(&ipv6_cfg)
            .unwrap()
            .expect("IPv6 TCP literal must install resolver");
        assert_eq!(
            installed_v6.server(),
            "[2001:4860:4860::8888]:5353".parse().unwrap()
        );
        assert!(installed_v6.uses_tcp());
        assert_eq!(honk_transport::bootstrap::global(), Some(installed_v6));

        let bad_cfg = honk_config::Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [{ "type": "udp", "tag": "host-only", "server": "dns.alidns.com" }]
                },
                "route": { "default_domain_resolver": "host-only" }
            }"#,
        )
        .unwrap();
        assert!(super::install_userspace_bootstrap(&bad_cfg).is_err());
        assert_eq!(honk_transport::bootstrap::global(), Some(installed_v6));
    }
}
