//! Unified `honk-box` daemon entrypoint.
//!
//! Merges the former gateway and userspace entrypoints into one `Cli`
//! schema and one `run_with_args` entrypoint governed by the 9-row backend
//! selection matrix in [`crate::launch::select_backend`].

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context as _;
use clap::Parser;
use honk_core::box_runtime::{
    BoxRuntime, EndpointComponent, EngineBackgroundComponent, InboundComponent,
};
use honk_core::userspace::{ProcessLookupFn, UserspaceRouter};
use honk_inbound::InboundRouter;
use tracing::info;
use tracing_subscriber::prelude::*;

use crate::launch::{BackendKind, BackendRequest, ConfigStoreArg, TargetPlatform};
use crate::process::lookup_process_name;
use crate::route::{StartupBypassSnapshot, collect_bypass_server_ips};

#[cfg(not(all(unix, feature = "core")))]
#[derive(clap::Subcommand, Debug)]
enum UnsupportedEngineCommand {
    /// Check Android kernel prerequisites without attaching a datapath
    AndroidCheck {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Set clash mode (rule / global / direct)
    Mode {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Set selector group proxy choice
    Proxy {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Test per-node TCP connect latency
    Delay {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Ask the running instance to reload its configured file
    Reload {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Read the configuration db
    Config {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Manage the password-mode administrator
    Admin {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Run the built-in MCP stdio server
    Mcp {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
}

#[cfg(not(all(unix, feature = "core")))]
impl UnsupportedEngineCommand {
    fn name(&self) -> &'static str {
        match self {
            Self::AndroidCheck { .. } => "android-check",
            Self::Mode { .. } => "mode",
            Self::Proxy { .. } => "proxy",
            Self::Delay { .. } => "delay",
            Self::Reload { .. } => "reload",
            Self::Config { .. } => "config",
            Self::Admin { .. } => "admin",
            Self::Mcp { .. } => "mcp",
        }
    }
}

#[cfg(any(not(all(unix, feature = "core")), test))]
fn unsupported_subcommand_error(name: &str, platform: TargetPlatform) -> String {
    match platform {
        TargetPlatform::Windows => {
            format!("engine subcommand '{name}' is not supported on Windows")
        }
        TargetPlatform::Unix => {
            format!("engine subcommand '{name}' requires building honk-box with the 'core' feature")
        }
    }
}

#[cfg(any(not(all(unix, feature = "core", feature = "native_api")), test))]
fn store_db_unsupported_error(
    platform: TargetPlatform,
    has_core: bool,
    has_native_api: bool,
) -> Option<String> {
    match (platform, has_core, has_native_api) {
        (TargetPlatform::Windows, _, _) => {
            Some("--store db is not yet supported on Windows".to_owned())
        }
        (TargetPlatform::Unix, false, _) => Some(
            "--store db requires building honk-box with the 'core' and 'native_api' features"
                .to_owned(),
        ),
        (TargetPlatform::Unix, true, false) => {
            Some("--store db requires building honk-box with the 'native_api' feature".to_owned())
        }
        (TargetPlatform::Unix, true, true) => None,
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "honk-box",
    author,
    version = honk_core::VERSION,
    about = "honk-box unified client / server / endpoint / TUN / eBPF gateway runner",
    disable_version_flag = true
)]
#[command(arg(
    clap::Arg::new("version")
        .short('v')
        .short_alias('V')
        .long("version")
        .action(clap::ArgAction::Version)
        .help("Print version")
))]
struct Cli {
    #[cfg(all(unix, feature = "core"))]
    #[command(subcommand)]
    command: Option<honk_core::ClashCommand>,

    #[cfg(not(all(unix, feature = "core")))]
    #[command(subcommand)]
    command: Option<UnsupportedEngineCommand>,

    /// Path to JSON configuration file (`config.json`).
    #[arg(short, long, default_value = "/etc/honk/config.json")]
    config: PathBuf,

    /// Override default fallback outbound node name (or `direct`).
    #[arg(long)]
    outbound: Option<String>,

    /// Enable L3 TUN adapter (`honk-tun`; requires root/CAP_NET_ADMIN on Linux or Administrator privileges on Windows).
    #[arg(long)]
    tun: bool,

    /// TUN adapter name.
    #[arg(long, default_value = "honk")]
    tun_name: String,

    /// TUN adapter IPv4 address.
    #[arg(long, default_value = "198.18.0.1")]
    tun_ip: Ipv4Addr,

    /// DNS server IPv4 address assigned to the TUN adapter.
    #[arg(long, default_value = "1.1.1.1")]
    tun_dns: Ipv4Addr,

    /// Install default routes (0.0.0.0/1 and 128.0.0.0/1) onto the TUN adapter.
    #[arg(long)]
    auto_route: bool,

    /// Append operational logs to this path, overriding `global.log_file`.
    #[arg(long, value_name = "PATH")]
    log_file: Option<PathBuf>,

    /// Path to an external eBPF object file (for real eBPF backend).
    /// If omitted, the built-in object file is used.
    #[arg(short = 'b', long)]
    bpf_object: Option<PathBuf>,

    /// BPF pin root directory (defaults to `/sys/fs/bpf` only on the real-eBPF branch).
    #[arg(long)]
    bpf_pin_root: Option<PathBuf>,

    /// Run in debug mode with verbose logging.
    #[arg(short, long)]
    debug: bool,

    /// Omit timestamps from console log lines. The log file keeps its timestamps.
    #[arg(long)]
    disable_timestamp: bool,

    /// Use mock eBPF backend when an `ebpf` inbound is configured (no-op otherwise on Unix).
    #[arg(long)]
    mock_ebpf: bool,

    /// Where the administered configuration lives: the `-c` file tree, or the
    /// revisions in `<data-dir>/state/honk.db`.
    #[arg(long, value_enum, default_value = "file")]
    store: ConfigStoreArg,

    /// Runtime data directory, instead of the configured one; with `--store db` both must be equal.
    #[arg(long, value_name = "PATH", global = true)]
    data_dir: Option<PathBuf>,
}

impl Cli {
    fn explicit_real_flags(&self) -> bool {
        self.bpf_object.is_some() || self.bpf_pin_root.is_some()
    }

    #[cfg(all(unix, feature = "core"))]
    fn has_userspace_only_cli_flags(&self) -> bool {
        self.tun || self.auto_route || self.outbound.is_some()
    }

    fn cli_tun_options(&self) -> Option<honk_config::inbound::CliTunOptions> {
        self.tun.then(|| honk_config::inbound::CliTunOptions {
            name: self.tun_name.clone(),
            ip: self.tun_ip,
            auto_route: self.auto_route,
        })
    }
}

/// Keep the gateway's RSS high-water mark accountable at base-page granularity.
#[cfg(all(unix, feature = "core", feature = "jemalloc", target_os = "linux"))]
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

#[cfg(any(all(unix, feature = "core"), test))]
fn block_on_worker<F, T>(runtime: &tokio::runtime::Runtime, future: F) -> anyhow::Result<T>
where
    F: std::future::Future<Output = anyhow::Result<T>> + Send + 'static,
    T: Send + 'static,
{
    runtime.block_on(runtime.spawn(future))?
}

#[cfg(all(unix, feature = "core"))]
fn into_core_cli(cli: Cli, own_config: bool, userspace_only: bool) -> honk_core::Cli {
    honk_core::Cli {
        command: cli.command,
        config: cli.config,
        log_file: cli.log_file,
        bpf_object: cli.bpf_object,
        bpf_pin_root: cli.bpf_pin_root,
        debug: cli.debug,
        disable_timestamp: cli.disable_timestamp,
        mock_ebpf: cli.mock_ebpf,
        store: match cli.store {
            ConfigStoreArg::File => honk_core::ConfigStore::File,
            ConfigStoreArg::Db => honk_core::ConfigStore::Db,
        },
        userspace_only,
        merged_config: !own_config,
        data_dir: cli
            .data_dir
            .unwrap_or_else(|| PathBuf::from(honk_config::paths::DEFAULT_DATA_DIR)),
    }
}

#[cfg(all(unix, feature = "core"))]
fn prepare_core_process() -> anyhow::Result<()> {
    honk_core::configure_process_environment();
    honk_core::register_allocator_purge(crate::purge_allocator_pages);
    #[cfg(all(feature = "jemalloc", target_os = "linux"))]
    disable_transparent_huge_pages()?;
    Ok(())
}

#[cfg(all(unix, feature = "core"))]
async fn run_core_gateway(core_cli: honk_core::Cli) -> anyhow::Result<()> {
    let result = honk_core::run_with_apis(
        core_cli,
        #[cfg(feature = "clash_api")]
        Some(Box::new(honk_clash_api::gateway::from_launch)),
        #[cfg(feature = "native_api")]
        Some(Box::new(
            honk_native_api::gateway::GatewayNativeApiBridge::new(),
        )),
    )
    .await;
    crate::launch::log_fatal_result(result)
}

#[cfg(all(unix, feature = "core"))]
async fn run_engine_subcommand(core_cli: honk_core::Cli) -> anyhow::Result<()> {
    #[cfg(feature = "native_api")]
    let bridge = honk_native_api::gateway::GatewayNativeApiBridge::new();
    honk_core::handle_clash_command_with_native(
        &core_cli,
        #[cfg(feature = "native_api")]
        Some(&bridge),
    )
    .await
}

#[cfg(all(unix, feature = "core"))]
fn load_file_config_admitted(
    path: &Path,
) -> Result<honk_config::Config, honk_config::error::DetailedConfigError> {
    let mut diagnostics = Vec::new();
    #[cfg(feature = "native_api")]
    {
        honk_core::load_operator_config_captured(path, &mut diagnostics).map(|(cfg, _)| cfg)
    }
    #[cfg(not(feature = "native_api"))]
    {
        let path_str = path.to_str().unwrap_or("");
        honk_core::load_operator_config(path_str, &mut diagnostics)
    }
}

#[cfg(all(unix, feature = "core"))]
fn materialize_pipe_config(path: &Path) -> anyhow::Result<Option<crate::cli::MergedConfig>> {
    let is_non_regular = std::fs::metadata(path).is_ok_and(|f| !f.is_file());
    if !is_non_regular {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("read config stream '{}'", path.display()))?;
    let temp = crate::cli::write_merged_temp_config(&raw)?;
    Ok(Some(temp))
}

#[cfg(all(unix, feature = "core"))]
fn peek_db_has_ebpf(cli: &Cli) -> Option<bool> {
    #[cfg(feature = "native_api")]
    {
        use honk_core::native_bridge::NativeApiBridge as _;
        let data_dir = cli
            .data_dir
            .as_deref()
            .unwrap_or_else(|| Path::new(honk_config::paths::DEFAULT_DATA_DIR));
        let bridge = honk_native_api::gateway::GatewayNativeApiBridge::new();
        if let Ok(text) = bridge.export_db(data_dir, false) {
            return honk_config::Config::from_json_str(&text)
                .ok()
                .map(|cfg| cfg.has_ebpf_inbound());
        }
    }
    load_file_config_admitted(&cli.config)
        .ok()
        .map(|cfg| cfg.has_ebpf_inbound())
}

/// `own_config` is false if the arguments name a merged copy of the user's files.
pub fn run_with_args(args: Vec<String>, own_config: bool) -> anyhow::Result<()> {
    crate::launch::validate_raw_daemon_args(&args, TargetPlatform::current())?;
    #[cfg_attr(not(all(unix, feature = "core")), allow(unused_mut))]
    let mut cli = Cli::parse_from(args);

    #[cfg(all(unix, feature = "core"))]
    if cli.command.is_some() {
        prepare_core_process()?;
        let runtime = crate::launch::build_tokio_runtime(false, true)?;
        return block_on_worker(
            &runtime,
            run_engine_subcommand(into_core_cli(cli, own_config, false)),
        );
    }
    #[cfg(not(all(unix, feature = "core")))]
    if let Some(cmd) = &cli.command {
        anyhow::bail!(
            "{}",
            unsupported_subcommand_error(cmd.name(), TargetPlatform::current())
        );
    }

    #[cfg(not(all(unix, feature = "core", feature = "native_api")))]
    if cli.store == ConfigStoreArg::Db
        && let Some(msg) = store_db_unsupported_error(
            TargetPlatform::current(),
            cfg!(all(unix, feature = "core")),
            cfg!(feature = "native_api"),
        )
    {
        anyhow::bail!("{msg}");
    }

    #[cfg(all(unix, feature = "core"))]
    {
        if cli.store == ConfigStoreArg::Db {
            anyhow::ensure!(
                !cli.has_userspace_only_cli_flags(),
                "--tun, --auto-route, and --outbound are not yet supported with --store db"
            );
            let userspace_only = match peek_db_has_ebpf(&cli) {
                Some(has_ebpf) => {
                    let backend = crate::launch::select_backend(BackendRequest {
                        platform: TargetPlatform::current(),
                        has_ebpf_inbound: has_ebpf,
                        mock_ebpf: cli.mock_ebpf,
                        explicit_real_flags: cli.explicit_real_flags(),
                        has_ebpf_cap: cfg!(all(unix, feature = "ebpf")),
                        has_mock_cap: cfg!(all(unix, feature = "core")),
                    })?;
                    backend == BackendKind::Userspace
                }
                None => false,
            };
            prepare_core_process()?;
            let core_cli = into_core_cli(cli, own_config, userspace_only);
            if !userspace_only && !core_cli.mock_ebpf {
                honk_core::preload_startup_btf(&core_cli);
            }
            let runtime = crate::launch::build_tokio_runtime(false, true)?;
            return block_on_worker(&runtime, run_core_gateway(core_cli));
        }

        // Materialize non-regular config streams (e.g. FIFO / /dev/fd/N) once so
        // backend selection and startup share the same bytes without double-reading.
        let _pipe_temp = materialize_pipe_config(&cli.config)?;
        let effective_own_config = own_config && _pipe_temp.is_none();
        if let Some(temp) = _pipe_temp.as_ref() {
            cli.config = temp.0.clone();
        }
        let _config_path = crate::launch::config_path_str(&cli.config)?;
        match load_file_config_admitted(&cli.config) {
            Ok(cfg) => {
                let backend = crate::launch::select_backend(BackendRequest {
                    platform: TargetPlatform::current(),
                    has_ebpf_inbound: cfg.has_ebpf_inbound(),
                    mock_ebpf: cli.mock_ebpf,
                    explicit_real_flags: cli.explicit_real_flags(),
                    has_ebpf_cap: cfg!(all(unix, feature = "ebpf")),
                    has_mock_cap: cfg!(all(unix, feature = "core")),
                })?;
                if backend == BackendKind::Userspace {
                    prepare_core_process()?;
                    return run_userspace_blocking(cli, Some(cfg), effective_own_config);
                }
                anyhow::ensure!(
                    !cli.has_userspace_only_cli_flags(),
                    "--tun, --auto-route, and --outbound are only supported when running the userspace backend (no ebpf inbound)"
                );
                prepare_core_process()?;
                let core_cli = into_core_cli(cli, effective_own_config, false);
                if backend == BackendKind::RealEbpf {
                    honk_core::preload_startup_btf(&core_cli);
                }
                let runtime = crate::launch::build_tokio_runtime(false, true)?;
                return block_on_worker(&runtime, run_core_gateway(core_cli));
            }
            Err(_) => {
                // Delegate invalid files to gateway startup so full diagnostics are reported
                // without touching kernel BPF state or acquiring the host-wide lock.
                prepare_core_process()?;
                let core_cli = into_core_cli(cli, effective_own_config, true);
                let runtime = crate::launch::build_tokio_runtime(false, true)?;
                return block_on_worker(&runtime, run_core_gateway(core_cli));
            }
        }
    }

    #[cfg(not(all(unix, feature = "core")))]
    run_userspace_blocking(cli, None, own_config)
}

fn run_userspace_blocking(
    cli: Cli,
    preloaded_cfg: Option<honk_config::Config>,
    own_config: bool,
) -> anyhow::Result<()> {
    honk_platform::configure_process_environment();
    let _timer_resolution = honk_platform::enable_high_resolution_timer();
    let runtime = crate::launch::build_tokio_runtime(true, false)?;
    let result = runtime.block_on(async_userspace_main(cli, preloaded_cfg, own_config));
    crate::launch::log_fatal_result(result)
}

fn open_userspace_log_file(path: &Path) -> anyhow::Result<std::fs::File> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create log directory '{}'", parent.display()))?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    opts.open(path)
        .with_context(|| format!("open log file '{}'", path.display()))
}

#[cfg(feature = "clash_api")]
type UserspaceLogHandle = honk_core::clash_log::ClashLogHandle;
#[cfg(not(feature = "clash_api"))]
type UserspaceLogHandle = ();

fn init_userspace_logging(
    cli: &Cli,
    cfg: &honk_config::Config,
) -> anyhow::Result<UserspaceLogHandle> {
    let default_level = if cli.debug {
        "debug"
    } else {
        cfg.log.effective_level()
    };
    #[cfg(unix)]
    let default_filter = format!("{default_level},{}", honk_core::logging::QUIET_LOG_TARGETS);
    #[cfg(not(unix))]
    let default_filter = default_level.to_owned();
    let console_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(default_filter));
    let console_layer: Box<
        dyn tracing_subscriber::Layer<tracing_subscriber::Registry> + Send + Sync,
    > = if cli.disable_timestamp {
        Box::new(
            tracing_subscriber::fmt::layer()
                .without_time()
                .with_filter(console_filter.clone()),
        )
    } else {
        Box::new(tracing_subscriber::fmt::layer().with_filter(console_filter.clone()))
    };
    let log_file_path = cli
        .log_file
        .as_deref()
        .map(honk_config::paths::resolve_artifact_path)
        .or_else(|| match cfg.log.output.trim() {
            "" => None,
            path => Some(honk_config::paths::resolve_artifact_path(path)),
        });
    let log_file_layer = if let Some(path) = log_file_path.as_ref() {
        let file = open_userspace_log_file(path)?;
        Some(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(std::sync::Mutex::new(file))
                .with_filter(console_filter),
        )
    } else {
        None
    };

    // The filter covers console/file only: Clash `/logs` clients choose their own level.
    let subscriber = tracing_subscriber::registry()
        .with(console_layer)
        .with(log_file_layer);
    #[cfg(feature = "clash_api")]
    let (subscriber, log_handle) = {
        let (layer, handle) = honk_core::clash_log::layer();
        (subscriber.with(layer), handle)
    };
    subscriber.init();
    #[cfg(feature = "clash_api")]
    return Ok(log_handle);
    #[cfg(not(feature = "clash_api"))]
    Ok(())
}

async fn async_userspace_main(
    cli: Cli,
    preloaded_cfg: Option<honk_config::Config>,
    #[cfg_attr(not(feature = "native_api"), allow(unused_variables))] own_config: bool,
) -> anyhow::Result<()> {
    let cli_tun = cli.cli_tun_options();
    let mut cfg = match preloaded_cfg {
        Some(cfg) => cfg,
        None => {
            let config_path = crate::launch::config_path_str(&cli.config)?;
            honk_config::Config::from_file(config_path)
                .with_context(|| format!("failed to parse config '{}'", cli.config.display()))?
        }
    };
    honk_config::inbound::synthesize_cli_tun(&mut cfg, cli_tun.as_ref())
        .with_context(|| format!("CLI --tun conflict with config '{}'", cli.config.display()))?;

    let backend = crate::launch::select_backend(BackendRequest {
        platform: TargetPlatform::current(),
        has_ebpf_inbound: cfg.has_ebpf_inbound(),
        mock_ebpf: cli.mock_ebpf,
        explicit_real_flags: cli.explicit_real_flags(),
        has_ebpf_cap: cfg!(all(unix, feature = "ebpf")),
        has_mock_cap: cfg!(all(unix, feature = "core")),
    })?;
    anyhow::ensure!(
        backend == BackendKind::Userspace,
        "selected backend {backend:?} cannot run on the userspace runner"
    );

    let effective_data_dir = cli.data_dir.clone().or_else(|| {
        let configured = cfg.runtime().data_dir.trim();
        (!configured.is_empty()).then(|| PathBuf::from(configured))
    });
    if let Some(dir) = effective_data_dir.as_ref() {
        honk_config::paths::set_data_dir(dir).map_err(|req| {
            anyhow::anyhow!(
                "runtime data directory is already {}; cannot switch to {}",
                honk_config::paths::data_dir().display(),
                req.display()
            )
        })?;
        cfg.runtime_mut().data_dir = dir.to_string_lossy().into_owned();
    }

    #[cfg(feature = "clash_api")]
    let log_handle = init_userspace_logging(&cli, &cfg)?;
    #[cfg(not(feature = "clash_api"))]
    init_userspace_logging(&cli, &cfg)?;

    if cli.mock_ebpf {
        info!("--mock-ebpf ignored because configuration has no ebpf inbound (userspace backend)");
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

    let (_instance_lock, instance_locked) = if let Some(dir) = effective_data_dir.as_deref() {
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
            cli.config.parent(),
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
            cli.config.parent(),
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
    // [1] Inbounds (registered unconditionally so reloads can add listeners).
    // Note: `select_backend` already guaranteed `!cfg.has_ebpf_inbound()` above.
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
            honk_core::configuration::ReloadRequester::new(own_config.then(|| cli.config.clone()));
        if let Some(clash_api) = honk_clash_api::gateway::GatewayClashApiComponent::from_engine(
            &cfg,
            Arc::clone(&core),
            reload_requester,
            log_handle,
        )? {
            box_rt.register_component(Arc::new(clash_api));
            let reload_core = Arc::clone(&core);
            let reload_path = cli.config.clone();
            let reload_cli_tun = cli_tun.clone();
            Some(tokio::spawn(async move {
                while let Some(answer) = reload_rx.recv().await {
                    let outcome = async {
                        let raw = std::fs::read_to_string(&reload_path)
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
                        honk_adapter::refuse_placeholder(&raw)
                            .map_err(|_| honk_core::configuration::ActivationFailure::Rejected)?;
                        let reload_path_str = crate::launch::config_path_str(&reload_path)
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

    #[cfg(feature = "native_api")]
    if let Some(obs) = native_observation
        && let Some(native_api) = honk_native_api::gateway::UnifiedNativeApiComponent::from_engine(
            &cfg,
            &cli.config,
            own_config,
            Arc::clone(&core),
            obs,
            None,
            honk_core::native_bridge::EngineLevel::default(),
        )?
    {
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
    crate::purge_allocator_pages();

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
                    let Ok(path_str) = crate::launch::config_path_str(&cli.config) else {
                        tracing::warn!(
                            path = %cli.config.display(),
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
                                    crate::purge_allocator_pages();
                                    info!(config = %cli.config.display(), "SIGHUP configuration reloaded");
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
mod tests {
    use super::*;

    #[test]
    fn top_level_future_runs_on_a_runtime_worker() {
        let caller = std::thread::current().id();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();

        let worker = block_on_worker(&runtime, async {
            Ok::<_, anyhow::Error>(std::thread::current().id())
        })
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
    fn unified_cli_parses_all_gateway_and_userspace_flags() {
        let cli = Cli::try_parse_from([
            "honk-box",
            "-c",
            "cfg.json",
            "--outbound",
            "direct",
            "--tun",
            "--tun-name",
            "utun9",
            "--tun-ip",
            "10.0.0.1",
            "--tun-dns",
            "8.8.8.8",
            "--auto-route",
            "--log-file",
            "/tmp/honk.log",
            "-d",
            "--disable-timestamp",
            "--mock-ebpf",
            "--store",
            "db",
            "--data-dir",
            "/tmp/honk-data",
        ])
        .unwrap();

        assert_eq!(cli.config, PathBuf::from("cfg.json"));
        assert_eq!(cli.outbound.as_deref(), Some("direct"));
        assert!(cli.tun);
        assert_eq!(cli.tun_name, "utun9");
        assert_eq!(cli.tun_ip, Ipv4Addr::new(10, 0, 0, 1));
        assert_eq!(cli.tun_dns, Ipv4Addr::new(8, 8, 8, 8));
        assert!(cli.auto_route);
        assert_eq!(cli.log_file, Some(PathBuf::from("/tmp/honk.log")));
        assert!(cli.debug);
        assert!(cli.disable_timestamp);
        assert!(cli.mock_ebpf);
        assert_eq!(cli.store, ConfigStoreArg::Db);
        assert_eq!(cli.data_dir, Some(PathBuf::from("/tmp/honk-data")));
        assert_eq!(cli.bpf_object, None);
        assert_eq!(cli.bpf_pin_root, None);
        assert!(!cli.explicit_real_flags());

        let real = Cli::try_parse_from([
            "honk-box",
            "-c",
            "cfg.json",
            "-b",
            "custom.o",
            "--bpf-pin-root",
            "/sys/fs/bpf",
        ])
        .unwrap();
        assert_eq!(real.bpf_object, Some(PathBuf::from("custom.o")));
        assert_eq!(real.bpf_pin_root, Some(PathBuf::from("/sys/fs/bpf")));
        assert!(real.explicit_real_flags());

        let pin_only = Cli::try_parse_from([
            "honk-box",
            "-c",
            "cfg.json",
            "--bpf-pin-root",
            "/sys/fs/bpf",
        ])
        .unwrap();
        assert!(pin_only.explicit_real_flags());
    }

    #[test]
    fn unified_cli_handles_engine_subcommands() {
        let cases: &[&[&str]] = &[
            &["honk-box", "android-check", "--so-mark", "256"],
            &["honk-box", "mode", "global"],
            &["honk-box", "proxy", "Auto", "Node1"],
            &["honk-box", "delay", "Node1", "--url", "https://example.com"],
            &["honk-box", "reload"],
            &["honk-box", "config", "export", "--out", "out.json"],
            &["honk-box", "admin", "reset"],
        ];
        for args in cases {
            let cli = Cli::try_parse_from(*args).unwrap();
            assert!(cli.command.is_some(), "missing command for {args:?}");
        }
        #[cfg(any(not(all(unix, feature = "core")), feature = "mcp"))]
        {
            let cli = Cli::try_parse_from(["honk-box", "mcp"]).unwrap();
            assert!(cli.command.is_some());
        }
        assert!(
            unsupported_subcommand_error("reload", TargetPlatform::Windows).contains("Windows")
        );
        assert!(unsupported_subcommand_error("reload", TargetPlatform::Unix).contains("'core'"));
    }

    #[test]
    fn missing_db_store_capability_fails_clearly() {
        assert!(store_db_unsupported_error(TargetPlatform::Windows, false, false).is_some());
        assert!(store_db_unsupported_error(TargetPlatform::Windows, true, true).is_some());
        assert!(
            store_db_unsupported_error(TargetPlatform::Unix, false, true)
                .unwrap()
                .contains("'core'")
        );
        assert!(
            store_db_unsupported_error(TargetPlatform::Unix, true, false)
                .unwrap()
                .contains("'native_api'")
        );
        assert!(store_db_unsupported_error(TargetPlatform::Unix, true, true).is_none());
    }
}
