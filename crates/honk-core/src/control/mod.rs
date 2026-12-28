//! Control plane: TPROXY accept loop, routing, proxy dial, relay, graceful shutdown.

mod bootstrap;
pub(crate) use bootstrap::PreparedControlPlane;
pub(crate) mod cache;
pub mod client;
mod connection;
pub mod dns_control;
mod dns_listener;
pub mod drain;
pub mod janitor;
#[cfg(feature = "ebpf")]
pub(crate) mod nfqueue;
#[cfg(feature = "ebpf")]
mod nfqueue_runtime;
#[cfg(all(test, feature = "ebpf"))]
use nfqueue_runtime::{
    NFQUEUE_INGEST_BYTE_BUDGET, NFQUEUE_INGEST_QUEUE_LEN, NfqueueActorQueue, NfqueueRuntimeFatal,
    NfqueueTokenRetryBackoff,
};
#[cfg(feature = "ebpf")]
use nfqueue_runtime::{NfqueueRuntime, NfqueueRuntimeEvent, wait_nfqueue_event};
mod lifecycle;
pub use honk_router::sniff::packet_sniffer;
pub(crate) use lifecycle::RuntimeEpoch;
mod preconnect;
pub(crate) mod probers;
pub use honk_router::sniff::quic;
pub mod reload;
#[cfg(test)]
mod reload_tests;
mod resource_budget;
mod runtime;
mod shutdown;
#[cfg(test)]
mod tests;
#[cfg(test)]
use udp_ingress::{
    UdpLoopState, UdpSlowPathWork, begin_udp_slow_path, dispatch_udp_slow_path,
    reserve_udp_slow_path, try_admit_udp_slow_path, udp_fast_path,
};
mod retirement_worker;
mod sockets;
pub use honk_router::sniff::tcp_sniff;
mod udp_dial;
pub mod udp_endpoint;
mod udp_ingress;
pub mod ui_download;
pub(crate) mod vpn_ready;
use crate::connection_tracker::ConnectionTracker;
use crate::control::packet_sniffer::PacketSnifferPool;
use crate::control::udp_endpoint::{EndpointReservation, UdpEndpointPool, UdpInitLease};
use crate::pool::ConnectionPool;
use crate::relay;
use crate::sniffing;
use crate::stats::StatsManager;
use bytes::Bytes;
use drain::DrainTracker;
#[cfg(feature = "ebpf")]
use futures::FutureExt;
use honk_config::node::{Group, GroupPolicy};
use honk_config::{
    Config,
    node::Node,
    types::{DialMode, NodeProtocol},
};
use honk_dns::DnsResolver;
use honk_dns::query::{ValidatedDnsQuery, validate_exact_dns_query};
use honk_ebpf_common::*;
use honk_ebpf_runtime::ebpf::EbpfBackend;
use honk_ebpf_runtime::routing_matcher;
use honk_group::alive::{AliveDialerSet, IpVersion, ProbeDomain};
use honk_group::group::{GroupManager, SharedGroupManager};
use honk_outbound::proxy::ProxyRegistry;
use honk_router::{ConnectionInfo, Router};
use janitor::BpfJanitor;
use socket2::{Domain, Socket, Type};
use std::io;
use std::net::SocketAddr;
use std::os::unix::io::{AsRawFd, RawFd};
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(any(target_os = "linux", target_os = "android"))]
use std::sync::Mutex;
use std::time::Duration;
#[cfg(feature = "ebpf")]
use std::time::Instant;
use tokio::io::Interest;
#[cfg(test)]
use tokio::net::TcpListener;
use tokio::net::{TcpStream, UdpSocket};
use tokio::sync::{RwLock, mpsc};
use tracing::{debug, error, info, trace, warn};

mod commands;

pub use client::ControlClient;
pub use commands::{ControlCommand, ReloadReply};
use connection::*;
use honk_adapter::ReloadOutcome;
use probers::*;
#[cfg(feature = "native_api")]
pub use reload::restart_required_fields;
use reload::*;
pub use reload::{LogFiles, StartupDowngrades};
pub(crate) use resource_budget::{MAX_EFFECTIVE_NOFILE, ResourceBudget};
use sockets::*;
#[cfg(all(any(test, feature = "test_support"), feature = "native_api"))]
#[path = "tests/reload_harness.rs"]
mod reload_harness;
#[cfg(all(any(test, feature = "test_support"), feature = "native_api"))]
pub use reload_harness::ReloadBehavior;

