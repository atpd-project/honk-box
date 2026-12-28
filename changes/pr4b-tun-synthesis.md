# PR4b — Pure CLI TUN Synthesis, Startup-Only Bypass Snapshot, and `tun.rs` Disposition

Replaces the standalone Windows CLI `--tun` bridge in `crates/honk-box/src/tun.rs` with pure synthesis into `InboundConfig::Tun` executed uniformly at startup and across every reload/validation entrypoint (`Clash PUT /configs`, `SIGHUP`, and Native API / MCP `validate`, `CandidateCheck::validate`, and `load`).

## Synthesis & Bypass Summary

- **Pure synthesis helper:** `crates/honk-config/src/inbound/cli_tun.rs` (`synthesize_cli_tun`, `effective_tun_excluded_ifaces`, `CliTunOptions`, `CLI_TUN_TAG = "honk-cli-tun"`).
  - `--tun` absent: `cfg.inbounds` untouched; `os_resolver = None`.
  - `--tun` present with 0 explicit TUNs: appends `InboundConfig::Tun` tagged `"honk-cli-tun"`, `interface_name = --tun-name` (default `"honk"`), `address = ["{ip}/24"]` (default `"198.18.0.1/24"`), `mtu = 9000`, `auto_route = strict_route = --auto-route`, no `dns_mode`/`dns_address`. Fails if any existing inbound already uses tag `"honk-cli-tun"`.
  - `--tun` present with 1 compatible explicit TUN: reuses the entire explicit item and its original `tag`, preserving all other inbounds and order. Compatibility compares normalized `interface_name`, parsed `address` list (`[{ip}/24]`), `mtu` (`9000`), `auto_route`, and `strict_route`.
  - `--tun` present with 0 or >1 compatible explicit TUNs: returns `CliTunConflict` naming inbound tags and conflicting fields before any device/route setup.
  - `--tun-dns` remains resolver-only (`with_os_resolver(cli.tun.then_some(cli.tun_dns.into()))`).
- **Startup-only bypass snapshot:**
  - `crates/honk-box/src/main.rs` calls `collect_bypass_server_ips(&cfg).await` once after acquiring the instance lock and confirming initial source & nodes (only under `--tun --auto-route`), passing the result via `honk_inbound::tun::set_startup_bypass_ips`.
  - `crates/honk-inbound/src/tun.rs` applies those unique IPv4 `/32` exclusions via `apply_bypass_ips` into `TunOptions.route_exclude_address` without touching `S`, `E`, config hash, or `restart_required_fields`.
  - Reloads never re-run `collect_bypass_server_ips` and never mutate `STARTUP_BYPASS_IPS`.
- **No `honk-core` growth:** `honk-core prod LOC` remains `50679` (+0).

## Old-Case Disposition Table (`crates/honk-box/src/tun.rs`)

Every item from deleted `crates/honk-box/src/tun.rs` (179 lines) mapped to its exact replacement or deletion:

