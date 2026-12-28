# Single-Engine Phase 2 (`EngineCore`, Two-Phase `BoxRuntime` Reload, `S1` Slots & `secure_fs`) Implementation Plan (Rev 6 — GO Approved + D1–D4)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Unify `UserspaceState`/`UserspaceRouter` and `PreparedControlPlane`/`ControlPlane` userspace state into a single cross-platform `EngineCore` with daemon-owned reload & file-persist transactions (`B1` & `C4`), overlap-safe and retryable two-phase `Reloadable` `BoxRuntime` (`B2`, `C1`, `C2`), slim `ControlPlane` into `[1] EbpfInboundComponent` (+ 20-line non-eBPF stub) with `drain_and_retire` before reverse `close()` on both normal shutdown and failed start (`B5` & `N9`), land `S1` synthetic single-node BPF slots with cold-UDP reuse fences (`B3` & `C3`) and full-lifecycle subscription routing target rules (`B4`), implement cross-platform `honk_platform::secure_fs`, unmask both `runtime/gateway.rs` and `userspace.rs`, and bring `honk-core` counted production LOC to `<= 50,000` (`~49,387`, margin `613`, `C5`).

**Architecture:** `EngineCore` (`crates/honk-core/src/engine/`) becomes the sole cross-platform owner of configuration/routing/outbound/group/endpoint/DNS/health/mode/subscription/state-db generations, dispatching mutations to `ControlPlane::run()` (`&mut ControlPlane`) when `EbpfInboundComponent` is active and to `inflight_mutations.spawn(...)` when userspace-only (`C4`), running multi-step `userspace/config.rs` edit-and-save (`replace_source`/`commit` and `reload_file` owning `config_lock`) inside `EngineCore::run_daemon_mutation` (`B1`), and refreshing `PublishedEngineView` through one `publish_sync_view` helper (`N1`). `BoxRuntime` registers `[0] Ntp -> [1] EbpfInbound -> [2] Inbound -> [3] Tailscale (PostStart, N8) -> [4] Endpoint -> [5] EngineBackground` (`N9`), diffing against live running entries (`C2`), tracking QUIC/UDP tasks per entry + retrying `AddrInUse` for up to 500ms on both new and restore binds (`C1`), and reporting Phase-4 bind failures as `ReloadOutcome::CommittedDegraded` (`B2`).

**Tech Stack:** Rust 2024, Tokio, `tokio-util` (`TaskTracker`), `parking_lot`, `rusqlite`, `windows-sys` 0.61.2 (`Win32_Security`, `Win32_Security_Authorization`, `Win32_Storage_FileSystem`, `Win32_System_IO` — already in `Cargo.lock`, zero new crates).

**Spec:** `docs/superpowers/specs/SINGLE-ENGINE-SINGBOX-PLAN.md` (Rev 8, §0, §2.1 PR 2, §2.2 Items 1–9, §4) at base commit `testing` @ `2439bba4b` (`git diff c1ffa60ce..2439bba4b -- crates/` == 0 lines, `N11`).

## Global Constraints & `CONTRIBUTING.md` §2/§11 Governance (`N10`)

