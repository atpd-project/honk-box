# Single-Engine PR 1: Unified `flow_router/` Directory Module & `CoreInboundRouter` Removal Plan (Rev 4 — Final `GO`)

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` to implement this plan task-by-task with an independent reviewer gate after every task. Reference spec: `docs/superpowers/specs/SINGLE-ENGINE-SINGBOX-PLAN.md` (mirror of PR #345 `SINGLE-ENGINE-SINGBOX-PLAN.md` Rev 4 Final).

**Goal:** Replace `CoreInboundRouter` (`crates/honk-core/src/inbound.rs`, `740` prod lines) and the duplicated inbound routing/dialing path in `crates/honk-core/src/userspace.rs` (`1,463` prod lines) with `crates/honk-core/src/flow_router/{mod,dns,source,decide,dial,gateway,tests}.rs` (`#[cfg(feature = "userspace")]`), closing all 3 live divergences and all review items (`B1–B8`, `N1–N5`) while enforcing `honk-core` prod LOC `<= 51,916`.

**Architecture:** `FlowRouter` (`pub`) + `ProcessLookupFn` (`pub`) wrap `pub(crate)` `FlowDns`, `FlowSnapshot` (with `#[cfg(feature = "native_api")] native_catalog`), and `FlowStateSource` (`UserspaceFlowSource` and `#[cfg(all(unix, feature = "server"))]` `GatewayFlowSource`). Re-snapshots occur after every DNS `.await` so retired `OutboundRuntimeRegistry` generations and reloaded `UserspaceState` policies are never bypassed.

**Tech Stack:** Rust 2024, Tokio, `async-trait`, `parking_lot`, `honk-core`, `honk-inbound`, `honk-router`, `honk-dns`, `honk-group`, `honk-outbound`, `honk-endpoint`, `honk-transport`.

**Spec:** `docs/superpowers/specs/SINGLE-ENGINE-SINGBOX-PLAN.md` (Rev 4 Final)

## Global Constraints (Rev 4 — B1..B8 & N1..N5 Closed)

1. **AGENTS.md CI-First Rule (MANDATORY HOST CONSTRAINT):** This host has ~2.7 GiB free RAM. Do **NOT** run `cargo test`, `cargo nextest`, `cargo check`, `cargo build`, `cargo clippy`, `musl` container builds, or VM eBPF tests locally. Local verification commands are strictly limited to `cargo fmt --all -- --check`, `python3 ci/check-arch-limits.py --strict-files`, `python3 .github/ci/changelog.py render >/dev/null`, and lightweight git/file inspections. Every implementer MUST inspect exact struct/trait/function signatures in target crates before writing code so all feature combinations (`default`, `native_api`, `no-default-features --features userspace`, Windows non-unix, Unix `server`) compile cleanly on GitHub Actions CI in Task 4.
2. **Visibility & module layout (B7 + LOC truncation):** Only `FlowRouter` and `ProcessLookupFn` are `pub`; `FlowSnapshot`, `GenerationStamp`, `FlowStateSource`, `FlowDns`, `SystemDnsFallback`, `SystemResolver`, and `GatewayFlowSource` (and their fields) are `pub(crate)`. Place `#[cfg(test)] mod tests;` on the **very last line** of `flow_router/mod.rs` (since `ci/check-arch-limits.py` truncates `prod_lines()` at the first `^#[cfg(test)]`). Keep every file `< 400` prod lines (`<= 1,500` hard cap). Zero SPDX headers; comments in English explaining "why", never narrating "what".
3. **`FlowDns` service-first evaluation & `MarkedBootstrap` delegation (B3 + N2 + N4):** When `service` is `Some(svc)`, **always** query `svc.resolve_name_for_source(host, src_addr).await` first (protecting Android's default `223.5.5.5` server and desktop's default `Local` server; tests must not expect `MissingOriginalDestination` from `Config::default()`). Fall back to `system_resolver.resolve_system(system_fallback, host)` on `Err(err)` **only** when `default_dns_fallback || matches!(err.downcast_ref(), Some(honk_dns::routing::PlanError::MissingOriginalDestination))`; fail closed on any other `Err`. In the default `SystemResolver`, `UserspaceHostOrBesideTun` MUST construct and delegate via `self.resolve_system(SystemDnsFallback::MarkedBootstrap, host).await` when `honk_transport::system_dns::nameservers_beside_tun().is_some()` so Windows non-`server` builds construct `MarkedBootstrap` under `-D warnings` (N2). `UserspaceFlowSource` passes `reverse: Some(self.dns_names.clone())`.
4. **Native + Clash mode override & `native_catalog` capture (B1):** Capture `mode` and `#[cfg(feature = "native_api")] native_catalog: Option<Arc<CatalogIdentity>>` inside `GatewayFlowSource::snapshot()` **while holding `router` and `config` read guards** (`router -> config -> group_manager -> runtime_registry`, zero `.await` under sync guards; never call `snapshot()` while already holding `router` or `config` locks). When `mode.is_native()`, evaluate `mode.native_override(base_target, action.must, &config, &catalog.groups)` (handling typed `ModeOverride::Node(id)` directly without calling `override_outbound`, which returns `"block"` on `Selection::Target`). Pass `native_catalog.as_ref().map(|c| &c.groups)` into `captured_groups`.
5. **Re-snapshot after EVERY DNS `.await` (B2 + N3):** Take entry snapshot after sniffing and `process_lookup`. Always re-snapshot (`latest = source.snapshot().await`) after: (a) `run_resolve_rules` (if `>= 1` async DNS query ran: abort if `latest.stamp != initial.stamp`, else switch to `latest`), (b) implicit pre-route lookup (`!has_resolve_rules()` + `needs_destination_ip` -> run final `route_action` on `latest`, or enter `run_resolve_rules` once if `latest.router.has_resolve_rules()` became `true`), and (c) terminal-hop DNS lookup (**unconditionally** take `latest`, and if `!Arc::ptr_eq(&latest.runtimes, &snapshot.runtimes) || latest.stamp != snapshot.stamp`, abort if explicit `resolve` results crossed a `stamp` mismatch, otherwise re-decide on `latest` — N3). Sample `tracker.reloads()` right before the snapshot used to dial.
6. **Terminal framing hop table (B4), health-reporting filters (N5), & selection-only Score:** Extract terminal hop via `target.route().map(|r| &r.exit)`, `node.chain_hops().last()`, or `&target.node` (`detour` leaves node itself terminal). Pre-resolve `TargetAddr::Domain` via `FlowDns::resolve_for_source` on TCP for `Direct`, `Bridge` (all IPs + `bridged::refuse_host`), `Tailscale`, `WireGuard`, `Masque`, and `Socks5` (`SocksVersion::V4`); on UDP, pre-resolve for all of those **plus** `TrustTunnel` (`_udp2` is IP-only) and `packet_encoding == "packetaddr"` `VLess`/`VMess` (passing `domain_opt = None`). Keep custom `type: "direct"` nodes (`node.id != DIRECT_NODE_ID`) on `ProxyRegistry::dial_ref`. Only report TCP/UDP dial outcomes when `!snapshot.runtimes.is_shutdown()` and `!matches!(dial_failure_scope(error.as_ref()), DialFailureScope::Target | DialFailureScope::LocalRejection)`, and check `GroupManager::is_tailscale_node(owner)` via `self.nodes` in **both** `report_tcp_dial` and `report_udp_dial_failure` (N5). Keep selection-only Score (`dial_plan_for_target(..., None)`), never `try_probe_runtime` / `GuardedStream`.

