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
