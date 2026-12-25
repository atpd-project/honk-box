//! DNS benchmark support.

#[cfg(all(unix, feature = "dns_bench"))]
pub mod bench_support;