- **Origination & `CONTRIBUTING.md` §2/§11 Record (`N10`):** Tasks 1–5 touch `CONTRIBUTING.md` §2 areas (`honk-platform::secure_fs::windows` Win32 FFI `unsafe`, `control/reload/transaction.rs`, lock order extensions `endpoints_guard`/`published_guard`, `s1_slot_fences`, and Phase-4 `CommittedDegraded` fallback). All §2 invariants and designs in this plan are originated and authorized by the project maintainer (`debiansid`) under **`CONTRIBUTING.md` §11 (Domain-expert exception)**, and require maintainer confirmation that they understand and stand behind every line (§4), PR AI disclosure (§5), and SHA-pinned adversarial deep review (§6). Task 6 (`changes/` fragment) is non-§2.
- **Zero kernel/ABI/NFQUEUE/UDP-endpoint edits (`SINGLE-ENGINE-SINGBOX-PLAN.md` §0.2.2):** `crates/honk-ebpf/`, `crates/honk-ebpf-common/`, `crates/honk-ebpf-runtime/`, `crates/honk-nfqueue/`, and `crates/honk-core/src/control/udp_endpoint/` MUST remain **100% untouched** (`git diff --exit-code` across all five paths).
- **Zero new third-party dependencies:** Only enable existing `windows-sys = "0.61"` features in `crates/honk-platform/Cargo.toml`; `Cargo.lock` adds zero external packages.
- **Host CI-first rule (`AGENTS.md`):** Never run `cargo test`, `cargo nextest`, `cargo check`, `cargo build`, or `cargo clippy` locally on the 5.8 GiB WSL host. Local verification is strictly `cargo fmt --all -- --check`, `python3 ci/check-arch-limits.py --strict-files`, and `.github/ci/check-changelog.sh`; full compile/clippy/test/VM/Windows verification runs on GitHub Actions `.github/workflows/ci.yml` (`ci:full`).
- **Hard LOC & file-size gates (`ci/check-arch-limits.py --strict-files`):**
  - `crates/honk-core` counted `prod_lines()` MUST be **`<= 50,000`** (target `~49,387`, `613`-line hard margin, zero `WARN:` lines even after unmasking both `runtime/gateway.rs` lines 25 & 55 AND `userspace.rs` lines 45 & 52).
  - **0** production `.rs` files `> 1,500` lines across the entire workspace (`crates/honk-router/src/lib.rs` stays at `1,449 <= 1,500`).
  - Every `#[cfg(test)] mod tests` in new or touched `honk-core` files MUST appear at the bottom of the file using exact line-anchored `#[cfg(test)]`.

---

## Review Focus

1. **Caller disconnect mid-reload or between `reload` and `staged.replace` (`B1`):** Dropping the caller future during Phase 1/3/4 OR between `engine.userspace.reload(config).await` and `staged.replace(&path)` in `userspace/config.rs` must complete atomically under `config_lock` inside the daemon task without leaving memory and disk out of sync (Task 4 `dropping_caller_mid_reload_or_between_reload_and_file_replace_completes_cleanly`).
2. **Overlapping port / fixed-port WireGuard & QUIC inbound hot replacement with live session & retryable degradation (`B2`, `C1`, `C2`):** Replacing a fixed-port `WireGuard`/`Masque` endpoint or `Hysteria2`/`TUIC`/UDP listener while a live session holds socket clones must drain tracked tasks, retry `AddrInUse` up to 500ms on new and restore binds, report `CommittedDegraded` if Phase-4 bind fails, and skip `Noop` to heal when the same config is reloaded again (Task 2 `overlap_reload_hands_over_fixed_port_endpoint_and_quic_inbound_with_live_session_and_heals_degradation`).
3. **`S1` slot reuse `Node A -> Node B` & UUID-only cold-UDP fencing (`B3` & `C3`) + subscription restart paths (`B4`):** Reusing an `S1` slot across plain/`Chain` bare nodes or changing only `node.id` must force route publication (`s1_owners_changed`) and reject pre-reload cold UDP via `s1_slot_fences`; restarting with a cached subscription body OR after a refresh removed a referenced node must pass pre-merge validation and start cleanly (resolving the node or failing closed to `Block (1)` with diagnostic) (Task 3).
4. **Windows mandatory byte-range lock vs PID reads (`secure_fs`):** Locking sentinel offset `0xFFFF_FFFF_0000_0000` (len `1`, `FILE_SHARE_READ | FILE_SHARE_WRITE` without `FILE_SHARE_DELETE`) blocks concurrent exclusive lock holders while allowing PID reads at offset `0` (Task 1 `lock_blocks_second_exclusive_holder_while_allowing_pid_read`).
5. **Failed `BoxRuntime::start` after `[1] EbpfInboundComponent` & unprivileged userspace startup (`B5`, `N9`, `S5`):** A later component failure during `BoxRuntime::start` must run `ebpf_component.drain_and_retire(true).await` outside the 10s limit *before* reverse `close()` invokes `ebpf.cleanup()`, while pure userspace `BoxRuntime` touches zero `/run` or BPF paths (Task 5).

---

## Implementation Tasks

### Task 1 (`CONTRIBUTING.md` §11 Authorized): Cross-Platform `honk_platform::secure_fs`, Unified `StateDb` & `SubscriptionSupervisor`, `native_api_ebpf` Split, Acyclic Leaf Extractions (`sniff`/`stats`/`ntp`/`clash_log` + `QUIET_TARGET`) & `.agents/rules/native-api.md`