---

### Task 1: Create `crates/honk-core/src/flow_router/` (`mod`, `dns`, `source`, `decide`, `dial`, `tests`) & `GroupManager::report_udp_dial_failure`

**Files:**
- Modify: `crates/honk-group/src/group/alternatives.rs`
- Create: `crates/honk-core/src/flow_router/mod.rs`
- Create: `crates/honk-core/src/flow_router/dns.rs`
- Create: `crates/honk-core/src/flow_router/source.rs`
- Create: `crates/honk-core/src/flow_router/decide.rs`
- Create: `crates/honk-core/src/flow_router/dial.rs`
- Create: `crates/honk-core/src/flow_router/tests.rs`
- Modify: `crates/honk-core/src/lib.rs` (add `#[cfg(feature = "userspace")] pub mod flow_router;`)

**Mandatory Pre-Read Before Writing Code:**
Inspect exact types and helper signatures in:
- `crates/honk-group/src/group/{mod.rs,alternatives.rs}` (`GroupManager`, `OwnedTarget`, `failure_owner`, `uses_route_evidence`, `dial_plan_for_target`, `ScoreSelectionContext`, `ScoreTarget`, `AliveDialerSet`)
- `crates/honk-core/src/inbound.rs` and `crates/honk-core/src/userspace.rs` + `crates/honk-core/src/userspace/{decide,resolve,bridge,failover}.rs`
- `crates/honk-provider/src/download_route.rs` (`needs_destination_ip`, `resolve_inbound`, `decide_inbound`, `Tunnel::dial_with_guard`, UDP composed-route & direct dialing)
- `crates/honk-core/src/control/connection/handoff.rs:860-920` (`ModeState::native_override`, `ModeOverride`, `CatalogIdentity`)
- `crates/honk-core/src/{bridged.rs,flow_sniff.rs,connection_tracker.rs,observe.rs,observe/inert.rs}`
- `crates/honk-dns/src/{lib.rs,routing.rs}` (`DnsService::resolve_name_for_source`, `ReverseMapping`, `PlanError::MissingOriginalDestination`, `DnsResolver`)
- `crates/honk-transport/src/{bootstrap.rs,system_dns.rs,util.rs}` (`bootstrap::resolve_with`, `bootstrap::global`, `nameservers_beside_tun`, `connect_direct`)
- `crates/honk-inbound/src/lib.rs` (`InboundRouter`, `InboundMeta`, `InboundStatus`, `BridgeGrant`, `BridgeVia`, `TargetAddr`)

**Exact Contracts to Implement:**

1. **`crates/honk-group/src/group/alternatives.rs` (Step 1 — N5 fix):**
   - Add private helper on `GroupManager`:
     ```rust
     fn is_tailscale_node(&self, id: uuid::Uuid) -> bool {
         self.nodes
             .get(&id)
             .is_some_and(|node| node.protocol() == NodeProtocol::Tailscale)
     }
     ```
   - In `GroupManager::report_tcp_dial`: keep `if target.uses_route_evidence() { return; }`; on `Ok(())`, skip if `target.node.protocol() == NodeProtocol::Tailscale`; on `Err(error)`, compute `let Some(owner) = target.failure_owner(error) else { return; }; if self.is_tailscale_node(owner) { return; }` before reporting unavailable traffic / dial failure / `notify_check_tcp(owner)` (so multi-hop chains/detours failing inside a Tailscale front hop do not mark the tailnet dead either!).
   - Add `pub fn report_udp_dial_failure(&self, target: &OwnedTarget, error: &anyhow::Error, family: IpVersion)`:
     - Return early if `target.uses_route_evidence()`.
     - Look up `let Some(alive) = &self.alive_set else { return; };`.
     - `let Some(owner) = target.failure_owner(error) else { return; };`
     - `if self.is_tailscale_node(owner) { return; }`
     - Call `alive.report_unavailable_traffic(owner, ProbeDomain::DataUdp, family);`, `alive.record_dial_failure(owner, ProbeDomain::DataUdp, family);`, and the appropriate UDP check notification on `alive` (inspect `AliveDialerSet` in `crates/honk-group/src/alive/` to use its exact method name, e.g. `notify_check_udp` or equivalent if present).