/// Re-send `NetworkChanged` with bounded backoff after a rejected refresh.
/// Duplicate deliveries after the interface-dependent state converges are
/// cheap no-ops.
fn spawn_network_refresh_retry(tx: mpsc::Sender<ControlCommand>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        for delay_secs in [5, 15, 60] {
            tokio::time::sleep(Duration::from_secs(delay_secs)).await;
            if tx.send(ControlCommand::NetworkChanged).await.is_err() {
                return;
            }
        }
        warn!("network-triggered ECS refresh retries exhausted");
    })
}

#[cfg(test)]
type PreDnsPublicationHook = Box<dyn FnOnce(&Arc<GroupManager>) + Send>;

#[cfg(all(any(test, feature = "test_support"), feature = "clash_api"))]
struct ClashPublicationPause {
    unlocked: Arc<tokio::sync::Notify>,
    resume: std::sync::mpsc::Receiver<()>,
}

#[cfg(all(any(test, feature = "test_support"), feature = "clash_api"))]
impl Drop for ClashPublicationPause {
    fn drop(&mut self) {
        self.unlocked.notify_one();
        assert_ne!(
            self.resume.recv_timeout(std::time::Duration::from_secs(15)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout),
            "Clash delay did not release publication"
        );
    }
}

#[cfg(feature = "native_api")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnginePhase {
    Starting,
    Running,
    Draining,
    Failed,
}