**Files:**
- Modify: `crates/honk-adapter/src/lib.rs` *(add `pub trait BarePoolProbe`)*
- Modify: `crates/honk-platform/Cargo.toml` & `crates/honk-platform/src/lib.rs`
- Create: `crates/honk-platform/src/secure_fs/{mod.rs,unix.rs,windows.rs}`
- Modify: `crates/honk-provider/Cargo.toml` & `crates/honk-provider/src/lib.rs` *(add `dashmap`, `honk-ebpf-common`, optional `tracing-subscriber` under `clash_api = ["dep:tracing-subscriber"]`, export `pub const QUIET_TARGET`, `C5`)*
- Modify: `crates/honk-provider/src/{state.rs,state/import.rs,state/startup.rs,subscription.rs,subscription/store.rs}`
- Delete: `crates/honk-provider/src/state/non_unix.rs`
- Move/Adapt: `crates/honk-core/src/stats/{mod.rs,udp.rs,outbound.rs,warm.rs}` -> `crates/honk-provider/src/stats/{mod.rs,udp.rs,outbound.rs,warm.rs}`
- Move/Adapt: `crates/honk-core/src/ntp.rs` -> `crates/honk-provider/src/ntp.rs`
- Move/Adapt: `crates/honk-core/src/clash_log.rs` (+ `QUIET_TARGET`) -> `crates/honk-provider/src/clash_log.rs`
- Modify: `crates/honk-router/Cargo.toml` & `crates/honk-router/src/lib.rs` *(add ONLY `pub mod sniff;` -> `1,449 <= 1,500` lines; `bridged.rs` & `flow_sniff.rs` stay in `honk-core`)*
- Create/Move: `crates/honk-router/src/sniff/mod.rs`, `sniffing.rs` -> `sniff/tls_http.rs`, `control/quic.rs` -> `sniff/quic.rs` *(inline 14-line `hkdf_expand_label`)*, `control/packet_sniffer.rs` -> `sniff/packet_sniffer.rs`, `control/tcp_sniff.rs` -> `sniff/tcp_sniff.rs`
- Modify: `crates/honk-core/Cargo.toml`, `crates/honk-native-api/Cargo.toml`, `crates/honk-box/Cargo.toml`
- Modify: `crates/honk-core/src/{lib.rs,pool.rs,observe.rs,configuration.rs}` *(re-export `pub use honk_provider::QUIET_TARGET;`, `C5`)*
- Modify: `crates/honk-core/src/control/{mod.rs,bootstrap.rs,cache.rs,nfqueue_runtime.rs,udp_ingress.rs}`
- Modify: `crates/honk-core/src/control/reload/transaction.rs`
- Modify: `crates/honk-core/src/control/connection/{handoff.rs,observation.rs}`
- Modify: `crates/honk-core/src/runtime/{process.rs,gateway.rs}`
- Modify: `.agents/rules/native-api.md`, `.github/workflows/ci.yml`, `.github/ci/prepare-kernel-test-bins.sh`

- [ ] **Step 1: Implement `crates/honk-platform/src/secure_fs/{mod,unix,windows}.rs` and cross-platform tests**

Implement full Gate 4 §2 Win32/Unix contract (`CreateWellKnownSid` + `TokenUser` protected SID DACL, reparse-point rejection + post-open `FileIdentity`, `FILE_SHARE_READ | FILE_SHARE_WRITE` without `FILE_SHARE_DELETE` + `0xFFFF_FFFF_0000_0000` sentinel `LockFileEx`, `ReplaceFileW` / `MoveFileExW(..., 0)`, `probe_writable_dir`, `acquire_data_dir_instance_lock`) and unit tests.

- [ ] **Step 2: Unify `honk-provider` `state` & `subscription` cross-platform (`N5`)**

Port `state.rs` & `state/startup.rs` to `secure_fs`, gate `LegacyFile` & `LegacySubscriptionStore` on `#[cfg(unix)]` with non-Unix stubs, delete `state/non_unix.rs`, and un-gate the named `subscription.rs` items per Gate 4 §3.

