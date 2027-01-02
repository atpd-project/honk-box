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
