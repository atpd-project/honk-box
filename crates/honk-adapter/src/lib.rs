//! Orthogonal adapter contracts mirroring `sing-box/adapter/`:
//! - [`StartStage`]: deterministic 3-stage lifecycle (`Initialize -> Start -> PostStart`)
//!   breaking circular dependencies between DNS, Router, Outbound, Endpoint, and Service.
//! - [`Service`]: pluggable system/ecosystem service contract
//!   (`derp`, `acme`, `ssmapi`, `resolved`, etc.).

pub mod activation;
pub mod clock;
pub mod contracts;
pub mod dns_path;
pub mod dns_stats;
pub mod engine;
pub mod outbound;
pub mod redact;
pub mod selection;
pub mod transport;
pub use activation::{
    ActivationCompletion, ActivationFailure, ActivationPort, ActivationRequest, OperatorConfigPort,
    PendingActivation, ReloadAnswer,
};
pub use contracts::{
    AtomicModeProvider, CacheStoreError, ControlError, DatapathCapability,
    DatapathDiagnosticsProvider, DnsCacheRow, DnsCacheStore, DnsWriteOutcome, ModeProvider,
    ReloadOutcome, RuntimeControlPort, RuntimeModeSnapshot, SelectionNetworkScope, SelectionResult,
    global_mode_provider, publish_mode_id, published_mode_id,
};
pub use dns_path::{
    DnsAttempt, DnsCarrier, DnsExchange, DnsPath, DnsPathEvidence, DnsPathQuery, DnsPaths,
    DnsProgress, DnsSelection,
};
pub use engine::{BuildInfo, EnginePhase, TailscaleControlError};
pub use outbound::{
    Dialer, DirectMark, DnsDialer, FrameInterrupted, MultiTargetTransport, OutboundLifetime,
    QuicSendAttempt, RuntimeOwnedIo, SpliceGuard, TunnelDialOptions, TunnelUnsupported,
    UdpSocketTransport, WarmOutcome, WarmRequirement, packet_transport_with_owner,
};
pub use redact::{
    drop_config_content, redact_config_text, redact_mcp_result, redact_sensitive_lines,
    refuse_placeholder,
};
pub use transport::{
    AsyncReadWrite, BridgeGrant, BridgeVia, GuardedPlainTcp, InboundMeta, InboundRouter,
    InboundStatus, PacketRejection, PacketTransport, QuicSendToken, StreamClose, TargetAddr,
    is_proxy_request_inbound,
};

use std::net::IpAddr;

/// Probes whether a bare pooled connection entry is currently live for `addr`.
pub trait BarePoolProbe: Send + Sync {
    fn has_live_bare_entry(&self, addr: &str) -> bool;
}

/// Constant-time byte-slice equality for comparing credentials and auth tags.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// Normalize IPv4-mapped IPv6 addresses (`::ffff:a.b.c.d`) to [`IpAddr::V4`].
pub fn normalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4),
        v4 => v4,
    }
}

/// Four-stage component startup lifecycle mirroring `sing-box` `adapter.StartStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StartStage {
    /// Validate configuration and register tags before binding sockets or dialing.
    Initialize,
    /// Bind listening sockets, open devices, and start internal loops.
    Start,
    /// Trigger active control-plane warm-ups once routers, DNS, and outbounds are live.
    PostStart,
    /// Final post-ready hook invoked after all components have completed `PostStart`.
    Started,
}

impl StartStage {
    pub const ALL: [Self; 4] = [
        Self::Initialize,
        Self::Start,
        Self::PostStart,
        Self::Started,
    ];
}

