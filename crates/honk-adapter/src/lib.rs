//! Orthogonal adapter contracts mirroring `sing-box/adapter/`:
//! - [`StartStage`]: deterministic 3-stage lifecycle (`Initialize -> Start -> PostStart`)
//!   breaking circular dependencies between DNS, Router, Outbound, Endpoint, and Service.
//! - [`Service`] & [`ServiceManager`]: pluggable system/ecosystem service contract
//!   (`derp`, `acme`, `ssmapi`, `resolved`, etc.).

pub mod clock;
pub mod contracts;
pub mod dns_stats;
pub mod mcp_dispatch;
pub mod mcp_tools;
pub mod outbound;
pub mod redact;
pub mod transport;
pub use contracts::{
    AtomicModeProvider, CacheStoreError, ControlError, DatapathCapability,
    DatapathDiagnosticsProvider, DnsCacheRow, DnsCacheStore, DnsWriteOutcome, ModeProvider,
    ReloadOutcome, RuntimeControlPort, RuntimeModeSnapshot, SelectionNetworkScope, SelectionResult,
    global_mode_provider, publish_mode_id, published_mode_id,
};
pub use outbound::{
    Dialer, DirectMark, FrameInterrupted, MultiTargetTransport, QuicSendAttempt, RuntimeOwnedIo,
    SpliceGuard, TunnelDialOptions, TunnelUnsupported, UdpSocketTransport, WarmOutcome,
    WarmRequirement, packet_transport_with_owner,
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

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;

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

/// Percent-encode a single URL path segment using the same control + delimiter
/// set shared by `honk-native-api` and `honk-mcp` (`percent_encoding::CONTROLS`
/// plus ` " # % / < > ? ` { }`).
pub fn encode_path_segment(segment: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(segment.len());
    for b in segment.bytes() {
        if b <= 0x1F
            || b >= 0x7F
            || matches!(
                b,
                b' ' | b'"'
                    | b'#'
                    | b'%'
                    | b'&'
                    | b'+'
                    | b'/'
                    | b'<'
                    | b'='
                    | b'>'
                    | b'?'
                    | b'`'
                    | b'{'
                    | b'}'
            )
        {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        } else {
            out.push(b as char);
        }
    }
    out
}

/// Canonical list of MCP tools shared between the embedded HTTP endpoint
/// (`POST /mcp` in `honk-native-api`) and the `honk-mcp` stdio bridge.
/// `list_devices` is intentionally stdio-only.
pub const SHARED_MCP_TOOLS: &[&str] = &[
    // --- Read-only diagnostic tools ---
    "get_status",
    "get_datapath_diagnostics",
    "get_tailscale_status",
    "list_groups",
    "get_group",
    "list_connections",
    "get_dns_logs",
    "trace_route",
    "get_logs",
    "get_config",
    "validate_config",
    "list_config_revisions",
    "list_providers",
    "list_nodes",
    "get_node",
    "list_rules",
    "list_rule_sets",
    "list_dns_rules",
    "query_dns",
    "list_dns_cache",
    "list_flows",
    "get_flow",
    "get_memory",
    "get_outbounds",
    "get_runtime_settings",
    "get_operation",
    "run_diagnostics",
    "watch_events",
    // --- Mutating control tools ---
    "set_mode",
    "select_group_node",
    "probe_delay",
    "set_tailscale_exit_node",
    "flush_dns_cache",
    "close_connection",
    "close_all_connections",
    "reload_config",
    "update_config_source",
    "patch_config_source",
    "activate_config_revision",
    "patch_group_config",
    "refresh_provider",
    "patch_runtime_settings",
    "reauth_tailscale",
];

/// Parsed Server-Sent Events (SSE) frame with borrowed slices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseFrame {
    pub id: Option<String>,
    pub event: Option<String>,
    pub data: String,
}

/// Parse one complete SSE frame (lines separated by `\n`, without trailing blank line).
/// Comment lines starting with `:` and empty frames without `data` return `None`.
pub fn parse_sse_frame(block: &str) -> Option<SseFrame> {
    let mut id = None;
    let mut event = None;
    let mut data_lines = Vec::new();
    for line in block.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, raw_val) = match line.split_once(':') {
            Some((k, v)) => (k, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        match field {
            "id" => id = Some(raw_val.to_owned()),
            "event" => event = Some(raw_val.to_owned()),
            "data" => data_lines.push(raw_val),
            _ => {}
        }
    }
    if data_lines.is_empty() {
        return None;
    }
    Some(SseFrame {
        id,
        event,
        data: data_lines.join("\n"),
    })
}

