Changed

- Merged `crates/honk-box/src/core_entry.rs` and `mod userspace_entry` into a single `main()` and unified daemon runner in `crates/honk-box/src/main.rs`, deleting dual `main()` selection, `Cli::select_datapath()`, `Cli::userspace_only`, and `preload_startup_btf()`.
- Unified `DaemonCli` flags across platforms/builds and implemented the 9-row post-load, post-synthesis backend selection matrix (`launch::decide_backend` and inline `runtime/gateway.rs`), with explicit `--outbound` rejection on eBPF inbounds and lazy `bpf_pin_root_or_default()`.
- Added portable `--store db` support to `UnifiedNativeApiComponent` via `PortableDbStartup`, acquiring exclusive `data_dir` lock (`lock_data_dir`) before `open_db` (and `instance_lock(false)` before BTF/netns/device setup for real eBPF).
- Replaced `EngineBackgroundComponent::gateway_mode` with `external_startup`, `with_gateway_supervisor` with `with_prepared_supervisor`, and `publish_userspace_instance` with `lock_data_dir`.
