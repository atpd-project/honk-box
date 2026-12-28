# PR4c — Unified Entrypoint, CLI Convergence, 9-Row Backend Matrix, and `gateway_mode` Removal

Merges `core_entry.rs` and `mod userspace_entry` into a single `main()` and unified daemon runner in `crates/honk-box/src/main.rs`, removes `Cli::select_datapath` / `Cli::userspace_only` and `EngineBackgroundComponent::gateway_mode`, unifies CLI parameters across both platforms/builds, implements the 9-row backend selection matrix from `pr4-plan-v4.md` section 3.2, and adds portable `--store db` support to `UnifiedNativeApiComponent` via `PortableDbStartup`.

## Old-Case Disposition Table

Every symbol, branch, and test from the deleted entrypoints and selection logic mapped to its exact replacement or deletion:

### 1. `crates/honk-box/src/core_entry.rs` (116 lines)

| Old item | Lines | Disposition | Exact replacement / rationale |
| --- | --- | --- | --- |
| `disable_transparent_huge_pages` (`#[cfg(all(feature = "jemalloc", target_os = "linux"))]`) | 8-25 | Moved | Unified `main.rs` (same `#[cfg(all(feature = "jemalloc", target_os = "linux"))]`) before Tokio runtime build. |
| `block_on_worker` | 27-33 | Moved | Unified `main.rs` (executes Unix+core top-level future on a Tokio worker thread). |
| `run_with_args(args, own_config)` | 36-51 | Merged | Unified `run_daemon(args, own_config)` in `main.rs`: calls `launch::validate_raw_daemon_args`, `configure_process_environment`, `register_allocator_purge`, THP disable (Linux+jemalloc), `enable_high_resolution_timer` (Windows), unified `Cli::parse_from`, sets `cli.merged_config = !own_config` (Unix+core), calls `build_tokio_runtime(false, true)` on Unix+core or `build_tokio_runtime(true, false)` on non-core/Windows, and wraps result with `log_fatal_result`. |
| `cli.select_datapath()` call | 46 | Deleted | Replaced by post-load, post-synthesis 9-row backend matrix evaluated inline in `honk_core::runtime::gateway` (Unix+core) and via `launch::decide_backend` in `main.rs` (non-core/Windows). |
| `honk_core::preload_startup_btf(&cli)` call | 47 | Moved/Guarded | Guarded in `cli.rs` for `ConfigStore::File`, `is_file()`, `!mock_ebpf`, `bpf_object.is_none()`, and `has_ebpf_inbound()` while `core_entry.rs` exists; deleted from startup path once `core_entry.rs` is removed so `gateway.rs` starts BTF preload only after confirming `RealEbpf` and acquiring `instance_lock(false)`. |
| `async_main(cli)` subcommand branch (`cli.command.is_some()`) | 54-63 | Moved | Unified `main.rs` `#[cfg(all(unix, feature = "core"))]` branch calling `honk_core::handle_clash_command_with_native`. |
| `async_main(cli)` daemon branch (`honk_core::run_with_apis`) | 65-75 | Moved | Unified `main.rs` `#[cfg(all(unix, feature = "core"))]` branch with `log_fatal_result`. |
| `tests::top_level_future_runs_on_a_runtime_worker` | 83-97 | Migrated | Moved to `crates/honk-box/src/main.rs` unit tests. |
| `tests::explicit_runtime_keeps_time_and_io_enabled` | 100-115 | Migrated | Moved to `crates/honk-box/src/main.rs` unit tests. |

### 2. `mod userspace_entry` in `crates/honk-box/src/main.rs` (lines 74-497)

