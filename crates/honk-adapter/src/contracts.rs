//! Zero-internal-dependency L0 runtime contracts mirroring `sing-box/adapter/{dns,ebpf,experimental}.go`.
//!
//! These traits allow `honk-dns` and `honk-native-api` to consume cache persistence,
//! routing mode state, and datapath health without depending on `honk-core` internals.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

/// Error returned by a [`DnsCacheStore`] implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheStoreError(pub String);

impl fmt::Display for CacheStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CacheStoreError {}

/// Outcome of a batched DNS cache persistence write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsWriteOutcome {
    Written,
    Skipped,
}

/// Raw persisted DNS response row `(key_suffix, expire_at_unix, encoded_bytes)`.
pub type DnsCacheRow = (String, u64, Vec<u8>);

/// Persistence contract for DNS response cache
/// (mirroring `sing-box` `adapter.DNSCacheStore`).
pub trait DnsCacheStore: Send + Sync {
    fn for_each_dns(&self, visitor: &mut dyn FnMut(&str, &[u8])) -> Result<(), CacheStoreError>;

    fn write_dns(
        &self,
        entries: Vec<DnsCacheRow>,
    ) -> Result<DnsWriteOutcome, (CacheStoreError, Vec<DnsCacheRow>)>;

    fn flush_dns(&self) -> Result<(), CacheStoreError>;

    fn delete_dns_entries(&self, suffixes: &[String]) -> Result<(), CacheStoreError>;
}

static PUBLISHED_MODE_ID: AtomicModeProvider = AtomicModeProvider::new(0);

/// Returns the process-wide atomic [`ModeProvider`] updated by the control plane.
#[inline]
pub fn global_mode_provider() -> &'static dyn ModeProvider {
    &PUBLISHED_MODE_ID
}

/// Lock-free read of the currently published routing mode ID (`u8`).
#[inline]
pub fn published_mode_id() -> u8 {
    PUBLISHED_MODE_ID.get() as u8
}

/// Publishes the active routing mode ID (`u8`) for DNS and routing hot paths.
#[inline]
pub fn publish_mode_id(id: u8) {
    PUBLISHED_MODE_ID.set(u64::from(id));
}

/// Lock-free provider of the active published routing mode ID, decoupling
/// `honk-dns` planning from `honk-core::mode`.
pub trait ModeProvider: Send + Sync {
    fn published_mode_id(&self) -> u64;
}

/// Atomic implementation of [`ModeProvider`] for hot-path zero-allocation reads.
#[derive(Debug, Default)]
pub struct AtomicModeProvider {
    id: AtomicU64,
}

impl AtomicModeProvider {
    pub const fn new(initial: u64) -> Self {
        Self {
            id: AtomicU64::new(initial),
        }
    }

    #[inline]
    pub fn set(&self, id: u64) {
        self.id.store(id, Ordering::Release);
    }

    #[inline]
    pub fn get(&self) -> u64 {
        self.id.load(Ordering::Acquire)
    }
}

impl ModeProvider for AtomicModeProvider {
    #[inline]
    fn published_mode_id(&self) -> u64 {
        self.get()
    }
}

/// Outcome of a control-plane configuration reload or subscription merge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReloadOutcome {
    Rejected,
    Noop { generation: u64 },
    Committed { generation: u64 },
    CommittedDegraded { generation: u64 },
}

impl ReloadOutcome {
    pub fn accepted(self) -> bool {
        self.generation().is_some()
    }

    pub fn generation(self) -> Option<u64> {
        match self {
            Self::Rejected => None,
            Self::Noop { generation }
            | Self::Committed { generation }
            | Self::CommittedDegraded { generation } => Some(generation),
        }
    }
}

/// Datapath runtime health & identity summary exposed to API crates without
/// coupling them to optional eBPF / kernel backend internals
/// (mirroring `sing-box` `adapter.EBPFDiagnosticsProvider`).
pub trait DatapathDiagnosticsProvider: Send + Sync {
    fn datapath_kind(&self) -> &'static str;
    fn is_healthy(&self) -> bool;
}

/// Neutral datapath capability contract implemented by Unix eBPF gateway backends
/// and absent (`None`) on pure userspace / Windows runtimes.
///
/// Public signatures carry no kernel/eBPF types so API crates remain cross-platform.
#[async_trait::async_trait]
pub trait DatapathCapability: Send + Sync {
    /// Short datapath identifier (e.g. `"ebpf"`, `"mock"`).
    fn kind(&self) -> &'static str;