/// The main control plane.
pub struct ControlPlane {
    pub(crate) core: Arc<crate::engine::EngineCore>,
    dns_audit: Option<honk_dns::audit::DnsAuditWorker>,
    config: Arc<RwLock<Arc<Config>>>,
    diagnostics: honk_provider::config_diagnostics::SharedDiagnostics,
    /// Reuse decisions must observe the generation they eventually replace.
    reload_lock: tokio::sync::Mutex<()>,
    log_files: LogFiles,
    startup_downgrades: StartupDowngrades,
    ebpf: Arc<RwLock<Box<dyn EbpfBackend>>>,
    router: Arc<RwLock<Router>>,
    proxy_registry: Arc<ProxyRegistry>,
    dns_resolver: Arc<DnsResolver>,
    dns_controller: Arc<crate::control::dns_control::DnsController>,
    group_manager: SharedGroupManager,
    /// Traffic runtimes; DNS generations own separate session registries.
    runtime_registry: honk_outbound::runtime::SharedRuntimeRegistry,
    stats: Arc<StatsManager>,
    drain_tracker: Arc<DrainTracker>,
    udp_pool: Arc<UdpEndpointPool>,
    sniffer_pool: Arc<PacketSnifferPool>,
    tcp_sniff_neg_cache: Arc<crate::control::tcp_sniff::TcpSniffNegCache>,
    command_tx: mpsc::Sender<ControlCommand>,
    command_rx: Option<mpsc::Receiver<ControlCommand>>,
    /// Backoff retry for rejected interface-dependent runtime refreshes: the
    /// iface watcher consumes each change once, so a transient rejection
    /// would otherwise leave ECS on stale network-derived state.
    network_refresh_retry: Option<tokio::task::JoinHandle<()>>,
    alive_set: Arc<honk_group::alive::AliveDialerSet>,
    connection_pool: Arc<ConnectionPool>,
    connection_tracker: Arc<ConnectionTracker>,
    tcp_flow_pins: Arc<TcpFlowPins>,
    janitor_telemetry: Arc<janitor::JanitorTelemetry>,
    retirement: Arc<retirement_worker::RetirementPort>,
    /// Persistent cache (selector choices, delay samples); opened by `run()`
    /// via `init_cache_db` unless `experimental.cache_file.enabled` is false.
    cache_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    /// `cache_db` when `experimental.cache_file` also keeps the Clash mode.
    mode_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    /// The state database handed to `init_cache_db`.
    state_db: Option<Arc<honk_provider::state::StateDb>>,
    state_tick: cache::StateTick,
    /// Features running reduced; shared with startup and the native API.
    degradations: Arc<honk_ebpf_runtime::degradations::Degradations>,
    /// Built by `configure_health_loop`; a reload updates whether it is needed.
    quic_score_target: Option<Arc<probers::QuicScoreProbeTarget>>,
    /// First group slot for raw health callbacks, extended with routed dependencies.
    outbound_id_map: Arc<parking_lot::RwLock<OutboundHealthIndex>>,
    resource_budget: ResourceBudget,
    dns_socket_budget: honk_dns::transport::DnsSocketBudget,
    concurrency_limit: Arc<tokio::sync::Semaphore>,
    tcp_admission_target: Arc<std::sync::atomic::AtomicUsize>,
    /// Cold non-DNS UDP initialization budget. Ready endpoints bypass it.
    udp_concurrency_limit: Arc<tokio::sync::Semaphore>,
    health_task: Option<tokio::task::JoinHandle<()>>,
    /// Generation-owned UDP warm coordinator, joined before transport retirement.
    udp_warm_task: tokio::sync::Mutex<Option<reload::WarmTask>>,
    /// UDP warm NodeIds survive task replacement so a reload can release
    /// retention that disappeared from the replacement plan.
    udp_warm_ids: Arc<parking_lot::Mutex<std::collections::HashSet<uuid::Uuid>>>,
    /// Generation-owned task that pins every Selector's configured leaf.
    selector_warm_task: tokio::sync::Mutex<Option<reload::WarmTask>>,
    /// Choice changes wake reconciliation immediately; a short periodic pass
    /// repairs sessions lost independently of group changes.
    selector_warm_notify: Arc<tokio::sync::Notify>,
    /// Desired selector NodeIds survive task replacement across reloads so
    /// reused runtimes can release choices that disappeared.
    selector_warm_ids: Arc<parking_lot::Mutex<std::collections::HashSet<uuid::Uuid>>>,
    /// Bare-TCP pins are userspace-pool resources rather than NodeRuntime
    /// state, so their addresses are tracked separately for exact cleanup.
    selector_bare_warm: Arc<parking_lot::Mutex<std::collections::HashMap<uuid::Uuid, String>>>,
    /// Startup mode snapshot shared by routing decisions and serialized flags updates.
    mode_state: Option<crate::mode::SharedModeState>,
    /// Sole writer for mode state and DATAPATH_FLAGS_MAP publication.
    datapath_flags: Option<crate::mode::DatapathFlagsHandle>,
    #[cfg(feature = "ebpf")]
    pending_udp_verdicts: Option<Arc<nfqueue::PendingUdpVerdicts>>,
    #[cfg(feature = "ebpf")]
    nfqueue_prebind: Option<
        std::thread::JoinHandle<Result<honk_nfqueue::PreparedNfqueue, honk_nfqueue::StartError>>,
    >,
    datapath_healthy: Arc<std::sync::atomic::AtomicBool>,
    #[cfg(feature = "native_api")]
    phase: Option<tokio::sync::watch::Sender<EnginePhase>>,
    #[cfg(feature = "native_api")]
    configuration: Option<Arc<crate::configuration::AcceptedSources>>,
    native: Option<Arc<crate::observe::Observation>>,
    #[cfg(feature = "native_api")]
    native_owner: Option<Arc<dyn crate::observe::Owner>>,
    #[cfg(feature = "native_api")]
    subscriptions: Option<honk_provider::subscription::SubscriptionSupervisorHandle>,
    shutdown_requested: Arc<std::sync::atomic::AtomicBool>,
    #[cfg(feature = "clash_api")]
    ui_download: Arc<tokio::sync::Mutex<Option<ui_download::UiDownloadTask>>>,
    #[cfg(feature = "clash_api")]
    clash_api_ready: Option<tokio::sync::oneshot::Sender<()>>,
    active_routing_plan: routing_matcher::SharedRoutingPlan,
    s1_slot_fences: Arc<parking_lot::RwLock<S1SlotFences>>,
    s1_slot_owners: parking_lot::RwLock<S1SlotOwners>,
    #[cfg(feature = "reload_bench_counters")]
    reload_slow_path_entries: std::sync::atomic::AtomicU64,
    #[cfg(test)]
    pre_dns_publication_hook: parking_lot::Mutex<Option<PreDnsPublicationHook>>,
    #[cfg(all(any(test, feature = "test_support"), feature = "clash_api"))]
    clash_publication_pause: parking_lot::Mutex<Option<ClashPublicationPause>>,
    /// Interface watcher, stopped and joined before `detach_hooks` during
    /// shutdown so it cannot re-attach hooks mid-drain.
    #[cfg(feature = "ebpf")]
    iface_watcher: Option<honk_ebpf_runtime::ebpf::real::IfaceWatcher>,
    vpn_watcher: Option<vpn_ready::VpnWatcher>,
}