- [ ] **Step 3: Wire `native_api_ebpf`, promote `honk-inbound`/`honk-endpoint`/`tokio-util`, and update `.agents/rules/native-api.md`**

Apply Gate 4 §1 Cargo/CI feature splits and update `.agents/rules/native-api.md:10`.

- [ ] **Step 4: Extract `sniff/` to `honk-router` and `stats/` + `ntp.rs` + `clash_log.rs` (+ `QUIET_TARGET`) to `honk-provider` (`N2`, `N6`, `C5`)**

Move stateless `sniff/` to `honk-router` (`lib.rs == 1,449 <= 1,500`) and `stats/` + `ntp.rs` + `clash_log.rs` (`honk-provider/clash_api` forwarding `tracing-subscriber`, `QUIET_TARGET` re-exported at `honk_core::QUIET_TARGET`) to `honk-provider/`.

- [ ] **Step 5: Verify formatting, architecture limits, zero `honk-ebpf*` diff, and commit**

Run:
```bash
cargo fmt --all -- --check && \
  python3 ci/check-arch-limits.py --strict-files && \
  git diff --exit-code crates/honk-ebpf crates/honk-ebpf-common crates/honk-ebpf-runtime crates/honk-nfqueue crates/honk-core/src/control/udp_endpoint
```
Commit: `TZ=Asia/Tokyo git commit -m "feat(platform,core): add cross-platform secure_fs, unified StateDb, and portable observe"`

---

### Task 2 (`CONTRIBUTING.md` §11 Authorized): Async `ModeController` (`B5` & `N7`) & Overlap-Safe, Retryable Two-Phase `Reloadable` `BoxRuntime` (`B2`, `C1`, `C2`)

**Files:**
- Modify: `crates/honk-adapter/src/lib.rs`
- Modify: `crates/honk-inbound/src/{lib.rs,hysteria2.rs,tuic.rs,direct.rs,ss.rs,udp_sessions.rs}`
- Modify: `crates/honk-endpoint/src/{lib.rs,wireguard.rs,masque.rs}`
- Modify: `crates/honk-core/src/box_runtime.rs`
- Modify: `crates/honk-core/src/experimental/mode.rs`
- Modify: `crates/honk-core/src/control/reload/policy.rs` & `crates/honk-core/src/reload_policy.rs`
- Modify: `crates/honk-core/src/flow_router/mod.rs` *(add `inbound_stopped(&self, tag: &str)`)*

- [ ] **Step 1: Relocate `experimental/mode.rs` inline tests to bottom `#[cfg(test)]` and implement async `ModeController` (`B5` & `N7`)**

Implement full Gate 6 contract (`publish_mode_id`, `"runtime.updated"`, Native `503` on empty Global catalog, rejecting `Endpoint` tags in Native mode with `400` `Unsupported`, leaving `CacheDb` Clash rows untouched on disk when `native_api.enabled`, fallible `PreparedModePublication::commit() -> anyhow::Result<()>`).

- [ ] **Step 2: Implement `PostCommitReport`/`Reloadable` (`has_reload_degradation`, `C2`), recursive per-entry `TaskTracker` + bounded `AddrInUse` retry (`C1` & `D4`), and live-entry `binds_overlap` handover (`B2` & `C2`)**

Diff against live `RunningInbound.config` / `RunningEndpoint.config` (`C2`); pass the per-entry `TaskTracker` down into QUIC connection handlers so **all nested uni/bi stream, auth-watchdog, and datagram sub-tasks** (`hysteria2.rs:239-283`, `tuic.rs:333-483`, `masque.rs:434-436`, `D4`) as well as UDP reply tasks (`direct.rs`, `ss.rs:830`) spawn via `tracker.spawn(...)` (`endpoint.close(0u32.into(), b"reload")` + `wait_idle()` + `tracker.close()` + 2s `tracker.wait()`); wrap both new and `live_old_cfg` restore binds in a 10-attempt / 500ms `AddrInUse` retry (`C1`); report Phase-4 bind failures as `PostCommitReport` -> `CommittedDegraded` (`B2`).

- [ ] **Step 3: Unify cross-platform `restart_required_fields` and add unit tests**