2. **`crates/honk-core/src/flow_router/dns.rs` (Step 2 — B3, N2, N4):**
   - Visibility: everything `pub(crate)`.
   - Exact types:
     ```rust
     #[derive(Clone, Copy, Debug, PartialEq, Eq)]
     pub(crate) enum SystemDnsFallback {
         MarkedBootstrap,
         UserspaceHostOrBesideTun,
     }

     #[async_trait::async_trait]
     pub(crate) trait SystemResolver: Send + Sync + 'static {
         async fn resolve_system(
             &self,
             mode: SystemDnsFallback,
             host: &str,
         ) -> std::io::Result<Vec<IpAddr>>;
     }

     #[derive(Clone)]
     pub(crate) struct FlowDns {
         pub(crate) service: Option<honk_dns::DnsService>,
         pub(crate) reverse: Option<honk_dns::ReverseMapping>,
         pub(crate) default_dns_fallback: bool,
         pub(crate) system_fallback: SystemDnsFallback,
         pub(crate) system_resolver: Arc<dyn SystemResolver>,
     }
     ```
   - Provide `FlowDns::default_system_resolver() -> Arc<dyn SystemResolver>` returning a unit struct `DefaultSystemResolver`:
     - `SystemDnsFallback::MarkedBootstrap`: call `honk_transport::bootstrap::resolve_with(honk_transport::bootstrap::global(), host).await` (converting error to `io::Error` and returning non-empty `Vec<IpAddr>` or `ErrorKind::AddrNotAvailable`).
     - `SystemDnsFallback::UserspaceHostOrBesideTun`: when `honk_transport::system_dns::nameservers_beside_tun().is_some()` is `true`, explicitly delegate via `self.resolve_system(SystemDnsFallback::MarkedBootstrap, host).await` (wait: check how `userspace/resolve.rs` resolves beside-tun nameservers vs `bootstrap::resolve_with`! Inspect `crates/honk-core/src/userspace/resolve.rs` and `crates/honk-transport/src/bootstrap.rs` + `system_dns.rs` first: `bootstrap::global()` already checks `nameservers_beside_tun()` or `/etc/resolv.conf`! Confirm by reading `crates/honk-transport/src/bootstrap.rs` and `crates/honk-core/src/userspace/resolve.rs` so beside-TUN behavior on Windows/Linux is 100% preserved while constructing `SystemDnsFallback::MarkedBootstrap` under `-D warnings`!). When `nameservers_beside_tun().is_none()`, call `tokio::net::lookup_host((host, 0)).await` mapping addrs to `IpAddr`.
   - `FlowDns::resolve_for_source(&self, host: &str, src_addr: SocketAddr) -> io::Result<Vec<IpAddr>>`:
     1. Parse literal IP (stripping `[...]` brackets if IPv6 literal) -> return `Ok(vec![ip])` immediately without network I/O.
     2. If `let Some(svc) = &self.service`: **always** call `svc.resolve_name_for_source(host, src_addr).await` first:
        - `Ok(ans)` -> convert via `ans.into_addrs()` (verify exact method on `DnsAnswer` in `honk-dns`), non-empty -> `Ok(ips)`, empty -> `Err(io::Error::new(io::ErrorKind::AddrNotAvailable, ...))`.
        - `Err(err)` when `self.default_dns_fallback || matches!(err.downcast_ref(), Some(honk_dns::routing::PlanError::MissingOriginalDestination))` -> call `self.system_resolver.resolve_system(self.system_fallback, host).await`.
        - Any other `Err(err)` -> fail closed immediately with `Err(io::Error::other(format!("configured DNS failed for '{host}': {err:#}")))` (never fall back to `system_resolver`).
     3. If `self.service` is `None`: call `self.system_resolver.resolve_system(self.system_fallback, host).await`.
   - Also provide helper(s) needed by `InboundRouter::handle_dns` (delegating to `svc.exchange_for_source(...)` or the exact `DnsService` method used in `inbound.rs` / `userspace.rs` — inspect both `inbound.rs` and `userspace.rs` `handle_dns` implementations and preserve their exact behavior!).

3. **`crates/honk-core/src/flow_router/source.rs` (Step 2 — B1, B2, B7):**
   - Visibility: everything `pub(crate)`.
   - Exact types:
     ```rust
     #[derive(Clone, Copy, Debug, PartialEq, Eq)]
     pub(crate) struct GenerationStamp {
         pub(crate) policy_fingerprint: [u8; 32],
         pub(crate) mode_id: u8,
     }

     pub(crate) struct FlowSnapshot {
         pub(crate) stamp: GenerationStamp,
         pub(crate) config: Arc<honk_config::Config>,
         pub(crate) router: honk_router::Router,
         pub(crate) groups: Arc<honk_group::group::GroupManager>,
         pub(crate) runtimes: Arc<honk_outbound::runtime::OutboundRuntimeRegistry>,
         pub(crate) endpoints: Option<Arc<honk_endpoint::EndpointManager>>,
         pub(crate) bridges: Arc<crate::bridged::Bridges>,
         pub(crate) dns: FlowDns,
         pub(crate) mode: crate::mode::ModeState,
         #[cfg(feature = "native_api")]
         pub(crate) native_catalog: Option<Arc<crate::observe::catalog::CatalogIdentity>>,
         pub(crate) os_resolver: Option<IpAddr>,
         pub(crate) outbound_override: Option<String>,
         pub(crate) needs_process_lookup: bool,
         pub(crate) connect_timeout: Duration,
     }

     #[async_trait::async_trait]
     pub(crate) trait FlowStateSource: Send + Sync + 'static {
         async fn snapshot(&self) -> FlowSnapshot;
         fn bridges_hint(&self) -> Option<Arc<[honk_inbound::BridgeVia]>>;
     }
     ```
     (Note: `endpoints: Option<Arc<EndpointManager>>` or `Arc<EndpointManager>` — verify whether `EndpointManager` has an inexpensive empty default or if `Option<Arc<EndpointManager>>` is cleaner for unit tests and `gateway.rs` when no endpoints exist; `Option<Arc<EndpointManager>>` avoids forcing dummy `EndpointManager` allocations when `None`, and works cleanly in both `UserspaceFlowSource` and `GatewayFlowSource`.)