pub(in crate::control) use retirement_worker::spawn_retirement_worker;

impl ControlPlane {
    #[cfg(feature = "native_api")]
    pub fn observe_phase(&mut self) -> tokio::sync::watch::Receiver<EnginePhase> {
        self.phase
            .get_or_insert_with(|| tokio::sync::watch::channel(EnginePhase::Starting).0)
            .subscribe()
    }

    #[cfg(feature = "native_api")]
    pub(crate) fn phase_notifier(
        &self,
    ) -> (
        Option<tokio::sync::watch::Sender<EnginePhase>>,
        Option<Arc<crate::observe::Observation>>,
    ) {
        (self.phase.clone(), self.native.clone())
    }

    #[cfg(feature = "native_api")]
    pub fn publish_phase(&self, phase: EnginePhase) {
        if let Some(native) = &self.native
            && phase == EnginePhase::Running
        {
            native.started(self.diagnostics.read().generation);
        }
        if let Some(sender) = &self.phase {
            sender.send_replace(phase);
        }
        if let Some(native) = &self.native {
            native
                .events
                .publish("runtime.updated", serde_json::json!({}), None);
        }
    }

    #[cfg(feature = "native_api")]
    pub fn degradations_handle(&self) -> Arc<honk_ebpf_runtime::degradations::Degradations> {
        Arc::clone(&self.degradations)
    }

    #[cfg(feature = "native_api")]
    pub fn datapath_health_handle(&self) -> Arc<std::sync::atomic::AtomicBool> {
        Arc::clone(&self.datapath_healthy)
    }

    #[cfg(feature = "native_api")]
    pub fn janitor_telemetry_handle(&self) -> Arc<janitor::JanitorTelemetry> {
        Arc::clone(&self.janitor_telemetry)
    }

    pub(crate) fn core(&self) -> &Arc<crate::engine::EngineCore> {
        &self.core
    }

    pub fn mode_state_handle(&self) -> crate::mode::SharedModeState {
        Arc::clone(self.core.state.mode_controller.shared_state())
    }

    /// Install the startup mode snapshot before the flags writer starts.
    pub fn set_mode_state(&mut self, mode_state: crate::mode::SharedModeState) {
        assert!(
            self.datapath_flags.is_none(),
            "mode state cannot be replaced after datapath flags startup"
        );
        let shared = self.core.state.mode_controller.shared_state();
        if !Arc::ptr_eq(&mode_state, shared) {
            *shared.write() = mode_state.read().clone();
        }
        self.mode_state = Some(Arc::clone(shared));
    }

    #[cfg(feature = "ebpf")]
    pub(crate) fn set_nfqueue_prebind(
        &mut self,
        prebind: Option<
            std::thread::JoinHandle<
                Result<honk_nfqueue::PreparedNfqueue, honk_nfqueue::StartError>,
            >,
        >,
    ) {
        self.nfqueue_prebind = prebind;
    }

    /// Install the serialized flags writer after cache-backed mode restoration.
    pub fn start_datapath_flags_coordinator(&mut self) -> anyhow::Result<()> {
        if self.datapath_flags.is_some() {
            anyhow::bail!("datapath flags writer already started");
        }
        let shared = self.core.state.mode_controller.shared_state();
        let mode_state = self
            .mode_state
            .clone()
            .filter(|state| Arc::ptr_eq(state, shared))
            .ok_or_else(|| anyhow::anyhow!("mode state is not initialized"))?;
        // Pass cache_db: None so ModeController remains the sole CacheDb writer.
        let handle =
            crate::mode::DatapathFlagsHandle::new(Arc::clone(&self.ebpf), mode_state, None);
        self.core
            .state
            .mode_controller
            .set_datapath_flags(handle.clone());
        self.datapath_flags = Some(handle);
        Ok(())
    }