Add `box_runtime_prepare_reload_rolls_back_earlier_components_on_failure`, `overlap_reload_hands_over_fixed_port_endpoint_and_quic_inbound_with_live_session_and_heals_degradation` (testing both an active live session `C1` and skipping `Noop` on retry after Phase-4 degradation `C2`), and `mode_controller_native_rejects_endpoint_global_and_preserves_cached_clash_rows`.

- [ ] **Step 4: Format, check architecture limits, and commit**

Run: `cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`
Commit: `TZ=Asia/Tokyo git commit -m "feat(core,inbound): add overlap-safe two-phase BoxRuntime Reloadable and ModeController"`

---

### Task 3 (`CONTRIBUTING.md` §11 Authorized): `S1` Synthetic Single-Node BPF Slots, `s1_slot_fences` (`B3` & `C3`) & Full-Lifecycle Subscription Routing Targets (`B4` & `N4`)

**Files:**
- Modify: `crates/honk-config/src/config/validate.rs` & `crates/honk-config/src/config.rs` *(update line 1588 test)*
- Modify: `crates/honk-core/src/configuration/operator.rs`
- Modify: `crates/honk-core/src/control/{mod.rs,bootstrap.rs,lifecycle.rs,runtime.rs,udp_ingress.rs}`
- Modify: `crates/honk-core/src/control/reload/{mod.rs,connectivity.rs,transaction.rs}`
- Modify: `crates/honk-core/src/control/connection/{handoff.rs,tcp.rs,udp.rs}`
- Modify: `crates/honk-native-api/src/gateway/offline/admission.rs`

- [ ] **Step 1: Implement pre-merge & post-merge subscription routing target rules (`B4`) and `offline/admission.rs:31` passthrough (`N4`)**

Pre-merge static validation emits warning `"unresolved-routing-target-awaiting-subscription"` whenever any subscription is enabled (`self.subscriptions.iter().any(|s| s.enabled)`). Post-merge startup and subscription refresh map still-missing targets fail-closed to `Block (1)` / `Route::Block` with `"missing-subscription-routing-target"` warning instead of failing startup or refresh; operator reload rejects unknown targets when `!awaiting`; check `G + S <= 250` (`S1_SYNTHETIC_GROUP_LIMIT`, `SafeValue::Redacted`) pre- and post-merge; passthrough `DetailedConfigError` in `offline/admission.rs:31`.

- [ ] **Step 2: Implement `compile_routing_plan_with_previous` (with temporary `Cow<Config>` for `KernelTraceDictionary`), `plan_matches_effective_slots`, startup-seeded `s1_slot_owners` (`D3`), `s1_slot_fences`, and `s1_owners_changed` in `routing_publication_needed` (`B3`, `B5`, `C3`)**

Seed `s1_slot_owners` from `initial_routing_plan` + startup `config` when constructing `ControlPlane` (`D3`) so the first real reload does not falsely trigger `s1_owners_changed`; include `|| s1_owners_changed` in `routing_publication_needed` (`transaction.rs:766`) so UUID-only `S1` node changes publish a new routing generation and advance `s1_slot_fences[idx]`.

- [ ] **Step 3: Wire `CommittedUdpOwner`, `OutboundConstraint::Group` UDP, sole-TCP-leaf recovery, 6-slot connectivity (`N4`), and restart/fence tests**

Add tests:
- `s1_slot_reused_or_uuid_changed_fences_old_generation_cold_udp_for_plain_and_chain_nodes`
- `restart_with_cached_subscription_body_passes_pre_merge_validation_and_resolves_s1_target`
- `restart_after_refresh_removed_subscription_target_starts_fail_closed_to_block_with_diagnostic`
- `subscription_merge_enforces_250_slot_limit_and_operator_reload_rejects_unknown_when_not_awaiting`

- [ ] **Step 4: Format, verify zero `honk-ebpf*` / `udp_endpoint` diff, and commit**

Run:
```bash
cargo fmt --all -- --check && \
  python3 ci/check-arch-limits.py --strict-files && \
  git diff --exit-code crates/honk-ebpf crates/honk-ebpf-common crates/honk-ebpf-runtime crates/honk-nfqueue crates/honk-core/src/control/udp_endpoint
```
Commit: `TZ=Asia/Tokyo git commit -m "feat(core,config): add S1 synthetic BPF slots with cold-UDP fences and subscription target states"`

---

