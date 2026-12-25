//! Orthogonal ecosystem services aligned with `sing-box/service/`.
//!
//! Each service implements [`honk_adapter::Service`] (or [`honk_adapter::CertificateProvider`])
//! and has zero reverse dependency on `honk-core`.

pub mod cert_provider;
pub mod derp;
pub mod oomkiller;
pub mod resolved;

#[cfg(feature = "ssmapi")]
pub mod ssmapi;

#[cfg(feature = "with_acme")]
pub mod acme;

/// Pause after a failed accept, so running out of file descriptors does not spin.
const ACCEPT_RETRY: std::time::Duration = std::time::Duration::from_millis(100);