    pub fn datapath_flags_handle(&self) -> Option<crate::mode::DatapathFlagsHandle> {
        self.datapath_flags.clone()
    }

    pub async fn initialize_datapath_flags(
        &self,
        nfqueue_enabled: bool,
        nfqueue_ready: bool,
    ) -> anyhow::Result<()> {
        let vpn_gate = self
            .config
            .read()
            .await
            .ebpf_inbound()
            .vpn_server_bypass
            .enabled;
        self.datapath_flags
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("datapath flags writer is not running"))?
            .initialize(nfqueue_enabled, nfqueue_ready, vpn_gate)
            .await
    }

    pub fn diagnostics_handle(&self) -> honk_provider::config_diagnostics::SharedDiagnostics {
        self.diagnostics.clone()
    }
    pub fn config_handle(&self) -> Arc<RwLock<Arc<Config>>> {
        self.config.clone()
    }
    #[cfg(feature = "native_api")]
    pub fn log_files(&self) -> LogFiles {
        self.log_files.clone()
    }
    pub fn startup_downgrades(&self) -> StartupDowngrades {
        self.startup_downgrades.clone()
    }

    pub async fn install_startup_diagnostics(
        &self,
        mut buckets: honk_provider::config_diagnostics::DiagnosticBuckets,
    ) {
        let config = self.config.write().await;
        sync_active_routing_target_warnings(&config, &mut buckets);
        self.diagnostics.write().buckets = buckets;
    }

    #[cfg(feature = "reload_bench_counters")]
    pub fn reload_slow_path_entries(&self) -> u64 {
        self.reload_slow_path_entries
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Shared backend cell, used by the interface watcher for dynamic attach.
    pub fn ebpf_handle(&self) -> Arc<RwLock<Box<dyn EbpfBackend>>> {
        self.ebpf.clone()
    }

    /// Hand the interface watcher to the control plane so shutdown can stop
    /// it before detaching hooks.
    #[cfg(feature = "ebpf")]
    pub fn set_iface_watcher(
        &mut self,
        watcher: Option<honk_ebpf_runtime::ebpf::real::IfaceWatcher>,
    ) {
        self.iface_watcher = watcher;
    }

    pub fn stats_handle(&self) -> Arc<StatsManager> {
        self.stats.clone()
    }

    /// Shared connection pool (bare TCP + ready streams) for the clash
    /// API's pool metrics.
    pub fn connection_pool(&self) -> Arc<ConnectionPool> {
        self.connection_pool.clone()
    }

    pub fn alive_set(&self) -> Arc<honk_group::alive::AliveDialerSet> {
        self.alive_set.clone()
    }

    pub fn group_manager(&self) -> SharedGroupManager {
        self.group_manager.clone()
    }

    /// Shared traffic router cell (same handle DNS dial uses for dae-style
    /// "route the DNS server IP" selection).
    pub fn traffic_router(&self) -> Arc<RwLock<Router>> {
        self.router.clone()
    }

    #[cfg(all(feature = "server", feature = "native_api"))]
    pub(crate) fn observation(&self) -> Option<Arc<crate::observe::Observation>> {
        self.native.clone()
    }

    pub fn connection_tracker(&self) -> Arc<ConnectionTracker> {
        self.connection_tracker.clone()
    }

    pub fn proxy_registry(&self) -> Arc<ProxyRegistry> {
        self.proxy_registry.clone()
    }

    /// Shared per-node runtime registry (session-layer ownership).
    pub fn runtime_registry(&self) -> honk_outbound::runtime::SharedRuntimeRegistry {
        self.runtime_registry.clone()
    }

    pub fn dns_service(&self) -> honk_dns::DnsService {
        self.dns_controller.dns_service()
    }

    pub fn command_sender(&self) -> mpsc::Sender<ControlCommand> {
        self.command_tx.clone()
    }

    pub fn control_client(&self) -> ControlClient {
        ControlClient::new(self.command_sender())
    }

    #[cfg(feature = "clash_api")]
    pub fn ui_download_handle(
        &self,
    ) -> Arc<tokio::sync::Mutex<Option<ui_download::UiDownloadTask>>> {
        Arc::clone(&self.ui_download)
    }

    #[cfg(feature = "clash_api")]
    pub fn subscribe_clash_api_ready(&mut self) -> tokio::sync::oneshot::Receiver<()> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.clash_api_ready = Some(tx);
        rx
    }

    #[cfg(all(any(test, feature = "test_support"), feature = "clash_api"))]
    pub fn install_clash_publication_pause(
        &self,
        unlocked: Arc<tokio::sync::Notify>,
        resume: std::sync::mpsc::Receiver<()>,
    ) {
        *self.clash_publication_pause.lock() = Some(ClashPublicationPause { unlocked, resume });
    }

    #[cfg(any(test, feature = "test_support"))]
    pub async fn reload_group_manager_for_test(&self) -> anyhow::Result<()> {
        self.reload_group_manager().await
    }

    #[cfg(any(test, feature = "test_support"))]
    pub async fn lock_udp_warm_task_for_test(&self) -> impl Drop + '_ {
        self.udp_warm_task.lock().await
    }

    #[cfg(any(test, feature = "test_support"))]
    pub async fn inject_routing_fault_for_test(
        &self,
        phase: honk_ebpf_runtime::ebpf::RoutingPushPhase,
        countdown: usize,
    ) -> anyhow::Result<()> {
        self.ebpf
            .write()
            .await
            .inject_routing_fault(phase, countdown)
    }

    #[cfg(feature = "native_api")]
    pub fn attach_subscriptions(
        &mut self,
        subscriptions: honk_provider::subscription::SubscriptionSupervisorHandle,
    ) {
        self.subscriptions = Some(subscriptions);
    }

    #[cfg(feature = "tailscale")]
    pub(crate) fn set_tailscale_manager(
        &mut self,
        manager: Arc<crate::tailscale::TailscaleManager>,
    ) {
        *self.core.tailscale.write() = Some(manager);
    }

    #[cfg(feature = "tailscale")]
    pub fn tailscale_slot(
        &self,
    ) -> Arc<parking_lot::RwLock<Option<Arc<crate::tailscale::TailscaleManager>>>> {
        Arc::clone(&self.core.tailscale)
    }

    #[cfg(feature = "tailscale")]
    pub fn tailscale_manager(&self) -> Option<Arc<crate::tailscale::TailscaleManager>> {
        self.core.tailscale.read().clone()
    }

    pub(crate) fn shutdown_intent(&self) -> Arc<std::sync::atomic::AtomicBool> {
        Arc::clone(&self.shutdown_requested)
    }

    pub fn is_datapath_healthy(&self) -> bool {
        self.datapath_healthy
            .load(std::sync::atomic::Ordering::Acquire)
    }
}

