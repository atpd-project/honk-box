#![recursion_limit = "256"]
#![cfg_attr(not(unix), allow(dead_code))]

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

pub mod box_runtime;
#[cfg(feature = "clash_api")]
pub mod clash_log;
#[cfg(unix)]
#[doc(hidden)]
pub mod configuration;
pub mod connection_tracker;
#[cfg(unix)]
pub mod control;
#[cfg(not(unix))]
pub mod control {
    pub mod packet_sniffer;
    #[cfg(feature = "userspace")]
    pub(crate) mod probers;
    pub mod quic;
    pub mod tcp_sniff;
}
#[doc(hidden)]
pub mod digest;
#[cfg(all(unix, feature = "dns_bench"))]
pub mod dns;
#[cfg(all(unix, test, feature = "ebpf"))]
mod ebpf_routing_tests;
pub mod experimental;
#[cfg(all(unix, feature = "server"))]
pub mod inbound;
#[cfg(unix)]
#[doc(hidden)]
pub mod logging;
pub mod rule_set_remote;
pub use experimental::mode;
#[cfg(feature = "userspace")]
mod bridged;
#[cfg(feature = "userspace")]
pub mod flow_router;
#[cfg(feature = "userspace")]
mod flow_sniff;
#[cfg(any(unix, feature = "userspace"))]
mod group_health;
#[cfg(all(unix, feature = "native_api"))]
pub mod native_bridge;
#[cfg(all(target_os = "linux", test))]
mod network_namespace_tests;
#[cfg(any(unix, feature = "userspace"))]
pub mod ntp;
#[cfg_attr(not(feature = "native_api"), path = "observe/inert.rs")]
#[doc(hidden)]
pub mod observe;
pub mod pool;
#[cfg(all(test, feature = "userspace"))]
mod proxy_sniff_tests;
pub mod relay;
#[cfg(any(unix, feature = "userspace"))]
mod reload_policy;
#[cfg(all(unix, test))]
mod routing_memory_tests;
#[cfg(all(unix, test))]
mod routing_tests;
pub mod service;
pub mod sniffing;
pub mod stats;
#[cfg(feature = "tailscale")]
pub mod tailscale;
#[cfg(feature = "userspace")]
pub mod userspace;

/// Its endpoint-driver deaths are lifecycle noise; log capture for the APIs excludes it.
pub const QUIET_TARGET: &str = "quinn::endpoint";

/// Trust the CA certificates of the `certificate` section from now on. Call it before
/// the first download.
#[cfg(any(unix, feature = "userspace"))]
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

#[cfg(not(unix))]
pub const VERSION: &str = env!("HONK_VERSION");
#[cfg(not(unix))]
pub const REVISION: &str = env!("HONK_REVISION");
#[cfg(not(unix))]
pub const TARGET: &str = env!("HONK_TARGET");

#[cfg(all(unix, any(test, feature = "test_support")))]
#[doc(hidden)]
pub mod test_support;

#[cfg(unix)]
mod runtime;
#[cfg(all(unix, test))]
pub(crate) use runtime::TEST_INSTANCE_LOCK;
#[cfg(unix)]
pub use runtime::*;
#[cfg(unix)]
pub(crate) use runtime::{reclaim_memory, report_runtime_admission_error};
