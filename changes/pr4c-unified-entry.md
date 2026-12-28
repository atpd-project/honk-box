# PR4c — Unified Entry, 9-Row Backend Matrix & Disposition Table

> **Deletion Gate:** This branch is kept local pending Roududu's review and approval of the diff and the disposition table below. Do **not** push or open a PR until approved.

## Summary

- Replaced the two `#[cfg(...)] fn main()` blocks in `crates/honk-box/src/main.rs` with a single `fn main()` delegating to `entry::run_with_args(args, merged.is_none())`.
- Merged `core_entry.rs` and `mod userspace_entry` into a single unified `crates/honk-box/src/entry.rs` with one `Cli` schema covering all gateway and userspace flags.
- Added pure, unit-testable `select_backend(BackendRequest)` in `crates/honk-box/src/launch.rs` enforcing all 9 rows of the CLI backend selection matrix (plus missing-capability branches for rows 8 and 9).
- Removed the `--store db` kernel shortcut comment and silent `self.mock_ebpf |= self.userspace_only` coercion from `crates/honk-core/src/runtime/cli.rs`, changed `honk_core::Cli::bpf_pin_root` to `Option<PathBuf>` (defaulting `/sys/fs/bpf` only on the real-eBPF branch), guarded `preload_startup_btf` with `!cli.userspace_only`, replaced `.to_str().unwrap()` at `gateway.rs` non-`native_api` config load, and enforced post-lock effective-config invariants in `gateway.rs` (including DB/pipe configs) while reducing `honk-core` production LOC (`50679 -> 50674`, net `-5`).
- Did **not** modify `Cargo.toml` feature key `core` (deferred to PR4d/4e).
- Did **not** add any `--engine` fallback switch.
- Protected paths (`crates/honk-ebpf`, `crates/honk-ebpf-common`, `crates/honk-ebpf-runtime`, `crates/honk-nfqueue`, `crates/honk-core/src/control/udp_endpoint`) remain zero-diff from `bcf59438f`.

## Disposition Table: `crates/honk-box/src/core_entry.rs` (Deleted)

| Item | Kind | Old Location | Disposition / Replacement |
| --- | --- | --- | --- |
| `disable_transparent_huge_pages` | fn (`linux` + `jemalloc`) | `core_entry.rs:9` | Moved verbatim to `crates/honk-box/src/entry.rs::disable_transparent_huge_pages` (called by `prepare_core_process`) |
| `block_on_worker` | fn | `core_entry.rs:27` | Moved verbatim to `crates/honk-box/src/entry.rs::block_on_worker` |
| `run_with_args` | pub fn | `core_entry.rs:36` | Replaced by `crates/honk-box/src/entry.rs::run_with_args` (validates raw argv, parses unified `Cli`, dispatches subcommands, gates `--store db` capability, enforces `select_backend`) |
| `async_main` | async fn | `core_entry.rs:53` | Split into `crates/honk-box/src/entry.rs::run_engine_subcommand` and `crates/honk-box/src/entry.rs::run_core_gateway` |
| `top_level_future_runs_on_a_runtime_worker` | test | `core_entry.rs:83` | Moved verbatim to `crates/honk-box/src/entry.rs::tests::top_level_future_runs_on_a_runtime_worker` |
| `explicit_runtime_keeps_time_and_io_enabled` | test | `core_entry.rs:100` | Moved verbatim to `crates/honk-box/src/entry.rs::tests::explicit_runtime_keeps_time_and_io_enabled` |
| `honk_core::Cli` flags (`-c/--config`, `--log-file`, `-b/--bpf-object`, `--bpf-pin-root`, `-d/--debug`, `--disable-timestamp`, `--mock-ebpf`, `--store <file|db>`, `--data-dir`) | CLI schema | `core_entry.rs:5` | Merged into unified `crates/honk-box/src/entry.rs::Cli`; `--bpf-pin-root` and `--data-dir` are `Option<PathBuf>` so `/sys/fs/bpf` is resolved only on the real-eBPF branch and `--data-dir` works cross-platform |
| `honk_core::ClashCommand` (`android-check`, `mode`, `proxy`, `delay`, `reload`, `config export`, `admin reset`, `mcp`) | subcommands | `core_entry.rs:54` | Reused directly in `entry::Cli` under `#[cfg(all(unix, feature = "core"))]`; parsed into `UnsupportedEngineCommand` with explicit platform/feature error on builds without `all(unix, feature = "core")` |