impl honk_adapter::DatapathDiagnosticsProvider for ControlPlane {
    fn datapath_kind(&self) -> &'static str {
        if cfg!(feature = "ebpf") {
            "ebpf"
        } else {
            "mock"
        }
    }

    fn is_healthy(&self) -> bool {
        self.is_datapath_healthy()
    }
}

impl ControlPlane {
    #[cfg(feature = "reload_bench_counters")]
    #[doc(hidden)]
    pub fn reload_benchmark_dns_generation(&self) -> u64 {
        self.dns_controller
            .runtime_provider()
            .current_generation()
            .get()
    }
}

pub(in crate::control) type S1SlotOwners =
    [Option<(String, Option<uuid::Uuid>)>; honk_config::Config::S1_USER_SLOTS];
pub(in crate::control) type S1SlotFences = [u64; honk_config::Config::S1_USER_SLOTS];

/// Compute the dense `(slot, name)` layout for `config`, reusing in-place S1 indices
/// from `prev_plan` when its explicit-group prefix matches `config`.
pub(in crate::control) fn effective_group_slots(
    config: &Config,
    prev_plan: Option<&routing_matcher::RoutingPushPlan>,
) -> Result<Vec<(u8, String)>, honk_config::error::DetailedConfigError> {
    let group_count = config.group_count();
    let s1_targets = config.s1_routing_targets();
    let total = group_count + s1_targets.len();
    if total > honk_config::Config::S1_USER_SLOTS {
        let source = honk_config::diagnostic::DiagnosticSources::new(None).root();
        config.validate_s1_slot_limit(&source)?;
        return Err(honk_config::error::DetailedConfigError::new(
            honk_config::error::ErrorCategory::Validation,
            "S1_SYNTHETIC_GROUP_LIMIT",
            source,
            honk_config::diagnostic::SettingPath::new("routing"),
            format!(
                "eBPF routing slot limit exceeded: {group_count} groups + {} direct-node targets exceed maximum {} slots (2..=251)",
                s1_targets.len(),
                honk_config::Config::S1_USER_SLOTS,
            ),
        ));
    }
    let mut slots: Vec<Option<String>> = vec![None; total];
    for (idx, group) in config.groups().enumerate() {
        slots[idx] = Some(group.name.clone());
    }
    let prev_s1 = prev_plan.filter(|prev| {
        prev.group_slots.len() >= group_count
            && prev.group_slots[..group_count]
                .iter()
                .map(|(_, name)| name.as_str())
                .eq(config.groups().map(|group| group.name.as_str()))
    });
    let mut pending = Vec::new();
    if let Some(prev) = prev_s1 {
        for target in s1_targets {
            let reused = prev.group_slots[group_count..]
                .iter()
                .find(|(_, name)| name == target)
                .and_then(|(slot, _)| {
                    usize::from(*slot).checked_sub(OutboundIndex::UserBase as usize)
                })
                .filter(|&idx| idx >= group_count && idx < total && slots[idx].is_none());
            if let Some(idx) = reused {
                slots[idx] = Some(target.to_owned());
            } else {
                pending.push(target);
            }
        }
    } else {
        pending = s1_targets;
    }
    let mut next_free = group_count;
    for target in pending {
        while slots[next_free].is_some() {
            next_free += 1;
        }
        slots[next_free] = Some(target.to_owned());
        next_free += 1;
    }
    Ok(slots
        .into_iter()
        .enumerate()
        .map(|(idx, name)| {
            (
                OutboundIndex::UserBase as u8 + idx as u8,
                name.expect("dense effective slot layout"),
            )
        })
        .collect())
}

