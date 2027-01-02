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
