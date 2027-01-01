//! Orthogonal ecosystem services aligned with `sing-box/service/`.
//!
//! Each service implements [`honk_adapter::Service`] (or [`honk_adapter::CertificateProvider`])
//! and has zero reverse dependency on `honk-core`.

pub mod cert_provider;
pub mod derp;
pub mod manager;
pub mod oomkiller;
pub mod resolved;

pub use manager::{CertificateProviderManager, ServiceManager};

#[cfg(feature = "ssmapi")]
pub mod ssmapi;

#[cfg(feature = "acme")]
pub mod acme;

/// Pause after a failed accept, so running out of file descriptors does not spin.
const ACCEPT_RETRY: std::time::Duration = std::time::Duration::from_millis(100);
