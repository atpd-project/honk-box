//! Re-export of pure configuration reload-policy diffing helpers from `honk-config`,
//! plus cross-platform startup log/downgrade tracking shared by gateway and userspace reloads.

pub use honk_config::reload_policy::*;

use honk_config::Config;
use std::path::PathBuf;
use std::sync::Arc;

/// The log file the process opened at startup and the CLI override, which
/// takes precedence over any candidate's `global.log_file`.
#[derive(Clone, Debug, Default)]
pub struct LogFiles {
    pub cli_override: Option<PathBuf>,
    pub effective: Option<PathBuf>,
}

/// Settings this process turned off at startup because the host cannot honour
/// them. Reload candidates get the same downgrade, so a value the process could
/// never apply neither reads as a restart-only change nor reaches the active
/// configuration.
#[derive(Clone, Debug, Default)]
pub struct StartupDowngrades {
    nfqueue: Arc<std::sync::atomic::AtomicBool>,
    userspace_only: Arc<std::sync::atomic::AtomicBool>,
}

impl StartupDowngrades {
    pub fn record_nfqueue_unavailable(&self) {
        self.nfqueue
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// The process started without an `ebpf` inbound, so it has no datapath to give one.
    pub fn record_userspace_only(&self) {
        self.userspace_only
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn userspace_only(&self) -> bool {
        self.userspace_only
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn nfqueue_unavailable(&self) -> bool {
        self.nfqueue.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn apply(&self, config: &mut Config) {
        if self.nfqueue_unavailable()
            && let Some(ebpf) = config
                .inbounds
                .iter_mut()
                .find_map(honk_config::inbound::InboundConfig::as_ebpf_mut)
        {
            ebpf.nfqueue_enable = false;
        }
    }
}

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