| Old item (`crates/honk-box/src/tun.rs`) | Lines | Disposition | Exact replacement / rationale |
| --- | --- | --- | --- |
| `WindowsTunConfig` struct | 15–23 | Replaced | `honk_config::inbound::CliTunOptions` (`crates/honk-config/src/inbound/cli_tun.rs`) + synthesized `TunInboundConfig` (`crates/honk-config/src/inbound/transparent.rs`). |
| `WindowsTunConfig::adapter_name` | 16 | Replaced | `TunInboundConfig::interface_name` via `CliTunOptions::name` (default `"honk"`). |
| `WindowsTunConfig::ipv4_addr` / `ipv4_prefix` | 17–18 | Replaced | `TunInboundConfig::address` formatted as `"{ip}/24"` (`CLI_TUN_DEFAULT_PREFIX_LEN = 24`). |
| `WindowsTunConfig::dns_server` | 19 | Deleted (resolver-only) | Never written to `TunInboundConfig`; `--tun-dns` passes solely to `UserspaceRouter::with_os_resolver` in `crates/honk-box/src/main.rs`. Old `WindowsTunBridge::start` already never read `cfg.dns_server`. |
| `WindowsTunConfig::mtu` | 20 | Replaced | `TunInboundConfig::mtu = CLI_TUN_DEFAULT_MTU` (`9000`). |
| `WindowsTunConfig::auto_route` | 21 | Replaced | `TunInboundConfig::auto_route` and `TunInboundConfig::strict_route` (both set to `cli.auto_route`). |
| `WindowsTunConfig::bypass_ips` | 22 | Replaced (out-of-band) | `honk_inbound::tun::set_startup_bypass_ips` + `apply_bypass_ips` (`crates/honk-inbound/src/tun.rs`), computed once at startup via `collect_bypass_server_ips` (`crates/honk-box/src/route.rs`). |
| `impl Default for WindowsTunConfig` | 25–39 | Replaced | CLI defaults in `crates/honk-box/src/main.rs` (`"honk"`, `198.18.0.1`, `auto_route = false`) + `CLI_TUN_DEFAULT_MTU = 9000` / `CLI_TUN_DEFAULT_PREFIX_LEN = 24` in `crates/honk-config/src/inbound/cli_tun.rs`. |
| `WindowsTunBridge` struct | 42–46 | Replaced | `honk_inbound::InboundEntry` (`crates/honk-inbound/src/lib.rs`) + `honk_inbound::tun::Running` (`crates/honk-inbound/src/tun.rs`). |
| `WindowsTunBridge::start` (non-Windows stub) | 53–57 | Deleted | Unified `honk_inbound::tun::start` supports Linux, Android, macOS, and Windows natively via `honk-tun`. |
| `WindowsTunBridge::start` (Windows body) | 59–131 | Replaced | `honk_inbound::tun::start` + `build_tun_options` + `apply_bypass_ips` + `keep_direct_off_tun` + `dns_hijack` + `RouterFlowSink` + `TunRunner::start` + `sink.set_device` + `report_started` (`crates/honk-inbound/src/tun.rs`). Also gains automatic `keep_running` restart on device loss and `clear_bootstrap_cache()` on close. |
| `WindowsTunBridge::shutdown` | 133–136 | Replaced | `InboundEntry::close` (`crates/honk-inbound/src/lib.rs`) with bounded `TUN_CLOSE_LIMIT` drain and `clear_bootstrap_cache()`. |
| `WindowsTunComponent` struct & `new` | 141–155 | Replaced | `honk_core::box_runtime::InboundComponent` (`crates/honk-core/src/box_runtime/reload.rs`) hosting the synthesized or reused `InboundConfig::Tun` entry. |
| `impl Lifecycle for WindowsTunComponent` | 158–178 | Replaced | `impl Lifecycle for InboundComponent` (`crates/honk-core/src/box_runtime/reload.rs`), including `prevalidate` at `StartStage::Initialize` and reverse-order cleanup on start failure or close. |
| Caller `mod tun;` / `use crate::tun::...` | `main.rs:19,84` | Deleted | Switched to `honk_config::inbound::{CliTunOptions, effective_tun_excluded_ifaces, synthesize_cli_tun}` and `honk_inbound::tun::set_startup_bypass_ips`. |
| Caller `if cli.tun { ... WindowsTunComponent::new ... }` | `main.rs:409-427` | Replaced | Early `synthesize_cli_tun` before device/route/lock setup + startup-only `collect_bypass_server_ips` -> `set_startup_bypass_ips` right after instance lock and `UserspaceRouter` initialization. |
| Unit tests in `tun.rs` | (none) | N/A | `crates/honk-box/src/tun.rs` contained zero unit tests. Replacement coverage added in `crates/honk-config/src/inbound/cli_tun.rs`, `crates/honk-inbound/src/tun.rs`, and `crates/honk-box/src/route.rs`. |

## Notable Behavioral Deltas from Deleted `tun.rs`

1. **Inbound name / status tag:** `TunOptions.inbound_name`, `RouterFlowSink`, and `report_started` now use `tun.tag` (`"honk-cli-tun"` when synthesized, or the reused explicit TUN inbound's `tag`) instead of `cli.tun_name`.
2. **Linux `exclude_mark`:** `build_tun_options` sets `opts.exclude_mark = Some(bypass_mark())` when `auto_route = true` (consumed on Linux only; ignored by `honk-tun` on Windows).
3. **Lifecycle & shutdown hardening:** `InboundEntry::close` enforces the bounded 8s `TUN_CLOSE_LIMIT` and calls `honk_transport::bootstrap::clear_bootstrap_cache()`; unified `honk_inbound::tun::start` calls `sink.set_device(runner.device_name())` and wraps the device in `keep_running` auto-restart on device loss.

## Verification Notes

- Deletion gate: held on local branch `refactor/single-engine-phase4b-tun-synthesis` pending independent review of this disposition table before push/PR.
- `core_entry.rs`, `userspace_entry`, and `Cargo.toml` feature keys remain untouched (deferred to PR4c/PR4d/PR4e).
