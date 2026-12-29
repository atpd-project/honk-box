# Dead-Code Sweep (Issue #366)

Addresses the 5 real `dead_code` / `unused_imports` warnings harvested across all 12 CI jobs of PR #367 (run `52441859997`) on top of `9a19778de900db0a61838c7896e59a910bf99b9b`, without adding any `#[allow(dead_code)]` or `#[allow(unused_*)]` attributes and without touching protected kernel paths.

## Removed / Re-gated Items

| Location | Symbol | Action | Rationale |
| --- | --- | --- | --- |
| `crates/honk-dns/src/transport/doh3.rs:95` | `Doh3Client::with_quic_config` | Gated `#[cfg(any(feature = "quic", all(unix, test)))]` | Only callers are `Doh3Client::new_tracked` (`#[cfg(feature = "quic")]`) and `transport/tests_proto.rs:627` (`mod tests_proto` is `#[cfg(all(unix, test))]`). |
| `crates/honk-dns/src/transport/doq.rs:70` | `DoqClient::with_quic_config` | Gated `#[cfg(any(feature = "quic", all(unix, test)))]` | Only callers are `DoqClient::new` (`#[cfg(feature = "quic")]`) and `transport/tests_proto.rs:622` (`mod tests_proto` is `#[cfg(all(unix, test))]`). |
| `crates/honk-dns/src/transport/quic.rs:78` | `SharedQuicEndpoint::new` | Gated `#[cfg(any(feature = "quic", all(unix, test), all(test, feature = "native_api")))]` | Only callers are `Doh3Client::with_quic_config` / `DoqClient::with_quic_config`, Unix-only unit test modules (`doh3::tests`, `doq::tests`, `quic::direct_endpoint_tests`, `tests_proto::quic_lifecycle`), and `quic::tests` (`#[cfg(all(test, feature = "native_api"))]`). |
| `crates/honk-native-api/src/gateway/config_write.rs:5-6` | `portable::remove_stale_temporaries` re-export | Deleted | `startup.rs` (only production caller) is `#[cfg(all(unix, feature = "ebpf"))]` and `config_write/tests.rs` (only test caller) is `#[cfg(all(unix, test))]`. |
| `crates/honk-native-api/src/gateway/config_write/portable.rs:110-129` | `portable::remove_stale_temporaries` | Deleted | Non-Unix stub with zero callers anywhere in the workspace after removing the dead re-export. |
| `crates/honk-transport/src/tx_pipeline.rs:28` | `MAX_CONCURRENT_PIPELINES` | Tightened from `#[cfg(any(unix, test))]` to `#[cfg(unix)]` | Only referenced inside `TxPipeline::try_spawn_from_tcp`, which is `#[cfg(unix)]`; unit tests call `spawn_with_writer` directly. |

## Intentionally Retained Items

| Location | Symbol | Reason |
| --- | --- | --- |
| `crates/honk-dns/src/transport/doh3.rs:63,67` | `Doh3Client::new`, `Doh3Client::new_tracked` | Public API: returns explicit `"quic is not included in this build"` error when built without `quic`. |
| `crates/honk-dns/src/transport/doq.rs:45` | `DoqClient::new` | Public API: returns explicit `"quic is not included in this build"` error when built without `quic`. |
| `crates/honk-core/src/flow_sniff.rs:165` | `test_packets::ECH` | Test-only constant actively used by `crates/honk-core/src/userspace.rs` lines 389, 1160, 1175, 1718, and 1792 under unconditional `#[cfg(test)] mod tests`. |
| `crates/honk-ebpf-runtime` build script | `eBPF object embedded (569656 bytes)` | Informational `cargo:warning` notice emitted by build script; not a compiler dead-code warning. |