/// Fail-closed allowlist of read-only diagnostic MCP tools permitted when
/// `read_only` mode is enabled (`services[type="mcp"].read_only` or `--read-only`).
pub fn is_read_only_mcp_tool(name: &str) -> bool {
    matches!(
        name,
        "get_status"
            | "get_datapath_diagnostics"
            | "get_tailscale_status"
            | "list_groups"
            | "get_group"
            | "list_connections"
            | "get_dns_logs"
            | "trace_route"
            | "get_logs"
            | "get_config"
            | "validate_config"
            | "list_config_revisions"
            | "list_providers"
            | "list_nodes"
            | "get_node"
            | "list_rules"
            | "list_rule_sets"
            | "list_dns_rules"
            | "query_dns"
            | "list_dns_cache"
            | "list_flows"
            | "get_flow"
            | "get_memory"
            | "get_outbounds"
            | "get_runtime_settings"
            | "get_operation"
            | "run_diagnostics"
            | "watch_events"
    )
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

/// Manages named HTTP clients mirroring `sing-box/adapter/http.go` (`HTTPClientManager`).
#[derive(Debug, Default, Clone)]
pub struct HttpClientManager {
    order: Vec<String>,
    by_tag: HashMap<String, HttpClientSpec>,
    default_tag: Option<String>,
}

impl HttpClientManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, spec: HttpClientSpec) -> anyhow::Result<()> {
        if spec.tag.is_empty() {
            anyhow::bail!("http_client tag must not be empty");
        }
        if self.by_tag.contains_key(&spec.tag) {
            anyhow::bail!("duplicate http_client tag '{}'", spec.tag);
        }
        if self.default_tag.is_none() {
            self.default_tag = Some(spec.tag.clone());
        }
        self.order.push(spec.tag.clone());
        self.by_tag.insert(spec.tag.clone(), spec);
        Ok(())
    }

    pub fn get(&self, tag: &str) -> Option<&HttpClientSpec> {
        self.by_tag.get(tag)
    }

    pub fn default_client(&self) -> Option<&HttpClientSpec> {
        self.default_tag.as_deref().and_then(|t| self.by_tag.get(t))
    }

    pub fn tags(&self) -> &[String] {
        &self.order
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

/// Pluggable certificate provider contract (`certificate_providers[]` in `sing-box`).
#[async_trait::async_trait]
pub trait CertificateProvider: Send + Sync {
    fn tag(&self) -> &str;
    fn kind(&self) -> &'static str;
    async fn start(&self, stage: StartStage) -> anyhow::Result<()>;
    async fn close(&self) -> anyhow::Result<()>;
}

/// Manages registered [`CertificateProvider`] instances with atomic 4-stage lifecycle.
#[derive(Default)]
pub struct CertificateProviderManager {
    order: Vec<String>,
    by_tag: HashMap<String, Arc<dyn CertificateProvider>>,
}

impl CertificateProviderManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, provider: Arc<dyn CertificateProvider>) -> anyhow::Result<()> {
        let tag = provider.tag().to_owned();
        if tag.is_empty() {
            anyhow::bail!("certificate_provider tag must not be empty");
        }
        if self.by_tag.contains_key(&tag) {
            anyhow::bail!("duplicate certificate_provider tag '{tag}'");
        }
        self.order.push(tag.clone());
        self.by_tag.insert(tag, provider);
        Ok(())
    }

    pub fn get(&self, tag: &str) -> Option<Arc<dyn CertificateProvider>> {
        self.by_tag.get(tag).cloned()
    }

    pub fn tags(&self) -> &[String] {
        &self.order
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub async fn start_stage(&self, stage: StartStage) -> anyhow::Result<()> {
        for tag in &self.order {
            self.by_tag[tag].start(stage).await?;
        }
        Ok(())
    }

    pub async fn start_all(&self) -> anyhow::Result<()> {
        for stage in StartStage::ALL {
            if let Err(err) = self.start_stage(stage).await {
                let _ = self.close_all().await;
                return Err(err);
            }
        }
        Ok(())
    }

    pub async fn close_all(&self) -> anyhow::Result<()> {
        let mut result = Ok(());
        for tag in self.order.iter().rev() {
            if let Some(p) = self.by_tag.get(tag) {
                record_close(tag, p.close().await, &mut result);
            }
        }
        result
    }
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

/// Manages registered [`Provider`] instances with atomic 4-stage lifecycle.
#[derive(Default)]
pub struct ProviderManager {
    order: Vec<String>,
    by_tag: HashMap<String, Arc<dyn Provider>>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, provider: Arc<dyn Provider>) -> anyhow::Result<()> {
        let tag = provider.tag().to_owned();
        if tag.is_empty() {
            anyhow::bail!("provider tag must not be empty");
        }
        if self.by_tag.contains_key(&tag) {
            anyhow::bail!("duplicate provider tag '{tag}'");
        }
        self.order.push(tag.clone());
        self.by_tag.insert(tag, provider);
        Ok(())
    }

    pub fn get(&self, tag: &str) -> Option<Arc<dyn Provider>> {
        self.by_tag.get(tag).cloned()
    }

    pub fn tags(&self) -> &[String] {
        &self.order
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub async fn start_stage(&self, stage: StartStage) -> anyhow::Result<()> {
        for tag in &self.order {
            self.by_tag[tag].start(stage).await?;
        }
        Ok(())
    }

    pub async fn start_all(&self) -> anyhow::Result<()> {
        for stage in StartStage::ALL {
            if let Err(err) = self.start_stage(stage).await {
                let _ = self.close_all().await;
                return Err(err);
            }
        }
        Ok(())
    }

    pub async fn close_all(&self) -> anyhow::Result<()> {
        let mut result = Ok(());
        for tag in self.order.iter().rev() {
            if let Some(p) = self.by_tag.get(tag) {
                record_close(tag, p.close().await, &mut result);
            }
        }
        result
    }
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

/// Manages registered [`Service`] instances with atomic 3-stage startup and rollback.
#[derive(Default)]
pub struct ServiceManager {
    order: Vec<String>,
    by_tag: HashMap<String, Arc<dyn Service>>,
}

impl ServiceManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, service: Arc<dyn Service>) -> anyhow::Result<()> {
        let tag = service.tag().to_owned();
        if tag.is_empty() {
            anyhow::bail!("service tag must not be empty");
        }
        if self.by_tag.contains_key(&tag) {
            anyhow::bail!("duplicate service tag '{tag}'");
        }
        self.order.push(tag.clone());
        self.by_tag.insert(tag, service);
        Ok(())
    }

    pub fn get(&self, tag: &str) -> Option<Arc<dyn Service>> {
        self.by_tag.get(tag).cloned()
    }

    pub fn tags(&self) -> &[String] {
        &self.order
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub async fn start_all(&self) -> anyhow::Result<()> {
        for stage in StartStage::ALL {
            for tag in &self.order {
                let svc = &self.by_tag[tag];
                if let Err(err) = svc.start(stage).await {
                    let _ = self.close_all().await;
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    pub async fn close_all(&self) -> anyhow::Result<()> {
        let mut result = Ok(());
        for tag in self.order.iter().rev() {
            if let Some(svc) = self.by_tag.get(tag) {
                record_close(tag, svc.close().await, &mut result);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    use parking_lot::Mutex;

    struct MockService {
        tag: String,
        fail_on: Option<StartStage>,
        log: Arc<Mutex<Vec<(String, &'static str)>>>,
        ready: AtomicBool,
    }

    #[async_trait::async_trait]
    impl Service for MockService {
        fn tag(&self) -> &str {
            &self.tag
        }

        fn kind(&self) -> &'static str {
            "mock"
        }

        fn is_ready(&self) -> bool {
            self.ready.load(Ordering::Acquire)
        }

        async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
            let label = match stage {
                StartStage::Initialize => "init",
                StartStage::Start => "start",
                StartStage::PostStart => "post",
                StartStage::Started => "started",
            };
            self.log.lock().push((self.tag.clone(), label));
            if self.fail_on == Some(stage) {
                anyhow::bail!("mock service failed at {label}");
            }
            if stage == StartStage::Start {
                self.ready.store(true, Ordering::Release);
            }
            Ok(())
        }

        async fn close(&self) -> anyhow::Result<()> {
            self.ready.store(false, Ordering::Release);
            self.log.lock().push((self.tag.clone(), "close"));
            Ok(())
        }
    }

    #[tokio::test]
    async fn service_manager_runs_stages_in_order_and_rolls_back_on_failure() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut mgr = ServiceManager::new();
        mgr.register(Arc::new(MockService {
            tag: "svc-a".into(),
            fail_on: None,
            log: Arc::clone(&log),
            ready: AtomicBool::new(false),
        }))
        .unwrap();
        mgr.register(Arc::new(MockService {
            tag: "svc-b".into(),
            fail_on: Some(StartStage::PostStart),
            log: Arc::clone(&log),
            ready: AtomicBool::new(false),
        }))
        .unwrap();

        assert!(mgr.start_all().await.is_err());
        assert!(!mgr.get("svc-a").unwrap().is_ready());
        assert!(log.lock().contains(&("svc-a".into(), "close")));
    }
}
