//! [`FlowStateSource`] backed by [`super::EngineStateHandles`] without an `Arc` cycle.
use super::{EngineCore, EngineStateHandles, PublishedEngineView};
use crate::flow_router::dns::{FlowDns, SystemDnsFallback};
use crate::flow_router::source::{FlowSnapshot, FlowStateSource, GenerationStamp};
use async_trait::async_trait;
use honk_config::Config;
use honk_endpoint::EndpointManager;
use honk_group::group::GroupManager;
use honk_outbound::runtime::OutboundRuntimeRegistry;
use honk_router::Router;
use std::net::IpAddr;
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
    fn build_snapshot(
        &self,
        view: &PublishedEngineView,
        config: Arc<Config>,
        router: Router,
        groups: Arc<GroupManager>,
        runtimes: Arc<OutboundRuntimeRegistry>,
        endpoints: Arc<EndpointManager>,
        os_resolver: Option<IpAddr>,
    ) -> FlowSnapshot {
        let mode = self.mode_controller.snapshot();
        #[cfg(feature = "native_api")]
        let native_catalog = self
            .native
            .read()
            .as_ref()
            .map(|obs| obs.catalog.snapshot())
            .or_else(|| self.mode_controller.observation_catalog());
        #[cfg(not(feature = "native_api"))]
        let native_catalog = None;
        FlowSnapshot {
            stamp: GenerationStamp {
                policy_fingerprint: view.policy_fingerprint,
                mode_id: mode.mode_id,
            },
            config,
            router,
            groups,
            runtimes,
            endpoints: Some(endpoints),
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
            #[cfg(feature = "native_api")]
            native,
            #[cfg(feature = "native_api")]
            native_catalog,
            os_resolver,
            outbound_override: self.outbound_override.clone(),
            needs_process_lookup: view.needs_process_lookup,
            connect_timeout: view.connect_timeout,
        }
    }
}

impl EngineCore {
    /// Builds a synchronous [`FlowSnapshot`] from a published view for control/API callers.
    #[cfg(feature = "userspace")]
    pub(crate) fn flow_snapshot_sync(&self, view: &PublishedEngineView) -> FlowSnapshot {
        self.state.build_snapshot(
            view,
            Arc::clone(&view.config),
            view.router.clone(),
            Arc::clone(&view.groups),
            Arc::clone(&view.runtimes),
            Arc::clone(&view.endpoints),
            *self.state.os_resolver.read(),
        )
    }
}

#[async_trait]
impl FlowStateSource for EngineFlowSource {
    async fn snapshot(&self) -> FlowSnapshot {
        // Read-lock prefix matches Phase 3 write order: 1 (router) -> 2 (config) -> 6/9/10/11.
        let router_guard = self.handles.router.read().await;
        let config_guard = self.handles.config.read().await;
        let groups = Arc::clone(&self.handles.group_manager.read());
        let runtimes = Arc::clone(&self.handles.runtime_registry.read());
        let endpoints = Arc::clone(&self.handles.endpoints.read());
        let view = Arc::clone(&self.handles.published_view.read());
        let os_resolver = *self.handles.os_resolver.read();
        let (router, config) = (router_guard.clone(), Arc::clone(&config_guard));
        drop((config_guard, router_guard));
        self.handles.build_snapshot(
            &view,
            config,
            router,
            groups,
            runtimes,
            endpoints,
            os_resolver,
        )
    }
    fn bridges_hint(&self) -> Option<Arc<[honk_inbound::BridgeVia]>> {
        self.handles.published_view.read().bridges.vias.clone()
    }
}