    /// Whether the datapath backend is currently healthy and serving traffic.
    fn is_healthy(&self) -> bool;

    /// Whether kernel receive/route tracing is supported by this datapath.
    fn supports_trace(&self) -> bool {
        false
    }

    /// Optional datapath status summary JSON for status / datapath endpoints.
    async fn status_summary(&self) -> Option<serde_json::Value> {
        None
    }

    /// Optional full datapath diagnostics JSON for `/api/v1/datapath/diagnostics`.
    async fn diagnostics_json(&self) -> Option<serde_json::Value> {
        None
    }

    /// Offline eBPF routing-plan admission check when a config declares an eBPF inbound.
    fn validate_ebpf_plan(&self, _config_json: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Neutral snapshot of the active runtime mode and configured mode list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeModeSnapshot {
    pub mode: String,
    pub mode_list: Vec<String>,
}

/// Network scope for group selector and override mutations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionNetworkScope {
    Tcp,
    Udp,
    Both,
}

/// Outcome of a group selector or override mutation.
#[derive(Debug)]
pub struct SelectionResult {
    pub revision: u64,
    pub interrupted: bool,
    /// The group is automatic, so the choice is a runtime pin.
    pub overridden: bool,
    /// A cleared group's selections, read under the same reload lock as the
    /// clear so they match `revision`.
    pub selection: Option<serde_json::Value>,
}

/// Shared error returned by runtime mode and group selector control mutations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlError {
    NotFound,
    Unsupported,
    Conflict,
    Unavailable,
    InterruptionFailed,
}

impl fmt::Display for ControlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFound => "resource not found",
            Self::Unsupported => "selection is unsupported",
            Self::Conflict => "a selector has no override to clear",
            Self::Unavailable => "control owner is unavailable",
            Self::InterruptionFailed => "transport interruption could not be confirmed",
        })
    }
}

impl std::error::Error for ControlError {}

/// Cross-platform control-plane port for runtime mode and group selection mutations.
///
/// Decouples API layers (`honk-native-api`, future MCP/CLI callers) from direct
/// `honk_core::{engine, mode, control}` references.
#[async_trait::async_trait]
pub trait RuntimeControlPort: Send + Sync {
    /// Current runtime mode snapshot, or `None` when runtime mode is unavailable.
    fn runtime_mode(&self) -> Option<RuntimeModeSnapshot>;

    /// Update the active runtime mode.
    async fn set_runtime_mode(&self, mode: String) -> Result<RuntimeModeSnapshot, ControlError>;

    /// Select a native group member or pin an automatic group over `networks`.
    async fn select_native_group(
        &self,
        group_id: String,
        member_id: String,
        networks: SelectionNetworkScope,
    ) -> Result<SelectionResult, ControlError>;

    /// Clear a runtime override pin on an automatic group over `networks`.
    async fn clear_group_override(
        &self,
        group_id: String,
        networks: SelectionNetworkScope,
    ) -> Result<SelectionResult, ControlError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_mode_provider_round_trips_mode_id() {
        let provider = AtomicModeProvider::new(1);
        assert_eq!(provider.published_mode_id(), 1);
        provider.set(42);
        assert_eq!(provider.published_mode_id(), 42);
    }

    #[test]
    fn control_error_display_matches_contract() {
        assert_eq!(ControlError::NotFound.to_string(), "resource not found");
        assert_eq!(
            ControlError::Unsupported.to_string(),
            "selection is unsupported"
        );
        assert_eq!(
            ControlError::Conflict.to_string(),
            "a selector has no override to clear"
        );
        assert_eq!(
            ControlError::Unavailable.to_string(),
            "control owner is unavailable"
        );
        assert_eq!(
            ControlError::InterruptionFailed.to_string(),
            "transport interruption could not be confirmed"
        );
        let snap = RuntimeModeSnapshot {
            mode: "Rule".to_owned(),
            mode_list: vec!["Rule".to_owned(), "Global".to_owned(), "Direct".to_owned()],
        };
        assert_eq!(snap.mode, "Rule");
        assert_eq!(snap.mode_list.len(), 3);
    }
}
