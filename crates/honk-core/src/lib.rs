#![recursion_limit = "256"]
#![cfg_attr(not(all(unix, feature = "ebpf")), allow(dead_code))]

//! `honk-core`: unified cross-platform proxy engine library.
//!
//! - Cross-platform core (Linux, Windows, macOS, Android): configuration,
//!   routing (`honk-router`), outbound proxy/group stack,
//!   remote `.srs` rule-set fetching & caching (`rule_set_remote`), sniffing,
//!   and HTTP/TLS download transport (`marked_http`).
//! - Unix / Linux gateway datapath (`#[cfg(unix)]` + optional `ebpf`,
//!   `clash-api`, `native-api`, `tailscale`, `server`, `mcp`, `dns-syslog`):
//!   eBPF TC/sk_lookup transparent proxy, isolated `daens` netns, DNS engine,
//!   Clash/Native APIs, and control plane.

#[cfg(all(feature = "ebpf", not(unix)))]
compile_error!(
    "feature 'ebpf' is not supported on this target (supported: unix/linux/android); remove --features ebpf or build for a unix target"
);
#[cfg(all(feature = "native_api_ebpf", not(unix)))]
compile_error!(
    "feature 'native_api_ebpf' is not supported on this target (supported: unix/linux/android); remove --features native_api_ebpf or build for a unix target"
);

pub mod box_runtime;
#[cfg(feature = "clash_api")]
pub use honk_provider::clash_log;
#[doc(hidden)]
pub mod configuration;
pub mod connection_tracker;
#[cfg(all(unix, feature = "ebpf"))]
pub mod control;
#[cfg(not(all(unix, feature = "ebpf")))]
pub mod control {
    pub(crate) mod cache;
    pub use honk_router::sniff::packet_sniffer;
    pub(crate) mod probers;
    pub use honk_router::sniff::quic;
    pub use honk_router::sniff::tcp_sniff;
    pub mod ui_download;
}
#[doc(hidden)]
pub mod digest;
#[cfg(all(unix, feature = "dns_bench"))]
pub mod dns;
#[cfg(all(unix, test, feature = "ebpf"))]
mod ebpf_routing_tests;
pub mod engine;
pub mod experimental;
#[cfg(all(unix, feature = "ebpf"))]
#[doc(hidden)]
pub mod logging;
pub mod rule_set_remote;
pub use experimental::mode;
mod bridged;
pub mod flow_router;
mod flow_sniff;
mod group_health;
#[cfg(feature = "native_api")]
pub mod native_bridge;
#[cfg(all(target_os = "linux", feature = "ebpf", test))]
mod network_namespace_tests;
pub use honk_provider::ntp;
#[cfg_attr(not(feature = "native_api"), path = "observe/inert.rs")]
#[doc(hidden)]
pub mod observe;
pub mod pool;
#[cfg(all(test, feature = "userspace"))]
mod proxy_sniff_tests;
pub use honk_provider::relay;
pub mod reload_policy;
#[cfg(all(unix, feature = "ebpf", test))]
mod routing_memory_tests;
#[cfg(all(unix, feature = "ebpf", test))]
mod routing_tests;
pub mod service;
pub use honk_provider::stats;
pub use honk_router::sniff::tls_http as sniffing;
#[cfg(feature = "tailscale")]
pub mod tailscale;
#[cfg(feature = "userspace")]
pub mod userspace;

/// Its endpoint-driver deaths are lifecycle noise; log capture for the APIs excludes it.
pub use honk_provider::QUIET_TARGET;

/// Trust the CA certificates of the `certificate` section from now on. Call it before
/// the first download.
#[cfg(any(all(unix, feature = "ebpf"), feature = "userspace"))]
pub fn install_roots(config: &honk_config::Config) -> anyhow::Result<()> {
    let roots = config.certificate.as_ref();
    honk_transport::tls::install_roots(roots)?;
    #[cfg(feature = "tailscale")]
    honk_tailscale::install_roots(
        roots
            .map(honk_transport::tls::configured_roots)
            .transpose()?,
    )?;
    Ok(())
}

#[cfg(not(all(unix, feature = "ebpf")))]
pub const VERSION: &str = env!("HONK_VERSION");
#[cfg(not(all(unix, feature = "ebpf")))]
pub const REVISION: &str = env!("HONK_REVISION");
#[cfg(not(all(unix, feature = "ebpf")))]
pub const TARGET: &str = env!("HONK_TARGET");

#[cfg(all(unix, feature = "ebpf", any(test, feature = "test_support")))]
#[doc(hidden)]
pub mod test_support;

#[cfg(all(unix, feature = "ebpf"))]
mod runtime;
#[cfg(all(unix, feature = "ebpf", test))]
pub(crate) use runtime::TEST_INSTANCE_LOCK;
#[cfg(all(unix, feature = "ebpf"))]
pub use runtime::*;
#[cfg(all(unix, feature = "ebpf"))]
pub(crate) use runtime::{reclaim_memory, report_runtime_admission_error};
