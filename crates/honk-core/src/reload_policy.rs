//! Re-export of pure configuration reload-policy helpers from `honk-config`, plus the
//! restart-required check, which depends on the engine this build runs.

pub use honk_config::reload_policy::*;

use honk_config::Config;

/// Cross-platform restart-required field check for pure userspace / Windows reloads.
#[cfg(not(all(unix, feature = "ebpf")))]
pub fn restart_required_fields_for_api(
    active: &Config,
    candidate: &Config,
    _log_files: &LogFiles,
    _startup_downgrades: &StartupDowngrades,
) -> Vec<RestartField> {
    restart_required_fields(active, candidate)
}

#[cfg(all(unix, feature = "ebpf"))]
pub fn restart_required_fields_for_api(
    active: &Config,
    candidate: &Config,
    log_files: &LogFiles,
    startup_downgrades: &StartupDowngrades,
) -> Vec<RestartField> {
    crate::control::restart_required_fields(active, candidate, log_files, startup_downgrades)
}