## Disposition Table: `mod userspace_entry` in `crates/honk-box/src/main.rs` (Deleted)

| Item | Kind | Old Location | Disposition / Replacement |
| --- | --- | --- | --- |
| `struct Cli` (`-c/--config`, `--outbound`, `--tun`, `--tun-name`, `--tun-ip`, `--tun-dns`, `--auto-route`) | CLI schema | `main.rs:94` | Merged into unified `crates/honk-box/src/entry.rs::Cli` |
| `run_with_args` | fn | `main.rs:123` | Merged into `crates/honk-box/src/entry.rs::run_with_args` and `run_userspace_blocking` |
| `async_main` | async fn | `main.rs:150` | Moved to `crates/honk-box/src/entry.rs::async_userspace_main`; additionally enforces `select_backend` post-parse and honors `--data-dir` (`honk_config::paths::set_data_dir`), `-d/--debug`, `--disable-timestamp`, and `--log-file` (`open_userspace_log_file` with Unix `0o600` + `O_NOFOLLOW` and `init_userspace_logging`; log file keeps timestamps) |
| `runtime_tests::worker_threads_respects_override_and_platform_default` | test | `main.rs:489` | Deleted duplicate; strictly superseded by `crates/honk-box/src/launch.rs::tests::worker_threads_parser_handles_valid_and_invalid_values` (asserts `"4"`, `"1"`, `" 2 "`, `None`, `"0"`, `"bad"`) |
| `#[cfg(all(not(all(unix, feature = "core")), any(windows, test)))] mod dll;` | module gate | `main.rs:11` | Changed to `#[cfg(any(windows, test))] mod dll;` |
| `#[cfg(not(all(unix, feature = "core")))] mod process;` | module gate | `main.rs:14` | Made unconditional `mod process;` for unified userspace runner |
| `#[cfg(not(all(unix, feature = "core")))] mod route;` | module gate | `main.rs:16` | Made unconditional `mod route;` for unified userspace runner |
| Dual `#[cfg(...)] fn main()` | entrypoints | `main.rs:66`, `main.rs:500` | Collapsed to single `fn main()` calling `entry::run_with_args(args, merged.is_none())` |

## 9-Row CLI Backend Selection Matrix (`launch::select_backend`)

| Row | Platform | `ebpf` inbound | `--mock-ebpf` | Explicit real flags (`-b` / `--bpf-pin-root`) | Result |
| --- | --- | --- | --- | --- | --- |
| 1 | Windows | no | no | no | `BackendKind::Userspace` |
| 2 | Windows | any | yes | any | Reject (`--mock-ebpf` refused on Windows) |
| 3 | Windows | any | no | yes | Reject (real eBPF flags refused on Windows) |
| 4 | Windows | yes | no | no | Reject (missing eBPF capability) |
| 5 | Unix | any | yes | yes | Reject (`--mock-ebpf` conflicts with real flags) |
| 6 | Unix | no | no | yes | Reject (real eBPF flags require an `ebpf` inbound) |
| 7 | Unix | no | no or yes | no | `BackendKind::Userspace` (`--mock-ebpf` ignored as no-op; no `MockEbpfBackend`, no BPF paths/locks) |
| 8 | Unix | yes | yes | no | `BackendKind::MockEbpf` if `has_mock_cap`, else reject |
| 9 | Unix | yes | no | no or yes | `BackendKind::RealEbpf` if `has_ebpf_cap`, else reject |

## Known Limitations / Deferred to PR4d/4e

- `Cargo.toml` feature key `core` is intentionally untouched in PR4c.
- `--store db` requires `all(unix, feature = "core", feature = "native_api")`; other builds fail cleanly before lock/open/listen/logging/data-dir creation without downgrading to `file`.
- `--tun`, `--auto-route`, and `--outbound` are rejected explicitly on `--store db`, piped configs on Unix+`core`, and `MockEbpf`/`RealEbpf` runs so accepted flags are never silently dropped.
