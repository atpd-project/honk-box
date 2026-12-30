//! [`FlowStateSource`] backed by [`super::EngineStateHandles`] without an `Arc` cycle.
use super::{EngineCore, EngineStateHandles, PublishedEngineView};
use crate::flow_router::dns::{FlowDns, SystemDnsFallback};
use crate::flow_router::source::{FlowSnapshot, FlowStateSource, GenerationStamp, SnapshotEpoch};
use std::sync::Arc;
use std::sync::atomic::Ordering;

pub(crate) struct EngineFlowSource {
    handles: Arc<EngineStateHandles>,
}

impl EngineFlowSource {
    pub(crate) fn new(handles: Arc<EngineStateHandles>) -> Self {
        Self { handles }
    }
}

impl EngineStateHandles {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_initial_snapshot(
        view: &PublishedEngineView,
        dns_service: &honk_dns::DnsService,
        dns_names: &honk_dns::ReverseMapping,
        mode_controller: &crate::mode::ModeController,
        outbound_override: Option<String>,
        system_resolver: &Arc<dyn crate::flow_router::dns::SystemResolver>,
        native: Option<Arc<crate::observe::Observation>>,
        has_ebpf_inbound: bool,
        raw_default_dns: bool,
    ) -> Arc<FlowSnapshot> {
        let mode_epoch = crate::mode::mode_state_epoch();
        let obs_epoch = crate::observe::observation_epoch();
        let mode = mode_controller.snapshot();
        let native_catalog = native
            .as_ref()
            .map(|obs| obs.catalog.snapshot())
            .or_else(|| mode_controller.observation_catalog());
        Arc::new(FlowSnapshot {
            stamp: GenerationStamp {
                policy_fingerprint: view.policy_fingerprint,
                mode_id: mode.mode_id,
            },
            epoch: SnapshotEpoch {
                seq: 1,
                mode: mode_epoch,
                obs: obs_epoch,
            },
            config: Arc::clone(&view.config),
            router: view.router.clone(),
            groups: Arc::clone(&view.groups),
            runtimes: Arc::clone(&view.runtimes),
            endpoints: Some(Arc::clone(&view.endpoints)),
            bridges: Arc::clone(&view.bridges),
            dns: FlowDns {
                service: Some(dns_service.clone()),
                reverse: Some(dns_names.clone()),
                default_dns_fallback: raw_default_dns,
                system_fallback: if has_ebpf_inbound {
                    SystemDnsFallback::MarkedBootstrap
                } else {
                    SystemDnsFallback::UserspaceHostOrBesideTun
                },
                system_resolver: Arc::clone(system_resolver),
            },
            mode,
            native,
            native_catalog,
            os_resolver: None,
            outbound_override,
            needs_process_lookup: view.needs_process_lookup,
            connect_timeout: view.connect_timeout,
        })
    }

    fn build_snapshot(&self, view: &PublishedEngineView, epoch: SnapshotEpoch) -> FlowSnapshot {
        let mode = self.mode_controller.snapshot();
        let native = self.native.read().clone();
        let native_catalog = native
            .as_ref()
            .map(|obs| obs.catalog.snapshot())
            .or_else(|| self.mode_controller.observation_catalog());
        let os_resolver = *self.os_resolver.read();
        FlowSnapshot {
            stamp: GenerationStamp {
                policy_fingerprint: view.policy_fingerprint,
                mode_id: mode.mode_id,
            },
            epoch,
            config: Arc::clone(&view.config),
            router: view.router.clone(),
            groups: Arc::clone(&view.groups),
            runtimes: Arc::clone(&view.runtimes),
            endpoints: Some(Arc::clone(&view.endpoints)),
            bridges: Arc::clone(&view.bridges),
            dns: FlowDns {
                service: Some(self.dns_service.clone()),
                reverse: Some(self.dns_names.clone()),
                default_dns_fallback: self.raw_default_dns.load(Ordering::Relaxed),
                system_fallback: if self.has_ebpf_inbound {
                    SystemDnsFallback::MarkedBootstrap
                } else {
                    SystemDnsFallback::UserspaceHostOrBesideTun
                },
                system_resolver: Arc::clone(&self.system_resolver),
            },
            mode,
            native,
            native_catalog,
            os_resolver,
            outbound_override: self.outbound_override.read().clone(),
            needs_process_lookup: view.needs_process_lookup,
            connect_timeout: view.connect_timeout,
        }
    }

    /// Rebuilds and publishes the cached immutable [`FlowSnapshot`] for `view`.
    /// Callers must hold `published_view` (read or write) so updates stay serialized
    /// against [`EngineCore::publish_sync_view`].
    pub(crate) fn publish_flow_snapshot(&self, view: &PublishedEngineView) -> Arc<FlowSnapshot> {
        let mode_epoch = crate::mode::mode_state_epoch();
        let obs_epoch = crate::observe::observation_epoch();
        let mut snap = self.build_snapshot(
            view,
            SnapshotEpoch {
                seq: 0,
                mode: mode_epoch,
                obs: obs_epoch,
            },
        );
        let mut guard = self.flow_snapshot.write();
        let seq = self.snapshot_seq.fetch_add(1, Ordering::AcqRel) + 1;
        snap.epoch.seq = seq;
        let published = Arc::new(snap);
        *guard = Arc::clone(&published);
        published
    }

    pub(crate) fn refresh_flow_snapshot(&self) -> Arc<FlowSnapshot> {
        let view_guard = self.published_view.read();
        self.publish_flow_snapshot(&view_guard)
    }

    #[cfg(any(test, all(unix, feature = "ebpf")))]
    pub(crate) fn set_native(&self, native: Option<Arc<crate::observe::Observation>>) {
        *self.native.write() = native;
        self.refresh_flow_snapshot();
    }
}

impl EngineCore {
    /// Builds a synchronous [`FlowSnapshot`] from a published view for control/API callers.
    #[cfg(test)]
    pub(crate) fn flow_snapshot_sync(&self, view: &PublishedEngineView) -> FlowSnapshot {
        self.state.build_snapshot(view, SnapshotEpoch::default())
    }
}

impl FlowStateSource for EngineFlowSource {
    fn snapshot(&self) -> Arc<FlowSnapshot> {
        let mode_epoch = crate::mode::mode_state_epoch();
        let obs_epoch = crate::observe::observation_epoch();
        {
            let guard = self.handles.flow_snapshot.read();
            if guard.epoch.mode == mode_epoch && guard.epoch.obs == obs_epoch {
                return Arc::clone(&guard);
            }
        }
        self.handles.refresh_flow_snapshot()
    }

    fn bridges_hint(&self) -> Option<Arc<[honk_inbound::BridgeVia]>> {
        self.handles.flow_snapshot.read().bridges.vias.clone()
    }

    fn dns_handles(&self) -> Option<(&honk_dns::DnsService, Option<&honk_dns::ReverseMapping>)> {
        Some((&self.handles.dns_service, Some(&self.handles.dns_names)))
    }

    fn is_current(&self, old: &FlowSnapshot) -> bool {
        let seq = old.epoch.seq;
        seq != 0
            && self.handles.snapshot_seq.load(Ordering::Acquire) == seq
            && crate::mode::mode_state_epoch() == old.epoch.mode
            && crate::observe::observation_epoch() == old.epoch.obs
    }
}
