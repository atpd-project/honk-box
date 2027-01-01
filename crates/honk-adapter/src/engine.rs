//! Engine facts the control APIs report.

/// What this build reports about itself.
#[derive(Clone, Copy, Debug)]
pub struct BuildInfo {
    /// Release tag or Git description; the package version without Git metadata.
    pub version: &'static str,
    /// The commit it was built from; empty when the build had no Git checkout.
    pub revision: &'static str,
    /// The target triple it was built for.
    pub target: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnginePhase {
    Starting,
    Running,
    Draining,
    Failed,
}

/// Why a runtime change to a Tailscale instance was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TailscaleControlError {
    NotFound(String),
    InvalidInput(String),
    Conflict(String),
    Unavailable(String),
}

impl std::fmt::Display for TailscaleControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(msg)
            | Self::InvalidInput(msg)
            | Self::Conflict(msg)
            | Self::Unavailable(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for TailscaleControlError {}
