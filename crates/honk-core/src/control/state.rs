//! The groups of state owned by [`ControlPlane`]. Each is a plain struct so that
//! `&mut self` methods can borrow single fields.

use super::*;

/// The eBPF backend handle and what keeps its datapath state current.
pub(in crate::control) struct DatapathState {
    pub(in crate::control) ebpf: Arc<RwLock<Box<dyn EbpfBackend>>>,
    /// Sole writer for mode state and DATAPATH_FLAGS_MAP publication.
    pub(in crate::control) datapath_flags: Option<crate::mode::DatapathFlagsHandle>,
    #[cfg(feature = "ebpf")]
    pub(in crate::control) pending_udp_verdicts: Option<Arc<nfqueue::PendingUdpVerdicts>>,
    #[cfg(feature = "ebpf")]
    pub(in crate::control) nfqueue_prebind: Option<
        std::thread::JoinHandle<Result<honk_nfqueue::PreparedNfqueue, honk_nfqueue::StartError>>,
    >,
    pub(in crate::control) datapath_healthy: Arc<std::sync::atomic::AtomicBool>,
    /// Interface watcher, stopped and joined before `detach_hooks` during
    /// shutdown so it cannot re-attach hooks mid-drain.
    #[cfg(feature = "ebpf")]
    pub(in crate::control) iface_watcher: Option<honk_ebpf_runtime::ebpf::real::IfaceWatcher>,
}

/// The published routing plan, its health index and the Selector slot fences.
pub(in crate::control) struct RoutingState {
    /// First group slot for raw health callbacks, extended with routed dependencies.
    pub(in crate::control) outbound_id_map: Arc<parking_lot::RwLock<OutboundHealthIndex>>,
    pub(in crate::control) active_routing_plan: routing_matcher::SharedRoutingPlan,
    pub(in crate::control) s1_slot_fences: Arc<parking_lot::RwLock<S1SlotFences>>,
    pub(in crate::control) s1_slot_owners: parking_lot::RwLock<S1SlotOwners>,
    #[cfg(feature = "reload_bench_counters")]
    pub(in crate::control) reload_slow_path_entries: std::sync::atomic::AtomicU64,
    #[cfg(test)]
    pub(in crate::control) pre_dns_publication_hook:
        parking_lot::Mutex<Option<PreDnsPublicationHook>>,
    #[cfg(any(test, feature = "test_support"))]
    pub(in crate::control) publication_pause: parking_lot::Mutex<Option<PublicationPause>>,
}

/// DNS audit, control and resolution.
pub(in crate::control) struct DnsState {
    pub(in crate::control) dns_audit: Option<honk_dns::audit::DnsAuditWorker>,
    pub(in crate::control) dns_controller: Arc<crate::control::dns_control::DnsController>,
    pub(in crate::control) dns_resolver: Arc<DnsResolver>,
}

/// Warm-up tasks and the sessions they keep.
pub(in crate::control) struct WarmState {
    /// Generation-owned UDP warm coordinator, joined before transport retirement.
    pub(in crate::control) udp_warm_task: tokio::sync::Mutex<Option<reload::WarmTask>>,
    /// UDP warm NodeIds survive task replacement so a reload can release
    /// retention that disappeared from the replacement plan.
    pub(in crate::control) udp_warm_ids:
        Arc<parking_lot::Mutex<std::collections::HashSet<uuid::Uuid>>>,
    /// Generation-owned task that pins every Selector's configured leaf.
    pub(in crate::control) selector_warm_task: tokio::sync::Mutex<Option<reload::WarmTask>>,
    /// Choice changes wake reconciliation immediately; a short periodic pass
    /// repairs sessions lost independently of group changes.
    pub(in crate::control) selector_warm_notify: Arc<tokio::sync::Notify>,
    /// Desired selector NodeIds survive task replacement across reloads so
    /// reused runtimes can release choices that disappeared.
    pub(in crate::control) selector_warm_ids:
        Arc<parking_lot::Mutex<std::collections::HashSet<uuid::Uuid>>>,
    /// Bare-TCP pins are userspace-pool resources rather than NodeRuntime
    /// state, so their addresses are tracked separately for exact cleanup.
    pub(in crate::control) selector_bare_warm:
        Arc<parking_lot::Mutex<std::collections::HashMap<uuid::Uuid, String>>>,
}

/// Flow admission, tracking and retirement.
pub(in crate::control) struct FlowState {
    pub(in crate::control) drain_tracker: Arc<DrainTracker>,
    pub(in crate::control) udp_pool: Arc<UdpEndpointPool>,
    pub(in crate::control) sniffer_pool: Arc<PacketSnifferPool>,
    pub(in crate::control) tcp_sniff_neg_cache: Arc<crate::control::tcp_sniff::TcpSniffNegCache>,
    pub(in crate::control) tcp_flow_pins: Arc<TcpFlowPins>,
    pub(in crate::control) retirement: Arc<retirement_worker::RetirementPort>,
    pub(in crate::control) concurrency_limit: Arc<tokio::sync::Semaphore>,
    pub(in crate::control) tcp_admission_target: Arc<std::sync::atomic::AtomicUsize>,
    /// Cold non-DNS UDP initialization budget. Ready endpoints bypass it.
    pub(in crate::control) udp_concurrency_limit: Arc<tokio::sync::Semaphore>,
}

/// Commands, accepted configuration, background tasks and shutdown.
pub(in crate::control) struct LifecycleState {
    pub(in crate::control) command_tx: mpsc::Sender<ControlCommand>,
    pub(in crate::control) command_rx: Option<mpsc::Receiver<ControlCommand>>,
    /// Backoff retry for rejected interface-dependent runtime refreshes: the
    /// iface watcher consumes each change once, so a transient rejection
    /// would otherwise leave ECS on stale network-derived state.
    pub(in crate::control) network_refresh_retry: Option<tokio::task::JoinHandle<()>>,
    pub(in crate::control) health_task: Option<tokio::task::JoinHandle<()>>,
    /// Whether `set_mode_state` has installed the startup mode snapshot.
    pub(in crate::control) mode_state_initialized: bool,
    pub(in crate::control) configuration: Option<Arc<crate::configuration::AcceptedSources>>,
    pub(in crate::control) shutdown_requested: Arc<std::sync::atomic::AtomicBool>,
    pub(in crate::control) vpn_watcher: Option<vpn_ready::VpnWatcher>,
}

/// Logs, degradations, telemetry and the observation owner.
pub(in crate::control) struct DiagnosticsState {
    pub(in crate::control) log_files: LogFiles,
    pub(in crate::control) startup_downgrades: StartupDowngrades,
    pub(in crate::control) janitor_telemetry: Arc<janitor::JanitorTelemetry>,
    /// Features running reduced; shared with startup and the native API.
    pub(in crate::control) degradations: Arc<honk_ebpf_runtime::degradations::Degradations>,
    pub(in crate::control) native_owner: Option<Arc<dyn crate::observe::Owner>>,
}
