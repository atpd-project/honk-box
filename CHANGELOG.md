# Changelog

This changelog follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Entries live in [changes/](changes/) until release.

## [0.1.0-beta.22] - 2027-01-02

### Before you upgrade

Read the [migration page](https://github.com/atpd-project/honk-box/blob/v0.1.0-beta.22/doc/migration/en/v0.1.0-beta.22.md) ([中文](https://github.com/atpd-project/honk-box/blob/v0.1.0-beta.22/doc/migration/zh/v0.1.0-beta.22.md)) and run the new version's `honk-box check` on your configuration first.

- **The Clash API is gone.** honk does not start with a configuration that sets any other option than `default_mode` and `mode_list` under `experimental.clash_api`. Use `experimental.native_api`. zashboard v3.30.0 or later works with it as a backend of type `dae`; dashboards that know only the Clash API stop working.
- **There is one package per platform.** The `honk-box-server` packages are gone. On Debian and Ubuntu, run `sudo systemctl enable --now honk-box` once after upgrading from `honk-box-server`. On Windows, point services and scripts from `honk-server.exe` to `honk-box.exe`.

### Changed

- Replanned `honk-box` Cargo features around an adaptive single binary where client and server roles are always compiled and selected by config (`inbounds[]` / `outbounds[]`).
- Defined the user-facing Cargo features (`acme`, `cloudflared`, `ebpf`, `grpc`, `jemalloc`, `mcp`, `naive_outbound`, `quic`, `reality`, `tailscale`, `tsubasa`, `sing_api`, `wireguard`).
- Switched `honk-box` to opt-in defaults (`default = []`, aligned with sing-box, #363): `jemalloc` and all optional capabilities are explicitly listed per platform in release recipes (including `grpc` and the Windows server recipe), and a bare `cargo build` compiles only the adaptive light-protocol client+server.
- Deleted `native_api` as a Cargo feature (now always on in `honk-box` / `honk-core`; listener remains off until `experimental.native_api.enabled` is set).
- Deleted `server_inbounds`, `server`, `userspace`, `rprx`, and `dns_syslog` (now always on; remove them from `--features`).
- Deleted `native_api_ebpf` (use `--features ebpf`).
- Dropped the `with_*` feature prefix with no aliases.
- Updated feature gating and fail-closed behavior (#363): `mcp` gates both stdio and HTTP `POST /mcp`; `acme` fails closed when disabled; `quic` gates Hysteria2/TUIC inbound+outbound, DoQ/DoH3, and TrustTunnel/XHTTP H3 inbounds; `grpc` gates both outbound and inbound gRPC with no lite fallback; `reality` is cfg-only while BoringSSL uTLS fingerprints remain always available; `wireguard` gates both WireGuard and MASQUE outbound/endpoint; `jemalloc` is Unix-only (compile-time error on non-Unix); `v2ray_api` is decoupled from `clash_api` in both userspace and Unix eBPF gateway.
- Narrowed `naive_outbound` to gate only the outbound client (naive inbound is always on).
- Restricted `ebpf` to Linux/Android (explicitly enabling it on macOS/Windows produces a compile-time error).
- Unified `FlowRouter` pre-resolved stale-generation upgrades, UDP pre-establishment member failover, and unconnected direct UDP multi-address/multi-target handling.
- Shared 1–10s `connect_timeout_ms` clamping across gateway and userspace engines.
- The release packages for Linux, Windows and Android now have the same features, apart from what a platform cannot have. `mcp` is included in all of them.
- Memory telemetry in the native API reads its procfs and cgroup files in one blocking task instead of up to eight at once.
- Switched shipped Linux (`x86_64`/`aarch64` musl tarballs and `.deb`) and Windows (`x86_64` zip) release builds in `.github/workflows/build.yml` from `release-perf` back to the compact `release` profile (`opt-level = "z"` globally while optimizing `honk-box` for `-O3` Fat LTO plus crypto/QUIC/`honk-netstack`, protocol/transport/inbound/outbound/tun/core, and `tokio`/`tokio-util`/`futures-util`/`mio`/`bytes`/`socket2`/`boring`/`tokio-boring` at `opt-level = 3`, with `honk-dns`/`honk-router`/`honk-group` at `opt-level = 2`), and added `[profile.release-android]` (wired via `HONK_ANDROID_PROFILE=release-android`) preserving the exact pre-#394 Android optimization table so Android arm64 keeps its compact binary size (#394).
- Switch AnyTLS client `session_demux` to a single zero-copy 512 KiB `BytesMut` slab (matching `honk-inbound`) and make `TcpInbound` retention tracking lock-free (`AtomicUsize` + `AtomicU64`).
- Eliminate per-connection heap allocations, empty `ReverseMapping` mutex/clock overhead, non-Global mode node scans, and redundant outer `tokio::time::timeout` registration on the direct IP `FlowRouter` hot path.
- Cached a pre-built immutable `Arc<FlowSnapshot>` on `EngineStateHandles` (refreshed atomically on `publish_sync_view`, `set_os_resolver`, `set_outbound_override`, `set_native`, and epoch-validated against `ModeState` and `Observation` catalog updates) and made `FlowStateSource::snapshot()` synchronous, eliminating `#[async_trait]` `Box<dyn Future>` heap allocations and the 11-lock fanout on every snapshot read (#394).
- Reused a single `Arc<FlowSnapshot>` across `FlowRouter` connection setup (`prepare_with` → `sniff_plan_with` → `tcp_flow`/`udp_flow`/`bridge_flow` → `decide_flow_with`), added an atomic `is_current` fast path to `upgrade_stale`, and wired `handle_dns` directly to `FlowStateSource::dns_handles()` to bypass `FlowSnapshot` on every DNS query (#394).
- Replaced `watch::Receiver<bool>` in `honk-inbound::InboundShutdown` with a lock-free `AtomicBool` + `tokio::sync::Notify` signal and pinned `shutdown.wait()` outside hot TCP accept and per-packet UDP loops (`tproxy`, `redirect`, `direct`, `ss`, `ss2022`, `snell`, `vless`, `hysteria2`, `tuic`) with `biased;` `tokio::select!`, eliminating per-packet/per-accept `watch` `RwLock` contention, `Notify` waiter register/unlink churn, and select RNG overhead.
- Unified `honk-native-api` and embedded 43-tool MCP across Linux and Windows onto a single shared `EngineCore` control plane (`DatapathCapability` abstraction, userspace TCP/UDP/DNS flow observation, cross-platform `ControlMutationCommand::SelectGroup`, shared `EventHub`/`Observation` injection).
- honk refuses `--mock-ebpf` together with `-b`/`--bpf-object` or `--bpf-pin-root`, and refuses all three options on Windows.
- Replaced the standalone Windows CLI `--tun` bridge in `crates/honk-box/src/tun.rs` with pure synthesis into `InboundConfig::Tun` via `crates/honk-config/src/inbound/cli_tun.rs` (`synthesize_cli_tun`, `effective_tun_excluded_ifaces`, `CliTunOptions`, `CLI_TUN_TAG = "honk-cli-tun"`), applied uniformly across startup, reload, and validation entrypoints.
- Synthesized `--tun` defaults to `interface_name = "honk"`, `address = ["198.18.0.1/24"]`, `mtu = 9000`, `auto_route = strict_route = --auto-route`, reusing a single compatible explicit TUN with its original tag and rejecting zero/multiple matches or tag collisions before device/route setup; `--tun-dns` remains resolver-only.
- Moved `--tun --auto-route` bypass server IP collection to a startup-only snapshot (`collect_bypass_server_ips` -> `honk_inbound::tun::set_startup_bypass_ips`), excluded from `S`, `E`, config hash, and `restart_required_fields`.
- Unified `DaemonCli` flags across platforms/builds and implemented the 9-row post-load, post-synthesis backend selection matrix (`launch::decide_backend` and inline `runtime/gateway.rs`), with explicit `--outbound` rejection on eBPF inbounds and lazy `bpf_pin_root_or_default()`.
- Added portable `--store db` support to `UnifiedNativeApiComponent` via `PortableDbStartup`, acquiring exclusive `data_dir` lock (`lock_data_dir`) before `open_db` (and `instance_lock(false)` before BTF/netns/device setup for real eBPF).
- Retired the separate Windows server release package `honk-box-server-windows-x86_64.zip` (`honk-server.exe`). Windows now ships a single unified `honk-box-windows-x86_64.zip` (`honk-box.exe`) built with the same features as the other packages, embedded `wintun.dll` and WinDivert, and no eBPF.
- Upgrade path: repoint Windows services, scheduled tasks, shortcuts, and scripts from `honk-server.exe` to `honk-box.exe` with the same config JSON. In file mode on Windows, keep an explicit `-c`/`--config` or `-C`/`--config-directory` (there is no `%ProgramData%\honk\config.json` default, and `-D`/`--directory` alone is rejected). With `--store db`, pass a single explicit `-c`/`--config <file>` (`-C`, `-D` alone, and `stdin` are rejected).
- Rollback path: reinstall the previous release's `honk-box-server-windows-x86_64.zip` (`honk-server.exe`) and repoint service/script paths back to it; config JSON remains compatible.
- Unified userspace and Unix eBPF gateway engines onto a single cross-platform `EngineCore` and two-phase `Reloadable` `BoxRuntime`, with overlap-safe listener and endpoint port handover, bounded `AddrInUse` retries, and `CommittedDegraded` reporting.
- Added cross-platform `honk_platform::secure_fs` (Windows protected SID DACLs, reparse-point rejection, high-offset sentinel file locks, and atomic file replacement) so `StateDb` persistence and `SubscriptionSupervisor` work across Unix and Windows, while making `honk_core::observe` portable and isolating kernel trace dictionaries under `native_api_ebpf`.
- Enabled routing directly to bare proxy nodes in eBPF mode via compact `S1` synthetic single-node BPF slots, with `S1_SYNTHETIC_GROUP_LIMIT` redacted diagnostics, cold-UDP reuse fences, and fail-closed `Block` degradation for awaiting or removed subscription targets.
- Made userspace config reload, file persistence (`replace_source` and `reload_file`), and mode mutations daemon-owned so client disconnects mid-operation never leave in-memory state and disk out of sync.
- Dispatch `honk-box` at runtime between the portable `BoxRuntime` daemon (when the validated configuration has no `ebpf` inbound) and the eBPF datapath (when an `ebpf` inbound is present), unifying pre-dispatch validation, CLI TUN synthesis, feature admission, and backend selection across builds.
- Reject configurations declaring multiple `ebpf` inbounds during validation (`duplicate-ebpf-inbound`) instead of silently overwriting earlier entries.
- Unify the single-instance `ebpf` inbound into `InboundComponent` via cycle-free `InboundHandle` / `InboundFactory` traits and `GatewayEbpfFactory` (removing `EbpfInboundStub` and `InboundServer`'s silent skip), with idempotent `EbpfDatapathHandle` teardown, `EBPF_DRAIN_TIMEOUT` (25s) plus second-`SIGINT`/`SIGTERM` escalation, shared `EbpfInboundConfig::structural_eq` (`dial_mode`-only hot-reload), and `"inbounds.ebpf"` add/remove/modify restart guards. No config schema change. (#358)
- Unified Linux releases into a single static musl package per architecture (`honk-box-linux-{x86_64,aarch64}-musl.tar.gz` and `honk-box-linux-{x86_64,aarch64}.deb`), retiring `honk-box-server-linux-{x86_64,aarch64}-musl.tar.gz`, `honk-box-server-linux-{x86_64,aarch64}.deb`, `build-linux-server`, and `LINUX_SERVER_FEATURES`.
- Debian package `honk-box` declares `Provides`/`Replaces`/`Conflicts: honk-box-server`, ships the default template at `/usr/share/doc/honk-box/config.min.json`, installs `/etc/honk-box/config.json` on fresh installs, migrates `/etc/honk-box/server.json` with `cp -p` while preserving `server.json` as backup on upgrade, leaves existing `/etc/honk-box/config.json` untouched, and never deletes config files on removal.
- **Upgrade warning (`honk-box-server` → `honk-box`):** Upgrading from legacy `honk-box-server` stops and disables `honk-box-server.service` during old-package removal and does **not** auto-enable or auto-start `honk-box.service` (CI has no live-systemd upgrade test); run `sudo systemctl enable --now honk-box` once after upgrading.
- On Windows, the TUN moves packets on its own thread that waits on Wintun directly, which makes downloads faster and uses less memory. (#497)

### Fixed

- The Docker image builds again. The build could not find its default configuration file, and it downloaded `geoip.dat` and `geosite.dat`, which honk no longer reads.
- Name lookups work while the Docker container runs on a host with systemd-resolved. If you start honk without the repository's `docker-compose.yml`, also mount `/run/systemd/resolve`.
- Custom `clash_mode` names, `default_mode` and `mode_list` work without the Clash API. Switch modes through the native API.
- Subscription updates and reloads that change only nodes no longer fail when `dns.rules` use `rule_set`. The failure left every subscription at 0 nodes in userspace and TUN mode (#427).
- A rejected subscription update now logs a warning with the reason (#427).
- `honk-box` applies a configuration reload that arrives while it is still starting. The reload used to report success without opening, closing or changing any inbound or endpoint.
- Without an `ebpf` inbound, `SIGHUP` and `honk-box reload` with `--store db` reload the active configuration revision instead of the `-c` file.
- Without an `ebpf` inbound, the native API shows the configuration that a `SIGHUP` loaded, and reloads through it download new remote rule sets.
- Ctrl-C during a `SIGHUP` reload stops honk-box once the reload finishes. Before, instances without an `ebpf` inbound ignored it.
- Tear down and rebuild direct UDP DNS `UdpPool` shards after socket-invalidating local errors: handle `libc::SO_EE_ORIGIN_LOCAL` `MSG_ERRQUEUE` errors and Unix `EACCES` in `send_invalidated_socket`, wake `receive_loop` immediately via `Notify` on `stop()`/`close()`, and evict stopped shards with a single transparent rebuild in `exchange_udp_shards` (#376).
- A `SIGHUP` that arrives while honk-box is still starting, for example from `honk-box reload`, no longer kills the process. The reload runs once start-up has finished.
- Skip blocking eBPF re-drain and slot lock wait in `EbpfDatapathHandle::finalize_shutdown` after `EBPF_DRAIN_TIMEOUT` expires so shutdown stays bounded while keeping second-signal escalation intact, and add concurrent real-handle drain/finalize and timeout tests (`crates/honk-core/src/runtime/ebpf_component.rs`).
- Formatted JSON route rule expressions in `/api/v1/rules` and `/api/v1/routing/trace` in `sing-box` style (`key=val`, `key=[v1 v2]`, `&&`/`||`, `!(...)`), omitting non-condition metadata (`outbound`, `action`, `name`, `mark`, `_*` comments) and expanding `not` blocks per field instead of exposing raw JSON rule objects.
- Skipped non-routing action rules (`sniff`, `resolve`, `hijack-dns`, `route-options`) in `honk_config::json_edit::source_indices` so subsequent route rules align with their own source location and expression.
- Align `suspend`/`resume` OpenAPI contract responses with `404 capability_not_supported` and advertise `runtime_mode` under discovery `links["x-honk"]`.
- Update the audited native SSE log target allowlist for the extracted `honk-native-api` crate, admitting `native HTTP listener recovered` and `native_api: rejected anonymous write request` while continuing to withhold remote `peer_ip`, `domain`, and rejection `status` values.
- Starting two honk processes at once on a new data directory no longer fails with "foreign application id or a newer schema".
- Resolve `route.default_domain_resolver` DNS-server tags centrally via `Config::resolve_default_domain_resolver` across all runtime consumers (supporting IPv4/IPv6 numeric literals and plain `udp`/`tcp` server tags, and failing closed on unknown tags, unsupported protocols, hostname endpoints, and malformed literals), fixing Android bootstrap DNS resolution without `/etc/resolv.conf` (#378).
- Install and hot-reload the global bootstrap resolver on the userspace / `BoxRuntime` daemon path (`run_userspace_daemon`, `EngineCore::build_with_observation`, and `EngineCore::reload_config`) before remote rule-set fetches, subscription fetches, or outbound dials (#378).
- Create a crash-consistent, permission-preserving `honk.db.v<old_version>.bak` snapshot via SQLite's online backup API before any in-place `honk.db` schema upgrade, retaining the newest 2 backups and aborting migration fail-closed (`StateError::BackupFailed`) if the backup cannot be written (#378).
- Fixed QUIC BBRv3 throughput stalling at ~7-10 Mbit/s on high-RTT links (e.g. 120 ms RTT) by bumping `honk-quinn` (`fe78db4d`): BBRv3 now measures first-ACK RTT directly from packet send time (avoiding `min_rtt` poisoning by `initial_rtt = 20ms`), runs model/control updates once per ACK frame in `on_end_acks()` after `GenerateRateSample`, clears stale `delivery_rate` when `interval < min_rtt`, and snapshots `cwnd >= inflight_longterm` before `ProbeBw(Up)` raises `inflight_longterm`.
- Raised `Hy2CongestionConfig` BBR fallback initial congestion window from 64 KiB to 256 KiB to match TUIC and Hysteria2 outbound BBR defaults.
- An old `cache.db` that holds a saved Clash mode is now imported and removed on the first start. honk used to keep it and read it again on every start.
- honk no longer deletes an old `cache.db` that also holds the saved choices of another instance (`cache_id`).
- Gateway server inbounds honour Clash and Native mode overrides and resolve direct and IP-only outbounds through configured DNS instead of unmarked host DNS.
- `TrustTunnel` and `packetaddr` UDP outbounds honour configured DNS rules without falling back to bootstrap resolution.
- Userspace UDP domain targets match domain routing rules before resolving DNS locally.
- Decouple non-ephemeral Tailscale node identities from `state/honk.db` into private, schema-free `<root>/state/tailscale/<sha256>.identity.json` files (`0700`/`0600`, atomic write + directory sync) with automatic one-time migration from legacy `tailscale_state` rows, dual-write rollback mirroring (newer `updated_at` wins, ties go to file), and merged read-only `inspect_tailscale_state` reporting (#399).
- Fail closed before starting any Tailscale engine (and before submitting `auth_key`) when a non-ephemeral instance's identity is missing or corrupt despite prior state evidence (`honk.db`, `honk.db.corrupt`, `honk.db.v*.bak`, or an unreadable/unsupported database), attempting read-only recovery from the newest `honk.db.v*.bak` first (#399).

### Removed

- The Clash API is gone, together with the `clash_api` build feature. `experimental.clash_api` accepts only `default_mode` and `mode_list`; any other setting is refused with an error that points to `experimental.native_api`.
- `honk-box api` no longer has `status`, `version`, `outbounds`, `group`, `mode`, `connection` and `reload`, which spoke only to the Clash API. `honk-box reload` still reloads.
- The `v2ray_api` build feature is now called `sing_api`. It still adds the sing-box `services[type=api]`, whose dashboard now also shows logs, and the release packages still do not include it.

### Only in builds from source

The release packages do not include these. Build with `--features tsubasa` or `--features sing_api`.

- Tsubasa: a node with `look: quic` and a site name in `sni` opens its session like Chrome 159 opens an HTTP/3 connection to that site. The handshake takes one round trip and is post-quantum. It works with one path only for now: `paths` above 1, `server_ports`, `also` and `obfs` are refused next to it.
- Tsubasa: an inbound answers such sessions by itself, without a setting. It does not stand in for a real site yet: whoever probes it with something else gets no answer, which a website would give.
- Tsubasa can spread one connection over several UDP paths, set with `paths`, `server_ports` and `also`.
- A Tsubasa connection no longer hangs or fails when packets are lost or arrive out of order while it starts.
- Tsubasa transfers no longer collapse when acknowledgements take longer than 120 ms, as on distant or busy servers.
- Tsubasa `CAP_ALONG` (bit 17): sliding-window FEC on client and server, with a per-path `came` bitmap in reports.
- Tsubasa lossy-WAN benchmark (`ci/tsubasa-bench-wan.py`) and an on-demand `bench_wan` workflow job.
- Tsubasa paths find their rate from one-way delay and delivery rate. A short, slower stretch of sending tells loss of the path itself from loss caused by sending too fast; moderate jitter, route changes and quiet times do not slow the sender for long.
- Tsubasa sends bulk data in stripes of up to 48 packets, and repairs are built when they are sent, so they do not pile up.
- Tsubasa resends `ServerHello` under loss, keeps TCP frames that arrive before their `Open`, and ends a finished stream on a `SEEN` report too.
- Tsubasa finds the longest packet a path takes and keeps to it. Connections over links that drop long packets, such as some tunnels and mobile networks, work instead of hanging.
- Tsubasa keeps to the packet sizes its peer declares, and answers size probes with packets of exactly the size asked for.
- Tsubasa marks its packets not to be fragmented (Linux and Android) and does not send packets that are longer than the first link takes.
- Large downloads through an official Tsubasa v314.03 server no longer stall.
- Tsubasa path Reports keep the newest packet number when packets arrive out of order.
- UDP through a Tsubasa server that sends error correction no longer loses every reply.
- A Tsubasa server no longer stops answering a client that is idle right after the handshake.
- Cancelling downloads or uploads no longer blocks every other connection on the same Tsubasa session.
- A Tsubasa client using obfuscation can reconnect from the same address right after a crash, instead of waiting for the server's idle timeout.
- Tsubasa waits longer between resends while the other side does not answer, instead of sending everything again every 120 ms.
- A Tsubasa UDP flow closed right after sending no longer sends the close ahead of its last datagrams, which made the peer drop them, and many closed flows no longer make new flows lose their first datagram.
- A long-lived Tsubasa session no longer keeps a record of every TCP connection that has finished.
- After an outage, Tsubasa resends lost packets at the normal pace again instead of waiting up to 4 seconds.
- UDP between honk and official Tsubasa v314.03 programs works: an official client's datagrams no longer get lost at a honk server, and a honk client's no longer arrive with extra bytes in front. Datagrams longer than a packet go through as well. Update both ends together when both are honk.
- The sing-box API service (`services` of type `api`) accepts gRPC-Web over WebSocket (`grpc-websockets`), so panels that use it, such as `ruaue/zashboard`, get live data.
- Opening the sing-box dashboard page at the moment its first download finished no longer returns an empty page.

### Internal

- TC program verification and startup prebinding moved out of `bindings.rs` into `bindings/load.rs`, so no production file exceeds the size limit. No behaviour change (#382 A3).
- `honk-dns` asks for outbound paths and reports its exchanges through the `DnsPaths` contract in `honk-adapter`, which `honk-group` implements, and no longer depends on `honk-group`. No behaviour change; the `honk-dns -> honk_group::` ceiling drops from `41` to `0` (#382 B4b).
- `honk-ebpf-runtime` no longer depends on `honk-dns` or `honk-group`: it takes statistics, trace records and address families from the crates below, and the control plane answers its two questions about a group. No behaviour change (#382 B6).
- The accepted configuration sources, their digests and the start-up reload policy moved from `honk-core` to `honk-config`.
- The native API admits and activates an operator configuration through interfaces in `honk-adapter`; `honk-core` implements them and `honk-box` passes them in.
- The engine phase, build information, Tailscale control errors and janitor telemetry the native API reports moved out of `honk-core`.
- The engine reads its attached `BoxRuntime` through one accessor instead of three separate upgrades of the weak link, and tests pin that an unchanged reload still runs while a component is degraded (#382 E2).
- TCP flow ownership and UDP slot ownership moved out of `control/connection/handoff.rs` into `tcp_flow.rs` and `udp_group.rs`, and the connection files name what they import instead of taking everything from `control`. No behaviour change (#382 E3).
- The captured packet route type lives with UDP endpoint admission, so `udp_endpoint` no longer refers back to `udp_ingress`. No behaviour change (#382 E4).
- Linux musl release builds now route rustc through pinned sccache (GHA cache backend, per-arch/profile isolation) so unchanged workspace crates are not recompiled every run. Feature branches read the cache only; `testing`/`main`/`stable` write it. The shipped profile, features, and fat-LTO final link are unchanged.
- Eliminated the 5 real `dead_code` / `unused_imports` warnings from PR #367 CI run `52441859997` without adding `#[allow(dead_code)]` or `#[allow(unused_*)]` attributes and without touching protected kernel paths.
- `crates/honk-dns/src/transport/doh3.rs`: gated `Doh3Client::with_quic_config` with `#[cfg(any(feature = "quic", all(unix, test)))]`.
- `crates/honk-dns/src/transport/doq.rs`: gated `DoqClient::with_quic_config` with `#[cfg(any(feature = "quic", all(unix, test)))]`.
- `crates/honk-dns/src/transport/quic.rs`: gated `SharedQuicEndpoint::new` with `#[cfg(any(feature = "quic", all(unix, test), all(test, feature = "native_api")))]`.
- `crates/honk-native-api/src/gateway/config_write.rs` and `portable.rs`: removed the dead non-Unix `remove_stale_temporaries` stub and its unused re-export.
- `crates/honk-transport/src/tx_pipeline.rs`: tightened `MAX_CONCURRENT_PIPELINES` from `#[cfg(any(unix, test))]` to `#[cfg(unix)]`.
- Intentionally retained `Doh3Client::new` / `new_tracked` and `DoqClient::new` (public API error stubs without `quic`), `crates/honk-core/src/flow_sniff.rs:165` (`test_packets::ECH`, used by unconditional `#[cfg(test)]` tests in `crates/honk-core/src/userspace.rs`), and the informational `honk-ebpf-runtime` build-script notice.
- Gate the `TestRouter::shared_outbounds` and `dns_resolver` test helpers (and the `DnsResolver` import) behind `feature = "tailscale"`, matching their only callers, so builds without the tailscale feature no longer warn about dead code.
- Disable default `rustls-ring` and `platform-verifier` features on workspace `quinn` and `quinn-proto` (`default-features = false`, enabling only `runtime-tokio`, `ring`, `log`, `bloom` for `quinn` and `ring`, `log`, `bloom` for `quinn-proto`), keeping `quinn/rustls-ring` scoped strictly to test `[dev-dependencies]` and `honk-transport/test_util` (#394).
- Add `ci/check-rustls-guard.py` (with unit tests in `ci/test-check-rustls-guard.py`) to the ordinary-PR `lint` fast-gate lane so any regression reintroducing `rustls` via `quinn`, `quinn-proto`, `reqwest`, or non-ACME `hyper-rustls` paths fails CI immediately.
- Extracted the marked/routed BoringSSL HTTP/1.1 client from `honk-provider::marked_http` into `honk-transport::http_client` with a streaming `HttpTransport` trait, explicit `DialPolicy` (`MarkedDirect` / `ViaOutbound`), and URL/credential redaction helpers.
- Migrated all `marked_http` consumers (`honk-provider` subscriptions, remote rule-sets, geodata refreshes, dashboard downloads, and `honk-box` WARP CLI) onto `honk-transport::http_client`.
- Migrated `honk-service` ACME (`instant-acme` via custom `HttpClient` adapter) and Cloudflare DNS-01 HTTPS requests onto `honk-transport::http_client`, dropping `hyper-rustls` from `instant-acme` and removing `reqwest` from `honk-service` and `honk-provider`.
- Tightened `ci/check-rustls-guard.py` (and `ci/test-check-rustls-guard.py`) to remove the temporary `instant-acme` allowlist and enforce strict zero `rustls` / `rustls-webpki` / `rustls-platform-verifier` / `hyper-rustls` across all shipped Linux feature sets including `acme`.
- Pass `--new-run`, `--date`, and `--commit` to `tools/generate_index.py` when archiving Windows benchmark runs to the `bench` branch so newly archived runs record accurate metadata before commit.
- The sing-box `services[type=api]` lives in the new `honk-sing-api` crate and calls the engine directly.
- Removed crate-level `#![cfg_attr(not(all(unix, feature = "ebpf")), allow(dead_code))]` from `honk-core` and `honk-native-api`, tightening `#[cfg(...)]` gates across both crates and narrowing justified schema/pool allows to item or module scope.
- Updated `ci/check-arch-limits.py` to recognize `#[cfg(all(..., test))] mod tests` when counting production lines.
- Consolidate duplicated `ControlPlane` runtime state (`reload_lock`, `state_db`, `cache_db`, `mode_db`, `state_tick`, `quic_score_target`, `phase`, `native`, `subscriptions`, `mode_state`, and shared `Arc` handles) into `EngineCore` so `ControlPlane` retains `Arc<EngineCore>`, datapath-exclusive state, and gateway-only control-plane/runtime handles (`log_files`, `configuration`, `native_owner`, `ui_download`, `startup_downgrades`, `dns_audit`, `dns_controller`, `dns_resolver`).
- Unify `honk_core::control` into a single unconditional module in `crates/honk-core/src/lib.rs`, gating eBPF-only items inside `crates/honk-core/src/control/mod.rs`.
- Fix `ci/check-arch-limits.py` production SLOC counting to exclude `*_tests/` / `tests_*` test modules and count production code after early `#[cfg(test)]` items, recalibrate `honk-core` soft/hard limits (`45,000`/`48,000`), add ratcheted legacy file-size exceptions for `bindings.rs` (`1,676`) and `sing_box.rs` (`1,649`), add reverse-dependency edge ceilings for #382, and wire `ci/test-check-arch-limits.py` into CI (#382 A1).
- Split `crates/honk-provider/src/subscription/json/sing_box.rs` (1,649 prod SLOC) via a pure move of shared packet-network, multiplex/UoT, stream-transport, TLS/REALITY, and QUIC option parsers into `sing_box/options.rs`, bringing both files below the 1,500-SLOC limit and removing the legacy exception from `ci/check-arch-limits.py` (#382 A2).
- Unwrap `h2::Error::get_io()` inside `honk_transport::error::find_packet_rejection` (and re-export `packet_rejection` / `is_packet_rejection` from `honk-outbound`) so HTTP/2 packet rejections are detected identically without going through `honk-outbound` (#382 B1).
- Import `honk-adapter` and `honk-transport` types directly in `honk-dns` instead of via `honk_outbound::` re-exports, lowering the `honk-dns -> honk_outbound::` reverse-dependency ceiling from `138` to `20` (#382 B1).
- Move DNS atomic statistics (`stats.rs` and `stats/snapshot.rs`) down from `honk-dns` to `honk-adapter::dns_stats`, keeping `honk_dns::stats` as a re-export (no changes to `honk-ebpf-runtime`, whose imports move in B6), switching `honk-provider` to `honk_adapter::dns_stats`, removing `honk-dns` from `honk-provider`'s `[dependencies]`, and lowering the `honk-provider -> honk_dns::` ceiling from `1` to `0` (#382 B2).
- Move dial failure classification and the QUIC endpoint over a proxied packet transport from `honk-outbound` to `honk-transport` without changing behaviour. `honk-outbound` still exports them, `honk-dns` takes them from `honk-transport`, and the `honk-dns -> honk_outbound::` ceiling drops from `20` to `11` (#382 B3a).
- `honk-dns` dials through the `DnsDialer` contract in `honk-adapter` instead of calling `honk-outbound`, which now implements it. Queries through a node behave as before; the `honk-dns -> honk_outbound::` ceiling drops from `11` to `0` (#382 B3b).
- Move the plain selection and dial data that `honk-dns` reads out of `honk-group` into `honk-config` and `honk-adapter`, and the control APIs' selection values into `honk-group`. `honk-group` still exports the moved types.
- Remove the live group and router handles of the DNS upstream pool, which each generation's snapshots had already replaced. Behaviour is unchanged; the `honk-dns -> honk_group::` ceiling drops from `53` to `41` (#382 B4a).
- Move the routed download dialing/Score implementation (`Outbounds`, `SharedOutbounds`, `Route`, `DownloadProxy`, `Tunnel`, `admit`, `settlement`) and `ntp.rs` upward from `honk-provider` into `honk-core`, keep pure types + `fetch_direct` + `DownloadRouter`/`DownloadSession` seam in `honk-provider`, and ratchet `honk-provider` reverse-dep ceilings (`honk_outbound: 13 -> 5`, `honk_group: 6 -> 2`) (#382 B5).
- Move shared plain-TCP unwrap (`PlainTcpUnwrap`, `DeferredPlainTcp`, `try_unwrap_plain_tcp`, `is_deferred_plain_tcp`), Windows QUIC relay-runtime tagging (`RelayRuntimeStream`, `try_take_relay_runtime`), and packet error classification (`PacketErrorClass`, `packet_error_class`, `io_packet_rejection`) down into `honk-transport`, point `honk-inbound` directly at `honk-proto-snell`, `honk-proto-hysteria2` (optional under `quic`), and `honk-transport`, remove `honk-outbound` from `honk-inbound`'s `[dependencies]`/`[features]`, and ratchet `honk-inbound -> honk_outbound::` from `17` to `0` (#382 B7).
- Inject `SsmServerRegistry` / `SsmServerHandle` into `honk_service::ssmapi::SsmApiService` from `honk-core` (`box_runtime.rs`), removing `honk-service`'s dependency on `honk-inbound` and lowering the `honk-service -> honk_inbound::` reverse-dependency ceiling from `1` to `0` (#382 B8).
- Move the four concrete lifecycle managers out of `honk-adapter`: `CertificateProviderManager` and `ServiceManager` to `honk-service` (`honk_service::manager`), and `HttpClientManager` and `ProviderManager` to `honk-core` (`honk_core::box_runtime::managers`), leaving only contracts and shared types/helpers in `honk-adapter` and removing its unused `parking_lot` dev-dependency (#382 C1).
- Move `mcp_tools.rs`, `mcp_dispatch.rs`, `SHARED_MCP_TOOLS`, `is_read_only_mcp_tool`, `SseFrame`, `parse_sse_frame`, and `encode_path_segment` out of `honk-adapter` into `honk-mcp`, wire `honk-native-api`'s optional `mcp = ["dep:honk-mcp"]` feature, and reconcile all 43 shared MCP tool definitions 1:1 with zero drift (#382 C2).
- Extract standalone `honk-observe` crate (`vocab`, `rules`, `catalog` identity/revision, and bounded `flows` store/records/producer) out of `honk-dns` with zero `honk-dns`, `honk-group`, or `honk-core` dependencies; retain DNS-internal and `honk-group`-typed helpers plus `pub use` shims in `honk-dns` (zero edits to `honk-ebpf-runtime`), migrate `honk-native-api` directly onto `honk-observe`, and ratchet `honk-native-api -> honk_core::` from `107` to `65` (#382 D1).
- Group 15 of `EngineCore`'s 31 top-level fields into four domain sub-structs (`EngineDns`, `EnginePersistence`, `EngineSubscriptions`, `EngineMutations`), reducing `EngineCore` to 20 top-level fields with behavior and lock ordering unchanged (#382 E1).
- Updated build feature documentation across `doc/en/`, `doc/zh/`, and `doc/zh-TW/`, and synced stale feature references in `AGENTS.md`.
- Updated `ci/build-android.sh`, `ci/check-shipped-recipes.py`, `.github/ci/build-deb.sh`, `.github/ci/render-release-body.py`, `.github/workflows/bench.yml`, `.github/workflows/stress-compare.yml`, `.agents/rules/release.md`, and `.agents/skills/honk-release/SKILL.md` to default to and enforce `release` / `release-android` while keeping `[profile.release-perf]` available as an opt-in benchmark profile.
- Deleted `crates/honk-box/src/tun.rs` (179 lines) after moving runtime hosting to `honk_inbound::tun::start` and `honk_core::box_runtime::InboundComponent` with bounded 8s close drain, `clear_bootstrap_cache()`, and `keep_running` restart on device loss.
- Merged `crates/honk-box/src/core_entry.rs` and `mod userspace_entry` into a single `main()` and unified daemon runner in `crates/honk-box/src/main.rs`, deleting dual `main()` selection, `Cli::select_datapath()`, `Cli::userspace_only`, and `preload_startup_btf()`.
- Replaced `EngineBackgroundComponent::gateway_mode` with `external_startup`, `with_gateway_supervisor` with `with_prepared_supervisor`, and `publish_userspace_instance` with `lock_data_dir`.
- Documented Windows single-package artifacts, explicit config source rules, and removed stale `core`-feature references across `README.md`, `README.zh.md`, `doc/en/`, `doc/zh/`, `doc/zh-TW/`, and `.agents/rules/release.md`.
- Remove the retired `crates/honk-core/src/userspace.rs` and `crates/honk-core/src/userspace/{decide,inspect,bridge,resolve}.rs` thin `UserspaceRouter` facade (`-529` prod lines; `honk-core` prod LOC `50,200 -> 49,671`) and its `pub mod userspace;` export.
- Switch `crates/honk-box/src/main.rs` and `crates/honk-core/src/box_runtime.rs` tests directly to `EngineCore`, `FlowRouter`, and `honk_transport::util::set_wan_device`.
- Migrate all 80 unit tests verbatim into `crates/honk-core/src/engine/router_tests.rs` (plus `bridge_tests.rs` and `resolve_tests.rs`) and refresh stale `.agents/rules/native-api.md` wording.
- Replaced `.github/ci/build-server-deb.sh` and `install/honk-server.service` with `.github/ci/build-deb.sh` and `install/honk-box.service` (`Type=simple`, `LimitMEMLOCK=infinity`, `ExecStart=/usr/bin/honk-box -c /etc/honk-box/config.json`, `Alias=honk-box-server.service`).
- Added `.github/ci/test-deb-package.sh` and wired it into the `scripts` CI job to verify `.deb` metadata, fresh install, legacy `honk-box-server` upgrade migration, existing `config.json` preservation, and `Alias=honk-box-server.service`.
- Updated release notes rendering, release workflow verification, `README.md`, `README.zh.md`, `doc/{en,zh,zh-TW}/{how-to-start.md,reference/api.md,design/overview.md}`, and `.agents/rules/release.md` for the unified Linux package set.
- Added `honk_adapter::RuntimeControlPort` (along with neutral `RuntimeModeSnapshot`, `SelectionNetworkScope`, `SelectionResult`, and `ControlError` types) and routed `honk-native-api` runtime mode and native group selection/override mutations through it, lowering the frozen `honk-native-api` production `honk_core::` direct-reference ceiling in `ci/check-arch-limits.py`.
- Split `crates/honk-core/src/tailscale/mod.rs` by domain into `transport.rs` (`CoreTailscaleTransport`, `dial_routed`), `inbound.rs` (`CoreInboundForwarder`, UDP NAT), and `mod.rs` (`TailscaleManager`, snapshots, identity helpers) with unchanged public API and behavior.
- The Windows TUN driver passes the Windows lint again. (#499)

## [0.1.0-beta.21] - 2026-12-27

### Performance Highlights

Verified head-to-head benchmark gains of `honk-box` (`release-perf` LTO) against `sing-box`, `concord`, and `shoes`:

- **AWS 20G Soft-Router Full-Protocol Stress Suite (Kernel `7.0.0-1018-aws`, `12s` stages, `128` HTTP conns, `1,000` hold conns, archived to `bench` at `runs/52126517774`)**:
  - **vs. `sing-box` (eBPF & TUN Go)**: **33/33 (100%)** clean sweep across all 11 comparable protocols on 8-stream TCP, HTTP RPS, and Peak HWM — eBPF Direct **133.86 Gbps** at `0.1%` CPU (`+112.1%` vs. `sing-box` eBPF `socket_assign` `63.10 Gbps`), **187.4k RPS** (`+56.3%`), **30,643 CPS** (`3.99x`), **398.4k PPS** 64B UDP (`5.14x`), **94.6k QPS** DNS (`2.59x`), and **41.17 MiB** idle RSS (`-49.6%` Peak HWM); encrypted proxy 8-stream TCP `+19.5%` to `+71.5%` (`ss-aead` **31.78 Gbps** `+71.5%`, `hysteria2` **5.96 Gbps** `+69.0%`, `trojan` **30.99 Gbps** `+67.6%`, `vless-vision` **29.03 Gbps** `+64.4%`, `vless-tls` **28.65 Gbps** `+60.6%`, `tuic` **5.51 Gbps** `+49.1%`, `ss-2022` **28.90 Gbps** `+47.8%`, `snell-v6` **22.10 Gbps** `+44.0%`, `anytls` **23.72 Gbps** `+22.7%`, `vmess` **20.20 Gbps** `+19.5%`) with `-24.4%` to `-49.6%` lower Peak HWM.
  - **TProxy & Userspace Linux TUN (`honk_tproxy_direct`, `honk_tun_direct`, `honk_tun_redirect_direct`)**:
    - **TProxy**: Boxed non-splice fallback futures out of the `splice(2)` fast-path frame (`~8.5 KiB` saved per idle connection) with per-chunk Tokio cooperative budget accounting — **64.66–69.13 Gbps** 8-stream / **50.08–50.89 Gbps** 1-stream TCP (`+2.2%` to `+5.9%` ahead of `concord` TProxy), **132.6k–134.8k RPS** (`+7.3%` to `+8.4%`), **23,225–23,407 CPS** (`1.98x–2.05x` `concord`), and **42.84 MiB** 1,000-connection Peak HWM (`-12.9%` vs. prior baseline).
    - **Userspace Linux TUN**: Batched 64-slot GSO/TSO `poll_recv_batch` (`1 MiB` drain per readiness wakeup) + lock-free `SocketReady` fast path — **53.78 Gbps** pure userspace 8-stream TCP (`+182.2%` vs. `sing-box` pure Go TUN `19.06 Gbps`, `-61.0%` Peak HWM `91.33` vs. `234.30 MiB`, and **61.77 MiB** post-12s recovery RSS `-11.9%`), **30,256 CPS** (`+49.9%` vs. `concord` TUN, `3.42x` `sing-box` pure Go TUN), and **65.16–68.05 Gbps** with `auto_redirect` (`+5.2%` TCP / `-48.2%` Peak HWM vs. `sing-box` `auto_redirect`).
  - **Memory Footprint**: **17/17 (100%)** scenarios reduced startup idle RSS, **14/17** reduced Peak HWM, and **4/4 (100%)** Direct datapaths reduced 1,000-connection post-recovery RSS (`-4.6%` to `-12.6%`) compared to the prior Diamond Baseline (`51442927086`).
- **Cross-Platform Full-Protocol E2E & Throughput Gate (Linux & Windows, archived at `runs/windows-52088929751`)**:
  - **65/65 (100%) E2E protocol & transport checks pass**: Linux **43/44** throughput wins vs. `sing-box` and **18/18** vs. `shoes`; Windows x64 Dual-End **28/28** and Client **44/44** clean sweep vs. `sing-box.exe`, with Windows Wintun 1-stream uplink `+27.7%` and Peak Working Set `-40.6%`.

### Added

- Linux eBPF musl release builds now include the `tailscale` feature by default, enabling `tailscale`, `wireguard`, and `masque` endpoints out of the box. (#241)
- An outbound of type `bridge` loads as a direct connection and gives a warning. One with `interface` is refused. (#248)
- `experimental.clash_api.access_control_allow_origin` names the web pages that may use the Clash API. Browsers keep other sites from reading responses, and honk refuses their WebSocket connections. Without a `secret`, a page listed by its full origin may use the API. (#248)
- `experimental.clash_api.access_control_allow_private_network` lets a dashboard on a public site reach the API on a private address. (#248)
- DNS rules accept `preferred_by`. It lists DNS servers of type `tailscale`, `hosts` or `local` and matches the names those servers know themselves, so a tailnet's names need no `domain_suffix` rule. (#255)
- Route rules accept `wifi_ssid` (Linux, Windows and rooted Android) and `default_interface_address`, with the meaning they have in sing-box. (#252)
- Route rules accept `preferred_by` for a `wireguard` endpoint and for a `tailscale` endpoint without `accept_routes`. It matches the addresses the endpoint carries, not names. (#248)
- `providers[].override_dialer.domain_resolver` and `domain_resolver` on proxy outbounds pick the DNS server, and optionally the strategy, that looks up proxy server names. Both were refused before. The server is dialed directly for these lookups, or through its `detour` if it has one. (#258)
- The userspace engine (Windows, `tun` and server inbounds) now applies `subtag` DNS rules and `use_host` aliases to proxy server names, as the gateway does. (#258)
- `route.rule_set[].tag` accepts a list. honk declares one rule set per tag and replaces `{tag}` in its URL and paths. `type` and `format` may be omitted, as in sing-box. (#243)
- `http_client` of a rule set accepts an object with `detour`, and providers accept `http_client` as a tag or such an object. (#243)
- Providers accept `initial_path`, a local file that supplies the nodes until a download does, and `override_dialer`, dial options for all of their nodes. (#243)
- On Windows and without the eBPF gateway, a provider with an empty or `routing` `download_detour` downloads directly. It used to fail with "routing is not ready yet". (#243)
- A download detour may name a `direct` outbound by its own tag. (#243)
- On Windows and without the eBPF gateway, a provider whose download fails is tried again every minute. It used to wait for its `update_interval`. (#243)
- A provider with `"type": "local"` and `path` reads its nodes from a file. `path` on a remote provider means `initial_path`. Any other provider `type` fails validation. (#243)
- A `tailscale` DNS server accepts sing-box's `endpoint`, `accept_search_domain` and `accept_default_resolvers`. honk always applies the tailnet's search domains and never asks its default resolvers; an option that asks for the opposite gives a warning. (#248)
- On Linux and rooted Android, a TUN flow that the rules send to a `bridge` outbound leaves as the packets the application sent, so TCP and `ping` work end to end. This needs root or `CAP_NET_ADMIN` and a kernel with nftables. Without them, or behind a firewall that drops forwarded packets, the flow connects directly. (#324)
- A `bridge` outbound accepts `bridge_name`, `iproute2_table_index` and `iproute2_rule_index`, and configurations with a `bridge` outbound load without a warning on systems that forward packets. (#324)
- A TUN flow that the rules send to a `bridge` outbound is refused if its destination is an address of the host itself. (#324)
- A `bridge` outbound keeps its own tag and accepts `interface`, which picks the network interface its connections leave by. Rules, groups, downloads and DNS servers can name it. It still connects directly instead of forwarding packets. (#320)
- `bind_interface` of an outbound works on Windows. It used to be ignored there. (#320)
- On Windows x64, a TUN flow that the rules send to a `bridge` outbound leaves as the packets the application sent, so TCP and `ping` work end to end. honk loads the embedded WinDivert driver for this, which needs administrator rights. Without it the flow connects directly. (#322)
- The top-level `certificate` section sets which certificate authorities honk trusts: the system's list, the built-in Mozilla list or none, plus your own certificates. It used to be refused. `store: chrome` is still refused. (#317)
- `dns.servers[].domain_resolver` picks the DNS server that looks up a server's host name, as in sing-box. It used to be ignored with a warning; an undeclared tag, a `group` server or a loop now fails validation. (#313)
- `dns.reverse_mapping` matches a connection to an address by the name that honk's DNS answered it for, as in sing-box. It used to be ignored with a warning. (#315)
- Add a static trilingual (`en` / `zh-cn` / `zh-tw`) documentation site under `site/` built with Fumadocs, Next.js static export, Tailwind CSS v4, Shiki, and Orama static search (`site/sync-docs.mjs` syncs from `doc/` at build time and `.github/workflows/docs-site.yml` deploys to GitHub Pages). (#265)
- `outbounds[].interval` sets how often a group's members are checked, as in sing-box. It used to be ignored with a warning. A `score` group still uses the global interval. (#314)
- `proxy_protocol_trusted` on `vless`, `vmess`, `trojan` and `anytls` inbounds: behind a listed TCP load balancer, honk reads the client address from the PROXY protocol header (version 1 or 2) and uses it for routing and logs. Connections from other addresses or without the header are dropped. (#289)
- VLESS inbounds with `transport: xhttp` and `h3` in `tls.alpn` also accept XHTTP over HTTP/3 (QUIC), in all three modes, on the UDP port with the number of their TCP port. honk does not start if that UDP port is in use. REALITY inbounds are not affected. (#288)
- A TUN inbound accepts `congestion: "bbr3"` (BBRv3 without ECN) for the TCP connections its stack serves; `bbr` stays the default. BBRv3 drops far fewer packets where buffers are shallow and queues less, but on a path that loses about 2 % or more for other reasons it gives up most of the bandwidth, so keep `bbr` there. (#208)
- `network_namespaces` works on Linux and Android as in sing-box: `default` names an existing namespace and `unshare` makes a new one. The new `netns` option of proxy outbounds and of all inbounds except `tun` and `ebpf` puts their sockets into one, given as a tag, a path or a name below `/run/netns`. honk needs the `CAP_SYS_ADMIN` capability for it. Other systems refuse to start with the section. (#319)
- The `ntp` section with `enabled: true` asks a time server and uses that time for VMess, Shadowsocks 2022, Snell v6, REALITY and certificate checks, and with `write_to_system` also sets the system clock. It used to be refused. (#319)
- Protocol crates under `crates/protocol/honk-proto-*` now declare explicit independent SemVer versions (`0.1.0`) in their own manifests and in root `[workspace.dependencies]`, and `honk-box version` (plus `honk-box version --json`) now lists all 17 protocol crate versions and upstream spec metadata. (#259)
- `services[]` of type `api` runs sing-box's gRPC and gRPC-Web control API and its dashboard, on every platform. It no longer enables the Native API: use type `native_api` or `experimental.native_api` for that. (#312)
- `endpoints[].state_directory` of a `tailscale` endpoint keeps the keys of that instance in its own directory. It used to be ignored with a warning. Existing keys are copied there once. (#316)
- The userspace engine (Windows, builds without `core`) serves 30 of the 43 shared MCP tools, all MCP resources and prompts, and the Native API routes behind them, including `/version`, `/capabilities`, `/runtime/memory`, `/nodes`, `/rules`, `/dns/rules`, routing traces, DNS queries, probes, and reading, checking and editing the configuration file. (#278)
- `GET /api/v1/x-honk/datapath/diagnostics` names its `backend` (`ebpf`, `tun` or `userspace_proxy`). Without eBPF it reports the inbounds, the TUN adapter, traffic totals and the process's real memory, also on Windows. (#278)
- `run_diagnostics` judges an engine without eBPF by whether its TUN and inbounds run, instead of warning about eBPF. (#278)
- The userspace MCP tool `select_group_node` takes `group_id` and `member_id` like everywhere else, instead of `group` and `node`. (#278)
- A routing trace evaluates rules with `invert`, and rule lists show what such a rule negates. (#278)
- `tun`, `tproxy` and `redirect` inbounds, on Linux and Windows, sniff the name and protocol of a flow when a rule needs them, so domain, `protocol` and `domain_is_ech` rules match their traffic (#225). (#228)
- The Windows client release includes the Clash API and the userspace part of the native API. Both stay off until the configuration enables them. (#251)
- On Windows, dashboards such as zashboard get live connections, traffic and logs, delay tests, providers and the `external_ui` folder. (#251)
- `/traffic` of the userspace engine streams one line per second instead of answering once, as the gateway does. (#251)
- The Windows client includes Tailscale. Rules, groups, DNS servers of type `tailscale` and `preferred_by` reach a tailnet there and in every other build without the `core` feature. (#260)
- With a TUN that takes the default route on Windows, Tailscale's UDP sockets use the physical network adapter and follow it when the host changes networks. (#260)
- Build and publish `honk-box-server-windows-x86_64.zip` (`honk-server.exe` with `server_inbounds`) in `build.yml` and `release.yml`, keeping the client-only `honk-box-windows-x86_64.zip` minimal. (#232)

### Changed

- A route rule with `"action": "resolve"` now looks the destination name up, as in sing-box, with `server`, `route_only` and its earlier name `match_only`. IP rules below it match the addresses found. Without `route_only` the outbound dials the addresses instead of the name. The rule used to be ignored with a warning; see the migration notes. (#244)
- An unsupported key on a `resolve`, `route-options` or `hijack-dns` rule fails loading, and `honk-box check` names it. Such keys used to be ignored. (#244)
- Protocol crates under `crates/protocol/honk-proto-*` now include upstream/spec identifiers as SemVer build metadata (e.g. `0.1.0+v26.11.9`, `0.1.0+v2.14.1`, `0.1.0+v154.0.8037.49-5`), so `cargo build` directly displays upstream versions alongside each crate during compilation. (#261)
- Internal protocol crates under `crates/protocol/honk-proto-*` now use their tracked upstream versions directly as their crate version (e.g. `honk-proto-vless 26.11.9`, `honk-proto-hysteria2 2.14.1`, `honk-proto-tailscale 1.106.7`, `honk-proto-naive 154.0.8037+49.5`) for cleaner build logs and version tracking. (#263)
- An outbound group that names no members now has none, instead of taking every node. Its traffic goes to `final`, or is dropped. honk logs a warning when such a group has no `final`. (#201)
- `"action": "sniff"` route rules now work on the eBPF gateway. A flow is sniffed only when it reaches such a rule, `sniffer` and `timeout` limit the protocols and the wait, and rules above it do not see the result. Without a sniff rule, sniffing works as before. (#212)
- `protocol` in route rules accepts `tls`, `http`, `ssh` and `rdp`, and matches the sniffed protocol of TCP flows. (#212)
- An unsupported key on a sniff rule, including `override_destination`, fails loading. (#212)
- A fragmented QUIC ClientHello may now span 16 packets and 300 ms, up from 8 packets and 250 ms. (#212)
- On the eBPF gateway, `protocol` rules, logical rules and rule sets with names are no longer skipped in the kernel. Before, a later rule or `final` could send such traffic `direct`. Rule sets of names alone are matched in the kernel; the others hand the flow to userspace. (#212)
- Clash Direct mode no longer sends traffic `direct` when a rule only userspace can evaluate may block it. (#212)
- Changing an inline rule set and reloading now takes effect in the kernel. (#212)
- Without `dns.servers`, honk asks the system's nameservers instead of `223.5.5.5`. Android keeps `223.5.5.5`. (#216)
- On Linux, a `local` DNS server forwards every query type to the system's nameservers and keeps their response codes. (#216)
- DNS answers are cached for their own TTL, which counts down on a hit. Failure codes other than `NXDOMAIN` are not cached. (#216)
- Expired DNS answers are served during an upstream failure only with `dns.optimistic` or a non-zero `dns.cache.stale_reply_ttl`. (#216)
- A DNS server group without `strategy` asks all members at once. `dns.cache_capacity` below `1024` becomes `1024`. (#216)
- DNS rules accept `ip_version`, `network`, `port` and logical rules (`"type": "logical"`). (#213)
- The DNS rule action `reject` accepts `rcode` and `"method": "drop"`, and answers `REFUSED` by default; `dns.default_reject_rcode` changes the default. `predefined` answers an `rcode` without records. (#213)
- `inbound` and `process_name` in a DNS rule fail loading with the reason, because a DNS query carries neither. (#213)
- With `ipv4_only` or `ipv6_only`, a query for the other address family gets an empty successful answer again, not `REFUSED`. (#213)
- `hosts` and `rcode` DNS servers answer queries; rules and `dns.final` can name them. They used to fail loading. (#214)
- `dns.strategy` `prefer_ipv4` and `prefer_ipv6` only order the addresses honk itself uses. They no longer empty a client's answer for the other family. (#214)
- `ipv4_only` and `ipv6_only` hide the other family's address hints in HTTPS and SVCB answers. (#214)
- `trusttunnel` nodes carry UDP, over HTTP/2 and HTTP/3, so groups and rules now choose them for UDP. Set `"network": "tcp"` on a node whose server has no `_udp2` support. (#297) (#301)
- A configuration with an unsupported key in a routing or DNS rule no longer loads. The key used to be ignored, so a rule could match more than intended, and a DNS rule left without conditions matched every query. `honk-box check` prints each such key. Keys that start with `_` are still comments. See the `v0.1.0-beta.21` migration note. (#89)
- A DNS request rule without conditions, or one that mixes matcher fields with `conditions`, no longer loads. (#89)
- Addresses of proxy servers and other hosts honk looks up for its own connections are kept for their DNS TTL, between 5 seconds and 5 minutes, instead of being looked up for every connection (#247). (#249)
- Relayed TCP flows shard reload notifications across 64 cache-line-aligned watches and skip redundant `AtomicWaker` re-registration on every poll of `StreamClose::closed`, reducing per-connection and bulk-relay contention. (#285)
- Direct connections through `tun`, `tproxy`, `redirect` and server inbounds format the destination address once less, which lowers the CPU cost of each new connection a little. (#284)
- The gRPC and XHTTP HTTP/2 servers raise the receive window of a stream from 256 KiB to 1 MiB once a connection has sustained uploads. At most 64 connections at a time have the large window; the others keep the previous one. (#287)
- The XHTTP HTTP/2 server accepts at most 256 concurrent streams per connection, as the gRPC server already did, and both refuse request headers above 16 KiB. (#287)
- On Windows, honk now looks up which process owns a new connection only when a rule, or a rule set used by a rule, contains `process_name`. Any rule that used a rule set previously turned the lookup on. The lookup also no longer holds up other connections while it runs. (#96)
- `route.find_process` now works on Windows: set it to `true` to look up the process of every connection, for example to keep process names in a Clash dashboard without a process rule. (#96)
- Connection tracking, userspace/gateway TCP/UDP relays, AnyTLS inbound framing, and Naive HTTP/2 tunnels cut per-connection, per-packet, and bulk-stream allocation and waker overhead. (#304)
- Box fallback userspace copy futures out of `relay_bidirectional_with_reply_prefix` and `relay_tcp_splice_tracked` so idle spliced TCP connections do not retain 8 KiB inline relay buffers per task, and pass `SPLICE_F_MOVE` on both splice directions. (#340)
- Batch Linux TUN reads per readiness check, coalesce multi-queue handoff gathers, eliminate per-I/O readiness mutex locking on the busy queue-reactor fast path, and batch epoll drain locking. (#335)
- Windows TUN downloads no longer hold a connection's lock while reading from its outbound socket, so one busy download does not hold up the others. (#145)
- VLESS Vision over standard TLS now uses the faster TLS 1.3 record layer. REALITY connections are unchanged. (#112)
- The Windows TUN adapter uses an 8 MiB packet ring instead of 16 MiB. (#145)
- Removed embedded Doona UI support, the `native_ui` Cargo feature, and `experimental.native_api.ui` static UI hosting; Native API (`/api`, `/api/v1/*`), MCP (`/mcp`), and Clash API (`experimental.clash_api.external_ui` for zashboard) remain intact. (#276)
- Merge `honk-box`'s `userspace_native_api` feature into `native_api` so `--features native_api` enables the Native API and Streamable HTTP MCP endpoint across platforms (including Windows) and activates Unix gateway observation (`honk-native-api/gateway`) when `core` is also enabled. (#334)
- `honk-box version` now reports Cargo feature tags using canonical underscore names (`clash_api`, `native_api`, `native_ui`, `server_inbounds`), matching Cargo `--features` flags, and includes `native_api` on Linux gateway builds as well. (#262)
- Switched configuration loading, includes, source administration, examples (`config.json`, `config.min.json`), systemd/packaging, fuzzers, and CI/benchmark scripts exclusively to JSON (supporting canonical `honk` JSON and native `sing-box` JSON), removing the legacy `.dae` DSL parser, oracle (`tools/dae-parse`), and `.dae` example/conformance fixtures.
- Pruned obsolete/non-standard outbound protocols (`Juicity` and `SudokuMask`) across configuration, outbound runtime, subscriptions, CI/interop, and docs while keeping `Snell` (v3–v6, QUIC proxy, and inbound) first-class.

### Fixed

- `honk-box check` accepts Clash modes from `experimental.clash_api.mode_list` in route rules. (#237)
- Without `mode_list`, custom Clash modes are the ones that rules and `default_mode` name, as in sing-box. Such a configuration used to be refused. (#237)
- `honk-box check` accepts a remote rule set that has not been downloaded yet. It names the rule set and checks it as empty. (#237)
- These sing-box options load: `dns.optimistic` as an object, `experimental.cache_file.store_fakeip` and `endpoint_independent_nat` of a `tun` inbound. All but `optimistic.enabled` have no effect and give a warning. (#237)
- `path` and `cache_id` of `experimental.cache_file` give the `legacy-cache-file` warning the documentation describes. (#237)
- On Windows, with `tun` and for server inbounds, a URLTest group tries up to three other members when the selected one cannot be reached, before any data is sent. (#182)
- Failed and successful connections there now count for node health, as they do on the gateway. A destination refused by the proxy does not count against the node. (#182)
- A direct connection to a domain tries every resolved address, not only the first. (#182)
- Setting up a TCP connection, including the process and DNS lookups, ends after four times `connect_timeout_ms`, and at least 10 seconds. (#182)
- A failed proxy connection keeps its error kind, such as refused or timed out. (#182)
- A DNS server group now asks its next member when one answers with a failure code such as SERVFAIL or REFUSED, with every strategy. NXDOMAIN and empty answers still count as answers. If no member can answer, the client gets the failure a member sent. (#159)
- REFUSED and other DNS failure answers are cached like SERVFAIL, for 60 seconds by default and at most 300. They no longer get the 600-second lifetime of a successful answer. (#159)
- The group reference and the configuration guide name the keys honk reads: `outbounds`, `filter`, `exclude_filter`, `providers`, `use_all_providers`, `url` and `interrupt_exist_connections`. The former `filters`, `check_url` and `interrupt_connections` were ignored at startup, so a group written that way took every node. (#179)
- The documentation no longer describes a FakeIP DNS server, which was removed, and states what an omitted `route.final` means. (#179)
- An MCP `path` that collides with the Native API, or has a segment starting with `:` or `*`, is refused with an error instead of crashing at startup. (#196)
- Shadowsocks inbounds with an older AEAD method accept every entry of `users`; only the first one, or only `password`, worked before. (#198)
- Taildrop stores a file only when the upload is complete, writes it to disk as it arrives, and refuses an upload without a length. (#198)
- Domain rules match a name written with a trailing dot, such as `example.com.`. (#198)
- AdGuard rules with many `*` no longer take exponential time to reject a name. (#198)
- Closing a bulk TLS connection after a write error no longer waits forever. (#198)
- MCP tools escape `&`, `=` and `+` in the values they put into a URL. (#198)
- The release page names the files, paths and service that the packages really contain, and no longer claims an embedded web UI. (#193)
- A VLESS inbound no longer uses a full CPU core while the process is out of file descriptors. (#193)
- A TUN interface answers at most 1024 hijacked DNS queries at a time, so a flood no longer grows memory without limit. (#193)
- A reload that changes routing rules, `dial_mode`, a rule set or a group now closes the gateway's open TCP connections and UDP sessions, so a new `block` or another exit also applies to them. Before, they kept using the old route for as long as they stayed active. (#163)
- Removing or editing a node, also through a subscription refresh, closes the connections that use it, and no others. A rejected reload and one that changes nothing relevant close none. (#163)
- A UDP flow ends after two minutes without a reply the client received. Packets from an unexpected sender no longer keep it open, and a blocked reply gives up after five seconds. (#189)
- An oversized UDP packet is dropped without ending its flow. (#189)
- Without the eBPF gateway, reloading the configuration keeps the nodes fetched from subscriptions, and the next subscription refresh no longer brings back the configuration from startup. The log names the changed sections that need a restart. (#189)
- Without the eBPF gateway, SIGTERM shuts down cleanly. Shutdown waits until listeners and services have stopped and reports what did not close. (#189)
- Traffic totals include plain TCP connections relayed on Windows, and count each connection once when tracking is turned off. (#189)
- The temporary file that holds a configuration merged from several files is deleted on exit. (#189)
- UDP sessions of the userspace router (Windows and `tun`) and of server inbounds are now listed as connections and can be closed from the dashboard or the API. Switching a group with `interrupt_exist_connections` ends the ones it carried; the next packet opens a new session on the current route. (#176)
- A UDP session whose upstream failed, for example after a "port unreachable" reply, is reopened by the next packet. Before, `direct`, `tproxy`, Shadowsocks, Hysteria2, TUIC, Snell, VLESS, TrustTunnel and multiplexed inbounds kept sending into it without ever receiving again. (#176)
- The UDP session limit of `direct` and `tproxy` inbounds now also holds while every session is busy: the least recently used one ends. Multiplexed and TrustTunnel streams have a limit as well. (#176)
- Server inbounds wait briefly instead of using a full CPU core when the system has no free file descriptors for a new connection. (#176)
- `cloudflared` inbounds no longer report the tunnel ID as the authenticated user, because connections to the listener are not authenticated. A route rule that matched it with `auth_user` must match the `inbound` tag instead. (#176)
- TCP connections of the userspace router (Windows and `tun`) and of server inbounds can now be closed from the dashboard or the API, and switching a group with `interrupt_exist_connections` closes the ones it carried. Before, they were listed but could not be closed. UDP sessions there are still not tracked. (#160)
- Closing a connection waits at most 5 seconds. A close that is not confirmed by then is reported as failed instead of blocking the request, a group switch or the shutdown. (#160)
- A server inbound no longer goes direct to a domain that did not resolve when IP rules could not be checked for it; the log says how to allow the name. Without IP rules or rule sets, honk no longer looks the domain up before routing. (#160)
- Reject unknown fields on `direct`/`block`/`dns` outbounds, `inbounds[].users[]`, `services[]` (including unsupported sing-box `derp` options), and `certificate_providers[]` instead of silently dropping them. A `vmess` user may still carry `"alterId": 0`. (#223)
- Reject non-default `route.find_neighbor` (`true`) and non-empty `route.dhcp_lease_files` instead of accepting them with no runtime consumer. (#223)
- `domain_regex` route rules now match the lowercased domain, as rule sets and sing-box do, so a name sent in capitals no longer misses its rule. (#222)
- Remote `rule_set` and subscription redirect checks now also refuse `localhost`, `*.localhost`, and CGNAT (`100.64.0.0/10`) literal hosts. (#222)
- `PacketSnifferPool::failed_dcids` and `sessions` now enforce per-shard caps with oldest-entry eviction even when all entries are unexpired. (#222)
- QUIC Initial ClientHellos carrying ECH (`0xfe0d`) now set `domain_is_ech` on UDP gateway flows while continuing to suppress outer SNI. (#222)
- `dns.disable_expire` now takes effect on the main gateway DNS cache: positive and definitive negative (NOERROR/NXDOMAIN) entries survive past their TTL without background-refresh storms or zero-lifetime projection updates, while transient negative responses (SERVFAIL, REFUSED, ...) still expire. (#185)
- V2Ray HTTP transport multi-host rotation is now scoped per outbound instead of sharing one global counter across all outbounds. (#190)
- A transport `host` array with non-string or empty entries, a non-string `host`, or a multi-value host on WebSocket/HTTPUpgrade transport now fails config load naming the entry instead of silently dropping hosts. (#190)
- Route rules carrying sing-box action options (`sniff` timeout, `resolve` strategy, `route-options`/`route` overrides, `reject` method, …) or combining an action with `outbound` now fail config load instead of silently dropping the option or action; bare `sniff`/`resolve`/`hijack-dns`/`route-options` rules still load with a warning that states the concrete consequence. (#190)
- `tls.insecure` and `tls.alpn` of a DNS server take effect. The loader used to drop them with a warning. (#218)
- `dns.timeout` no longer logs that it is not implemented; it already set the query timeout. (#218)
- A `fakeip` DNS server fails loading with an error that names it. `dns.independent_cache` logs that it is deprecated. (#218)
- honk starts with a DNS server of `type` `https`, `h3` or `group`. Startup used to fail with "failed to derive effective DNS policy identity". (#238)
- `honk-box check` refuses a DNS server address that startup would refuse. (#238)
- A `tun` inbound now answers DNS through honk's DNS servers. Before, no query was hijacked, so on Windows apps used whatever addresses the network's own DNS returned. (#239)
- `dns_hijack` on a `tun` inbound and route rules with `"action": "hijack-dns"` take effect. They were ignored. (#239)
- With a TUN, honk's own system lookups go to the system's other DNS servers and do not loop through the TUN. (#239)
- With `auto_redirect`, a userspace `tun` inbound answers IPv4 UDP port 53 of clients on the network. The redirect no longer breaks IPv6 DNS. (#239)
- `mixed`, `socks` and `http` inbounds follow `sniff` rules: a TCP or SOCKS5 UDP request for an IP address is routed by the TLS, HTTP or QUIC name the client sends, instead of passing the domain rules (#245). (#246)
- Opening one SOCKS5 UDP destination no longer holds up packets for the others. (#246)
- The default data directory on Windows is `%LOCALAPPDATA%\honk`. A remote rule set no longer fails to start with "Access is denied" when `experimental.runtime.data_dir` is not set. (#256)
- On Windows, HTTPS downloads of rule sets and subscriptions trust the bundled WebPKI root certificates. They used to refuse public servers. The client no longer reads `SSL_CERT_FILE` and `SSL_CERT_DIR` there. (#256)
- On Linux, a configuration without an `ebpf` inbound runs without the kernel datapath. It no longer needs `--mock-ebpf`, root or `/sys/fs/bpf`, and several such instances can run on one host, each with its own data directory. (#286)
- `honk-box reload` finds instances without the kernel datapath through their data directory. Pass it the same `--data-dir` and `-c` as the instance. (#286)
- `PUT /configs` of the Clash API reloads the running configuration file on Linux and Android. It used to answer 501. An instance started from several configuration sources refuses it. (#286)
- A connection of a `mixed`, `socks`, `http`, TUN or other userspace inbound tries the other members of a URLTest or Fallback group when the selected one cannot be dialed. Before, only the Windows engine did. Failed and successful dials now count for the member's health. (#286)
- An offline start no longer waits about 14 seconds for the health check's DNS lookups before it passes traffic or reacts to SIGTERM. The health checks now look up `tcp_check_url` and `udp_check_dns` in the background. (#283)
- A configuration without proxies no longer looks up the `tcp_check_url` host. (#283)
- After an offline start, URLTest groups with their own `url` and the QUIC probes of Score groups recover once DNS works again. Before, a failed first lookup lasted until a restart. (#283)
- A reload closes connections of the userspace router (Windows, `tun`) and of server inbounds when the new configuration no longer covers them: all of them after a change of rules or groups, otherwise those that use a removed or edited node. This needs the Clash or native API, or a group with `interrupt_exist_connections`; otherwise a reload still leaves them open. (#290) (#300)
- A reload of the userspace router no longer empties groups with `providers` until the next subscription refresh. (#300)
- `mixed` and `http` inbounds answer an HTTP proxy request that routing blocks with `403 Forbidden`, and one whose target cannot be reached with `502 Bad Gateway`. They used to close the connection without a reply, and still do when honk had to accept a `CONNECT` first to sniff it. (#291) (#300)
- On Windows, `process_name` rules match SOCKS5 UDP clients, and IPv4 clients of a listener on `[::]`. (#291) (#300)
- Configuration files that start with a UTF-8 byte order mark, as Notepad and PowerShell 5.1 write them, load. (#299)
- `--data-dir` replaces the configured data directory for all generated state, not only for the `reload` lock. Without it, a user who cannot write to `/var/lib/honk` could not start with a remote rule set. (#299)
- Remote rule sets are stored in the working directory when honk falls back to it because the data directory is unusable. (#299)
- VLESS inbounds unwrap and add the `xtls-rprx-vision` padding for XUDP too. Without it, UDP of a client that uses the flow got no answer. (#293) (#301)
- A VLESS inbound refuses the `xtls-rprx-vision` flow for XUDP when the user does not have it, as it does for TCP. (#301)
- `trusttunnel` inbounds accept UDP over HTTP/3, and their UDP replies no longer start with an extra zero byte that other clients took for data. Upgrade both ends together: a new client reads that byte of an old honk server as data. (#297) (#301)
- A `trusttunnel` node keeps its session when the server refuses one connection. (#301)
- XHTTP inbounds over HTTP/2 pass the end of a `stream-up` upload on, so a request that ends with a TCP half-close gets its reply. The reference now names the transports that cannot carry a half-close: AnyTLS, and XHTTP in `packet-up` mode. (#296, #298) (#301)
- A VLESS inbound tells the target when a client that uses `xtls-rprx-vision` ends its upload while its data is still padded. The target's connection used to stay open. (#301)
- A reload that adds members to a group, reorders them, or removes a member that was also deleted from the configuration no longer closes the connections of all groups. This now also holds for groups that list their members in `outbounds`, and for new subgroups. (#302) (#305)
- XHTTP inbounds over HTTP/2 share the sessions of `stream-up` and `packet-up` between all connections of a listener. A client that sends the upload on another connection than the download, as the default `xmux` does, no longer hangs. (#303) (#306)
- XHTTP inbounds over HTTP/2 put `packet-up` uploads in the order of their sequence numbers, keep sessions that are idle for more than a minute, and refuse an upload without a session after 10 seconds instead of answering `200 OK` and dropping it. (#306)
- XHTTP inbounds end a session when its client cancels the download, after passing on what the client had sent. (#306)
- Shadowsocks 2022 inbounds with several `users` relay UDP. Before, the server did not recognise the user of a UDP packet and dropped it, and it encrypted replies with the wrong key. (#307) (#309)
- Shadowsocks 2022 inbounds use one server session for all UDP targets of a client session. Before, a client that sent to three or more targets lost the replies of the later ones for up to a minute. (#309)
- VMess, VLESS, Shadowsocks, Naive and TUIC inbounds accept UDP over TCP (UoT v1 and v2), as AnyTLS inbounds already did. UDP from honk and sing-box clients that use it no longer times out. (#308) (#309)
- VMess inbounds no longer hold back data of a TCP stream that stays open. Over WebSocket, replies to UDP over TCP and to interactive connections arrived only when the target closed. (#310) (#311)
- A configuration that needs a feature the binary was built without is refused before `dae0` or any eBPF state changes, so such a failed start no longer takes down an instance that runs under another `HONK_RUNTIME_DIR`. An invalid `bypass_mark` is refused at the same point. The message names the inbound or endpoint and the missing feature. (#240)
- A Tailscale endpoint in a build without the `tailscale` feature is refused instead of being ignored. (#240)
- A start that fails before it created `dae0` no longer removes policy rules that belong to another instance. (#240)
- `honk-box check` rejects a `detour` of a DNS server or outbound, or a group member, that names no outbound. With an enabled subscription it warns instead, because the name may come from the fetched nodes. (#231)
- A routing rule that lists `Direct` in `clash_mode` and sends traffic to a group now keeps that group in Direct mode instead of going direct. Such a rule acts like one with `"must": true`: port-53 traffic it matches bypasses honk's DNS, and its connections are not sniffed. (#86)
- Health checks, delay tests, subscription and rule downloads, and other internal connections through an outbound with `detour` now go through the detour outbound. Checks and downloads used to refuse such an outbound, so a working server could be marked dead and its traffic dropped; raw TCP checks connected straight to its server. Without a check URL, raw TCP checks now leave its health unchanged. Native API `tcp_connect` probes report it as having no node address, as for a proxy chain. (#50)
- The eBPF packet counters no longer lose counts when several CPUs count at the same time. (#204)
- An NFQUEUE that cannot be reopened no longer leaves its nftables table behind after honk stops, and a missing netlink answer now fails after 5 seconds instead of blocking forever. (#204)
- An oversized rtnetlink message no longer blocks every later request on the same socket. (#204)
- Stopping honk keeps network namespaces that other tools registered under `/run/netns`, and cleaning up no longer deletes a `dae0` link that another tool created meanwhile. (#204)
- A runtime degradation notice can no longer deadlock when its handler changes the list. (#204)
- A TUN whose stack keeps ending soon after it starts is started again less and less often, up to every 30 seconds, instead of about every second. (#210)
- When `auto_redirect` cannot be set up, honk removes the TUN's routes before it tries again. (#210)
- Closing waits at most 8 seconds for all TUNs together, and says so when one hangs. (#210)
- Stopping honk no longer detaches a network namespace that another tool registers under `/run/netns` at that moment. (#210)
- On Windows TUN with `cubic` or `reno`, data sent straight from the relay no longer cancels an owed duplicate ACK or window update. (#210)
- On Windows TUN with `cubic` or `reno`, data sent straight from the relay always has a retransmission timer, also when an ACK empties the flight at that moment. (#210)
- UDP accepted by a server inbound (such as mixed, Shadowsocks or VLESS) now goes through the selected outbound's `detour` and its group's `exit`, as TCP already did. It previously connected straight to the outbound's own server. UDP through a proxy chain now works there too, instead of being refused. Where the last hop cannot carry UDP through another server, such as Shadowsocks or SOCKS5, UDP is refused instead of bypassing the detour or exit. (#51)
- Groups now choose a member for that UDP by UDP support and health. They previously used the TCP choice. (#51)
- On Linux, with a `tun` inbound that sets `auto_route`, connections routed `direct` no longer go back into honk's own TUN and loop. Proxy servers, DNS servers, downloads and WireGuard endpoints that use honk's default socket mark stay off the TUN too, over IPv4 and IPv6. An outbound with its own `routing_mark` still follows your own `ip rule` for that mark. (#99)
- MCP configuration edits no longer overwrite a change made in the meantime. `update_config_source` now requires `if_match`, the `content_sha256` from `get_config`, and no edit is sent without a known revision. (#80)
- MCP tools refuse unknown arguments and wrong types. A `dry_run` of `"true"` or `1` used to perform the real write, and a misspelled `exit_node` used to clear the Tailscale exit node. (#80)
- `run_diagnostics` reads the values the API reports, so it no longer passes a failed runtime or datapath, an unresolved DNS probe or a disconnected Tailscale instance. It reports `unknown` for what the server does not say. (#80)
- `close_all_connections`, `select_group_node`, `query_dns` with record types, `patch_group_config`, `list_rule_sets`, the `list_connections` filter and limit, and `get_logs` in `honk-mcp` now work. `patch_group_config` takes a list of JSON Patch operations, and `select_group_node` uses `both` instead of `all`. (#80)
- A `patch_config_source` dry run on an included file now checks it together with the main file. (#80)
- The `suspend` and `resume` MCP tools and the `resolve` argument of `trace_route` are gone; the engine never supported them. (#80)
- The native API gains `GET /api/v1/rule-sets` and `GET /api/v1/x-honk/logs`. (#80)
- Native API serves `GET /api/v1/geodata` and `POST /api/v1/geodata/update` on both engines, refreshing remote rule-set caches (picked up on next reload), so the dashboard geodata button no longer 404s. (#337)
- Userspace Native API serves public `GET /api` discovery in token mode, `GET /api/v1/x-honk/runtime/mode`, and allows PATCH in CORS preflight. (#337)
- The userspace TCP stack acknowledges data a peer resends after the connection closed, so that peer no longer waits several seconds to finish closing. (#233)
- The Native API checks the certificate, key and client CA files of inbounds, MASQUE endpoints and certificate providers before it accepts a configuration. A missing file, or a new one outside the entry directory and `data_dir`, is reported instead of written. (#230)
- A MASQUE endpoint looks up relative `tls.certificate_path` and `tls.key_path` below `data_dir` first, like the inbounds do. (#230)
- A spliced plain TCP relay on an inbound (`tproxy`, `mixed`, `socks`, `http`, direct VLESS) spends Tokio's cooperative budget for every chunk it moves, so a saturated connection no longer keeps its worker thread from DNS, the control APIs and other connections. (#343)
- A sing-box style `services` api entry accepts the split `listen` + `listen_port` form, not only the combined `ip:port` string.
- `honk-box check` prints parse warnings to stderr instead of dropping them before logging starts.
- Settings honk-box accepts but does not implement (unknown top-level keys, unknown service types, sing-box ebpf capture keys, action-only route rules) now produce warnings instead of being silently ignored.
- Documentation states the native API default listen address as `127.0.0.1:9080`, matching the code.
- Shadowsocks connections no longer hang, or end with an unexpected end of stream, when the server's last data has already arrived but did not fit in one read. (#109)
- The Shadowsocks 2022 inbound sends a complete response when the target closes its side without sending data, so clients no longer report an unexpected end of stream and abort an upload in progress. (#94)
- ShadowTLS connections cut in the middle of a record are reported as errors instead of a normal end of data, on both the client and the inbound. (#94)
- Proxied TCP connections through an outbound with `detour` now go through the detour outbound. They previously connected straight to the outbound's own server, while UDP already used the detour. Such outbounds are also no longer warmed up directly or kept as idle pooled streams. (#48)
- Windows TUN no longer waits for loss recovery to send bytes that a full Wintun ring refused while an ACK was being handled. (#205)
- Windows TUN no longer drops an owed ACK when data arrives while a segment is being sent, and always offers a receive window that matches its acknowledgement number. (#205)
- A TUN inbound starts again by itself after the system takes its device away. Before, it stayed down until honk was restarted. (#206)
- Closing a TUN inbound waits up to 10 seconds until its device, routes and rules are gone, so they are not left behind when honk exits. (#206)
- UDP packets from WireGuard and MASQUE peers to loopback, link-local and multicast addresses are dropped, as TCP already was. (#206)
- A UDP flow through the TUN (`--tun` on Windows, or a `tun` inbound) recovers after its connection fails: the next packet opens a new one. The flow previously stayed broken for as long as the application kept sending. (#92)
- Idle TUN UDP sessions now close after `udp_timeout` (5 minutes by default) and release their socket and memory. They were previously kept until 4,096 sessions had piled up. (#92)
- Several packets sent at once on a new TUN UDP flow now open one connection and keep their order. Each packet could previously open its own. (#92)
- A TUN UDP connection that cannot be opened is now logged at debug level, as TCP already was. (#92)
- In the userspace engine (Windows), DNS rules with `clash_mode` follow the active Clash mode, including `default_mode`. They always saw the first mode. (#260)
- On Windows and in the standalone userspace router, a group with no usable server now refuses traffic. It previously connected directly, without any proxy and without an error. Set `"final": "direct"` on the group to keep going direct; that setting now works there. UDP sent to a group whose servers all lack UDP support is refused too. DNS on port 53 still connects directly then, because Windows may be looking up the proxy servers themselves. (#53)
- Health checks there no longer mark working UDP-only servers dead, such as Hysteria2, TUIC, WireGuard and HTTP/3 ones. They tried a plain TCP connection, which those servers do not accept. The health of such servers is now left unchanged, so `fallback` and `urltest` groups do not leave one that stops working. (#53)
- On Windows, a proxy server given by hostname is now looked up through Windows itself. The lookup previously read `/etc/resolv.conf`, which Windows does not have. In TUN mode, that lookup can still time out while the group carrying DNS needs the same server; use an IP address there. (#53)
- IPv6 destinations there now use a group's servers when only IPv4 health is good. (#53)
- On Windows and in the standalone userspace router, TCP and UDP sent to a group with `exit` now go through that exit. They previously connected through the selected member alone and skipped it. (#52)
- When such a group has no usable path, its traffic is now refused. It previously connected directly, without any proxy. This includes UDP when the exit cannot carry UDP through another server, such as SOCKS5 or Shadowsocks. DNS on port 53 still connects directly then, because Windows may be looking up the proxy servers themselves. (#52)
- Health checks there no longer connect straight to a server used as an `exit`, which may accept connections only from the server before it. (#52)
- An outbound with `tls.reality.enabled: true` but no public key is rejected instead of connecting with plain TLS. The same holds for the REALITY settings of an XHTTP download peer. (#95)
- Groups in the userspace router (Windows) keep their `direct` and `block` members. Before, these were dropped, so a selector defaulting to `block` sent traffic to its first server. (#95)
- A group can list a `direct` or `block` outbound by its own tag, also as `default` or `final`. (#95)
- The userspace router warns at startup when TUN is combined with domain rules. TUN traffic carries only IP addresses, so those conditions never match it, and negated ones always do. (#95)
- The userspace router (Windows, `tun` and other inbounds without eBPF) now sends its health checks through the nodes. Before, it only opened a TCP connection to each server, and a group with its own `url` was never checked, so `urltest` could not measure its members. (#326)
- It now also checks UDP through each node, rests the nodes of groups that are not in use (`idle_timeout`), ignores the `url` of a `selector`, and checks nodes that come only from a subscription. (#326)
- On Windows, with `--auto-route` or a `tun` inbound with `auto_route`, connections routed `direct` no longer go back into honk's own TUN and loop. honk's own DNS queries are covered too. Such a connection now fails at once when the PC has no network besides the TUN. (#55)
- Windows release builds compile BoringSSL with optimizations, reducing the CPU cost of TLS handshakes. (#117)
- On Windows, `honk-box check` no longer rejects a configuration that leaves `data_dir` at its default. (#234)
- On Windows, a `tun` inbound in the configuration uses the `wintun.dll` built into `honk-box.exe`, as `--tun` already did, instead of requiring a copy beside it. (#235)
- Plain `http://` requests through a `mixed` or `http` inbound reach the web server with the path alone (`GET /ok`), and with a `Host` header if the client sent none. Some servers refused the full URL. (#273)
- Without the gateway engine, as on Windows, reloading a configuration that fails validation or names an undefined outbound is refused, and the running configuration stays. The Clash API and the native API answer 400 with the reason; the Clash API used to answer 204. (#273)
- `honk-box generate tls-keypair` works on Windows and in builds without the `core` feature. (#273)
- Without the gateway engine, as on Windows, a `fallback` group tries its other proxies in order when a TCP connection through the current one fails. This also applies to a `fallback` or `urltest` group inside another group. (#273)
- On Windows, a `process_name` rule written with its extension, such as `chrome.exe`, now matches. Previously only `chrome` did. Both spellings also work in rule sets. (#105)
- New TUN, TPROXY and redirect connections cost less CPU with many routing rules. Deciding whether to sniff a connection stops at the first rule that needs it, and the rules no longer copy the connection's details one by one. (#279)
- TLS 1.3 connections keep their receive buffer during a bulk transfer. They had started to free it whenever it was drained and to clear 260 KiB again for the next large record. A connection that goes idle right after a bulk transfer keeps the buffer, as in earlier releases. (#266)
- Without an API or an interrupting group, a gateway TCP connection no longer allocates a close signal or enters a global table. A reload still closes the same connections; each closed TCP connection is now logged at `debug` level instead of being counted in the summary line. (#266)
- An idle check for a requested close or a reload no longer takes a lock each time a relay runs. (#266)
- Sniffing on `tun`, `tproxy` and `redirect` inbounds reads a request that has arrived at once, without reserving 16 KiB for it. Rules without a domain, `protocol` or `domain_is_ech` condition skip the sniffing decision altogether. (#266)

### Removed

- Remove unused `experimental.runtime.fallback_resolver` and `experimental.runtime.relay_idle_timeout_secs` fields, drop the stale `experimental.native_api` deprecation warning (now separate from `services[type="api"]`), and update stale `bootstrap_resolver` documentation references to `route.default_domain_resolver`. (#336)

### Security

- WireGuard endpoints apply `allowed_ips` in both directions: a packet from a source outside its peer's networks is dropped, and an outgoing packet goes only to the peer whose networks contain the destination, instead of falling back to another one. A single peer without `allowed_ips` still carries everything; with several peers, one without `allowed_ips` carries nothing and is reported at startup. (#175)
- WireGuard endpoints limit handshake floods with cookies. (#175)
- The DERP service checks that a client holds the private key of the node key it presents. Earlier it accepted any key, so a client could take over the packets of another. Its ping and pong frame numbers now match the protocol. (#175)
- The `resolved` service answers only loopback, private, link-local and Tailscale source addresses, and at most 256 queries at once. (#175)
- ACME account and certificate keys are created readable by their owner only, instead of being restricted after the write. (#175)
- Closing the DERP, `ssmapi`, `resolved` and HTTP-01 services ends their open connections. DERP handshakes and `ssmapi` and HTTP-01 requests time out, and running out of file descriptors no longer stops or spins a listener. (#175)
- UDP sessions of userspace endpoints stay within 2048 and reopen after they were closed. (#175)
- `native_api.config_write` needs `secret` or `password_auth`. With only `deny_public` it passed validation although every write was refused. (#191)
- A Native API or MCP `secret` shorter than 8 bytes fails validation on a non-loopback address, and startup warns that credentials on such an address are sent unencrypted. (#191)
- The Native API no longer serves hidden files such as `.env` from the UI directory. (#191)
- A node or provider change that is still running after 30 seconds is reported as unknown, not as not written. (#191)
- A configuration dependency that cannot be read during a reload no longer switches off dependency tracking, and the log says so. (#191)
- A probe whose cleanup hangs is reported as failed after 15 seconds instead of blocking its target forever. (#191)
- `GET /logs` snapshots leave out records past their retention time, and every configuration write through the API is logged with its source and caller. (#191)
- On Windows and in the userspace engine, an MCP service with its own `listen` address is served only there. It used to be mounted on the native API's address instead. (#164)
- On Windows and in the userspace engine, web pages may read API replies only from origins listed in `native_api.allow_origins`. A control panel hosted on another origin must be added there. (#164)
- On Windows and in the userspace engine, `/api/v1/reload` accepts only the configuration file the process was started with, and anonymous callers no longer see rule-set paths or the full rule-set URLs. (#164)
- Anonymous callers no longer see the pending Tailscale login URL, observed endpoints or peers, and MCP results never show that login URL. (#164)
- Anonymous MCP callers can no longer send DNS queries with `query_dns` or `run_diagnostics`. (#164)
- A failure to bind the separate MCP address no longer leaves the native API listener running, and one MCP tool result is limited to 16 MiB. (#164)
- In the userspace engine (Windows, `tun` and server inbounds), port 53 no longer goes direct to arbitrary addresses while a proxy group has no usable member. Only known DNS servers are still reached directly, so that the proxies can be looked up; other port 53 traffic is blocked. If the system uses a public DNS server that honk did not set, list it in `dns.servers`. (#164)
- The native API slows down guessing of `native_api.secret` and the MCP `secret`: after 20 different wrong values within a minute, a peer gets `429` until the minute is over. (#178)
- On Windows and in the userspace engine, the native API holds at most 64 connections, 16 of them from one peer, and closes a connection that sends no request for 30 seconds. (#178)
- Anonymous callers share 8 event, log and connection streams, so they can no longer take every slot. Over MCP they can no longer use `trace_route`, whose request quota is shared with everyone; the API already refused it. (#178)
- All replies to one MCP batch together are limited to 16 MiB. (#178)
- The external UI download refuses a redirect from `https` to `http`. (#178)
- Rejected requests to the native API log a warning at most every 10 seconds for each reason. (#178)
- Without a secret, the Clash API answers only pages and tools on this machine. (#192)
- A subscription redirected to another host no longer receives the configured headers or the URL's token. (#192)
- Remote rule sets refuse redirects to plaintext or private addresses, no longer hang on a silent server, and keep their URL out of logs and cache files. (#192)
- mDNS lookups accept only replies that come from the mDNS port and repeat the question. (#192)
- Reject invalid IP, MAC, IP version and DSCP values in route rules, and `invert` without conditions. They were dropped, so an inverted rule could match all traffic. (#195)
- Reject `source` rule sets with unsupported fields, and never match rules that depend on Wi-Fi or network state. honk used to ignore those conditions. (#195)
- `honk-box rule-set decompile` keeps path and package regexes and Wi-Fi conditions. (#195)
- A node with ECH refuses to connect when its ECH settings have no supported parameters or TLS 1.3 is disabled, instead of connecting without ECH and showing the server name. (#184)
- The Clash API refuses to start on a non-loopback address without a `secret`. Set `experimental.clash_api.secret`, or bind `127.0.0.1`. (#184)
- In password mode, creating the first administrator from another device needs the one-time token printed in the log. Setup from the same machine is unchanged. (#184)
- Failed protocol detection is remembered per client. One LAN device could switch off domain detection, and with it domain rules, for every other device and a given server for ten minutes. (#197)
- QUIC session tickets are kept apart by certificate pins and by whether certificates are checked. A ticket from a connection that skipped the check could be resumed by one that requires it. (#177)
- TLS 1.3: an unencrypted `close_notify`, which anyone on the path can inject, and a connection cut inside a record are reported as errors instead of a normal end of the stream. More than 32 key updates in a row without data end the connection. (#177)
- gRPC refuses a message above 4 MiB instead of buffering whatever length the peer announces. (#177)
- `smux` and `yamux`: at most about 1 MiB per session waits for a slow carrier, where it used to grow without limit. A graceful `GOAWAY` lets open streams finish, a window update can no longer overflow the send window, and writing after the peer closed the session fails instead of losing the data. (#177)
- HTTP/3 `CONNECT`: a frame header split across packets no longer loses the frame boundary. (#177)
- The conservative and aggressive BBR profiles pass every event on to BBR. They missed most of them. (#177)
- Anonymous MCP callers can no longer call `validate_config`, which previously bypassed the anonymous HTTP `POST` restriction and could trigger local `rule_set` path reads. (#221)
- MCP `query_dns` and `run_diagnostics(probe_domain)` now send `cache_mode: "bypass"`, so read-only MCP diagnostic queries do not write to the live DNS cache. (#221)
- Subscription and provider downloads no longer send a `Referer` header when they follow a redirect. It held the previous URL, including a token in its query when the redirect stayed on the same server. (#257)
- Reject anonymous `masque` server endpoints that advertise default/full routes (`0.0.0.0/0` or `::/0`), require non-empty credentials without `:`, and reject pinned user addresses that collide with the server/network/broadcast IP or overlap other pinned entries. (#203)
- Add bounded-memory per-IP Basic authentication rate limiting (`429` + `Retry-After`) with throttled warning logs to `masque` server endpoints. (#203)
- A DNS response keeps only OPT and the A and AAAA records of the queried name, or names below it, in its Additional section. An upstream can no longer slip addresses for unrelated domains into the cache or a client's reply. (#229)
- The MCP endpoint now asks for a credential whenever the native API or the MCP service has one: the MCP `secret`, or the native API's own credential. The MCP `secret` opens only the MCP path. An MCP client that sent no token must now send one. (#57)
- MCP tools and resources return configuration with credentials replaced by `<redacted>`, in the built-in endpoint and in `honk-mcp`. Source text is returned only by `get_config` with `include_source`, and an edit that contains the placeholder is refused. (#57)
- An MCP service with its own `listen` address now works beside the native API, and applies its own `deny_public` and `allow_tailscale` there. (#57)
- On Windows and in the userspace router, a native API or MCP listener without a secret refuses requests from web pages, and requests that reach it by a host name other than `localhost`, unless `allow_origins` or `allowed_hosts` lists them. A wrong credential is refused there too. Listeners reachable from other machines refuse every request until a secret or an anonymous setting is configured, `deny_public` is honoured, and an MCP service without `native_api` serves only MCP. Failed MCP tool calls there are marked with `isError`. (#57)
- An MCP `secret` with whitespace, commas or non-ASCII characters, or an MCP `path` with braces, is now a configuration error. (#57)
- The userspace router (Windows, `tun` and server inbounds) no longer sends traffic direct when its rules do not compile or a rule names an undefined outbound. Startup fails or the reload is rejected in the first case; the traffic is blocked with a warning in the second, except port 53, which still goes direct. (#56)
- With `dns` configured, the userspace router no longer asks the operating system's resolver after a failed, empty or rejected lookup. Add a `"type": "local"` DNS server to use it on purpose. (#56)
- Userspace DNS servers honour their `detour`, DNS rules can use `rule_set`, and traffic `clash_mode` rules can use names from `mode_list`. A DNS server of type `tailscale`, or with an endpoint as its `detour`, does not work there; its lookups now fail with a warning at startup instead of going to the operating system. (#56)
- Rules, `route.final` and DNS detours can name a `direct` or `block` outbound by its own tag. (#56)

### Internal

- Release gate cannot be skipped; releases include an SPDX SBOM. Bench competitor pinned, workflow permissions least-privilege, weekly evidence kept 90 days, cargo runs use --locked (#83). (#202)
- CI jobs run on GitHub-hosted runners. (#200)
- Mark `$GITHUB_WORKSPACE` as a git `safe.directory` in the `stress-compare` job before archiving benchmark reports to `bench`. (#341)
- Skip redundant `build` jobs on `stress-compare.yml` AWS runner retries by passing `binaries_run_id` and downloading the already-built `honk-core`/`honk-server` artifacts from the first attempt. (#339)
- CI compile warnings cleared: unused imports and dead helpers removed or feature-gated to their only callers. (#211)
- The VLAN WAN real-kernel test pins its neighbours, bounds the host client's connect, retries the exchange until the server accepts, and runs the control task and exchange on separate runtime workers. (#208)
- The real-kernel routing tests use an impossible IP version as the condition that never matches, because the router now refuses the `icmp` network they used. (#82)
- CI runs the real-kernel tests when the router or the kernel routing tests change. (#82)
- `honk-box` no longer lists `reqwest` as a direct dependency, and the VLESS stream reader passes the newer Clippy lint. (#220)
- Skipped per-connection allocations and redundant timeout wrappers on untracked Linux userspace direct TCP connects, and raised the TLS 1.3 `record13` receive-buffer shrink threshold to avoid mid-stream buffer re-zeroing under multiplexed transfers. (#294)
- The embedded MCP endpoint and `honk-mcp` now share one mapping from tools to API requests, so a tool is fixed in one place. (#98)
- Removed unused code: the old Windows route guard, the TUN handler sink and the built-in protocol registry. (#97)

## [0.1.0-beta.20] - 2026-12-20

### Added

- Support `tun.auto_redirect` on Linux (`nftables`) and Android (`iptables`), including direct UDP port 53 redirect to the local DNS engine and fail-closed cleanup guards.
- Add `GuardedPlainTcp` and `relay_tcp_splice_tracked` so tracked direct TCP connections keep kernel `splice(2)` acceleration while preserving Clash `/connections` byte counters and lifetime.
- Add `PacketTransport::try_send_packet` for zero-spawn direct UDP forwarding in TUN inbound.
- Support `SnellHandler::dial_over` and register Snell's `tunneled_tcp` handler so Snell v3–v6 works over `detour` / ShadowTLS v3.
- Add ShadowTLS v3 multi-protocol E2E combos (`ss2022`, `snell-v6`, `vless-plain`, `vmess`, `trojan`) and matching `bench-server.yml` summary table columns.

### Changed

- Remove `fakeip` support across the workspace (`honk-dns/src/fakeip.rs`, config schema, DNS routing action, `/cache/fakeip/flush`, `handle_l3_icmp`, and `CacheDb` runtime methods; legacy SQLite v5 table DDL is retained for smooth upgrades).
- Split `honk-config/src/config.rs` (`validate.rs`, `decode.rs`) and `honk-outbound/src/proxy/anytls/mod.rs` (`stream.rs`).
- Box `relay_vless_plain_then_fast` handoff future in `honk-inbound` to shrink every non-VLESS TCP inbound task by `20 KiB` (1,000-conn `tproxy` `pss_anon` down `46.5%`, Peak HWM `59.87` → `43.46 MiB`).
- Bump `RELAY_BUF_SIZE` to `288 KiB` so a full 4-chunk SS-2022 burst fits in one `poll_read` (flipping `ss-2022` vs `concord` from `-13.6%` to `+50.9%`).
- Add AnyTLS `SessionLocalBudget` (`256 KiB` local credit chunking with cross-session reclaim), 8-slot demux cache, `dispatch_payload_with_tx` lock reduction, and `was_empty` writer wakeups.
- Avoid wasted full software TCP checksum on queued TUN egress (`Egress::can_send_in_place`) and break immediately on `WouldBlock` when progress was made in Windows TUN `poll_send_batch`.
- Replace the Python UDP 64B echo client in `ci/stress-compare.py` with a compiled C `pthread` load generator (`gcc -O2 -pthread`) to remove GIL measurement ceilings.
- Cut over configuration to unified `sing-box` JSON schema, port `honk-tun` / `honk-box`, split `honk-api` / `honk-clash-api` / `honk-native-api`, and consolidate history into clean milestone commits.

## [0.1.0-beta.19] - 2026-12-16

### Performance Highlights

Verified head-to-head benchmark gains of `honk` (`release-perf` fat LTO) against `sing-box`, `concord`, and `shoes`:

- **AWS 20G Full-Protocol Stress Suite (Kernel `7.0.0-1018-aws`, archived to `bench`)**:
  - **vs. `sing-box` (eBPF & TUN Go)**: **42/42 (100%)** clean sweep — Direct **130.06 Gbps** 8-stream TCP at `0.2%` CPU, 8-stream proxy TCP `+37.0%` to `+116.0%`, Hysteria2 **6.49 Gbps** (`+79.7%`), and Peak HWM `-34.2%` to `-62.5%`.
  - **vs. `concord` TUN (`concord-netstack`)**: **21/21 (100%)** clean sweep — 8-stream TCP `+49.4%` to `+137.9%`, HTTP RPS `+5.2%` to `+52.3%`, and Peak HWM `-2.6%` to `-22.4%`.
  - **vs. `concord` TProxy**: 8-stream TCP **5W-1T-1L** (Direct `+106.2%`, Hysteria2 `+76.6%`, VLESS+TLS `+57.5%`, VLESS+Vision `+40.2%`, SS-AEAD `+8.8%`), Direct DNS QPS `+32.0%`, and HTTP CPS `2.62x`.
- **Loopback E2E Throughput & Binary Footprint (Linux & Windows)**:
  - **Linux (`AMD EPYC 9V45`)**: **21/21** functional & fallback checks pass; **54/54 (100%)** clean sweep across dual-end vs. `sing-box` (**20/20**, `+24.6%` to `+301.0%`: `vless-plain` **4.51 / 5.95 GB/s**, `ss-2022-multi` **2.71 / 3.74 GB/s**, `trojan-tls` **2.88 / 3.61 GB/s**, `snell-v6` **2.46 / 3.36 GB/s**, `hysteria2` **819.4 / 793.4 MB/s**), server swap vs. `shoes` (**16/16**, `+6.0%` to `+149.9%`), and client swap vs. `concord` (**18/18**, `+1.8%` to `+74.2%`).
  - **Windows Client (`AMD EPYC 7763`, `honk.exe` 15.60 MiB vs. `concord.exe` 43.03 MiB vs. `sing-box.exe` 79.46 MiB)**: **11/11** functional pass; **16/16 (100%)** vs. `sing-box.exe` (`+15.6%` to `+135.5%`: `vless-plain` **2.75 GB/s**, `hysteria2` **232.5 / 210.7 MB/s** `+58.4% / +31.9%`); **15/16** vs. `concord.exe` including **8/8** 4-Stream sweep (`hysteria2` `+63.3% / +52.6%`, `vless-plain` `+23.1% / +22.7%`, `snell-v6` `+105.4% / +15.8%`); `0.45–0.65 ms` connect / `1.46–1.60 ms` total `P50` across non-TLS and Hysteria2 protocols.

### Added

- Add the `[profile.release-perf]` fat-LTO / single-codegen-unit build profile and publish static musl `honk-server` Debian packages (`honk-server-linux-x86_64.deb`, `honk-server-linux-aarch64.deb`) with `honk-server.service`.

- `experimental.clash_api.mode_list` declares custom Clash modes after `Rule`, `Global` and `Direct`; the Clash API lists them in `mode-list`, switches to them with `PATCH /configs`, and the mode cache restores them while they are still declared.
- `clash_mode(...)` and `!clash_mode(...)` match the active Clash mode in `routing` rules, in both the eBPF datapath and userspace, and in `dns.routing.request` rules, as in sing-box.
- Add `honk-core android-check` to load anonymous programs and inspect rooted Android kernel prerequisites without attaching or changing network configuration. Passing these checks does not establish Android datapath support.
- Fall back from `TCX` to owned `clsact` direct-action `cls_bpf` filters on kernels without `TCX`, preserving foreign filters and `clsact` qdiscs.
- Admit Android Linux 6.1+ kernels alongside `6.6+` via the `clsact` TC datapath and extend the Linux 6.1 VM test gate (`android61-full`) to cover real eBPF hooks, routing extensions, and netns forwarding.
- The NDK-built arm64 honk-core admits rooted Android kernels from Linux 6.1, subject to the required runtime capabilities. Ordinary Linux retains its 6.12 floor.
- Android real-eBPF startup now checks the running-kernel BTF, embedded object relocation, root-cgroup multi-program coexistence, TCX availability, and marked socket ownership before changing network state; it refuses exclusive foreign cgroup hooks instead of detaching them.
- Android runtime and instance-lock paths are opened relative to retained directory descriptors, reject symlink components and foreign ownership, and keep the private runtime directory at mode 0700.
- Clash API `/proxies` node objects report `alive`, the TCP health state of the address families that have a probe or traffic result, so dashboards can tell a dead node from one showing its last successful delay. (#545)
- `GET /api/v1/x-honk/datapath/diagnostics?detail=summary|deep` reports datapath flags, kernel counters, per-CPU map occupancy with janitor-watermark pressure and, in `deep` mode, the loaded programs and maps.
- `GET /api/v1/datapath?detail=full` reports `conn_state` occupancy and lists the cgroup, `dae0peer_ingress` and `tproxy_sk_lookup` attachments.
- `GET` and `PUT /api/v1/x-honk/runtime/mode` inspect and switch `clash_mode` using `native-api` alone without requiring `clash-api`.
- Kernel eBPF datapath verification for `dae0peer_ingress` and `tproxy_sk_lookup` inside the isolated `daens` namespace, plus automatic `kprobe`/`kretprobe` fallback for UDP receive tracing when `fentry`/`fexit` trampolines are unsupported (`ENOTSUPP`).
- Expanded `/api/v1/x-honk/datapath/diagnostics` with structured `tc`, `policy`, `udp_trace`, `janitor`, and `backend_selections` views, per-map semantic metadata/thresholds and bounded small-map counts, and live TCP/UDP/sk_lookup/fragment activity telemetry counters.
- Snell connection reuse (`snell_reuse`, Clash `reuse: true`) for v4 and later.
- Snell simple-obfs (`snell_obfs` http/tls, Clash `obfs-opts`) for v3–v5. Surge's official `snell-server` only accepts `http`.
- Snell v3–v6 outbound with UDP over TCP, configurable with `snell_psk`/`snell_version`/`snell_mode` and importable from Clash subscriptions. Connection reuse and obfs are not supported yet.
- Pure-Rust, zero-TUN Tailscale/Headscale client integration (`tailscale { ... }` config block with `exit_node`, `advertise_exit_node`, `advertise_routes`, `advertise_tags`, `detour`, and `accept_routes`, `tailscale://<name>` MagicDNS upstream, `ts2021` Noise over HTTP/2 control client with dynamic endpoint updates and automatic/on-demand NodeKey rotation, DERP/STUN/Disco path discovery, `gotatun` WireGuard + safe-Rust sharded userspace netstack, inbound subnet-router/exit-node forwarding that enforces tailnet ACLs and follows honk's routing rules, `honk.db` schema v4 identity persistence, fail-closed `TailscaleHandler`/`TailscaleManager`, Native API `GET /api/v1/x-honk/tailscale`, `PUT .../exit-node`, and `POST .../reauth` endpoints, plus `honk-tool tailscale` CLI commands).
- VMess nodes can opt into UDP-over-TCP v2 with a compatible peer. Single nodes and configured chains can share one association across destinations. Existing TCP-only nodes keep their IDs. (#565)
- VMess TCP streams and UoT associations can use up to 65,536 AES-GCM record nonces per direction. The next record that needs a nonce returns `BrokenPipe` to prevent reuse. Open a new session to continue. (#565)
- WebSocket upgrades now bracket IPv6 literals in the URI and Host header and accept relative paths. TLS uses the unbracketed IPv6 address from the WebSocket Host or endpoint for certificate verification. (#565)
- VPN server bypass for a VPN app on the same host: once its tunnel is ready, new flows to `vpn_server_ip`/`vpn_server_port` go direct (`vpn_server_l4proto`, `vpn_interface_address`).
- Enforce `connect_timeout` on SOCKS5 handshakes and UDP associate exchanges.
- Cache precomputed `AesBlock` header ciphers across Shadowsocks 2022 UDP packets per session.
- Fill VLESS Vision padding frames with cryptographically random bytes and select Chrome 133+ ALPS `0x44cd` when configured via `utls_imitate`.
- Support VMess `chacha20-poly1305`, `none`, and `zero` ciphers as well as native `CMD_UDP` and `CMD_MUX` (`packet_encoding`).
- Add Snell v3 ciphers (`aes-256-gcm`, `chacha20-ietf-poly1305`), per-user `userkey` authentication headers, and HTTP `obfs_uri`.
- Support randomized Hysteria2 hop intervals (`hop_interval_max` / `min-max`) and server `Hysteria-CC-RX` congestion negotiation.
- Expose TUIC `udp_relay_mode` (`quic` UDP-over-stream), QUIC 0-RTT early data, configurable `heartbeat_interval`, and AnyTLS `padding_scheme` and `disable_reuse`.
- Verify REALITY ML-DSA-65 extension signatures (`pqv` / `reality_mldsa65_verify`) and enforce TLS 1.3 `reality_cipher_suites` post-handshake.
- Support WebSocket 0-RTT early data (`ws_max_early_data`, `ws_early_data_header`, `?ed=`) and `httpupgrade` stream transport.
- Extend XHTTP with HTTP/1.1 (`http/1.1` ALPN) and HTTP/3 (`h3` ALPN over QUIC), runtime `xmux` session/request/keepalive bounds, IPv6 and independent `none`/`tls`/`reality` `downloadSettings`, and `xPaddingObfsMode`.
- Add protocol-agnostic `h2mux`/`smux`/`yamux` `multiplex` support across Shadowsocks, Trojan, and VMess, Shadowsocks TLS/stream transports/`udp_over_tcp`, Trojan inner Shadowsocks AEAD (`ss-opts`), and SOCKS5 UoT v2 (`udp_over_tcp`).
- HTTP/HTTPS CONNECT (`http://`, `https://`), pooled NaiveProxy H2 CONNECT with Variant 1 padding (`naive://`, `naive+https://`), and ShadowTLS v3 (`shadowtls` standalone/chainable plus Shadowsocks `plugin: shadow-tls`) outbounds and subscription imports.
- `sudoku_mask` outermost TCP byte masking, Snell v5/v6 QUIC proxy (`quic_proxy`), generic `transport: "quic"` TCP stream transport, and configurable TLS/QUIC `key_exchange_groups` (including PQ hybrid groups).
- Standalone `wireguard` (`wg`) outbound powered by the pure-Rust WireGuard handshake and sharded userspace netstack.

### Changed

- On TCX kernels, the `dae0` and `dae0peer` ingress hooks also start as pass-through placeholder links during verification and swap in their programs in place.
- Startup creates `ROUTE_TRACE_MAP` with the other preallocated LRU maps before the eBPF object loads.
- The packet parser publishes its parsed headers from one shared BPF subprogram, so the verifier checks that copy once per program.
- eBPF startup is faster: the datapath programs no longer contain byte-at-a-time zeroing loops the kernel verifier had to walk, and the preallocated per-CPU `NEW_FLOW_RATE` and `FLOW_EXPIRY_HINT` maps are created in parallel with kernel BTF loading instead of on the loader's critical path. Map types, sizes and new-flow limits are unchanged. Startup interface links are created concurrently, the last one no longer holds up the rest of startup, and `dae0peer` is created inside `daens` instead of being moved there.
- Geosite matching stores each selector's domains in one packed index, keys routing predicates by selector, and expands or decodes a selector once per build for traffic and DNS routing, which cuts honk-core memory with large geosite categories. Different selectors with identical contents no longer share one routing domain fact.
- On Android, a missing `/sys/kernel/btf/vmlinux` now names the requirement: the kernel must be built with working BTF, because the 6.1 verifier types the TC programs' global subprogram arguments through it.
- Control-plane preparation runs on its own thread while the eBPF datapath loads, instead of waiting for the load to yield.
- The early preallocated LRU maps are created in parallel, and startup no longer installs the retirement grace map, which waited out an RCU grace period before attaching.
- Startup sizes the descriptor table for 1024 descriptors before it starts threads, so the eBPF load no longer waits out an RCU grace period each time the table grows.
- On TCX kernels, startup creates each interface link with a pass-through placeholder while the programs verify, then swaps in the verified program in place, so attach grace periods no longer follow verification.
- VLESS Vision over TLS reads up to 128 KiB per socket read instead of two reads per TLS record.
- The SS-2022 server reads up to four chunks from the target with one vectored read on Unix.
- Trojan and VLESS over TLS 1.3 cache the server's session tickets, so later handshakes to the same server resume instead of running in full.
- On non-Linux hosts the plain TCP relay uses 256 KiB buffers and allocates them only once a connection carries data.
- The honk_inbound::tls_trace log target, at debug, records each VLESS and Trojan server TLS handshake timeline.
- A Snell inbound client that half-closes its upload no longer ends the relay with a "zero chunk" warning; the download direction stays open.
- The VLESS Vision server relay keeps reading while a write is pending after the padding phase, with 256 KiB buffers as the Trojan relay uses.
- The VLESS Vision client returns every TLS record already buffered above the socket in one read after the padding phase, instead of one record per read.
- Validate inline `ech_config` and file-backed `ech_config_path` Base64 and RFC 9849 `ECHConfigList` wire syntax fail-closed (up to 65,537 decoded bytes) at node admission, file load, registry preflight, and QUIC client initialization; plaintext nodes outside QUIC, AnyTLS, and REALITY reject active ECH fields, QUIC and AnyTLS nodes with `tls: false` share TLS preflight and native offline-dependency validation with ordinary non-REALITY TCP TLS, and offline validation authorizes active `ech_config_path` entries only when actually used (excluding REALITY and inline-overridden paths). (#568)
- Preserve literal `+` in share-link ECH query parameters (`ech_config`, `echconfig`, `ech`), trim stored static values, accept static Base64 `ECHConfigList` values in `ech=<base64>`, and enforce `ech_config` > `echconfig` > `ech` precedence while rejecting empty values and conflicts with `ech=0`/`false`. Breaking: unrecognized share-link `ech=...` values (such as `ech=https://...` or `ech=name+https://...`) are now rejected fail-closed instead of being silently treated as disabled. (#568)
- Import Clash `ech-opts` (`enable`, `config`, `query-server-name`) and sing-box `tls.ech` (`enabled`, single `ECH CONFIGS` PEM `config`) in subscriptions, skipping malformed or unsupported ECH entries individually without rejecting healthy siblings. (#568)
- Ignore and negatively cache (5 minutes) malformed DNS HTTPS RR `ech` payloads during discovery, align QUIC ECH discovery with `uses_ech_discovery()` and `tls_server_name()`, and keep Chrome (`utls`) ECH GREASE enabled when a valid `ECHConfigList` offers no supported parameters. (#568)
- Build static musl binaries natively in Alpine 3.24 (`ci/build-musl.sh`), replacing the Zig wrappers and enabling native `aarch64` release builds and startup checks. (#547)
- Shrink expanded TCP copy-relay buffers to 8 KiB after 60–120 seconds idle with writes flushed, and drop them on EOF before draining. (#547)
- Share BoringSSL contexts across DoT/DoH DNS and HTTP probes, cap the ECH discovery cache at 256 entries, shrink oversized TCP sniff negative-cache storage on prune, and add the opt-in `jemalloc-stats` Cargo feature. (#547)
- On Android, the eBPF load reuses the kernel BTF read started at process launch instead of reading it again and fully parsing it, which removes tens of MiB from the startup peak on phones, and the early read no longer stays held for the life of the process.
- Tailscale control and DERP connections share one parsed copy of the Mozilla root certificates instead of building their own store of about 150 certificates on every dial and keeping it for the life of the connection.
- Inline `regex:` and wildcard `full:` routing rules are compiled only into their matcher's regex set instead of first one by one; an invalid pattern still fails the router build with the same message.
- Each UDP listener receives into one zeroed buffer of eight 64 KiB slots instead of eight separate buffers, so only the pages datagrams reach become resident; on Android the eight transparent listeners kept about 4 MiB of zero pages resident.
- A bulk write through a TLS outbound stages at most 64 KiB per call, so AnyTLS's 256 KiB batches no longer grow each connection's write stage to about 272 KiB for the life of the connection.
- A Shadowsocks stream allocates its 272 KiB receive buffer already zeroed instead of writing zeros through it, so a connection keeps resident only the pages its reads reach; on Android each such buffer had stayed fully resident for the life of the connection.
- The flow retirement worker grows its batch buffers on demand instead of reserving room for 1,024 retirements at startup, which kept about 400 KiB resident.
- On Android, startup no longer parses the full kernel BTF in the preflight or the eBPF load when the embedded object needs no CO-RE relocation, which removes tens of MiB of short-lived allocations on phones.
- The kernel UDP receive trace parses the kernel BTF only when the kernel declares its `__skb_recv_udp` target, so ThinLTO kernels that rename it skip the parse.
- Geoip decoding reads each country code before its CIDRs, so building the traffic and DNS routers no longer allocates a list of every CIDR in geoip.dat (about 34 MB per router with the full v2fly asset).
- Geo assets are read straight into their shared buffer instead of being copied out of a temporary one, halving the load's peak (about 25 MB less with the full v2fly geoip.dat).
- Geosite entries are no longer copied per entry while the routers are built: decoded entries borrow from geosite.dat, expansion shares them, and regexes are compiled only into each matcher's `RegexSet` instead of first one by one (174 regexes in a common profile churned about 36 MB). An invalid geosite regex is still skipped with a warning, and asset validation still rejects it.
- Cache domain-upstream bootstrap DNS addresses per DNS runtime generation with TTL clamping (30–300 s), stale fallback, same-family affinity, and invalidation on network changes or full DNS cache flush. (#550)
- Harden bootstrap DNS with UDP retransmits, policy-aware dual-stack completion windows, RCODE validation, and non-blocking system resolver fallback. (#550)
- Sized bulk TCP copy buffers to `144 KiB` (`147,456` bytes) to fit two maximum SS-2022 wire chunks (`2 × 65,569` bytes) plus carry headroom, deferred Shadowsocks batch-buffer allocations until active I/O, and added `TlsBatchStream` / `ObservedTcp` write coalescing to batch bulk TLS record writes into a single socket write.
- Added vectored scatter-writes (`write_vectored_spans`) to the `honk-inbound` Shadowsocks server, `coop::unconstrained` task scheduling hints on Hysteria2 relays, a shared `bind_tcp_listener` helper across TCP inbound listeners, and RAII 1 ms Windows timer resolution (`timeBeginPeriod(1)`) in `honk-wintun`.
- TCP relay wakes only the copy direction whose socket became ready, so an idle TLS side is no longer re-polled on every wake of the other side.
- Compiled `honk-inbound` at `opt-level = 2` (matching `honk-outbound`) and `quinn` / `quinn-udp` at `opt-level = 3` (matching `quinn-proto`) in release builds.
- Reused a `1 MiB` `BytesMut` slab once Hysteria2 server upstream-to-client reads ramp to `256 KiB` so bulk QUIC streams avoid per-chunk jemalloc arena allocations.
- Hysteria2 server connections relay streams via zero-copy `read_chunks` / `write_chunk` with a 12 MiB `send_window`, while keeping `8 MiB` stream / `20 MiB` connection receive windows and a `256 KiB` Cubic initial window.
- Hysteria2 outbound configures a `20 ms` `initial_rtt` and a `256 KiB` initial congestion window, while keeping `client_config`'s default DPLPMTUD start unless `quic.mtu` is configured.
- Tuned Hysteria2 inbound memory footprint (`SLAB_U2C_BUF` `1 MiB -> 512 KiB`, QUIC conn/stream receive windows `20/8 MiB -> 12/6 MiB`, UDP receive/datagram buffers `8/2 MiB -> 4/1 MiB`).
- Switched default unhinted Hysteria2 client congestion control from `Bbr3Config` to `CubicConfig` (`256 KiB` initial window) to remove BBRv3 pacing ceilings on high-speed uplinks while preserving loss-based congestion control.
- Optimize Hysteria2 UDP receive and send hot paths with zero-copy single-fragment datagram demux and defragmentation, single-lock receive state, and lazy fragmentation planning while keeping multi-fragment reassembly memory strictly bounded. (#571)
- Precompute Salamander BLAKE2b-256 password prefix blocks and XOR payloads in 32-byte word chunks while redacting the password from debug output. (#571)
- Enable Linux UDP GSO `sendmsg` (capped at 16 segments and 65,507 bytes per batch with automatic single-packet fallback) and `recvmmsg` batching on Hysteria2 Salamander and port-hopping sockets, and avoid port-hopping lock overhead when hopping is disabled. (#571)
- Tune Windows QUIC/UDP socket receive and send buffers up to 8 MiB in `marked_udp_socket_with_mark`, coalesce ready Windows QUIC datagrams via `RecvMeta::stride` using `try_recv_from`, fast-path single-packet Windows sends via `try_send_to`, and use `ConnectEx` with a 512 KiB relay poll budget on Windows.
- On Windows, Hysteria2 QUIC connections, their drivers and the relays of their streams run on one dedicated thread while other proxy relays keep the multi-threaded runtime; small Hysteria2 reads yield once so each relay write carries more packets.
- Optimize TCP relay and cipher hot paths: 256 KiB coalesced reads and 128 KiB batched writes on Snell v6, Shadowsocks-2022 partial-read coalescing, 260 KiB TLS 1.3 record buffers, and Linux `splice(2)` with 256 KiB pipes for plain TCP streams with reply prefixes.
- Snell v6 server connections read through a 256 KiB buffer and return consecutive records from one read, while datagram paths keep one record per read.
- The Hysteria2 server uses Cubic congestion control instead of BBRv3, keeping its 256 KiB initial window.
- Extended `honk-outbound`'s `record13` zero-BIO BoringSSL TLS 1.3 data plane to inbound TCP listeners (`VLESS+TLS`, `VLESS+Vision`, `Trojan`) via `honk_outbound::tls::accept_fast_tcp`, replacing `HandshakeBufferedStream` and `TlsCoalescedStream` while preserving TLS 1.2 fallback.
- Added `CoalescedRead` multi-record coalescing for bulk BoringSSL inbound TLS reads (`VLESS+TLS`, `VLESS+Vision`, `Trojan`).
- Removed `tokio::io::split` mutex contention and `copy_one_way` overhead from steady-state `VLESS+Vision` server relay.
- Shadowsocks AEAD and SS-2022 uploads decrypt every chunk of a read in place and forward them in one write; the read buffer starts at one chunk and grows to 256 KiB only while reads fill it.
- A Shadowsocks client that closes mid-chunk now ends the relay with an error instead of a clean upstream half-close.
- Added `TlsCoalescedStream` for BoringSSL inbound TLS streams (`VLESS+TLS`, `VLESS+Vision`, `Trojan`) with lazy 128 KiB post-handshake read-ahead, same-call bulk TLS record write coalescing (`> 16 KiB` writes staged up to 128 KiB), and buffer release on EOF and shutdown while keeping small HTTP keep-alive flows unbuffered.
- Added `VISION_CMD_DIRECT` outer-TLS bypass and Linux `splice(2)` kernel handoff to `honk-inbound` `VLESS+Vision`, with fail-closed `try_into_direct_tcp` state checks on `Tls13RecordStream<TcpStream>` and `VISION_CMD_END` fallback for non-TLS/TLS 1.2 flows.
- Raised the per-source, per-CPU new-flow rate limit (`NEW_FLOW_LIMIT_PER_CPU_SECOND`) from `1024` to `8192` and allowed stateless UDP/53 queries whose tuple is already cached in `REDIRECT_TRACK` to refresh in place without consuming new-flow budget.
- Added an opt-in `[profile.release-perf]` (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`) and `build_profile` workflow dispatch inputs while keeping the shipping `[profile.release]` binary compact.
- Used `write_vectored` spans in `honk-inbound` Shadowsocks AEAD/2022 uploads, removed the legacy `ss-2022` dual-read path in `SsStream`, coalesced legacy Shadowsocks AEAD salt and address writes, and unconstrained Tokio coop budgeting on Hysteria2 QUIC stream relays.
- Bounded background TCP pool replenishment (`try_begin_bare_replenish` / `try_begin_ready_replenish`) before task spawn to prevent full-pool connect-and-drop storms and `dial_semaphore` contention on high-CPS TCP workloads.
- Requested 1 ms Windows multimedia timer resolution (`timeBeginPeriod(1)`) on `honk` startup and unified inbound TCP listeners on `bind_tcp_listener`.
- The standalone `honk` binary uses jemalloc on Unix instead of the system allocator; on musl builds this removes the allocator bottleneck in Hysteria2 and other per-packet server paths.
- The Shadowsocks legacy inbound seals uploaded AEAD chunks in place via vectored target reads on Unix, matching SS-2022.
- The Shadowsocks outbound coalesces consecutive large decrypted chunks per read so SS-2022 and legacy streams batch across 16 KiB+ payloads.
- Windows mixed and VLESS listeners and outbound/direct TCP sockets set a 512 KiB `SO_RCVBUF` before the handshake, so the negotiated receive window starts larger; `SO_SNDBUF` keeps Winsock dynamic send buffering.
- Replaced per-handshake TLS 1.3 secret heap allocations in `record13` with stack `SecretBuf` storage, switched `honk-inbound` protocol header reads to a `512 B` inline `HeadBuf`, moved inbound VLESS/Trojan bidirectional copy to a `4 KiB`-stack / `288 KiB`-lazy adaptive relay, coalesced `[0x00, 0x00]` VLESS response headers with initial upstream data, and passed borrowed leftover slices into `relay_vision`.
- Used stack-allocated `IoSliceMut` vectored reads on `honk-inbound` SS-2022 (`2` slots / `131 KiB` matching the `144 KiB` outbound relay buffer), capped ChaCha20-Poly1305 inbound batches at `8` slots (`128 KiB`) for L2 cache locality, and tuned Linux `splice(2)` pipes to `128 KiB` with a `1 MiB` cooperative Tokio yield boundary.

### Fixed

- Non-Linux builds of `honk-core` no longer compile `libsystemd` for daemon notifications. (#532)
- Android clsact datapaths remove `honk_*` filters a crashed honk left behind before attaching, and rebind or shutdown deletes a filter at honk's handle only while it is still a `honk_*` filter; deletion failures are logged.
- Clear per-packet conntrack arguments with fixed stores to avoid another older-kernel verifier loop. Android 6.6 datapath support remains under validation.
- The Android build defaults `data_dir` to `/data/adb/honk`, as documented.
- DNS replies echo the client's own question-name case, so case-randomizing (0x20) clients accept answers from upstreams that change it.
- Initialize flow-expiry events with fixed stores to avoid a byte-clearing loop in older Linux eBPF verifiers. Lower-kernel Android runtime support remains under validation.
- Android sock_ops uses zero cgroup link-create flags, matching the kernel's internal multi-attach behavior instead of failing with EINVAL.
- Android socket-ownership preflight uses a loopback UDP connect, so missing external routes do not prevent startup.
- Android configuration defaults NFQUEUE off; startup continues to disable explicit enablement without probing or installing NFQUEUE/nftables.
- NFQUEUE nftables transactions no longer wait indefinitely for batch-end acknowledgements that Linux 6.6 does not send.
- DNS responses that preserve a question but change its ASCII letter case are accepted.
- Android kernel release suffixes are accepted after either the minor or patch version.
- Android routing descriptor maps retain their BTF metadata so Linux 6.1 can publish them through the map-in-map routing root.
- Packet parse, tuple, and routing scratch are cleared with fixed volatile stores so older Android GKI verifiers do not expand byte-wise `memset` loops across packet branches.
- LAN ingress parsing, TCP, UDP socket probing, and UDP routing use sibling global eBPF frames so Linux 6.6 does not reject their combined stack depth.
- On Android, subscription, geodata and external UI downloads verify TLS against the bundled WebPKI root certificates instead of the platform verifier, which needs a JVM that a standalone binary does not have. CA certificates installed on the device are not trusted for these downloads.
- Raise `RLIMIT_MEMLOCK` toward `RLIM_INFINITY` (falling back to the hard limit on `EPERM`) before loading real eBPF programs or maps, preventing map-creation failures on rooted Android shells capped at 64 KiB.
- Initialize redirect snapshots with fixed stores to reduce Linux 6.6 verifier complexity on raw-IP WAN interfaces.
- Preserve Android netd hooks and identify honk-owned sockets independently of rewritten socket marks, with explicit rejection of unsupported Android routing configurations.
- Preserve Android host network sysctls during WAN-only startup and shutdown.
- Tailscale keeps its DERP connection when a server reports a departed peer with a trailing reason byte, instead of dropping the connection and every packet in flight on it.
- Tailscale no longer starts a WireGuard handshake with every peer in the netmap every 25 seconds; idle and offline peers stay quiet until traffic needs them.
- Tailscale checks mac1 and the per-source handshake rate on UDP WireGuard handshakes before any key exchange, and answers a flooding source with a cookie reply.
- The Tailscale netstack re-ACKs duplicate segments, retransmits after an RTO even when the peer had SACKed the whole flight, counts every RTO toward the abort limit, reopens the receive window after small reads, paces with sub-millisecond credit instead of one segment per millisecond, and fails dials immediately after shutdown.
- Tailscale drops peers whose node key has expired, caps control-server response bodies, and pings at most 64 endpoints from one CallMeMaybe message.
- Oversized Tailscale UDP datagrams are reported as a local size rejection rather than a transport failure, and a Tailscale identity that fails to load no longer leaves earlier instances running without an owner.
- Keep TCP connection insertion values in typed per-CPU scratch storage to avoid exceeding Linux 6.6's combined BPF call-stack limit.
- Initialize TCP publication snapshots with fixed stores to reduce Linux 6.6 verifier complexity on raw-IP WAN interfaces.
- Pooled TLS connections (Trojan, plain TLS transport and VLESS over TLS) are now checked for a server-side close before reuse, as plain TCP connections already were; a tunnel the server had closed could previously be handed to a new flow.
- Initialize UDP snapshots with fixed stores to avoid a libc-call spill that exceeds the Linux 6.6 BPF call-stack limit.
- VPN server bypass re-decides gated UDP flows when the VPN goes down even if the earlier ready-edge retirement failed, and rescans once more after each readiness change so packets routed across the flag update cannot keep a stale bypass.
- VPN server bypass scans connection state on a blocking thread, and its watcher is aborted when shutdown times out.
- `wan_interface: auto` resolves on Android and other policy-routed hosts whose main table has no IPv4 default route, by following the IPv4 policy rules to the active network's table, and re-plans when a Wi-Fi/cellular switch changes only a rule.
- On Android, honk binds its own outbound sockets to the resolved WAN interface, so Google VPN and other uid-range VPN rules no longer capture or blackhole honk's proxy, DNS and probe connections.
- Reuse fixed stores for absent WAN process names to reduce Linux 6.6 verifier complexity.
- Isolate WAN parsing, TCP and UDP verifier states in sibling global subprograms to address Android 6.6 verifier complexity without changing packet policy. Lower-kernel support still requires complete VM and device validation.
- Dead `DataUdp` and `DnsUdp` health states require two consecutive successful probes to recover instead of reviving on a single probe success, and clear stale failure backoff on the first recovery probe so the recovery cycle can confirm the second. (#551)
- Accept CRLF lines, whitespace around separators, and `stop=-1` in AnyTLS padding schemes while rejecting invalid or overflowing `stop` counts.
- Avoid premature EOF and preserve inline body bytes on HTTP `simple-obfs` responses whose headers arrive separately or on zero-capacity reads.
- Clash subscriptions coalesce equivalent Hysteria2 `ports`, `mport`, `port-hopping`, and `port_hopping` port-hopping aliases instead of dropping nodes that supply multiple aliases. (#544)
- Ready-pool liveness checks now detect idle peer-closed TLS tunnels (such as TLS 1.3 Trojan connections left in `CLOSE-WAIT` behind unread post-handshake records) before reuse, preventing immediate connection resets on checkout. (#585)
- Consume the server ready byte in Snell v3 UDP handshakes.
- Accept Go `ParseBool` truthy strings in Hysteria2 `Hysteria-UDP` headers.
- Use `https` and SNI authority for gRPC over REALITY with a `grpc-go` user-agent.
- Encode `HttpObfs` `Sec-WebSocket-Key` with standard Base64.
- Clash accepts `disable-mtu-discovery: true` on TUIC and Juicity nodes, fixing the Hysteria2-only import error. Both protocols honor the same QUIC path MTU discovery setting as Hysteria2 in sing-box subscriptions, client records, and share links. (#567)
- REALITY connections report client version 1.8.2, as sing-box and mihomo do, so servers that set `minClientVer` up to 1.8.2 accept them. (#591)

### Internal

- The bond failover test counts only frames toward the test server on each member, so unrelated member traffic no longer fails it.
- Run the complete Android-branch eBPF datapath VM suite on pinned Linux 6.6 as well as 6.12. The lower test-only floor does not change the shipped runtime requirement.
- Production and test builds use only the ring rustls provider; `aws-lc-rs` and `aws-lc-sys` are no longer built, including for the test-only reqwest HTTP client.
- Add a head-to-head `honk` server versus `shoes` 1v1 comparison mode (`upload`, `download`, `KeepAlive`, and `CPS`) to `stress-compare`.

## [0.1.0-beta.7] - 2026-11-24

### Added

- Define a TCP proxy chain of two to four supported nodes with `via: front -> mid -> land` in `node {}`. Later hops must support an existing stream and cannot use hostname-based TLS ECH discovery. Groups can select a chain, and the native API reports it as `chain` with its own health and Score. Its ID stays stable across display-name changes and changes when a hop's physical identity or order changes. (#510)
- Hysteria2 chain entries keep the opener and first payload in one scatter write when observation is enabled. Only submitted payload bytes count toward the final request's send milestone. (#510)
- A completed VMess exchange no longer counts as a relay failure when its physical WebSocket peer closes normally before the empty upload terminator. (#510)
- Queued native probes keep their admitted DNS and bootstrap configuration across reload, including separate XHTTP download peers. They skip physical peer lookups when the destination has no eligible address. (#510)
- A successful Clash delay test of an unregistered ordinary node updates its display history without changing health or Score. (#510)
- `honk-outbound` builds with `rprx` and `owned-tasks` enabled together without `flow-observation`. (#510)
- Groups accept `exit`: TCP dials the selected leaf, then each nested exit from the innermost group out, up to four physical hops. A failed path to a shared exit does not mark other paths to that exit down. Recovery uses an existing configured HTTP check through the affected path. A group exit does not forward UDP; an explicit `block` remains terminal. (#511)
- Chains and group exits can carry UDP when every hop supports tunneled TCP and the last hop supports Trojan or native VLESS UDP. Configured Trojan chains may share an association across a client’s destinations. Multi-hop group exits open one association per flow. Group exits, including one-node collapses, cancel a pending first datagram if its selected path is withdrawn before the transport accepts it. (#512)
- Routed UDP failures affect the identified carrier, framing operation or ordered prefix in the matching UDP domain and address family. Active recovery uses an explicitly configured `udp_check_dns` target on the original path. Removing that path ends its active checks. (#512)
- A reload that reassigns a group slot or changes its composed UDP capability can raise its minimum routing generation. Cached flows that need a new endpoint on that slot are dropped before dialing if their generation is missing or too old. (#512)
- `use_host` rule files support domain aliases: A/AAAA replies include the CNAME chain and target records, and bootstrap-hook lookups such as node server and download URL hosts follow matching aliases. (#485)

### Changed

- Automatic geodata updates run daily at 03:00 local time, plus the existing random delay of up to an hour, instead of every 24 hours. A schedule stored with `interval_hours` keeps its interval. (#484)
- `assets.geodata` takes `auto_update`, `cron` and `checksum`, written into the stored geodata settings at startup like the download URLs and route. (#484)
- The native API's geodata `auto_update` accepts a `cron` expression in place of `interval_hours` and reports it in `cron`. (#484)
- Cron schedules skip nonexistent local times and use the first occurrence of a repeated time. Startup and API changes reject a schedule with no future occurrence in the local time zone; a later time-zone change is reported without dropping pending failure retries. (#484)
- `docker-compose.yml` mounts the host's `/etc/localtime` read-only, so the container uses the host's time zone for log timestamps and the geodata schedule instead of UTC. (#484)
- Full builds embed doona 0.1.0-rc.7 with both editions. (#536)
- Health checks pause for every idle group policy after `idle_timeout` (default 1800 seconds) without traffic. Automatic groups resume probing their direct members on the next selection while keeping unselected Selector branches suspended; a Selector's current TCP and UDP picks, manually pinned automatic-group members (including custom `check_url`), and non-builtin `final` nodes keep being probed and wake immediately on change, and idle automatic groups still recover when all members fail TCP, data UDP, or a custom `check_url`. (#527)

### Fixed

- honk-core loads its eBPF programs on Linux 7.4 again; the 7.4 verifier rejected how packet headers were copied. (#488)
- Held-first-packet UDP is no longer disabled at startup when the `nfnetlink_queue` module is built but not loaded, as on Debian 13: honk binds the queue and the kernel loads the module. When the module cannot be loaded, the startup warning says so. (#520)
- A `routing` line holding only a vertical tab is ignored with a warning instead of crashing the parser. (#535)
- The native API accepts provider names outside `[A-Za-z0-9_.-]`, such as `机场`, and writes them quoted. (#518)
- After a userspace TCP relay reads EOF, its 30-second idle timeout covers the final flush and write-side shutdown. Delayed polling no longer extends an idle drain. On timeout, the returned byte totals count only bytes accepted by the destination. (#526)
- Kernel route trace keeps decoding rule hits on large policies: the per-policy and retained rule-text dictionary budgets grow from 64 KiB / 1 MiB to 128 KiB / 2 MiB; an oversized dictionary previously turned kernel route tracing off, with a warning at startup and reload. (#502)
- Routing traces from the native API (`POST /api/v1/routing/trace`) no longer fail with `413 request_too_large` on larger policies; the step limit now covers the whole loaded policy. (#504)
- WebSocket TLS nodes without an explicit `sni` offer the WebSocket `Host` name as SNI, so CDN-fronted nodes addressed by edge IP connect instead of failing certificate verification. (#514)

### Security

- Update `url` to 2.5.9 for RUSTSEC-2026-0592, a stack overflow in `Url::origin()` on nested `blob:` URLs. (#534)

### Internal

- SOCKS5, Shadowsocks, Trojan, VMess and VLESS outbounds can run their handshake over an already connected stream, in preparation for proxy chains. XHTTP, TLS that discovers its ECH configuration through DNS, and VLESS with Vision, encryption or TCP multiplexing are refused. Nothing changes for users yet. (#509)
- Build with Rust 1.100. (#533)
- Parser conformance cases follow the reordered reference examples. (#506)
- Parser conformance cases point at the start guide fences after the guide gained new examples. (#522)
- Tests that free an ephemeral port and rebind it, or open TCP and UDP on one port number, now use a loopback address of their own, which keeps them off the shared 127.0.0.1 port pool and narrows the AddrInUse race with parallel tests; a wildcard bind elsewhere can still take a freed port. (#498)
- The UDP endpoint closure tests check that the endpoint released its socket through a weak handle instead of rebinding the freed port. (#498)
- Janitor tests that count candidates per tick no longer trip the wall-clock scan budget on a loaded debug build, and password-mode API tests give the PBKDF2 derivation its own request timeout. (#486)

## [0.1.0-beta.6] - 2026-11-09

### Added

- DNS request rules accept `subtag(...)`, which resolves the server hosts of nodes from matching subscriptions through a chosen `-> direct` upstream (for example a provider's own DoH) instead of the bootstrap resolver. Each DNS generation precomputes host policy outcomes; native flow traces explicitly mark consumption of these decisions as incomplete evidence (`not_instrumented`). (#463)
- Add default-off `dns-syslog` Cargo support to send client DNS outcomes to a configured TCP syslog receiver with `global.syslog_dns_enabled` and `global.syslog_addr`, independently of native API history. (#462)
- Preserve complete DNS answers and include deduplicated IP, CNAME and record-type arrays for search. (#462)
- Include monotonic processing time as numeric `duration_ms` and final upstream name as `upstream` in DNS audit events; cache responses use `cache`, and results without upstream metadata use null. (#462)
- Configure sender hostname and application name only in syslog headers using `global.syslog_hostname` and `global.syslog_app_name`, avoiding duplicate fields when receivers parse the JSON body. (#462)
- Reuse one TCP connection with octet-counted whole events, bounded batching and reconnect backoff. (#462)
- Emit a fixed RFC 5424 header and JSON schema; optionally prefix CEE with `global.syslog_cee_enabled` (default false), and reject obsolete format-template settings. (#462)
- Preserve final-upstream and response-source metadata when a concurrent DNS query reuses an in-flight result without a cache hit, including stale-cache fallback. (#462)
- Include a readable `message` in DNS audit JSON so CEE syslog receivers can display each event; VictoriaLogs maps it to `_msg` instead of using its missing-message placeholder. (#462)
- Keep the DNS audit event when a delivered response's answers cannot be rendered, with `answers: null` and the reason in `answers_omitted`. (#462)

### Changed

- The shipped `honk-core` binary now allocates through jemalloc instead of mimalloc; `-stock` archives still use the system allocator. (#455)
- The `honk-core` Cargo feature formerly named `mimalloc` is now `jemalloc`; builds with `--no-default-features` keep the system allocator. (#455)
- Release downloads label the default allocator `jemalloc-*` instead of `mimalloc-*`. (#455)
- Removed the mimalloc-only `HONK_MI_COLLECT_SECS` and `MIMALLOC_PURGE_DELAY` environment variables and the worker idle-collection machinery they controlled. (#455)
- Runtime jemalloc options use `_RJEM_MALLOC_CONF`, not `MALLOC_CONF`: the crate prefixes jemalloc symbols and the environment variable with `_rjem_`. (#455)
- Startup verifies only the TC programs the configured interfaces bind (plus one routing target when they bind none), so a WAN-only Ethernet host no longer loads the LAN or L3 variants. Later variants are verified outside the shared backend lock and become bindable only after receiving the current routing generation; a failed variant does not block independent variants. Logging and event-consumer cancellation preserve the original map FDs required by deferred loads. (#450)
- Full builds embed doona 0.1.0-rc.6 with both editions. (#472)

### Fixed

- Bound each DNS cache shard's answer bytes to `max(entry capacity × 1 KiB, 65,535 bytes)`, evicting LRU entries when large answers fill the budget. (#454)
- Inline DNS cache insert/remove accounting in size-optimized builds. (#454)
- Group probes measure up to 10 members at once, so a slow member no longer leaves later members at `deadline`. (#459)
- Probe target resolution failures are logged with the host and DNS error instead of appearing only as `address_unavailable`. (#459)
- Probe targets fall back to bootstrap DNS when the running DNS configuration cannot answer, so `asis` routing no longer reports every probe as `address_unavailable`. (#459)
- A refused `--store db` start no longer leaves an empty state database, or its data directory, behind. (#467)
- Subscription connection and HTTP status failures name the selected node and group in the log. Classified fetch failures report their stage and available outbound attribution in native API provider `last_error.details`, including completed failures retained during shutdown; unusable subscription content reports `parse_failed`. (#451)

### Internal

- Move the aya family to userspace `aya` 0.16, `aya-obj` 0.6, `aya-log` 0.4 and kernel-side `aya-ebpf` 0.3, adapting call sites to the new map, loader and TC context APIs while preserving programs, map names and shared binary layouts. (#436)
- Make shared payload padding explicit and restrict locked-value `Pod` implementations to the three audited payloads; reject stale BTF schemas without changing existing field offsets or map-value sizes. (#436)

## [0.1.0-beta.5] - 2026-11-03

### Added

- Formal releases attach `.deb`, `.rpm` and Arch Linux packages for `x86_64` and `aarch64`, which install `honk-core`, `honk-core.service` and an example configuration. (#417)

### Changed

- Full builds embed doona 0.1.0-rc.5 with both editions.
- Add reloadable `global.shutdown_wait_connections` (default `false`). Set `true` to retain the previous five-second connection grace; mandatory cleanup and native HTTP shutdown are unchanged. (#410)

### Fixed

- AnyTLS nodes with `min_idle_session` above one now keep that many idle sessions open. The pool janitor previously reused the idle session it already had and never dialed the rest ([#260](https://github.com/daeuniverse/honk/issues/260)). (#405)
- Clash subscriptions that pin a server certificate with `fingerprint` now import it as `tls_pin_sha256` instead of failing the TLS handshake. (#420)
- Clash and Clash-compatible subscriptions keep VMess nodes whose `udp: true` claim honk cannot honor; the node now imports for TCP instead of being dropped. (#443)
- Clash and sing-box subscriptions import WebSocket upgrade headers other than `Host`, so nodes that require `ws-opts.headers.User-Agent` are no longer dropped. The headers participate in node identity and are sent on the upgrade. (#421)
- Direct and supplied-TCP WebSocket dials enforce the same header limits and reserved-name rules as subscription admission, before network I/O. (#421)
- sing-box keeps empty WebSocket header strings and rejects invalid or conflicting claims instead of silently dropping them. (#421)
- Structured node errors retain the actual transport or header field instead of being mislabeled as XHTTP errors. (#421)
- Clash WebSocket Host extraction retains its first-usable scalar and lazy fallback behavior while additional headers remain strictly checked. (#421)
- Subscription stream-normalization failures retain their canonical field alongside the original entry index, preserving transport context without exposing supplied header names or values. (#421)
- A TCP health-check cooldown no longer skips a node's due UDP probe, and an emergency TCP probe no longer clears UDP cooldowns. (#408)
- Health-check cycles skip worker creation when both TCP and UDP probes are cooling down. (#408)
- When NFQUEUE is unavailable at startup, configuration writes and reloads are no longer refused because `global.nfqueue_enable` needs a restart; the reloaded configuration keeps NFQUEUE disabled. (#407)
- A subscription that shares a node with another subscription now loads its other nodes; the shared node stays with the subscription that published it first. (#406)
- Retry failed subscription fetches with exponential backoff instead of waiting for the full refresh interval. (#412)
- Traffic on L3-typed interfaces whose driver still sends Ethernet frames (for example RAWIP cellular modems) is intercepted again. (#427)

### Security

- AES-GCM no longer uses a `ctutils` release whose mask generation and `u128` comparisons are not constant-time (RUSTSEC-2026-0385); `ctutils` is now 0.4.7. (#441)

## [0.1.0-beta.4] - 2026-10-30

### Added

- `ui: 'embedded-lite'` serves doona lite from the binary, and full builds embed doona 0.1.0-rc.4 with both editions. (#363)

### Changed

- Negative cache-hit outcome expiry uses the stored deadline, excluding preferred-family waits without reconstructing the deadline from a rounded TTL. Wire TTLs and routing behavior are unchanged. (#390)
- Clash `/stats.dns` reports DNS socket admission refusals and timeouts, proxy admission timeouts, and idle resources selected for pressure retirement, without per-query warnings. (#390)
- DNS UDP client admission now shares one process-wide budget across reloads; requests in retiring generations keep their permits until they finish instead of receiving a fresh quota each generation. (#390)
- Tests that replace the process-global bootstrap resolver run in an isolated child process. (#390)
- The lint gates compile the DNS benchmarks. (#390)

### Fixed

- WebSocket and gRPC nodes whose path or service name contains a space now connect instead of failing with "invalid uri character"; non-ASCII text is now normalized to percent-encoded UTF-8 ([#378](https://github.com/daeuniverse/honk/issues/378)). (#382)
- The standalone `dns.bind` UDP listener handles much higher concurrent query load. Up to four supervisors, bounded by the Tokio worker count, receive datagrams in batches of up to eight, and an answer that is ready on its first poll is sent without spawning a task. A recent cache hit with an unchanged address set skips the route-projection locks for up to one second, so its route may expire up to one second later than the cache entry. (#381)
- Sockets owned by upstream DNS use one bounded budget that persists across reloads. Under pressure, idle transports are reclaimed and a busy direct UDP upstream spreads over up to four sockets per address. A query whose upstream cannot obtain a socket is answered with `SERVFAIL`. (#381)
- Concurrent UDP DNS client queries per DNS generation are capped at `min(1536, MemTotal / 4 / 256 KiB)`, replacing the previous cap of at most 256, with a fallback of 1536 when `MemTotal` is unreadable. Above the cap, `dns.bind` answers `REFUSED` and transparent port-53 UDP drops the query. (#381)
- The startup descriptor-budget log replaces `dns_slow` with `dns_sockets` and `dns_udp_queries`. (#381)

### Internal

- Changelog entries come from per-PR fragments in `changes/`, and release notes list the released CHANGELOG section with the embedded doona version. (#364)
- The README follows the doona README layout, with a table of release builds and both kinds of web UI. (#364)
- CI path filters list only the files each lane reads, the release-script tests run on every PR, and the CI report shows unfinished runs as pending. (#364)

## [0.1.0-beta.3] - 2026-10-27

Summarised from the [release notes](https://github.com/daeuniverse/honk/releases/tag/v0.1.0-beta.3), which list every change. Interface and VLAN handling changed for existing configurations: see the [migration guide](doc/migration/en/v0.1.0-beta.3.md).

### Changed

- honk plans and owns interface hooks per interface index, with type-aware framing and lazy reconciliation. (#352, #353)
- A missing or late interface no longer aborts startup, and TCX links follow device deletion and recreation. (#353)
- Per-device sysctl paths and the `interface_binding` degradation report interface setup failures explicitly.

### Fixed

- Bond interception and replies stay on the logical master, so active-backup failover keeps working while LAN bridge ports remain covered. (#354)
- VLAN-tagged and unsupported frames go to their own upper device. To manage a VLAN subnet, list the VLAN subinterface (for example `eth1.20`); a parent-only configuration no longer black-holes that subnet. (#355)

## [0.1.0-beta.2] - 2026-10-25

Summarised from the [release notes](https://github.com/daeuniverse/honk/releases/tag/v0.1.0-beta.2), which list every change.

### Changed

- The per-source UDP new-flow budget is 1024/s per CPU.
- The UDP endpoint pool scales with RAM: a quarter of `MemTotal` at 64 KiB per endpoint, capped at 32,768.
- The 64 KiB UDP receive buffers moved out of endpoint and source task futures, cutting per-source and per-destination memory.
- BBRv3 is the default BBR for QUIC, and direct QUIC dials bind fresh sockets to recover from carrier loss.

### Fixed

- All client sources share one reply-socket pool per peer, so more than seven foreign peers no longer kill an ordinary full-cone endpoint or drop replies; flows that end by themselves are no longer fenced.

## [0.1.0-beta.1] - 2026-10-23

Summarised from the [release notes](https://github.com/daeuniverse/honk/releases/tag/v0.1.0-beta.1), which list every change. Configuration moved since `v0.0.1.beta.84`: see the [migration guide](doc/migration/en/v0.1.0-beta.1.md).

### Added

- The opt-in native API (`native-api`) serves authenticated HTTP and SSE over runtime, sources, DNS, probes and lifecycle, and `native-ui` embeds the web UI. The Clash API remains the default.

### Changed

- AnyTLS uses eight carriers per node, a 1 MiB per-session write budget and single-copy frame serialization, raising upload throughput and lowering CPU and new-stream latency.
- Release archives are split by API (`full`, `clash-api`, `native-api`) and ship with `SHA256SUMS` and build provenance.
- Runtime state lives in `<data_dir>/state/honk.db`, `cache_file.enabled` changed meaning, and download defaults moved to the new `assets` block.

### Fixed

- Bounded `replenish_tcp_pool` concurrency via `ReplenishSlot` tokens so bursty proxies no longer flood the dial semaphore or thrash host sockets (lifting AWS HTTP CPS from ~3,100 RPS to 6,000–13,200+ RPS), removed legacy dual-read fallback overhead on `ss-2022` streams, and coalesced legacy Shadowsocks salt and header writes.
- A cancelled AnyTLS write no longer sends a payload the caller never accepted, and a spread re-election no longer fails a healthy pool or trips its dial breaker.
- OpenWrt kernels start from their external BTF.
- Shared UDP sources survive malformed SOCKS5, Trojan and Juicity datagrams.
- QUIC session tickets honour `skip_cert_verify`, and a reload restores warm carriers and probes.

[Unreleased]: https://github.com/atpd-project/honk-box/compare/v0.1.0-beta.22...HEAD
[0.1.0-beta.22]: https://github.com/atpd-project/honk-box/compare/v0.1.0-beta.21...v0.1.0-beta.22
[0.1.0-beta.21]: https://github.com/atpd-project/honk-box/compare/v0.1.0-beta.20...v0.1.0-beta.21
[0.1.0-beta.20]: https://github.com/atpd-project/honk-box/compare/v0.1.0-beta.19...v0.1.0-beta.20
[0.1.0-beta.19]: https://github.com/atpd-project/honk-box/compare/v0.1.0-beta.18...v0.1.0-beta.19
[0.1.0-beta.7]: https://github.com/daeuniverse/honk/compare/v0.1.0-beta.6...v0.1.0-beta.7
[0.1.0-beta.6]: https://github.com/daeuniverse/honk/compare/v0.1.0-beta.5...v0.1.0-beta.6
[0.1.0-beta.5]: https://github.com/daeuniverse/honk/compare/v0.1.0-beta.4...v0.1.0-beta.5
[0.1.0-beta.4]: https://github.com/daeuniverse/honk/compare/v0.1.0-beta.3...v0.1.0-beta.4
[0.1.0-beta.3]: https://github.com/daeuniverse/honk/compare/v0.1.0-beta.2...v0.1.0-beta.3
[0.1.0-beta.2]: https://github.com/daeuniverse/honk/compare/v0.1.0-beta.1...v0.1.0-beta.2
[0.1.0-beta.1]: https://github.com/daeuniverse/honk/compare/v0.0.1.beta.84...v0.1.0-beta.1