/// Degradation summary emitted by Phase 4 post-commit reload work.
#[derive(Debug, Default)]
pub struct PostCommitReport {
    /// `(degradation_code, safe_redacted_message)`; non-empty degrades reload outcome to [`ReloadOutcome::CommittedDegraded`].
    pub degradations: Vec<(&'static str, String)>,
}

/// Out-of-lock async cleanup and overlap-rebind work returned by [`PreparedReload::commit`].
pub type PostCommitTask =
    std::pin::Pin<Box<dyn std::future::Future<Output = PostCommitReport> + Send + 'static>>;

/// Staged component reload created in Phase 1 and finalized in Phase 3/4.
#[async_trait::async_trait]
pub trait PreparedReload: Send {
    /// Phase 3 synchronous infallible swap under write locks (zero `.await`);
    /// returns optional Phase 4 out-of-lock async cleanup and overlap-rebind task.
    fn commit(self: Box<Self>) -> Option<PostCommitTask>;

    /// Destroys any non-overlapping listeners/endpoints started in Phase 1 if reload is rejected or aborted.
    async fn rollback(self: Box<Self>);
}

/// Hot-reloadable [`Lifecycle`] component participating in two-phase `BoxRuntime` reload.
#[async_trait::async_trait]
pub trait Reloadable: Lifecycle {
    async fn prepare_reload(
        &self,
        current: &honk_config::Config,
        next: &honk_config::Config,
    ) -> anyhow::Result<Option<Box<dyn PreparedReload>>>;

    /// Whether this component currently has an unhealed Phase 4 delayed-bind degradation.
    /// When `true`, the outer reload orchestrator MUST NOT take the `Noop` fast path.
    fn has_reload_degradation(&self) -> bool {
        false
    }
}

/// Generic 4-stage lifecycle contract for runtime managers and components.
#[async_trait::async_trait]
pub trait Lifecycle: Send + Sync {
    fn name(&self) -> &str;
    async fn start(&self, stage: StartStage) -> anyhow::Result<()>;
    async fn close(&self) -> anyhow::Result<()>;

    fn as_reloadable(&self) -> Option<&dyn Reloadable> {
        None
    }
}

/// Collects one component's close result: the others still close, and none is forgotten.
pub fn record_close(name: &str, closed: anyhow::Result<()>, result: &mut anyhow::Result<()>) {
    if let Err(error) = closed {
        let error = match std::mem::replace(result, Ok(())) {
            Ok(()) => anyhow::anyhow!("closing '{name}' failed: {error:#}"),
            Err(earlier) => anyhow::anyhow!("{earlier:#}; closing '{name}' failed: {error:#}"),
        };
        *result = Err(error);
    }
}

/// Aborts `task` and waits until it has released what it owns.
pub async fn stop_task(task: Option<tokio::task::JoinHandle<()>>) {
    if let Some(task) = task {
        task.abort();
        let _ = task.await;
    }
}

/// Named HTTP client configuration entry (`http_clients[]` in `sing-box`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpClientSpec {
    pub tag: String,
    pub detour: Option<String>,
    pub disable_http3: bool,
    pub timeout_ms: Option<u64>,
    pub idle_timeout_ms: Option<u64>,
}

/// Pluggable certificate provider contract (`certificate_providers[]` in `sing-box`).
#[async_trait::async_trait]
pub trait CertificateProvider: Send + Sync {
    fn tag(&self) -> &str;
    fn kind(&self) -> &'static str;
    async fn start(&self, stage: StartStage) -> anyhow::Result<()>;
    async fn close(&self) -> anyhow::Result<()>;
}

/// Pluggable outbound/subscription provider contract (`providers[]` in `sing-box`).
#[async_trait::async_trait]
pub trait Provider: Send + Sync {
    fn tag(&self) -> &str;
    fn kind(&self) -> &'static str;
    async fn start(&self, stage: StartStage) -> anyhow::Result<()>;
    async fn update(&self) -> anyhow::Result<()>;
    async fn close(&self) -> anyhow::Result<()>;
}

/// Pluggable background service contract (`services[]` in `sing-box` / `honk-box`).
#[async_trait::async_trait]
pub trait Service: Send + Sync {
    fn tag(&self) -> &str;
    fn kind(&self) -> &'static str;
    fn is_ready(&self) -> bool;

    async fn start(&self, stage: StartStage) -> anyhow::Result<()>;
    async fn close(&self) -> anyhow::Result<()>;
}
