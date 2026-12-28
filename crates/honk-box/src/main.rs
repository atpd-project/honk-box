#![recursion_limit = "256"]

//! Unified `honk-box` cross-platform CLI entrypoint:
//! - On Unix with `--features core`: runs the full `honk-core` eBPF/DNS/API gateway.
//! - Otherwise (Windows client-only or Linux userspace server): runs the
//!   unified `honk-core::userspace::UserspaceRouter` + `BoxRuntime` (inbounds / endpoints / `honk-tun`).

mod cli;
#[cfg(all(unix, feature = "core"))]
mod core_entry;
#[cfg(all(not(all(unix, feature = "core")), any(windows, test)))]
mod dll;
mod launch;
#[cfg(not(all(unix, feature = "core")))]
mod process;
#[cfg(not(all(unix, feature = "core")))]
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

#[cfg(all(unix, feature = "core"))]
fn main() -> anyhow::Result<()> {
    match cli::dispatch_from_env() {
        cli::Dispatch::Handled(res) => res,
        // `merged` lives until the run ends: a reload reads that file again.
        cli::Dispatch::Run(args, merged) => core_entry::run_with_args(args, merged.is_none()),
    }
}

#[cfg(not(all(unix, feature = "core")))]
mod userspace_entry {
    use std::net::Ipv4Addr;
    use std::path::PathBuf;
    use std::sync::Arc;

    use crate::process::lookup_process_name;
    use crate::route::{StartupBypassSnapshot, collect_bypass_server_ips};
    use anyhow::Context as _;
    use clap::Parser;
    use honk_core::box_runtime::{
        BoxRuntime, EndpointComponent, EngineBackgroundComponent, InboundComponent,
    };
    use honk_core::userspace::{ProcessLookupFn, UserspaceRouter};
    use honk_inbound::InboundRouter;
    use tracing::info;
    use tracing_subscriber::prelude::*;

    #[derive(Parser)]
    #[command(
        name = "honk-box",
        version,
        about = "honk-box unified client / server / endpoint / TUN runner"
    )]
    struct Cli {
        /// Path to JSON configuration file (`config.json`).
        #[arg(short, long)]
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
    }

    /// `own_config` is false if the arguments name a merged copy of the user's files.
    pub(super) fn run_with_args(args: Vec<String>, own_config: bool) -> anyhow::Result<()> {
        crate::launch::validate_raw_daemon_args(&args, crate::launch::TargetPlatform::current())?;
        honk_platform::configure_process_environment();
        let _timer_resolution = honk_platform::enable_high_resolution_timer();
        // The filter covers the console only: `/logs` clients choose their own level.
        let console = tracing_subscriber::fmt::layer().with_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        );
        let subscriber = tracing_subscriber::registry().with(console);
        #[cfg(feature = "clash_api")]
        let (subscriber, log_handle) = {
            let (layer, handle) = honk_core::clash_log::layer();
            (subscriber.with(layer), handle)
        };
        subscriber.init();

        let runtime = crate::launch::build_tokio_runtime(true, false)?;
        let result = runtime.block_on(async_main(
            args,
            own_config,
            #[cfg(feature = "clash_api")]
            log_handle,
        ));
        crate::launch::log_fatal_result(result)
    }

    async fn async_main(
        args: Vec<String>,
        #[cfg_attr(not(feature = "native_api"), allow(unused_variables))] own_config: bool,
        #[cfg(feature = "clash_api")] log_handle: honk_core::clash_log::ClashLogHandle,
    ) -> anyhow::Result<()> {
        let cli = Cli::parse_from(args);
        let cli_tun = cli.tun.then(|| honk_config::inbound::CliTunOptions {
            name: cli.tun_name.clone(),
            ip: cli.tun_ip,
            auto_route: cli.auto_route,
        });
        let config_path = crate::launch::config_path_str(&cli.config)?;
        let mut cfg = honk_config::Config::from_file(config_path)
            .with_context(|| format!("failed to parse config '{}'", cli.config.display()))?;
        honk_config::inbound::synthesize_cli_tun(&mut cfg, cli_tun.as_ref()).with_context(
            || format!("CLI --tun conflict with config '{}'", cli.config.display()),
        )?;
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

        let (_instance_lock, instance_locked) = if !cfg.runtime().data_dir.trim().is_empty() {
            match honk_platform::secure_fs::acquire_data_dir_instance_lock(
                std::path::Path::new(cfg.runtime().data_dir.trim()),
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
            let (reload_requester, mut reload_rx) = honk_core::configuration::ReloadRequester::new(
                own_config.then(|| cli.config.clone()),
            );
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
                            let raw = std::fs::read_to_string(&reload_path).map_err(|_| {
                                honk_core::configuration::ActivationFailure::Rejected
                            })?;
                            honk_adapter::refuse_placeholder(&raw).map_err(|_| {
                                honk_core::configuration::ActivationFailure::Rejected
                            })?;
                            let reload_path_str = crate::launch::config_path_str(&reload_path)
                                .map_err(|_| {
                                    honk_core::configuration::ActivationFailure::Rejected
                                })?;
                            let mut new_cfg = honk_config::Config::from_file(reload_path_str)
                                .map_err(|_| {
                                    honk_core::configuration::ActivationFailure::Rejected
                                })?;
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
                                .map_err(|_| {
                                    honk_core::configuration::ActivationFailure::Rejected
                                })?;
                            match reload_core.reload_config(new_cfg, Vec::new()).await {
                                Ok(honk_adapter::ReloadOutcome::CommittedDegraded {
                                    generation,
                                }) => Err(honk_core::configuration::ActivationFailure::Degraded(
                                    generation,
                                )),
                                Ok(other) => Ok(other),
                                Err(_) => {
                                    Err(honk_core::configuration::ActivationFailure::Rejected)
                                }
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
            && let Some(native_api) =
                honk_native_api::gateway::UnifiedNativeApiComponent::from_engine(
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
            let mut sighup =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup())?;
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
    }
}

#[cfg(not(all(unix, feature = "core")))]
fn main() -> anyhow::Result<()> {
    match cli::dispatch_from_env() {
        cli::Dispatch::Handled(res) => res,
        // `merged` lives until the run ends: a reload reads that file again.
        cli::Dispatch::Run(args, merged) => userspace_entry::run_with_args(args, merged.is_none()),
    }
}
