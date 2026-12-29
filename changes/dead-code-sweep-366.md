Internal

- Eliminated the 5 real `dead_code` / `unused_imports` warnings from PR #367 CI run `52441859997` without adding `#[allow(dead_code)]` or `#[allow(unused_*)]` attributes and without touching protected kernel paths.
- `crates/honk-dns/src/transport/doh3.rs`: gated `Doh3Client::with_quic_config` with `#[cfg(any(feature = "quic", all(unix, test)))]`.
- `crates/honk-dns/src/transport/doq.rs`: gated `DoqClient::with_quic_config` with `#[cfg(any(feature = "quic", all(unix, test)))]`.
- `crates/honk-dns/src/transport/quic.rs`: gated `SharedQuicEndpoint::new` with `#[cfg(any(feature = "quic", all(unix, test), all(test, feature = "native_api")))]`.
- `crates/honk-native-api/src/gateway/config_write.rs` and `portable.rs`: removed the dead non-Unix `remove_stale_temporaries` stub and its unused re-export.
- `crates/honk-transport/src/tx_pipeline.rs`: tightened `MAX_CONCURRENT_PIPELINES` from `#[cfg(any(unix, test))]` to `#[cfg(unix)]`.
- Intentionally retained `Doh3Client::new` / `new_tracked` and `DoqClient::new` (public API error stubs without `quic`), `crates/honk-core/src/flow_sniff.rs:165` (`test_packets::ECH`, used by unconditional `#[cfg(test)]` tests in `crates/honk-core/src/userspace.rs`), and the informational `honk-ebpf-runtime` build-script notice.