pub(in crate::control) fn plan_matches_effective_slots(
    plan: &routing_matcher::RoutingPushPlan,
    config: &Config,
) -> bool {
    effective_group_slots(config, Some(plan)).is_ok_and(|effective| plan.group_slots == effective)
}

pub(in crate::control) fn sync_active_routing_target_warnings(
    config: &Config,
    buckets: &mut honk_provider::config_diagnostics::DiagnosticBuckets,
) {
    let source = buckets.static_diagnostics.first().map_or_else(
        || honk_config::diagnostic::DiagnosticSources::new(None).root(),
        |d| d.source.clone(),
    );
    config.sync_unresolved_routing_target_warnings(
        &source,
        config.awaiting_subscription_body(),
        &mut buckets.static_diagnostics,
    );
}

pub(in crate::control) fn compute_s1_slot_owners(
    config: &Config,
    plan: &routing_matcher::RoutingPushPlan,
) -> S1SlotOwners {
    let mut owners: S1SlotOwners = std::array::from_fn(|_| None);
    let group_count = config.group_count();
    for (idx, (slot, name)) in plan.group_slots.iter().enumerate() {
        debug_assert_eq!(
            usize::from(*slot),
            usize::from(OutboundIndex::UserBase as u8) + idx
        );
        if idx >= honk_config::Config::S1_USER_SLOTS {
            break;
        }
        owners[idx] = if idx < group_count {
            Some((name.clone(), None))
        } else {
            let node_id = config
                .nodes()
                .find(|node| Config::is_s1_bare_node(node) && node.name == *name)
                .map(|node| node.id);
            Some((name.clone(), node_id))
        };
    }
    owners
}

/// Borrow `config`, or clone it with temporary 1-node synthetic groups for S1 slots
/// when constructing a kernel flow-trace dictionary (never mutating runtime `Config`).
#[cfg(feature = "native_api_ebpf")]
pub(in crate::control) fn config_with_s1_trace_groups<'a>(
    config: &'a Config,
    plan: &routing_matcher::RoutingPushPlan,
) -> std::borrow::Cow<'a, Config> {
    let group_count = config.group_count();
    if plan.group_slots.len() <= group_count {
        return std::borrow::Cow::Borrowed(config);
    }
    let mut extended = config.clone();
    for (_, name) in &plan.group_slots[group_count..] {
        let nodes = config
            .nodes()
            .find(|node| Config::is_s1_bare_node(node) && node.name == *name)
            .map(|node| vec![node.id])
            .unwrap_or_default();
        extended.push_group(Group {
            name: name.clone(),
            nodes,
            ..Default::default()
        });
    }
    std::borrow::Cow::Owned(extended)
}

