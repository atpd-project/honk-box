#![recursion_limit = "256"]

//! Unified `honk-box` cross-platform CLI entrypoint.

#[cfg(all(feature = "ebpf", not(any(target_os = "linux", target_os = "android"))))]
compile_error!(
    "feature 'ebpf' is not supported on this target (supported: linux, android); remove --features ebpf or build for linux/android"
);

mod cli;
#[cfg(all(not(all(unix, feature = "ebpf")), any(windows, test)))]
mod dll;
mod launch;
#[cfg(not(all(unix, feature = "ebpf")))]
mod process;
#[cfg(not(all(unix, feature = "ebpf")))]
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

#[cfg(all(unix, feature = "ebpf"))]
fn run_daemon(args: Vec<String>, own_config: bool) -> anyhow::Result<()> {
    use clap::Parser as _;

    launch::validate_raw_daemon_args(&args, launch::TargetPlatform::current())?;
    honk_core::configure_process_environment();
    honk_core::register_allocator_purge(purge_allocator_pages);
    #[cfg(all(feature = "jemalloc", target_os = "linux"))]
    disable_transparent_huge_pages()?;

    let mut cli = honk_core::Cli::parse_from(args);
    cli.merged_config = !own_config;
    let runtime = launch::build_tokio_runtime(false, true)?;
    block_on_worker(&runtime, async move {
        if cli.command.is_some() {
            #[cfg(feature = "native_api")]
            let bridge = honk_native_api::gateway::GatewayNativeApiBridge::new();
            return honk_core::handle_clash_command_with_native(
                &cli,
                #[cfg(feature = "native_api")]
                Some(&bridge),
            )
            .await;
        }
        let result = honk_core::run_with_apis(
            cli,
            #[cfg(feature = "clash_api")]
            Some(Box::new(honk_clash_api::gateway::from_launch)),
            #[cfg(feature = "native_api")]
            Some(Box::new(
                honk_native_api::gateway::GatewayNativeApiBridge::new(),
            )),
        )
        .await;
        launch::log_fatal_result(result)
    })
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

#[cfg(all(not(all(unix, feature = "ebpf")), feature = "clash_api"))]
type UserspaceLogHandle = honk_core::clash_log::ClashLogHandle;
#[cfg(all(not(all(unix, feature = "ebpf")), not(feature = "clash_api")))]
type UserspaceLogHandle = ();

#[cfg(not(all(unix, feature = "ebpf")))]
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

#[cfg(not(all(unix, feature = "ebpf")))]
fn run_daemon(args: Vec<String>, own_config: bool) -> anyhow::Result<()> {
    use clap::Parser as _;

    launch::validate_raw_daemon_args(&args, launch::TargetPlatform::current())?;
    honk_platform::configure_process_environment();
    let _timer_resolution = honk_platform::enable_high_resolution_timer();
    #[cfg(all(feature = "jemalloc", target_os = "linux"))]
    disable_transparent_huge_pages()?;

    let cli = DaemonCli::parse_from(args);
    let runtime = launch::build_tokio_runtime(true, false)?;
    let result = runtime.block_on(run_userspace_daemon(cli, own_config));
    launch::log_fatal_result(result)
}

#[cfg(not(all(unix, feature = "ebpf")))]
async fn run_userspace_daemon(
    cli: DaemonCli,
    #[cfg_attr(not(feature = "native_api"), allow(unused_variables))] own_config: bool,
) -> anyhow::Result<()> {
    use std::sync::Arc;

    use anyhow::Context as _;
    use honk_core::box_runtime::{
        BoxRuntime, EndpointComponent, EngineBackgroundComponent, InboundComponent,
    };
    use honk_core::userspace::{ProcessLookupFn, UserspaceRouter};
    use honk_inbound::InboundRouter;
    use tracing::info;

    use crate::process::lookup_process_name;
    use crate::route::{StartupBypassSnapshot, collect_bypass_server_ips};

    let config_path = match cli.config {
        Some(path) => path,
        None if launch::TargetPlatform::current() == launch::TargetPlatform::Unix
            && cli.store == ConfigStore::File =>
        {
            std::path::PathBuf::from("/etc/honk/config.json")
        }
        None => anyhow::bail!("explicit -c/--config <file> is required"),
    };
    let cli_tun = cli.tun.then(|| honk_config::inbound::CliTunOptions {
        name: cli.tun_name.clone(),
        ip: cli.tun_ip,
        auto_route: cli.auto_route,
    });
    #[cfg_attr(not(feature = "native_api"), allow(unused_mut))]
    let mut data_dir_lock = None;
    #[cfg(feature = "native_api")]
    let mut db_startup: Option<honk_native_api::gateway::PortableDbStartup> = None;

    let mut cfg = match cli.store {
        ConfigStore::File => {
            let path_str = launch::config_path_str(&config_path)?;
            honk_config::Config::from_file(path_str)
                .with_context(|| format!("failed to parse config '{}'", config_path.display()))?
        }
        #[cfg(feature = "native_api")]
        ConfigStore::Db => {
            let data_dir = cli
                .data_dir
                .clone()
                .unwrap_or_else(honk_config::paths::default_data_dir);
            data_dir_lock = Some(honk_platform::secure_fs::acquire_data_dir_instance_lock(
                &data_dir,
                std::time::Duration::ZERO,
            )?);
            let entry = std::fs::canonicalize(&config_path)
                .or_else(|_| std::path::absolute(&config_path))?;
            let mut diags = Vec::new();
            let opened =
                honk_native_api::gateway::PortableDbStartup::open(&entry, &data_dir, &mut diags)?;
            let loaded = opened.config().clone();
            db_startup = Some(opened);
            loaded
        }
        #[cfg(not(feature = "native_api"))]
        ConfigStore::Db => anyhow::bail!("--store db needs the native-api feature"),
    };
    honk_config::inbound::synthesize_cli_tun(&mut cfg, cli_tun.as_ref())
        .with_context(|| format!("CLI --tun conflict with config '{}'", config_path.display()))?;
    let explicit_real_args = cli.bpf_object.is_some() || cli.bpf_pin_root.is_some();
    let _backend = launch::decide_backend(
        launch::TargetPlatform::current(),
        cfg.has_ebpf_inbound(),
        cli.mock_ebpf,
        explicit_real_args,
        false,
        false,
    )?;

    let log_file_path = cli
        .log_file
        .as_deref()
        .map(honk_config::paths::resolve_artifact_path)
        .or_else(|| match cfg.log.output.trim() {
            "" => None,
            path => Some(honk_config::paths::resolve_artifact_path(path)),
        });
    #[cfg(feature = "clash_api")]
    let log_handle =
        init_userspace_logging(cli.debug, cli.disable_timestamp, log_file_path.as_deref())?;
    #[cfg(not(feature = "clash_api"))]
    init_userspace_logging(cli.debug, cli.disable_timestamp, log_file_path.as_deref())?;

    let effective_data_dir = cli.data_dir.clone().or_else(|| {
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
    #[cfg(feature = "native_api")]
    if let Some(db) = db_startup.as_mut() {
        db.record()?;
    }

    honk_core::install_roots(&cfg)?;
    let _namespaces = honk_transport::netns::install(&cfg.network_namespaces)?;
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
            honk_core::userspace::set_wan_device(Some(&iface.name));
        }
        let mut iface_rx = iface_monitor.subscribe();
        Some(tokio::spawn(async move {
            while iface_rx.changed().await.is_ok() {
                let name = iface_rx.borrow().as_ref().map(|i| i.name.clone());
                honk_core::userspace::set_wan_device(name.as_deref());
            }
        }))
    } else {
        None
    };

    honk_core::box_runtime::admit_protocol_features(&cfg)?;
    #[cfg(feature = "native_api")]
    let native_observation = cfg.experimental.native_api.enabled.then(|| {
        Arc::new(honk_native_api::gateway::NativeObservation::new_portable(
            &cfg,
        ))
    });
    #[cfg(feature = "native_api")]
    let userspace = Arc::new(
        UserspaceRouter::from_config_with_observation(
            &cfg,
            cli.outbound.as_deref(),
            // Only Windows has a lookup; elsewhere it always returns nothing.
            cfg!(windows).then(|| Arc::new(lookup_process_name) as ProcessLookupFn),
            instance_locked,
            config_path.parent(),
            native_observation
                .as_ref()
                .map(|obs| obs.core_observation()),
        )?
        .with_os_resolver(cli.tun.then_some(cli.tun_dns.into())),
    );
    #[cfg(not(feature = "native_api"))]
    let userspace = Arc::new(
        UserspaceRouter::from_config_with_options(
            &cfg,
            cli.outbound.as_deref(),
            // Only Windows has a lookup; elsewhere it always returns nothing.
            cfg!(windows).then(|| Arc::new(lookup_process_name) as ProcessLookupFn),
            instance_locked,
            config_path.parent(),
        )?
        .with_os_resolver(cli.tun.then_some(cli.tun_dns.into())),
    );
    userspace.publish_mode();
    let router: Arc<dyn InboundRouter> = Arc::clone(&userspace) as _;
    let core = Arc::clone(userspace.engine());

    let mut box_rt = BoxRuntime::from_config(&cfg)?;
    // [0] Before subscriptions and listeners whose TLS depends on system time.
    if let Some(ntp) = &cfg.ntp {
        let userspace = Arc::clone(&userspace);
        box_rt.register_component(Arc::new(honk_core::ntp::NtpComponent::new(
            ntp.clone(),
            move || userspace.shared_outbounds(),
        )));
    }
    // [1] Reject explicit eBPF inbound on non-eBPF/userspace builds; omit otherwise (S5).
    if cfg.has_ebpf_inbound() {
        box_rt.register_component(Arc::new(honk_core::box_runtime::EbpfInboundStub));
    }
    // [2] Inbounds (registered unconditionally so reloads can add listeners).
    let userspace_inbounds: Vec<_> = cfg
        .inbounds
        .iter()
        .filter(|i| i.kind() != honk_config::inbound::InboundType::Ebpf)
        .cloned()
        .collect();
    box_rt.register_component(Arc::new(
        InboundComponent::new(userspace_inbounds, Arc::clone(&router))
            .with_certificate_providers(cfg.certificate_providers.clone()),
    ));
    // [3] Tailscale stays at PostStart (N8).
    #[cfg(feature = "tailscale")]
    if cfg.has_tailscales() {
        box_rt.register_component(Arc::new(honk_core::box_runtime::TailscaleComponent::new(
            Arc::clone(&core),
        )));
    }
    // [4] Endpoints sharing EngineCore's live manager slot.
    box_rt.register_component(Arc::new(
        EndpointComponent::with_shared_manager(
            Arc::clone(core.endpoints_handle()),
            Arc::clone(&router),
        )
        .with_update_hook({
            let core = Arc::clone(&core);
            Arc::new(move |mgr| core.publish_endpoints_view(mgr))
        }),
    ));
    // [5] Cache init, health checks, and subscription supervisor.
    box_rt.register_component(Arc::new(EngineBackgroundComponent::new(Arc::clone(&core))));
    #[cfg(feature = "clash_api")]
    let _clash_reload_task = {
        let (reload_requester, mut reload_rx) =
            honk_core::configuration::ReloadRequester::new(own_config.then(|| config_path.clone()));
        if let Some(clash_api) = honk_clash_api::gateway::GatewayClashApiComponent::from_engine(
            &cfg,
            Arc::clone(&core),
            reload_requester,
            log_handle,
        )? {
            box_rt.register_component(Arc::new(clash_api));
            let reload_core = Arc::clone(&core);
            let reload_path = config_path.clone();
            let reload_cli_tun = cli_tun.clone();
            Some(tokio::spawn(async move {
                while let Some(answer) = reload_rx.recv().await {
                    let outcome = async {
                        let raw = std::fs::read_to_string(&reload_path)
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
                        honk_adapter::refuse_placeholder(&raw)
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
                        let reload_path_str = launch::config_path_str(&reload_path)
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
                        let mut new_cfg = honk_config::Config::from_file(reload_path_str)
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
                        if let Err(err) = honk_config::inbound::synthesize_cli_tun(
                            &mut new_cfg,
                            reload_cli_tun.as_ref(),
                        ) {
                            tracing::warn!(
                                error = %err,
                                "Clash reload rejected: CLI TUN synthesis conflict"
                            );
                            return Err(honk_core::configuration::ActivationFailure::Rejected);
                        }
                        honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut new_cfg)
                            .await
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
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
    #[cfg(not(feature = "clash_api"))]
    anyhow::ensure!(
        cfg.experimental
            .clash_api
            .external_controller
            .trim()
            .is_empty(),
        "experimental.clash_api.external_controller is configured, but this build was compiled without the clash-api feature"
    );
    #[cfg(all(feature = "v2ray_api", not(feature = "clash_api")))]
    if let Some(v2ray_api) = honk_clash_api::v2ray_api_component(&cfg, Arc::clone(&core))? {
        box_rt.register_component(v2ray_api);
    }
    #[cfg(not(feature = "v2ray_api"))]
    anyhow::ensure!(
        cfg.api_services().next().is_none(),
        "v2ray_api is not included in this build, rebuild with --features v2ray_api"
    );
    #[cfg(feature = "native_api")]
    if let Some(obs) = native_observation
        && let Some(native_api) = honk_native_api::gateway::UnifiedNativeApiComponent::from_engine(
            &cfg,
            &config_path,
            own_config,
            Arc::clone(&core),
            obs,
            None,
            honk_core::native_bridge::EngineLevel::default(),
        )?
    {
        let native_api = match db_startup {
            Some(db) => native_api.with_db(db),
            None => native_api,
        };
        box_rt.register_component(Arc::new(native_api.with_cli_tun(cli_tun.clone())));
    }
    #[cfg(not(feature = "native_api"))]
    anyhow::ensure!(
        !cfg.experimental.native_api.enabled,
        "experimental.native_api.enabled is true, but this build was compiled without the native-api feature"
    );
    let bypass_snapshot = StartupBypassSnapshot::new();
    if cli.tun && cli.auto_route {
        let bypass_ips = bypass_snapshot
            .get_or_collect(|| collect_bypass_server_ips(&cfg))
            .await
            .to_vec();
        honk_inbound::tun::set_startup_bypass_ips(bypass_ips);
    }
    let box_rt = Arc::new(box_rt);
    box_rt.start().await?;
    core.attach_box_runtime(&box_rt);
    purge_allocator_pages();

    info!(
        inbounds = cfg.inbounds.len(),
        endpoints = cfg.endpoints.len(),
        tun = cli.tun,
        "honk-box unified BoxRuntime started; press Ctrl-C to stop"
    );
    #[cfg(unix)]
    {
        let mut sighup = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup())?;
        let mut sigterm =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
                _ = sigterm.recv() => break,
                _ = sighup.recv() => {
                    let Ok(path_str) = launch::config_path_str(&config_path) else {
                        tracing::warn!(
                            path = %config_path.display(),
                            "SIGHUP reload: config path is not valid UTF-8"
                        );
                        continue;
                    };
                    match honk_config::Config::from_file(path_str) {
                        Ok(mut new_cfg) => {
                            if let Err(err) = honk_config::inbound::synthesize_cli_tun(
                                &mut new_cfg,
                                cli_tun.as_ref(),
                            ) {
                                tracing::warn!(error = %err, "SIGHUP reload rejected: CLI TUN synthesis conflict");
                                continue;
                            }
                            if let Err(err) = honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut new_cfg).await {
                                tracing::warn!(error = %err, "SIGHUP reload: failed to prepare remote rule_sets");
                                continue;
                            }
                            match userspace.reload(&new_cfg).await {
                                Ok(()) => {
                                    purge_allocator_pages();
                                    info!(config = %config_path.display(), "SIGHUP configuration reloaded");
                                }
                                Err(err) => tracing::warn!(error = %err, "SIGHUP reload rejected; keeping active config"),
                            }
                        }
                        Err(err) => tracing::warn!(error = %err, "SIGHUP reload: failed to parse config"),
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
}
