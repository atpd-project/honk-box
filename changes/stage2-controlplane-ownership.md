Internal

- Consolidate duplicated `ControlPlane` runtime state (`reload_lock`, `state_db`, `cache_db`, `mode_db`, `state_tick`, `quic_score_target`, `phase`, `native`, `subscriptions`, `mode_state`, and shared `Arc` handles) into `EngineCore` so `ControlPlane` retains `Arc<EngineCore>`, datapath-exclusive state, and gateway-only control-plane/runtime handles (`log_files`, `configuration`, `native_owner`, `ui_download`, `startup_downgrades`, `dns_audit`, `dns_controller`, `dns_resolver`, `clash_api_ready`).
- Unify `honk_core::control` into a single unconditional module in `crates/honk-core/src/lib.rs`, gating eBPF-only items inside `crates/honk-core/src/control/mod.rs`.
- Wire `ClashApiLaunch` and `NativeState::with_observation` shared handles through `EngineCore`.