impl ControlPlane {
    pub fn compile_routing_plan(
        config: &Config,
        router: &Router,
    ) -> anyhow::Result<routing_matcher::RoutingPushPlan> {
        Self::compile_routing_plan_with_previous(config, router, None)
    }

    pub fn compile_routing_plan_with_previous(
        config: &Config,
        router: &Router,
        prev_plan: Option<&routing_matcher::RoutingPushPlan>,
    ) -> anyhow::Result<routing_matcher::RoutingPushPlan> {
        let mut outbound_name_to_id = std::collections::HashMap::new();
        outbound_name_to_id.insert("direct".into(), OutboundIndex::Direct as u8);
        outbound_name_to_id.insert("block".into(), OutboundIndex::Block as u8);
        // Tailscale instances and endpoints are resolved by userspace, not group slots.
        for ts in config.tailscales() {
            outbound_name_to_id.insert(ts.name.clone(), OutboundIndex::ControlPlaneRouting as u8);
        }
        for ep in &config.endpoints {
            outbound_name_to_id.insert(
                ep.tag().to_owned(),
                OutboundIndex::ControlPlaneRouting as u8,
            );
        }
        // The kernel sends by its own routes: only a bridge without socket options leaves it that.
        for node in config.nodes() {
            if node.protocol() == honk_config::types::NodeProtocol::Bridge {
                let index = if node.is_plain_bridge() {
                    OutboundIndex::Direct
                } else {
                    OutboundIndex::ControlPlaneRouting
                };
                outbound_name_to_id.insert(node.name.clone(), index as u8);
            }
        }
        let slots = effective_group_slots(config, prev_plan)?;
        for (slot, name) in &slots {
            outbound_name_to_id.insert(name.clone(), *slot);
        }
        if config.has_enabled_subscription() {
            for target in config
                .routing
                .rules
                .iter()
                .map(|rule| rule.outbound.as_str())
                .chain(std::iter::once(config.routing.default_outbound.as_str()))
            {
                outbound_name_to_id
                    .entry(target.to_owned())
                    .or_insert(OutboundIndex::Block as u8);
            }
        }

        let dial_mode = config
            .ebpf_inbound()
            .dial_mode
            .parse::<DialMode>()
            .map_err(|_| anyhow::anyhow!("invalid global.dial_mode"))?;
        let mut plan =
            routing_matcher::RoutingPushPlan::compile(router, &outbound_name_to_id, dial_mode)?;
        plan.group_slots = slots;
        plan.enable_trace(
            cfg!(feature = "native_api_ebpf")
                && config.experimental.native_api.enabled
                && config.experimental.native_api.record_flows,
        );
        // Witnesses of a policy without a dictionary could not be decoded.
        #[cfg(feature = "native_api_ebpf")]
        if plan.trace_enabled() {
            let trace_config = config_with_s1_trace_groups(config, &plan);
            if !honk_ebpf_runtime::kernel::KernelTraceDictionary::fits(router, &trace_config, &plan)
            {
                tracing::warn!(
                    "routing policy too large for its kernel trace dictionary; kernel route tracing is off"
                );
                plan.enable_trace(false);
            }
        }
        Ok(plan)
    }
}

/// direct probe target: the configured `bootstrap_resolver` (scheme
/// stripped), falling back to the built-in default when unset/invalid.
/// The bootstrap resolver is a plain directly-reachable DNS server, which
/// is exactly what a direct-egress health probe should measure.
pub(crate) fn direct_check_addr(bootstrap_resolver: &str) -> String {
    let s = bootstrap_resolver.trim();
    let s = s.split_once("://").map(|(_, rest)| rest).unwrap_or(s);
    if s.parse::<std::net::SocketAddr>().is_ok() {
        s.to_string()
    } else {
        honk_group::alive::DEFAULT_DIRECT_CHECK_ADDR.to_string()
    }
}

#[cfg(test)]
use preconnect::preconnect_candidates;