4. **`crates/honk-core/src/flow_router/{mod,decide,dial}.rs` (Step 3 — B1, B2, B4, B7, N3, N5):**
   - Only `pub struct FlowRouter` and `pub type ProcessLookupFn = Arc<dyn Fn(SocketAddr, bool) -> Option<String> + Send + Sync>;` are `pub`.
   - Provide clean `pub(crate)` constructor / builders on `FlowRouter`:
     - `FlowRouter::new(source: Arc<dyn FlowStateSource>, proxy_registry: Arc<ProxyRegistry>) -> Self`
     - Builder / setter methods: `.with_tracker(Option<Arc<ConnectionTracker>>)`, `.with_process_lookup(Option<ProcessLookupFn>)`, plus `pub fn inbounds(&self) -> Vec<Arc<InboundStatus>>` (returning `self.inbounds.lock().clone()`, matching `UserspaceRouter::inbounds(&self)`!) and `InboundRouter::record_inbounds` storing into `self.inbounds: parking_lot::Mutex<Vec<Arc<InboundStatus>>>`.
   - Preserve `within_setup_limit` (connection setup concurrency semaphore/limit — inspect `userspace.rs` for how `within_setup_limit` works and preserve it cleanly!).
   - **Sniffing & Process Lookup (`mod.rs` / `decide.rs`)**:
     - Inspect `inbound.rs` and `userspace.rs` implementations of `open_tcp`, `open_tcp_with_sniff`, `open_udp`, `open_udp_with_sniff`, `handle_dns`, `bridges`, `bridge_flow`, `record_inbounds`, and `close_connections_to` (or check all trait methods of `honk_inbound::InboundRouter` in `crates/honk-inbound/src/lib.rs`!). Implement EVERY method of `honk_inbound::InboundRouter` faithfully!
     - Use a short snapshot only to compute `sniff_plan` (drop snapshot before awaiting `FlowSniffer::tcp` / `FlowSniffer::udp`), run `process_lookup` if `needs_process_lookup`, then take the entry `FlowSnapshot` and apply `or_dns_name` using `snapshot.dns.reverse` if present.
     - Preserve `os_resolver` self-loop protection from `userspace.rs` (when `snapshot.os_resolver == Some(dst_ip)` on port 53, inspect `userspace/decide.rs` to preserve the exact OS-resolver bypass / handling!).
   - **Clash + Native dual mode override (`decide.rs`, B1)**:
     - Compute `base_target` from `action` (applying `snapshot.outbound_override` when `!matched`). If `action.must || base_target == "block"`, keep `base_target`.
     - When `#[cfg(feature = "native_api")]` and `snapshot.mode.is_native()`:
       - Require `let Some(catalog) = &snapshot.native_catalog else { return Ok(ResolvedOutbound::Block); };` (fail-closed).
       - Match `snapshot.mode.native_override(base_target, action.must, &snapshot.config, &catalog.groups)`:
         - `ModeOverride::Unchanged` -> resolve `base_target` normally;
         - `ModeOverride::Direct` -> `Direct` (honoring `action.rule_mark` if `Unchanged`, or `0` on override — check `handoff.rs:866-905`);
         - `ModeOverride::Block` -> `Block`;
         - `ModeOverride::Group(group_name)` -> select through `snapshot.groups.dial_plan_for_target(&group_name, &context, None)`;
         - `ModeOverride::Node(node_id)` -> look up `node.id == node_id` in `snapshot.config.nodes()` and construct `OwnedTarget` via `snapshot.groups.own_target(...)` (or `OwnedTarget` constructor — verify exact method on `GroupManager`!) without EVER calling `ModeState::override_outbound`.
     - When not Native mode: call `snapshot.mode.override_outbound(base_target, action.must, selection_resolvable)`.
     - For `ConnectionTracker`: pass `#[cfg(feature = "native_api")] snapshot.native_catalog.as_ref().map(|c| &c.groups)` (and `None` when `not(feature = "native_api")`) into `crate::connection_tracker::captured_groups(&selection_chain, &leaf_name, &snapshot.config, native_ids)`.
   - **Re-snapshot after EVERY DNS `.await` (`decide.rs` & `dial.rs`, B2 + N3)**:
     - (a) Explicit `action: "resolve"` (`run_resolve_rules`): if `>= 1` async DNS query ran, immediately `let latest = self.source.snapshot().await;`; verify `latest.stamp == initial.stamp` (checking both `policy_fingerprint` and `mode_id`), aborting with `io::Error::other(format!("the routing rules changed while '{host}' was being looked up"))` if mismatched, else switch `snapshot = latest`.
     - (b) Implicit pre-route lookup (`!snapshot.router.has_resolve_rules()` and preliminary `route_action` hits `needs_destination_ip`): resolve via `snapshot.dns.resolve_for_source(host, meta.src_addr).await` (note: if resolution fails when an IP rule was skipped, fail closed with `"domain '{host}' did not resolve..."` matching `download_route.rs` / `inbound.rs:1173`!), then immediately `let latest = self.source.snapshot().await;` and evaluate final `route_action` & outbound selection on `latest` (if `latest.router.has_resolve_rules()` became `true`, run `run_resolve_rules` once on `latest`).
     - (c) Terminal-hop DNS lookup (`dial.rs`, N3): after `snapshot.dns.resolve_for_source(host, meta.src_addr).await` returns, **unconditionally** fetch `let latest = self.source.snapshot().await;`. If `!Arc::ptr_eq(&latest.runtimes, &snapshot.runtimes) || latest.stamp != snapshot.stamp`:
       - If explicit `action: "resolve"` answers were in effect and `latest.stamp != snapshot.stamp`, abort with `"the routing rules changed while '{host}' was being looked up"`;
       - Otherwise re-evaluate routing & selection on `latest` (using the resolved IP/addrs) and dial on `latest`.
     - Sample `reloads = tracker.reloads()` right before the final `FlowSnapshot` used for dialing.
   - **Terminal Framing Hop Pre-Resolve, Pooling, Composed UDP, & Health Filters (`dial.rs`, B4 + N5)**:
     - Only treat `node.id == DIRECT_NODE_ID && target.route().is_none()` as bare `Direct`; custom user `type: "direct"` nodes (`node.id != DIRECT_NODE_ID`) stay on `ProxyRegistry`.
     - Extract terminal framing node: `target.route().map(|r| &r.exit)` else `target.node.chain_hops().last()` else `&target.node` (verify exact `OwnedTarget` / `Node` methods in `honk-group` and `honk-config`).
     - TCP pre-resolve via `snapshot.dns.resolve_for_source`: `Direct` (including off-TUN multi-addr happy-ish sequential share timeout `connect_direct_any`, and Windows `connect_direct` — check `#[cfg(target_os = "windows")]` in `userspace.rs` and `honk_transport::util::connect_direct`!), `Bridge` (try all resolved IPs in order + call `bridged::refuse_host(meta, &node, &TargetAddr::Ip(addr))`), `Tailscale` (via `crate::tailscale` / `ProxyRegistry` — verify how `userspace.rs` and `inbound.rs` dial `Tailscale`!), `WireGuard`, `Masque`, `Socks5` (`SocksVersion::V4` only). Do NOT pre-resolve `ShadowTLS`.
     - UDP pre-resolve via `snapshot.dns.resolve_for_source` (passing `domain_opt = None` / `TargetAddr::Ip` to packet transport): all TCP pre-resolve protocols **plus** `TrustTunnel` and `packet_encoding == "packetaddr"` `VLess` (`VlessUdpEncoding::PacketAddr`) / `VMess`.
     - TCP node dialing: ALWAYS use `ProxyRegistry::dial_ref` (with `DialRef` from `snapshot.runtimes`, preserving multi-hop chains, detours, group exits, and `other_members` failover retry loop + `report_tcp_dial`). NEVER call `try_probe_runtime` or `GuardedStream`.
     - UDP node dialing: support composed multi-hop UDP (`detour`, `chain`, `group exit`, and `TCP-only first member` fallback in `other_members` / dial plan — inspect `inbound.rs` and `download_route.rs` for how `CoreInboundRouter::open_udp` handled multi-hop composed UDP and fallback across group members so `inbound_udp_crosses_every_hop_of_its_outbound` passes all 4 cases!).
     - Health reporting guard (N5): report `report_tcp_dial` / `report_udp_dial_failure` ONLY when `!snapshot.runtimes.is_shutdown()` and (on `Err(ref err)`) `!matches!(dial_failure_scope(err.as_ref()), DialFailureScope::Target | DialFailureScope::LocalRejection)`.
   - **Last line of `crates/honk-core/src/flow_router/mod.rs`**:
     `#[cfg(test)] mod tests;` MUST be the final line of `flow_router/mod.rs`, and each file in `flow_router/` (`mod.rs`, `dns.rs`, `source.rs`, `decide.rs`, `dial.rs`) MUST stay `< 400` prod lines.