| Old item | Lines | Disposition | Exact replacement / rationale |
| --- | --- | --- | --- |
| `userspace_entry::Cli` (7 flags only) | 92-120 | Replaced | Unified `DaemonCli` in `main.rs` (non-core/Windows) matching `honk_core::Cli` flags: `-c/--config`, `--log-file`, `-b/--bpf-object`, `--bpf-pin-root`, `-d/--debug`, `--disable-timestamp`, `--mock-ebpf`, `--store`, `--data-dir`, `--outbound`, `--tun`, `--tun-name`, `--tun-ip`, `--tun-dns`, `--auto-route`. |
| `userspace_entry::run_with_args` | 123-148 | Merged | Unified `run_daemon(args, own_config)` in `main.rs`. Preserves `#[cfg(feature = "clash_api")] honk_core::clash_log::layer()` and `log_handle`, and honors `--log-file` (append mode), `-d/--debug`, and `--disable-timestamp` (console only; file keeps timestamps). |
| `userspace_entry::async_main` config load + `synthesize_cli_tun` | 155-171 | Moved + Extended | Unified `run_userspace_daemon` in `main.rs`: supports `--store file` and `--store db` (via `honk_native_api::gateway::PortableDbStartup`), runs `synthesize_cli_tun`, calls `launch::decide_backend` (all 9 rows), keeps `honk_core::install_roots(&cfg)?`, `honk_transport::netns::install(&cfg.network_namespaces)?`, and startup `prepare_remote_rule_sets(&mut cfg).await`. |
| Windows Wintun/WinDivert setup + `DefaultInterfaceMonitor` | 173-208 | Moved | Kept identically in `run_userspace_daemon` when `has_tun`. |
| `acquire_data_dir_instance_lock` | 210-232 | Moved + Extended | Resolves `--data-dir` override (or config/DB `runtime.data_dir`) before acquiring lock and before opening/recording `PortableDbStartup`; fails loudly on `WouldBlock` (and on any lock failure in `--store db` mode). |
| `UserspaceRouter::from_config_with_observation` / `from_config_with_options` + `.with_os_resolver` | 233-269 | Moved | Kept identically in `run_userspace_daemon`: keeps `NativeObservation::new_portable(&cfg)`, `cfg!(windows).then(\|\| Arc::new(lookup_process_name) as ProcessLookupFn)`, `.with_os_resolver(cli.tun.then_some(cli.tun_dns.into()))`, and `userspace.publish_mode()`. |
| `BoxRuntime` registration `[0..=5]` | 270-313 | Moved | Kept identically (`NtpComponent`, `InboundComponent` filtering `InboundType::Ebpf` with `.with_certificate_providers(...)`, `TailscaleComponent`, `EndpointComponent`, `EngineBackgroundComponent`). `EbpfInboundStub` registration is kept for structural parity though unreachable under the 9-row backend matrix (non-core/Windows rejects eBPF inbounds before `BoxRuntime` construction). |
| Clash API reload task (`ReloadRequester::new`, `GatewayClashApiComponent::from_engine`, `synthesize_cli_tun`, `reload_config`) | 314-389 | Moved | Kept identically, including `#[cfg(not(feature = "clash_api"))]` guard. Preserves `--outbound` across reloads via `EngineCore` (not re-validated on reload because `EngineCore` holds the startup-validated override). |
| Native API registration (`UnifiedNativeApiComponent`) | 390-409 | Moved + Extended | Kept `#[cfg(not(feature = "native_api"))]` guard; passes `.with_db(db_startup)` when `--store db` is active (enables `list_config_revisions` / `activate_config_revision` on Windows and non-core Linux) and `.with_cli_tun(cli_tun.clone())`. |
| Startup-only bypass snapshot (`StartupBypassSnapshot` + `collect_bypass_server_ips`) | 410-417 | Moved | Kept identically under `cli.tun && cli.auto_route`. |
| `box_rt.start()`, `attach_box_runtime`, `purge_allocator_pages` | 418-428 | Moved | Kept identically. |
| Signal handling (`SIGHUP`/`SIGINT`/`SIGTERM` on Unix, `ctrl_c` on Windows) + `box_rt.close()` | 429-482 | Moved | Kept identically, including the non-UTF-8 `config_path_str` warning branch on SIGHUP and `synthesize_cli_tun` + `prepare_remote_rule_sets`. |
| `runtime_tests::worker_threads_respects_override_and_platform_default` | 485-496 | Migrated | Moved to `crates/honk-box/src/main.rs` unit tests. |