### Task 4 (`CONTRIBUTING.md` §11 Authorized): Cross-Platform `EngineCore`, `datapath_executor` / `run_daemon_mutation` (`B1` & `C4`), `userspace/config.rs` Full Commit Ownership (`B1`), Single `publish_sync_view` (`N1`) & `UserspaceRouter` Facade

**Files:**
- Create: `crates/honk-core/src/engine/{mod.rs,budget.rs,build.rs,reload.rs,flow_source.rs}`
- Modify: `crates/honk-core/src/control/{probers.rs,probers/http.rs,cache.rs,resource_budget.rs}`
- Delete: `crates/honk-core/src/userspace/{health.rs,reload.rs,reload_check.rs,tailscale.rs}`
- Modify: `crates/honk-core/src/userspace.rs` & `crates/honk-core/src/userspace/{decide.rs,inspect.rs}`
- Modify: `crates/honk-core/src/box_runtime.rs` *(keep `TailscaleComponent` at `PostStart` `N8`, add `EngineBackgroundComponent`, remove `SubscriptionRefreshComponent` & `HealthCheckComponent`)* & `crates/honk-core/src/lib.rs`
- Modify: `crates/honk-clash-api/src/userspace.rs` *(lines 308, 350, 568)*
- Modify: `crates/honk-native-api/src/userspace/{config.rs,control.rs}` *(`config.rs:248-274, 332, 348-352, 368-397`, `control.rs:32`)*
- Modify: `crates/honk-box/src/main.rs` *(line 372 + component registration order & `<data_dir>/run/honk-userspace.lock`)*

- [ ] **Step 1: Implement portable `engine/budget.rs`, `StateTick`/`init_cache_db`, and `probers`**

Decouple via `Option<DegradationReporter>` and const-assert `engine/budget.rs` constants on Unix tests.

- [ ] **Step 2: Implement `EngineCore` (`datapath_executor` + `inflight_mutations` + `run_daemon_mutation` `B1`/`C4`, `rebase_subscription_nodes` + existing `same_worker_spec` `SubscriptionAuthorizations::publish` `B5`/`D1`, `has_reload_degradation` skip-`Noop` `C2`, and `publish_sync_view` `N1`)**

Implement the 9-step DAG, reuse `SubscriptionAuthorizations::publish(&current.subscriptions, &next.subscriptions)` as-is so `same_worker_spec` (including `override_dialer`, `D1`) governs revision bumps while `same_subscription_fetch_identity` governs only `rebase_subscription_nodes`, wire platform default DNS / `servable_dns` / `FlowDns` rules (Gate 7), and preserve `EngineFlowSource` read-lock prefix order (Gate 2).

- [ ] **Step 3: Wrap `userspace/config.rs` `replace_source`/`commit` and `reload_file` in `run_daemon_mutation` owning `config_lock` (`B1`), slim `UserspaceRouter`, and add tests**

Upgrade `userspace/config.rs` `config_lock` to `Arc<tokio::sync::Mutex<()>>` (`lock_owned().await`) and run the entire `commit` (`reload` -> `staged.replace` -> compensating rollback `reload` on replace error) and `reload_file` sequences inside `engine.userspace.run_daemon_mutation(...)`. Add tests:
- `dropping_caller_mid_reload_or_between_reload_and_file_replace_completes_cleanly`
- `engine_core_retains_dns_cache_and_reverse_mapping_across_reload`
- `stale_inflight_subscription_fetch_is_discarded_after_url_reload`
- `concurrent_reload_never_yields_torn_engine_flow_snapshot`

- [ ] **Step 4: Format, check architecture limits, and commit**

Run: `cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`
Commit: `TZ=Asia/Tokyo git commit -m "refactor(core): introduce daemon-owned EngineCore transactions and slim UserspaceRouter facade"`

---

### Task 5 (`CONTRIBUTING.md` §11 Authorized): Slim `ControlPlane` into `[1] EbpfInboundComponent` + 20-Line Stub, Failed-Start `drain_and_retire` (`B5` & `N9`), State-Machine Rollback Guard (`N3`), Unmask `gateway.rs` & Enforce `<= 50,000` LOC