5. **`crates/honk-core/src/flow_router/tests.rs` (Step 4 — §3.4 tests 1–7 + Windows safety):**
   - Implement all 7 test groups with real behavior assertions (no tautologies or mock-only no-ops):
     1. `flow_dns_asks_service_before_default_fallback_and_never_leaks_on_reject` (asserts `default_dns_fallback: true` queries `DnsService` first — protecting Android `223.5.5.5` — falls back to `SystemResolver` when `DnsService` returns `MissingOriginalDestination` or fails under `default_dns_fallback: true`, and NEVER calls `SystemResolver` when `default_dns_fallback: false` and a `DnsConfig` rule rejects or fails; do NOT assert `MissingOriginalDestination` on `DnsConfig::default()` since desktop default config has a `Local` server, N4).
     2. `clash_and_native_mode_override_honours_global_direct_and_must_rules` (tests Clash `Global`, `Direct`, `Rule`, `must`, and `block` finality, plus under `#[cfg(feature = "native_api")]` tests `ModeState::native` with `Global -> Node(id)`, `Global -> Group`, `Direct`, and `must`/`block` finality).
     3. `reload_during_implicit_or_terminal_dns_lookup_dials_live_generation` (uses a custom `SystemResolver` or delayed DNS lookup that triggers `old_runtimes.begin_retirement()` and swaps the test `FlowStateSource` to a new generation mid-lookup, asserting both implicit pre-route DNS lookup and terminal-hop `Direct`/node DNS lookup upgrade to the live generation and succeed instead of failing with `shut down`, and also covers Userspace-style reload where `old_runtimes` is NOT marked shut down but `runtimes` Arc / `stamp` changed, N3).
     4. `resolve_rule_aborts_when_policy_fingerprint_or_mode_changes_mid_lookup` (triggers a `policy_fingerprint` change and separately a `mode_id` change during an explicit `action: "resolve"` lookup, asserting both abort with `"the routing rules changed while"`).
     5. `configured_dns_resolves_ip_only_outbounds_and_blocks_trusttunnel_udp_on_reject` (verifies `Direct` / IP-only outbound uses `cfg.dns` hosts answer, and `TrustTunnel` UDP with a domain target fails closed when `cfg.dns` rejects the domain without leaking to `SystemResolver` / `bootstrap`).
     6. `udp_domain_matched_before_ip_rules_skips_local_dns_lookup` & `an_unresolved_domain_goes_direct_only_when_no_ip_rule_was_skipped` (both TCP and UDP; uses a counting `SystemResolver` to prove 0 DNS calls when a top domain rule blocks/matches UDP before IP rules, and proves an unresolvable `.invalid` domain fails closed whenever an IP rule was skipped).
     7. Migrated `inbound.rs` suites against `FlowRouter`:
        - `another_member_takes_a_connection_the_first_could_not_open` (use a small cross-platform local SOCKS5 TCP forwarder helper in `tests.rs` instead of `#[cfg(unix)]` `crate::test_support::routed_udp::Peer` so this test compiles and runs on Windows too!)
        - `a_tun_flow_leaves_by_the_bridge_its_rule_names_until_a_reload`
        - `tun_flows_are_routed_by_the_name_they_start_with`
        - `resolve_rules_route_and_dial_what_they_found`
        - `an_address_is_routed_by_the_name_dns_answered_it_for`
        - `crate::proxy_sniff_tests::proxy_sniff_tests!(...)`
        - `#[cfg(unix)] async fn inbound_udp_crosses_every_hop_of_its_outbound()` (keep `use crate::test_support::routed_udp::{PASSWORD, Peer, dns_reply, front, trojan_peer};` scoped INSIDE this `#[cfg(unix)]` function so non-Unix builds never reference `crate::test_support`!).

6. **Verification & Commit (Step 5):**
   - Remember **Global Constraint 1 (`AGENTS.md` CI-First Rule)**: Do **NOT** run `cargo test`, `cargo check`, or `cargo clippy` locally!
   - Run:
     ```bash
     cargo fmt --all && cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files
     ```
   - Confirm every new file in `crates/honk-core/src/flow_router/` has `< 400` prod lines (`tests.rs` = `0` prod lines) and `#[cfg(test)] mod tests;` is on the last line of `flow_router/mod.rs`.
   - Perform a careful manual cross-feature / cross-OS compile audit (`#[cfg(feature = "native_api")]`, `#[cfg(not(feature = "native_api"))]`, `#[cfg(feature = "tailscale")]`, `#[cfg(not(unix))]` Windows, unused imports/variables under `-D warnings`).
   - Commit with GPG signature:
     ```bash
     TZ=Asia/Tokyo git commit -m "feat(core): add unified FlowRouter module with FlowDns and coherent snapshots"
     ```

---

### Task 2: Switch `UserspaceRouter` (including `userspace/tailscale.rs`) onto `FlowRouter`

**Files:**
- Modify: `crates/honk-core/src/userspace.rs`
- Modify: `crates/honk-core/src/userspace/bridge.rs`
- Modify: `crates/honk-core/src/userspace/inspect.rs`
- Modify: `crates/honk-core/src/userspace/reload.rs`
- Modify: `crates/honk-core/src/userspace/resolve.rs`
- Modify: `crates/honk-core/src/userspace/tailscale.rs`
- Delete: `crates/honk-core/src/userspace/failover.rs`

**Mandatory Pre-Read Before Writing Code:**
Inspect:
- `crates/honk-core/src/flow_router/{mod,dns,source,decide,dial}.rs` (created in Task 1)
- `crates/honk-core/src/userspace.rs` and all files in `crates/honk-core/src/userspace/`
- `crates/honk-clash-api/src/userspace.rs` and `crates/honk-native-api/src/userspace.rs` (read-only check of every `pub` method on `UserspaceRouter` they call so zero external callers break!)

**Exact Contracts to Implement:**