### 3. Dual `fn main()` selection logic in `crates/honk-box/src/main.rs`

| Old item | Lines | Disposition | Exact replacement / rationale |
| --- | --- | --- | --- |
| `#[cfg(all(unix, feature = "core"))] fn main()` | 65-72 | Deleted | Replaced by single unconditional `fn main()` calling `run_daemon(args, merged.is_none())`. |
| `#[cfg(not(all(unix, feature = "core")))] fn main()` | 499-506 | Deleted | Replaced by single unconditional `fn main()`. |

### 4. `honk-core` selection logic and `gateway_mode`

| Old item | File | Disposition | Exact replacement / rationale |
| --- | --- | --- | --- |
| `Cli::select_datapath()` | `crates/honk-core/src/runtime/cli.rs` | Deleted (no-op in prep commit, removed in deletion commit) | Replaced by post-load, post-synthesis 9-row matrix inline in `runtime/gateway.rs` (matches `launch::decide_backend` in `honk-box`). |
| `Cli::userspace_only` | `crates/honk-core/src/runtime/cli.rs` | Deleted | Replaced by local `userspace_only` derived from `!config.has_ebpf_inbound()` after loading and synthesizing CLI TUN. |
| `Cli::bpf_pin_root: PathBuf` (eager default `/sys/fs/bpf`) | `crates/honk-core/src/runtime/cli.rs` | Replaced | `Option<PathBuf>` with lazy `bpf_pin_root_or_default()`, preserving explicit-default detection for backend conflict checks. |
| `EngineBackgroundComponent::gateway_mode` | `crates/honk-core/src/box_runtime.rs` | Renamed/Replaced | `external_startup: bool` (zero `mode` terminology; truthful when `runtime/gateway.rs` runs without an eBPF inbound). |
| `EngineBackgroundComponent::with_gateway_supervisor` | `crates/honk-core/src/box_runtime.rs` | Renamed | `with_prepared_supervisor`. |
| `publish_userspace_instance` | `crates/honk-core/src/runtime/process.rs` | Replaced | `lock_data_dir(dir, strict)` called before `open_db` in `--store db` mode (`strict = true`) and right after `prepare_runtime_data_dir` for non-real-eBPF file mode (`strict = false`, still fails on `WouldBlock`). |

### 5. Lock Ordering and `--outbound` Fixes from Pre-Deletion Review

- `--store db` acquires the exclusive `data_dir` lock (`lock_data_dir(&cli.data_dir, true)`) before `bridge.open_db(...)`, preventing concurrent DB initialization or mutation before lock acquisition; real eBPF additionally acquires `instance_lock(false)` before BTF preload, `prepare_runtime_data_dir`, `record_db`, netns, or device setup.
- Mock/userspace file mode acquires `lock_data_dir(&runtime_data_dir, false)` right after `prepare_runtime_data_dir` (failing on `WouldBlock`), replacing the late best-effort `publish_userspace_instance` call.
- `--outbound` rejects configurations with `ebpf` inbounds explicitly instead of silently ignoring the flag, and `validate_outbound_override` matches `direct`/`block` case-insensitively plus endpoints.
- `same_data_dir` in `PortableDbStartup` canonicalizes existing paths and normalizes Windows separators/case when paths do not yet exist.

## Deletion Gate Status

- Commit 1 (prep): holds `core_entry.rs`, `mod userspace_entry`, and the temporary empty `Cli::select_datapath()` no-op pending re-check of the fixes above.
- Commit 2 (deletion): merges `main.rs`, deletes `core_entry.rs`, `mod userspace_entry`, dual `main()`, and `Cli::select_datapath()`.