**Files:**
- Create: `crates/honk-core/src/runtime/ebpf_component.rs`
- Create: `crates/honk-core/src/box_runtime/ebpf_stub.rs`
- Delete: `crates/honk-core/src/flow_router/gateway.rs`
- Modify: `crates/honk-core/src/flow_router/mod.rs`
- Modify: `crates/honk-core/src/control/{mod.rs,bootstrap.rs,lifecycle.rs,lifecycle/teardown.rs,runtime.rs}`
- Modify: `crates/honk-core/src/control/reload/{connectivity.rs,transaction.rs}`
- Modify: `crates/honk-core/src/runtime/{mod.rs,gateway.rs}`
- Modify: `crates/honk-core/src/box_runtime.rs`

- [ ] **Step 1: Create 20-line `ebpf_stub.rs` and `[1] EbpfInboundComponent` with `fatal_rx`, `datapath_executor` wiring (`C4`), and `drain_and_retire` + `cleanup` whenever `ControlPlane` exists (`B5`, `N9`, `D2`)**

Ensure `abort_startup` and any failed stage of `BoxRuntime::start` run `control_plane.drain_and_retire(true).await` outside the 10s limit whenever a `ControlPlane` has been constructed (`control/bootstrap.rs:280` already publishes the initial routing plan during construction, `D2`), followed by reverse `box_rt.close()` (or direct `dns_controller.shutdown` + `dns_audit.shutdown` + `ebpf.cleanup()` if `[1]` was not yet registered in `BoxRuntime`).

- [ ] **Step 2: Embed `Arc<EngineCore>` in `ControlPlane`, enforce state-machine `rollback().await` on every `Rejected` exit (`N3`), skip `Noop` on degradation (`C2`), and call `publish_sync_view` on `Noop` & `reload_group_manager` (`N1`)**

Delete `flow_router/gateway.rs`, switch `gateway.rs` to `EngineCore.flow_router`, and wire `PreparedBoxReload` guard in `transaction.rs`.

- [ ] **Step 3: Unmask lines 25 & 55 of `runtime/gateway.rs`, add failed-start & `S5` tests, and assert `honk-core prod LOC <= 50,000`**

Add `failed_later_component_start_runs_ebpf_drain_and_retire_before_cleanup` and `unprivileged_box_starts_without_ebpf_and_stub_rejects_explicit_ebpf_inbound`, then verify:
```bash
cargo fmt --all -- --check && \
  out=$(python3 ci/check-arch-limits.py --strict-files) && \
  printf '%s\n' "$out" && \
  loc=$(printf '%s\n' "$out" | sed -n 's/^honk-core prod LOC: \([0-9]*\).*/\1/p') && \
  test -n "$loc" && test "$loc" -le 50000 && \
  ! printf '%s\n' "$out" | grep -q '^WARN:' && \
  git diff --exit-code crates/honk-ebpf crates/honk-ebpf-common crates/honk-ebpf-runtime crates/honk-nfqueue crates/honk-core/src/control/udp_endpoint
```
Commit: `TZ=Asia/Tokyo git commit -m "refactor(core): unify ControlPlane on EngineCore, unmask gateway.rs, and enforce <=50k LOC"`

---

### Task 6 (Non-§2): Changelog Fragment, `CONTRIBUTING.md` §6 Adversarial Deep Review & Full GitHub Actions `ci:full` Verification

**Files:**
- Create: `changes/single-engine-phase2-engine-core.md`

- [ ] **Step 1: Add `changes/single-engine-phase2-engine-core.md` and validate gates**

Verify `BASE_SHA=2439bba4b70dddbf4e8804cc681c2229f33538f9 HEAD_SHA=HEAD bash .github/ci/check-changelog.sh && cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`, then commit `TZ=Asia/Tokyo git commit -m "docs(changelog): record single-engine phase 2 EngineCore unification"`.

- [ ] **Step 2: Run SHA-pinned `CONTRIBUTING.md` §6 adversarial deep review, verify maintainer line-by-line review + §5 AI disclosure, and run 20/20 `ci:full`**

Confirm 0 merge commits (`git log --oneline --first-parent -n 8`), complete §6 deep review, push branch, verify fast gate + `ci:full` (specifically inspecting Task 1 Windows `secure_fs`/`StateDb` test execution and all 4 eBPF VM shards), and record run URL, job conclusions, LOC delta, and §5/§11 disclosure in the PR description.