1. **`UserspaceState` & `UserspaceFlowSource` (Step 1):**
   - Store `bridges: Arc<crate::bridged::Bridges>` in `UserspaceState` (wrapping `Bridges::of(...)` in `Arc::new(...)`).
   - Store `policy_fingerprint: [u8; 32]` in `UserspaceState` (computed deterministically when `UserspaceState` is built — check `crate::reload_policy` / `crate::digest` or `serde_json` / `sha2::Sha256` over `cfg.routing` + `outbound_override`, matching how policy fingerprints are computed in `honk-core`, so any routing rule change changes `GenerationStamp::policy_fingerprint`!). Also compute `mode_id` in `UserspaceFlowSource::snapshot()` deterministically from `ModeState` (check `ModeState` methods in `crates/honk-core/src/experimental/mode.rs` so switching `Rule` <-> `Global` <-> `Direct` or Native mode changes `mode_id`!).
   - Implement `UserspaceFlowSource` (`impl FlowStateSource`) holding weak/shared handles to `UserspaceRouter`'s `state` (`parking_lot::RwLock<Arc<UserspaceState>>`), `endpoints` (`Arc<EndpointManager>`), `mode` (`SharedModeState`), `dns_service` (`parking_lot::Mutex<Option<honk_dns::DnsService>>` or read lock — check how `UserspaceRouter` stores its `DnsService` / `DnsResolver`! Wait: check `userspace.rs` carefully: does `UserspaceRouter` build a `DnsService` from `state.dns_resolver.forwarder()`? Inspect `userspace.rs` around `handle_dns` and `dns_resolver` so `FlowDns.service` always wraps the active `state.dns_resolver`!), `dns_names: honk_dns::ReverseMapping`, `os_resolver`, `outbound_override`, and `system_resolver` (`FlowDns::default_system_resolver()`, or test override seam if needed).
   - **CRITICAL (`B3` / `N2`)**: `UserspaceFlowSource` MUST construct `FlowDns` with:
     - `service: Some(honk_dns::DnsService::with_forwarder(state.dns_resolver.forwarder()))` (verify exact lightweight construction in `userspace.rs`!)
     - `reverse: Some(self.dns_names.clone())` (because `UserspaceRouter`'s persistent reverse mapping lives on `self.dns_names` across reloads!)
     - `default_dns_fallback: state.os_dns_fallback`
     - `system_fallback: SystemDnsFallback::UserspaceHostOrBesideTun`
     - `system_resolver`
   - Embed `flow_router: crate::flow_router::FlowRouter` inside `UserspaceRouter` (passing `tracker: Some(Arc::clone(&tracker))` and `process_lookup`).

2. **`interrupt_flows_on_change` Group ID alignment (Step 2):**
   - Because `FlowRouter` records group UUIDs (via `connection_tracker::captured_groups`) in `ConnectionTracker` `owner.groups`, update `UserspaceRouter::interrupt_flows_on_change(&self, groups: &GroupManager, group_configs: &[honk_config::node::Group])` to take `group_configs` explicitly (since `userspace/reload.rs:85` calls it BEFORE writing `new_state` into `self.state`!), map each interrupting group name to its `group.id.to_string()` from `group_configs` (falling back to name if not found), and pass that key to `self.tracker.snapshot_group(&group_key)`. Update both call sites (`from_config` / initialization and `userspace/reload.rs`).

3. **Delegate `InboundRouter` & Delete Duplicated Dialing Code (Step 3):**
   - Delegate `impl InboundRouter for UserspaceRouter` (`open_tcp`, `open_tcp_with_sniff`, `open_udp`, `open_udp_with_sniff`, `bridges`, `bridge_flow`, `record_inbounds`, `close_connections_to`, and `handle_dns` — verify `handle_dns` still updates `self.dns_names` reverse mapping identically!) and `UserspaceRouter::inbounds(&self)` (`inspect.rs:68`) directly to `self.flow_router`.
   - Delete `crates/honk-core/src/userspace/failover.rs` (`mod failover;`).
   - Delete duplicated inbound dialing/bridging helpers and fields from `userspace.rs`, `userspace/bridge.rs`, and `userspace/resolve.rs`: `dial_node`, `connect_tcp`, `open_udp_internal`, `grant_bridge`, `within_setup_limit`, `inbounds` mutex field on `UserspaceRouter`, and unused helpers (shrink or empty `userspace/bridge.rs` / `userspace/resolve.rs` cleanly — if a submodule becomes completely empty, remove its `mod` declaration and delete the file rather than leaving an empty file, or keep only what API inspection / tests genuinely use).
   - **MUST RETAIN** on `UserspaceRouter` for `honk-clash-api` / `honk-native-api` inspection paths: `decide`, `decide_with_meta`, `build_conn_info`, `resolve_outbound_name`, `is_known_resolver`, `effective_outbound`, and all `pub` methods in `userspace/inspect.rs`, `userspace/reload.rs`, `userspace/health.rs`.
   - Re-point the 3 `resolve_domain_addrs` unit tests in `userspace.rs` to test via `FlowDns` (preserving their exact behavioral assertions).

4. **Port Tailscale Test & Add Userspace UDP Pre-IP Domain-Block Regression Test (Step 4 — B6):**
   - In `crates/honk-core/src/userspace/tailscale.rs` (around lines 280–299), port `a_failed_dial_does_not_mark_the_tailnet_dead` from calling deleted `router.dial_node(...)` to routing through `router.open_tcp(&meta, &TargetAddr::Ip(peer)).await` 5 times and asserting the tailnet node is not marked dead / demoted in `alive_set`.
   - In `crates/honk-core/src/userspace.rs` `#[cfg(test)]`, add a regression test proving that `router.open_udp(&meta, &TargetAddr::Domain("blocked.invalid".into(), 443)).await` under a config with `{ "domain": ["blocked.invalid"], "outbound": "block" }` above `{ "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" }` fails with a block error (NOT `AddrNotAvailable` from premature local DNS resolution!).

5. **Verification & Commit (Step 5):**
   - Remember **Global Constraint 1 (`AGENTS.md` CI-First Rule)**: Do **NOT** run `cargo test`, `cargo check`, or `cargo clippy` locally!
   - Run:
     ```bash
     cargo fmt --all && cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files
     ```
   - Verify `crates/honk-core/src/userspace.rs` `prod_lines()` dropped significantly (from `1,463` down toward `~900–1,050`) and zero files exceed `1,500` prod lines.
   - Perform a manual cross-feature / cross-OS compile audit (`#[cfg(target_os = "windows")]`, `#[cfg(not(target_os = "windows"))]`, `#[cfg(feature = "tailscale")]`, `#[cfg(feature = "native_api")]`, unused imports under `-D warnings`).
   - Commit with GPG signature:
     ```bash
     TZ=Asia/Tokyo git commit -m "refactor(userspace): delegate InboundRouter to unified FlowRouter"
     ```

---

### Task 3: Add `flow_router/gateway.rs`, Switch `gateway.rs`, Delete `inbound.rs`, and Clean Up `honk-provider/server` (B5, B8 & N1)

**Files:**
- Create: `crates/honk-core/src/flow_router/gateway.rs`
- Modify: `crates/honk-core/src/flow_router/mod.rs`
- Modify: `crates/honk-core/src/runtime/gateway.rs`
- Modify: `crates/honk-core/src/lib.rs`
- Delete: `crates/honk-core/src/inbound.rs`
- Modify: `crates/honk-core/src/userspace/tailscale.rs`
- Modify: `crates/honk-provider/src/download_route.rs`
- Modify: `crates/honk-provider/Cargo.toml`
- Modify: `crates/honk-core/Cargo.toml`

**Mandatory Pre-Read Before Writing Code:**
Inspect:
- `crates/honk-core/src/control/reload/transaction.rs:710-745` (exact reload publication lock order & `policy_fingerprint`)
- `crates/honk-core/src/control/connection/handoff.rs:860-910` (how `ControlPlane` reads `mode`, `native.catalog.snapshot()`, `router`, `config`, `group_manager`, `runtime_registry`)
- `crates/honk-core/src/runtime/gateway.rs:1240-1520` and `abort_startup` definition in `gateway.rs`
- `crates/honk-provider/src/download_route.rs` (all `feature = "server"` items) and `crates/honk-core/src/tailscale/mod.rs:250-275` (`Tunnel::dial_with_guard` caller)
- `crates/honk-core/src/userspace/tailscale.rs:225-250` (`decision.unwrap().outbound_tag`)

**Exact Contracts to Implement:**

1. **`crates/honk-core/src/flow_router/gateway.rs` & `flow_router/mod.rs` (Step 1 — B1, B7, B8):**
   - In `crates/honk-core/src/flow_router/mod.rs`, add `#[cfg(all(unix, feature = "server"))] pub(crate) mod gateway;` ABOVE `#[cfg(test)] mod tests;` so `#[cfg(test)] mod tests;` remains on the **very last line** of `flow_router/mod.rs`!
   - Implement `pub(crate) struct GatewayFlowSource` in `flow_router/gateway.rs`:
     - Holds handles from `ControlPlane`:
       - `router: Arc<tokio::sync::RwLock<honk_router::Router>>`
       - `config: Arc<tokio::sync::RwLock<Arc<honk_config::Config>>>`
       - `group_manager: Arc<parking_lot::RwLock<Arc<honk_group::group::GroupManager>>>`
       - `runtime_registry: Arc<parking_lot::RwLock<Arc<honk_outbound::runtime::OutboundRuntimeRegistry>>>`
       - `endpoints: Option<Arc<honk_endpoint::EndpointManager>>`
       - `dns_service: Option<honk_dns::DnsService>`
       - `mode: crate::mode::SharedModeState`
       - `#[cfg(feature = "native_api")] native: Option<Arc<crate::observe::Observation>>`
       - `connect_timeout: Duration`
       - `bridges_cache: parking_lot::Mutex<(usize, Arc<crate::bridged::Bridges>)>` (keyed by `Arc::as_ptr(&initial_config) as usize`, **pre-seeded at construction** from initial `Arc<Config>` so `bridges_hint()` is immediately warm even before the first `snapshot()`!).
     - **`GatewayFlowSource::snapshot(&self)` lock ordering (CRITICAL — B1 & `transaction.rs:722-735`)**:
       1. `let router_guard = self.router.read().await;`
       2. `let config_guard = self.config.read().await;`
       3. While holding BOTH `router_guard` and `config_guard` (purely synchronous, ZERO `.await`):
          - `let router = router_guard.clone();`
          - `let config = Arc::clone(&*config_guard);`
          - `let groups = Arc::clone(&*self.group_manager.read());`
          - `let runtimes = Arc::clone(&*self.runtime_registry.read());`
          - `let mode = self.mode.read().clone();`
          - `#[cfg(feature = "native_api")] let native_catalog = self.native.as_ref().map(|n| n.catalog.snapshot());`
          - Refresh/read `bridges_cache` if `Arc::as_ptr(&config) as usize != cached_ptr` (`Bridges::of(config.nodes(), config.groups())`).
          - Compute `GenerationStamp { policy_fingerprint, mode_id }` deterministically from `(router/config, &mode)` (inspect `Router` / `Config` to see if `Router` already carries a fingerprint/digest or compute a fast 32-byte digest / pointer+generation stamp — wait: check `transaction.rs` and `honk_router::Router`! If `Router` or `Config` is replaced as a fresh `Arc<Config>` / `Router` on every reload, check what `GenerationStamp.policy_fingerprint` needs: when a reload keeps identical routing policy vs changes routing policy! Inspect `crate::reload_policy` / `crate::digest` in `crates/honk-core/src/` so `policy_fingerprint` reflects routing policy changes accurately and cheaply!).
       4. Drop guards in reverse order and return `FlowSnapshot` with `FlowDns { service: self.dns_service.clone(), reverse: self.dns_service.as_ref().map(|s| s.reverse.clone()), default_dns_fallback: false, system_fallback: SystemDnsFallback::MarkedBootstrap, system_resolver: FlowDns::default_system_resolver() }`.
     - `bridges_hint(&self)`: synchronously check `self.config.try_read()` to refresh `bridges_cache` if uncontended and `Arc::as_ptr` changed, then return `self.bridges_cache.lock().1.vias.clone()`.
   - In `flow_router/gateway.rs` `#[cfg(test)] mod tests` (at the bottom of `flow_router/gateway.rs`), add test 8 (`B8`):
     - `concurrent_reload_never_yields_torn_flow_snapshot`: spawns writer tasks simulating `transaction.rs:722-735` lock order (`router.write().await` -> `config.write().await` -> `group_manager.write()` -> `runtime_registry.write()`, updating matching generation tags across all 4 + `mode`) concurrently with reader tasks calling `GatewayFlowSource::snapshot().await` hundreds of times, asserting every returned `FlowSnapshot` has 100% matching generation tags across `config`, `router`, `groups`, and `runtimes` (zero torn snapshots, zero deadlocks).

2. **Wire `FlowRouter` + `GatewayFlowSource` & Fix `box_rt` Abort Cleanup in `crates/honk-core/src/runtime/gateway.rs` (Step 2):**
   - Hoist `clash_cfg`, `clash_modes`, `native_mode`, `mode_value`, `let mode_state: mode::SharedModeState = ...;`, and `control_plane.set_mode_state(mode_state.clone());` AHEAD of `let box_rt = ...` so `GatewayFlowSource` receives the live `mode_state.clone()`!
   - Replace `inbound::CoreInboundRouter::new(...)` with `FlowRouter` backed by `Arc::new(GatewayFlowSource::new(...))` (passing `control_plane.proxy_registry()`, `control_plane.connection_tracker()`, `control_plane.observation()` under `native_api`, `control_plane.dns_service()`, `ep_mgr`, `mode_state.clone()`, and process lookup if available on Unix or `None`).
   - Update `abort_startup` in `gateway.rs` to accept `box_rt: Option<box_runtime::BoxRuntime>` and call `if let Some(mut rt) = box_rt { rt.close().await; }` during startup rollback!
   - Route **every** error exit after `rt.start().await?` and before the main runtime loop (specifically: `start_datapath_flags_coordinator()`, `native_api_bridge.as_deref().ok_or_else(...)`, `bridge.start_listener(...)`, `clash_api_factory.ok_or_else(...)`, `factory(ClashApiLaunch { ... })`, `component.start(StartStage::Initialize).await`, and `component.start(StartStage::Start).await`) through `abort_startup(&mut control_plane, subscription_supervisor, box_rt, error).await` instead of bare `?` so `InboundServer` / `EndpointComponent` listeners never leak on startup abort!

3. **Delete `crates/honk-core/src/inbound.rs` (Step 3):**
   - Delete `crates/honk-core/src/inbound.rs` and remove `#[cfg(all(unix, feature = "server"))] pub mod inbound;` from `crates/honk-core/src/lib.rs`.
   - Check `git grep -n 'inbound::\|CoreInboundRouter' crates/` to ensure no remaining callers exist anywhere in the workspace.

4. **Clean Up `honk-provider/server` Completely (Step 4 — B5):**
   - In `crates/honk-core/src/userspace/tailscale.rs:238`, replace `decision.unwrap().outbound_tag == "block"` with `matches!(decision.unwrap().route, honk_provider::download_route::Route::Block)`.
   - In `crates/honk-provider/src/download_route.rs`, remove all 15 `feature = "server"` items:
     1. `DownloadProxy::manager` field & constructor assignments
     2. `DownloadProxy::family` field & constructor assignments
     3. `Decision::selection_chain`
     4. `Decision::outbound_tag`
     5. `Decision::rule_desc`
     6. `Decision::dial_addrs`
     7. `pub struct InboundRoutingContext<'a>` and its `impl`
     8. `struct Resolved`
     9. `fn needs_destination_ip`
     10. `Outbounds::inbound_sniff_plan`
     11. `Outbounds::inbound_outbound`
     12. `Outbounds::resolve_inbound`
     13. `Outbounds::decide_inbound`
     14. `DownloadProxy::report_dial`
     15. `DownloadProxy::alternatives`
     - Also simplify `Outbounds::decide_with_inbound` (drop `inbound_ctx` parameter / collapse into `decide`), change `Tunnel::dial_with_guard`'s attribute from `#[cfg(any(feature = "tailscale", feature = "server"))]` to `#[cfg(feature = "tailscale")]` (keeping it for `crates/honk-core/src/tailscale/mod.rs:262`), and delete any imports in `download_route.rs` that were only used by `feature = "server"` items!
   - In `crates/honk-provider/Cargo.toml`, delete `server = []`.
   - In `crates/honk-core/Cargo.toml`, remove `"honk-provider/server"` from the `server = [...]` feature list (keeping `server = ["userspace", "honk-inbound/server_inbounds"]`).

5. **Verification & Commit (Step 5 — N1 chained `&&` gate):**
   - Remember **Global Constraint 1 (`AGENTS.md` CI-First Rule)**: Do **NOT** run `cargo test`, `cargo check`, or `cargo clippy` locally!
   - Run the exact chained `&&` verification gate:
     ```bash
     cargo fmt --all && \
       cargo fmt --all -- --check && \
       out=$(python3 ci/check-arch-limits.py --strict-files) && \
       printf '%s\n' "$out" && \
       loc=$(printf '%s\n' "$out" | sed -n 's/^honk-core prod LOC: \([0-9]*\).*/\1/p') && \
       test -n "$loc" && test "$loc" -le 51916 && \
       ! git grep -n 'CoreInboundRouter\|honk-provider/server' crates/ && \
       ! git grep -n 'feature = "server"' crates/honk-provider/
     ```
   - Record the exact `honk-core prod LOC` number (and net delta vs `51,916` baseline) in your report!
   - Commit with GPG signature:
     ```bash
     TZ=Asia/Tokyo git commit -m "refactor(core): replace CoreInboundRouter with unified FlowRouter"
     ```

---

### Task 4: Changelog Fragment, Whole-Branch Review & GitHub Actions Full CI Gate

**Files:**
- Create: `changes/single-engine-phase1-flow-router.md`

**Steps:**
- [ ] **Step 1:** Read `changes/README.md` to confirm exact frontmatter/heading format, create `changes/single-engine-phase1-flow-router.md` (`Fixed`: gateway server inbounds honour Clash and Native mode overrides and resolve direct/IP-only outbounds through configured DNS instead of unmarked host DNS; `TrustTunnel` and `packetaddr` UDP outbounds honour configured DNS rules without leaking to bootstrap resolution; userspace UDP domain targets match domain routing rules before resolving DNS locally), and verify:
  ```bash
  python3 .github/ci/changelog.py render >/dev/null && cargo fmt --all -- --check
  ```
- [ ] **Step 2:** Commit `TZ=Asia/Tokyo git commit -m "docs(changelog): record unified FlowRouter fixes"` and verify `git log --oneline --first-parent -n 6` shows linear GPG-signed commits with zero merge commits.
- [ ] **Step 3:** Run Whole-Branch Review (`references/final-review.md` + `.agents/rules/review.md`) across `origin/testing..HEAD`.
- [ ] **Step 4:** Push `refactor/single-engine-phase1-flow-router` to `origin`, open PR against `testing` following `.github/pull_request_template.md`, wait for the automatic PR fast gate in bounded intervals (never `gh run watch` or `while sleep`), then add `ci:full` label and run `gh run rerun <run-id>` once to execute full CI (`features`, `windows`, `android-lint`, `smoke`, `aarch64`, `ebpf` VM gate), updating the PR body with exact run URL, lane conclusions, and `honk-core` prod LOC reduction.
