#![recursion_limit = "256"]

//! `honk-core`: unified cross-platform proxy engine library.
//!
//! - Cross-platform core (Linux, Windows, macOS, Android): configuration,
//!   routing (`honk-router`), outbound proxy/group stack,
//!   remote `.srs` rule-set fetching & caching (`rule_set_remote`), sniffing,
//!   and HTTP/TLS download transport (`honk_transport::http_client`).
//! - Unix / Linux gateway datapath (`#[cfg(unix)]` + optional `ebpf`,
//!   `clash-api`, `tailscale`, `mcp`):
//!   eBPF TC/sk_lookup transparent proxy, isolated `daens` netns, DNS engine,
//!   Clash/Native APIs, and control plane.

#[cfg(all(feature = "ebpf", not(any(target_os = "linux", target_os = "android"))))]
compile_error!(
    "feature 'ebpf' is not supported on this target (supported: linux, android); remove --features ebpf or build for linux/android"
);

pub mod box_runtime;
#[cfg(feature = "clash_api")]
pub use honk_provider::clash_log;
#[doc(hidden)]
pub mod configuration;
pub mod connection_tracker;
pub mod control;
#[doc(hidden)]
pub mod digest;
#[cfg(all(unix, feature = "dns_bench"))]
pub mod dns;
pub mod download_route;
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
pub mod native_bridge;
#[cfg(all(target_os = "linux", feature = "ebpf", test))]
mod network_namespace_tests;
pub mod ntp;
#[doc(hidden)]
pub mod observe;
pub mod pool;
#[cfg(test)]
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

/// Its endpoint-driver deaths are lifecycle noise; log capture for the APIs excludes it.
pub use honk_provider::QUIET_TARGET;

/// Trust the CA certificates of the `certificate` section from now on. Call it before
/// the first download.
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

/// Resolve `route.default_domain_resolver` to a [`honk_transport::bootstrap::BootstrapResolver`],
/// failing closed on invalid or non-numeric configurations rather than falling back to system DNS.
pub fn resolve_bootstrap_resolver(
    config: &honk_config::Config,
) -> anyhow::Result<Option<honk_transport::bootstrap::BootstrapResolver>> {
    let Some(endpoint) = config.resolve_default_domain_resolver()? else {
        return Ok(None);
    };
    let resolver =
        honk_transport::bootstrap::BootstrapResolver::parse(&endpoint).ok_or_else(|| {
            anyhow::anyhow!(
                "resolved route.default_domain_resolver '{}' is not a valid bootstrap endpoint",
                endpoint
            )
        })?;
    Ok(Some(resolver))
}

/// Install (or clear) the process-wide bootstrap resolver from `config`.
/// Call before any remote rule-set fetch, subscription fetch, or outbound dial.
pub fn install_bootstrap_resolver(
    config: &honk_config::Config,
) -> anyhow::Result<Option<honk_transport::bootstrap::BootstrapResolver>> {
    let resolver = resolve_bootstrap_resolver(config)?;
    honk_transport::bootstrap::set_global(resolver);
    Ok(resolver)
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
