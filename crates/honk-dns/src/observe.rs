//! Data-plane DNS and flow observation primitives shared between `honk-dns`,
//! `honk-core`, and `honk-native-api`.
//!
//! Standalone vocabulary, rule-evaluation, catalog-identity, and flow-store
//! primitives live in [`honk_observe`] and are re-exported here so DNS-internal
//! instrumentation and existing callers (`honk-ebpf-runtime` until #382 B6) keep
//! stable module paths.

pub mod catalog;
pub mod dns;
pub mod flows;

pub use dns::{DnsObserver, DnsOperation, DnsRecorder};
#[cfg(any(test, feature = "test_support"))]
pub use honk_observe::TestEvents;
pub use honk_observe::{Events, MAX_SAFE_UINT, rules, timestamp, vocab};

/// Pins `$future` in place for a scope hook, which borrows it so the hook's
/// own state stays small.
#[macro_export]
macro_rules! scope_pin {
    ($future:ident) => {
        let $future = std::pin::pin!($future);
    };
}
pub use crate::scope_pin;
