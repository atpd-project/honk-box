//! Cross-platform daemon-owned engine core backing both userspace and gateway runtimes.

pub mod budget;
pub(crate) mod build;
mod flow_source;
pub mod reload;
pub mod selector;
use crate::download_route::{SharedDownloadRouter, SharedOutbounds};
use crate::{
    bridged::Bridges,
    connection_tracker::ConnectionTracker,
    control::{cache::StateTick, probers::QuicScoreProbeTarget},
    flow_router::{FlowRouter, dns::SystemResolver},
    mode::{ModeController, ModeMutationError, ModeState},
    pool::ConnectionPool,
    stats::StatsManager,
};
pub use budget::ResourceBudget;
use honk_adapter::ReloadOutcome;
use honk_config::{
    Config, diagnostic::DetailedDiagnostic, error::DetailedConfigError, node::Node,
    subscription::Subscription,
};
use honk_dns::{
    DnsService, ReverseMapping, cache::DnsCache, runtime::DnsServiceProvider,
    transport::DnsSocketBudget, upstream_pool::UpstreamPool,
};
use honk_endpoint::EndpointManager;
use honk_group::{
    alive::AliveDialerSet,
    group::{GroupManager, SharedGroupManager},
};
use honk_outbound::{
    proxy::ProxyRegistry,
    runtime::{OutboundRuntimeRegistry, SharedRuntimeRegistry},
};
use honk_provider::{
    config_diagnostics::SharedDiagnostics,
    state::{StateDb, cache::CacheDb},
    subscription::{
        AuthorizedSubscription, SubscriptionAuthorizations, SubscriptionManager,
        SubscriptionMergeReply, SubscriptionStore, SubscriptionSupervisorHandle,
    },
};
use honk_router::{CompiledPredicate, Router};
pub use selector::EnginePhase;
pub use selector::{ControlError, ModeRequest, SelectionRequest, SelectionResult};
use std::{
    collections::HashSet,
    future::Future,
    net::IpAddr,
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::sync::{Mutex, RwLock, mpsc, oneshot};
use tokio_util::task::TaskTracker;

pub type DegradationReporter = Arc<dyn Fn(&'static str, String) + Send + Sync>;
pub type SharedEndpointManager = Arc<parking_lot::RwLock<Arc<EndpointManager>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("engine is shutting down; mutation cancelled")]
pub struct MutationCancelled;

/// Serialized control mutation dispatched to the Unix datapath loop when attached.
#[allow(clippy::large_enum_variant)]
pub enum ControlMutationCommand {
    ReloadConfig {
        config: Box<Config>,
        diagnostics: Vec<DetailedDiagnostic>,
        result: oneshot::Sender<Result<ReloadOutcome, DetailedConfigError>>,
    },
    MergeAuthorizedSubscription {
        subscription_id: uuid::Uuid,
        revision: u64,
        nodes: Vec<Node>,
        diagnostics: Vec<DetailedDiagnostic>,
        result: oneshot::Sender<SubscriptionMergeReply>,
    },
    SetClashMode {
        mode: String,
        result: oneshot::Sender<Result<ModeState, ModeMutationError>>,
    },
    SetClashGlobalSelection {
        selection: String,
        result: oneshot::Sender<Result<ModeState, ModeMutationError>>,
    },
    SelectGroup {
        request: SelectionRequest,
        result: oneshot::Sender<Result<SelectionResult, ControlError>>,
    },
}

/// Coherent read-side snapshot published solely through [`EngineCore::publish_sync_view`].
#[derive(Clone)]
pub struct PublishedEngineView {
    pub config: Arc<Config>,
    pub router: Router,
    pub groups: Arc<GroupManager>,
    pub runtimes: Arc<OutboundRuntimeRegistry>,
    pub endpoints: Arc<EndpointManager>,
    pub(crate) bridges: Arc<Bridges>,
    pub policy_fingerprint: [u8; 32],
    pub generation: u64,
    pub needs_process_lookup: bool,
    pub connect_timeout: Duration,
}

impl PublishedEngineView {
    pub(crate) fn build(
        config: Arc<Config>,
        router: Router,
        groups: Arc<GroupManager>,
        runtimes: Arc<OutboundRuntimeRegistry>,
        endpoints: Arc<EndpointManager>,
        generation: u64,
    ) -> Arc<Self> {
        let bridges = Arc::new(Bridges::of(config.nodes(), config.groups()));
        let policy_fingerprint = router.policy_fingerprint();
        let needs_process_lookup = router_needs_process_lookup(&config, &router);
        let connect_timeout = config.runtime().clamped_connect_timeout();
        Arc::new(Self {
            config,
            router,
            groups,
            runtimes,
            endpoints,
            bridges,
            policy_fingerprint,
            generation,
            needs_process_lookup,
            connect_timeout,
        })
    }
}

pub(crate) struct EngineStateHandles {
    pub(crate) router: Arc<RwLock<Router>>,
    pub(crate) config: Arc<RwLock<Arc<Config>>>,
    pub(crate) group_manager: SharedGroupManager,
    pub(crate) runtime_registry: SharedRuntimeRegistry,
    pub(crate) endpoints: SharedEndpointManager,
    pub(crate) published_view: Arc<parking_lot::RwLock<Arc<PublishedEngineView>>>,
    pub(crate) dns_service: DnsService,
    pub(crate) dns_names: ReverseMapping,
    pub(crate) mode_controller: Arc<ModeController>,
    pub(crate) os_resolver: Arc<parking_lot::RwLock<Option<IpAddr>>>,
    pub(crate) outbound_override: parking_lot::RwLock<Option<String>>,
    pub(crate) system_resolver: Arc<dyn SystemResolver>,
    pub(crate) native: parking_lot::RwLock<Option<Arc<crate::observe::Observation>>>,
    pub(crate) has_ebpf_inbound: bool,
    pub(crate) raw_default_dns: Arc<AtomicBool>,
    // Lock order: 11 (published_view) -> leaf locks -> 12 (flow_snapshot).
    pub(crate) flow_snapshot: parking_lot::RwLock<Arc<crate::flow_router::source::FlowSnapshot>>,
    pub(crate) snapshot_seq: AtomicU64,
}

/// DNS runtime, cache, upstream pool, and socket budget owned by [`EngineCore`].
pub(crate) struct EngineDns {
    pub(crate) socket_budget: DnsSocketBudget,
    pub(crate) provider: Arc<DnsServiceProvider>,
    pub(crate) cache: Arc<Mutex<DnsCache>>,
    pub(crate) pool: parking_lot::RwLock<Arc<UpstreamPool>>,
}

/// SQLite state/cache/mode stores and periodic maintenance tick owned by [`EngineCore`].
pub(crate) struct EnginePersistence {
    pub(crate) state_db: parking_lot::RwLock<Option<Arc<StateDb>>>,
    pub(crate) cache_db: parking_lot::RwLock<Option<Arc<CacheDb>>>,
    pub(crate) mode_db: parking_lot::RwLock<Option<Arc<CacheDb>>>,
    pub(crate) state_tick: parking_lot::Mutex<Option<StateTick>>,
}

/// Subscription storage, authorization revisions, supervisor handle, and delivery set.
pub(crate) struct EngineSubscriptions {
    pub(crate) store: Option<SubscriptionStore>,
    pub(crate) authorizations: Arc<parking_lot::Mutex<SubscriptionAuthorizations>>,
    pub(crate) supervisor_handle: parking_lot::RwLock<Option<SubscriptionSupervisorHandle>>,
    pub(crate) delivered: parking_lot::Mutex<HashSet<uuid::Uuid>>,
}

/// Serialized mutation lifecycle tracking and optional datapath executor channel.
pub(crate) struct EngineMutations {
    closed: parking_lot::Mutex<bool>,
    inflight: TaskTracker,
    pub(crate) datapath_executor: parking_lot::RwLock<Option<mpsc::Sender<ControlMutationCommand>>>,
}

/// Cross-platform owner of routing, DNS, outbound pools, mode, subscriptions, and reloads.
pub struct EngineCore {
    pub(crate) state: Arc<EngineStateHandles>,
    pub(crate) resource_budget: ResourceBudget,
    pub(crate) dns: EngineDns,
    pub(crate) persistence: EnginePersistence,
    pub(crate) subscriptions: EngineSubscriptions,
    pub(crate) mutations: EngineMutations,
    pub(crate) reload_lock: Mutex<()>,
    #[cfg(any(feature = "tailscale", test))]
    pub(crate) started_config: Arc<Config>,
    pub(crate) proxy_registry: Arc<ProxyRegistry>,
    pub(crate) connection_pool: Arc<ConnectionPool>,
    pub(crate) connection_tracker: Arc<ConnectionTracker>,
    pub(crate) stats: Arc<StatsManager>,
    pub(crate) alive_set: Arc<AliveDialerSet>,
    pub(crate) quic_score_target: parking_lot::RwLock<Option<Arc<QuicScoreProbeTarget>>>,
    pub(crate) diagnostics: SharedDiagnostics,
    #[cfg(feature = "tailscale")]
    pub(crate) tailscale: Arc<parking_lot::RwLock<Option<Arc<crate::tailscale::TailscaleManager>>>>,
    box_runtime: parking_lot::RwLock<Option<Weak<crate::box_runtime::BoxRuntime>>>,
    pub(crate) generation: AtomicU64,
    pub(crate) flow_router: Arc<FlowRouter>,
    pub(crate) phase: tokio::sync::watch::Sender<EnginePhase>,
}

#[derive(Clone)]
enum ModeOp {
    Mode(String),
    Global(String),
}

impl EngineCore {
    pub fn attach_box_runtime(&self, rt: &Arc<crate::box_runtime::BoxRuntime>) {
        *self.box_runtime.write() = Some(Arc::downgrade(rt));
    }
    /// `None` until the entrypoint attaches its runtime, and again once it is dropped.
    pub(crate) fn box_runtime(&self) -> Option<Arc<crate::box_runtime::BoxRuntime>> {
        self.box_runtime.read().as_ref().and_then(Weak::upgrade)
    }
    pub fn flow_router(&self) -> Arc<FlowRouter> {
        Arc::clone(&self.flow_router)
    }
    pub fn config_handle(&self) -> Arc<RwLock<Arc<Config>>> {
        Arc::clone(&self.state.config)
    }
    pub fn router_handle(&self) -> Arc<RwLock<Router>> {
        Arc::clone(&self.state.router)
    }
    pub fn group_manager(&self) -> SharedGroupManager {
        Arc::clone(&self.state.group_manager)
    }
    pub fn runtime_registry(&self) -> SharedRuntimeRegistry {
        Arc::clone(&self.state.runtime_registry)
    }
    pub fn proxy_registry(&self) -> Arc<ProxyRegistry> {
        Arc::clone(&self.proxy_registry)
    }
    pub fn alive_set(&self) -> Arc<AliveDialerSet> {
        Arc::clone(&self.alive_set)
    }
    pub fn connection_tracker(&self) -> Arc<ConnectionTracker> {
        Arc::clone(&self.connection_tracker)
    }
    pub fn connection_pool(&self) -> Arc<ConnectionPool> {
        Arc::clone(&self.connection_pool)
    }
    pub fn stats(&self) -> Arc<StatsManager> {
        Arc::clone(&self.stats)
    }
    pub fn diagnostics(&self) -> SharedDiagnostics {
        Arc::clone(&self.diagnostics)
    }
    pub fn dns_service(&self) -> DnsService {
        self.state.dns_service.clone()
    }
    pub fn mode_controller(&self) -> Arc<ModeController> {
        Arc::clone(&self.state.mode_controller)
    }
    pub fn cache_db(&self) -> Option<Arc<CacheDb>> {
        self.persistence.cache_db.read().clone()
    }
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn set_cache_db(&self, db: Option<Arc<CacheDb>>) {
        *self.persistence.cache_db.write() = db;
    }
    pub fn mode_db(&self) -> Option<Arc<CacheDb>> {
        self.persistence.mode_db.read().clone()
    }
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn set_mode_db(&self, db: Option<Arc<CacheDb>>) {
        *self.persistence.mode_db.write() = db;
    }
    pub fn state_db(&self) -> Option<Arc<StateDb>> {
        self.persistence.state_db.read().clone()
    }
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn set_state_db(&self, db: Option<Arc<StateDb>>) {
        *self.persistence.state_db.write() = db;
    }
    pub(crate) fn quic_score_target(&self) -> Option<Arc<QuicScoreProbeTarget>> {
        self.quic_score_target.read().clone()
    }
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn set_quic_score_target(&self, target: Option<Arc<QuicScoreProbeTarget>>) {
        *self.quic_score_target.write() = target;
    }
    pub fn supervisor_handle(&self) -> Option<SubscriptionSupervisorHandle> {
        self.subscriptions.supervisor_handle.read().clone()
    }
    pub fn observation(&self) -> Option<Arc<crate::observe::Observation>> {
        self.state.native.read().clone()
    }
    pub fn build_info() -> honk_adapter::BuildInfo {
        honk_adapter::BuildInfo {
            version: crate::VERSION,
            revision: crate::REVISION,
            target: crate::TARGET,
        }
    }

    pub fn observe_phase(&self) -> tokio::sync::watch::Receiver<EnginePhase> {
        self.phase.subscribe()
    }
    pub fn set_phase(&self, phase: EnginePhase) {
        let _ = self.phase.send(phase);
    }
    #[cfg(feature = "tailscale")]
    pub fn tailscale_handle(
        &self,
    ) -> Arc<parking_lot::RwLock<Option<Arc<crate::tailscale::TailscaleManager>>>> {
        Arc::clone(&self.tailscale)
    }
    pub fn set_datapath_executor(&self, tx: Option<mpsc::Sender<ControlMutationCommand>>) {
        *self.mutations.datapath_executor.write() = tx;
    }
    pub fn endpoints_handle(&self) -> &SharedEndpointManager {
        &self.state.endpoints
    }
    pub fn view(&self) -> Arc<PublishedEngineView> {
        Arc::clone(&self.state.published_view.read())
    }
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }
    pub fn set_os_resolver(&self, server: Option<IpAddr>) {
        *self.state.os_resolver.write() = server;
        self.state.refresh_flow_snapshot();
    }
    pub fn set_outbound_override(&self, outbound: Option<String>) {
        *self.state.outbound_override.write() = outbound;
        self.state.refresh_flow_snapshot();
    }
    pub fn publish_mode(&self) {
        honk_adapter::publish_mode_id(self.state.mode_controller.snapshot().mode_id);
        self.state.refresh_flow_snapshot();
    }
    pub(crate) fn set_supervisor_handle(&self, handle: Option<SubscriptionSupervisorHandle>) {
        *self.subscriptions.supervisor_handle.write() = handle;
    }
    pub(crate) fn has_reload_degradation(&self) -> bool {
        self.box_runtime()
            .is_some_and(|rt| rt.has_reload_degradation())
    }
    pub(crate) fn committed_subscriptions(
        &self,
        subs: &[Subscription],
    ) -> Vec<AuthorizedSubscription> {
        let mut out = self.subscriptions.authorizations.lock().committed(subs);
        if !self.state.has_ebpf_inbound {
            for entry in &mut out {
                if matches!(entry.subscription.download_detour.as_str(), "" | "routing") {
                    entry.subscription.download_detour = "direct".to_owned();
                }
            }
        }
        out
    }
    pub(crate) fn authorized_subscription(
        &self,
        name: &str,
    ) -> anyhow::Result<Option<(Subscription, u64)>> {
        let view = self.view();
        let Some(sub) = view
            .config
            .subscriptions
            .iter()
            .find(|s| s.enabled && s.name == name)
            .cloned()
        else {
            return Ok(None);
        };
        let rev = self
            .committed_subscriptions(&view.config.subscriptions)
            .into_iter()
            .find(|a| a.subscription.id == sub.id)
            .map(|a| a.revision)
            .ok_or_else(|| anyhow::anyhow!("subscription '{name}' is not authorized"))?;
        Ok(Some((sub, rev)))
    }
    pub(crate) fn close_inflight_mutations(&self) {
        let mut closed = self.mutations.closed.lock();
        *closed = true;
        self.mutations.inflight.close();
    }
    pub(crate) async fn wait_inflight_mutations(&self) {
        self.mutations.inflight.wait().await;
    }
    pub async fn run_daemon_mutation<T, F>(&self, fut: F) -> Result<T, MutationCancelled>
    where
        T: Send + 'static,
        F: Future<Output = T> + Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        {
            let closed = self.mutations.closed.lock();
            if *closed {
                return Err(MutationCancelled);
            }
            self.mutations.inflight.spawn(async move {
                let _ = tx.send(fut.await);
            });
        }
        rx.await.map_err(|_| MutationCancelled)
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn publish_sync_view(
        &self,
        published_guard: &mut Arc<PublishedEngineView>,
        config: Arc<Config>,
        router: Router,
        groups: Arc<GroupManager>,
        runtimes: Arc<OutboundRuntimeRegistry>,
        endpoints: Arc<EndpointManager>,
        generation: u64,
    ) {
        self.state.raw_default_dns.store(
            !self.state.has_ebpf_inbound && config.dns == honk_config::dns::DnsConfig::default(),
            Ordering::Relaxed,
        );
        let view =
            PublishedEngineView::build(config, router, groups, runtimes, endpoints, generation);
        *published_guard = Arc::clone(&view);
        self.state.publish_flow_snapshot(&view);
    }
    pub(crate) async fn dispatch_mutation<T, F, Fut>(
        self: &Arc<Self>,
        make_cmd: impl FnOnce(oneshot::Sender<T>) -> ControlMutationCommand,
        local: F,
        on_err: impl FnOnce(&'static str) -> T,
    ) -> T
    where
        T: Send + 'static,
        F: FnOnce(Arc<Self>) -> Fut + Send + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        let tx = self.mutations.datapath_executor.read().clone();
        if let Some(tx) = tx {
            let (result, rx) = oneshot::channel();
            if tx.send(make_cmd(result)).await.is_err() {
                return on_err("datapath executor stopped");
            }
            return rx
                .await
                .unwrap_or_else(|_| on_err("datapath executor dropped"));
        }
        let core = Arc::clone(self);
        self.run_daemon_mutation(async move { local(core).await })
            .await
            .unwrap_or_else(|_| on_err("engine is shutting down"))
    }
    pub fn publish_endpoints_view(&self, _endpoints: &Arc<EndpointManager>) {
        // Lock order: 10 (endpoints) -> 11 (published_view).
        let endpoints_guard = self.state.endpoints.read();
        let mut published_guard = self.state.published_view.write();
        let (cfg, router, groups, runtimes, generation) = (
            Arc::clone(&published_guard.config),
            published_guard.router.clone(),
            Arc::clone(&published_guard.groups),
            Arc::clone(&published_guard.runtimes),
            published_guard.generation,
        );
        self.publish_sync_view(
            &mut published_guard,
            cfg,
            router,
            groups,
            runtimes,
            Arc::clone(&endpoints_guard),
            generation,
        );
    }
    pub fn shared_outbounds(&self) -> SharedOutbounds {
        SharedOutbounds {
            router: Arc::clone(&self.state.router),
            config: Arc::clone(&self.state.config),
            group_manager: Arc::clone(&self.state.group_manager),
            proxy_registry: Arc::clone(&self.proxy_registry),
            runtime_registry: Arc::clone(&self.state.runtime_registry),
        }
    }
    pub fn download_router(&self) -> SharedDownloadRouter {
        Arc::new(self.shared_outbounds())
    }
    async fn run_mode_mutation(
        self: &Arc<Self>,
        op: ModeOp,
    ) -> Result<ModeState, ModeMutationError> {
        let remote = op.clone();
        self.dispatch_mutation(
            |result| match remote {
                ModeOp::Mode(mode) => ControlMutationCommand::SetClashMode { mode, result },
                ModeOp::Global(selection) => {
                    ControlMutationCommand::SetClashGlobalSelection { selection, result }
                }
            },
            move |core| async move {
                let _reload = core.reload_lock.lock().await;
                let view = core.view();
                match op {
                    ModeOp::Mode(m) => {
                        core.state
                            .mode_controller
                            .apply_clash_mode(&m, &view.config, &view.endpoints)
                            .await
                    }
                    ModeOp::Global(s) => {
                        core.state
                            .mode_controller
                            .apply_global_selection(s, &view.config, &view.endpoints)
                            .await
                    }
                }
            },
            |msg| Err(ModeMutationError::Unavailable(msg.into())),
        )
        .await
    }
    pub async fn set_clash_mode(
        self: &Arc<Self>,
        mode: String,
    ) -> Result<ModeState, ModeMutationError> {
        self.run_mode_mutation(ModeOp::Mode(mode)).await
    }
    pub async fn set_clash_global_selection(
        self: &Arc<Self>,
        selection: String,
    ) -> Result<ModeState, ModeMutationError> {
        self.run_mode_mutation(ModeOp::Global(selection)).await
    }
    pub(crate) async fn start_dns_cache_and_tick(&self) {
        let Some(state) = self.state_db() else {
            return;
        };
        let cache_db = self.cache_db();
        if let Some(db) = &cache_db {
            let cfg = Arc::clone(&*self.state.config.read().await);
            let dns_policy = self.dns.provider.current().forwarder().policy_id();
            crate::control::cache::restore_dns_cache_and_prune(
                &cfg,
                db,
                Some(Arc::clone(&self.dns.cache)),
                dns_policy,
            )
            .await;
        }
        let tick = crate::control::cache::start_state_tick(
            state,
            cache_db,
            Arc::clone(&self.alive_set),
            Arc::clone(&self.state.config),
        );
        *self.persistence.state_tick.lock() = Some(tick);
    }
    pub fn check_schedule(&self) -> (Duration, Duration) {
        let view = self.view();
        let rt = view.config.runtime();
        (
            Duration::from_secs(rt.check_interval_secs.max(10)),
            rt.clamped_connect_timeout(),
        )
    }
    pub async fn refresh_subscription(self: &Arc<Self>, name: &str) -> anyhow::Result<usize> {
        let (mut sub, rev) = self
            .authorized_subscription(name)?
            .ok_or_else(|| anyhow::anyhow!("no enabled subscription has this name"))?;
        if matches!(sub.download_detour.as_str(), "" | "routing") {
            sub.download_detour = "direct".to_owned();
        }
        let nodes = SubscriptionManager::new()?.fetch(&sub).await?;
        let count = nodes.len();
        let reply = self
            .merge_authorized_subscription(sub.id, rev, nodes, Vec::new())
            .await;
        anyhow::ensure!(reply.outcome.accepted(), "subscription merge rejected");
        Ok(count)
    }
    pub async fn finalize_persistence(&self) {
        self.close_inflight_mutations();
        self.wait_inflight_mutations().await;
        let tick = self.persistence.state_tick.lock().take();
        if let Some(mut tick) = tick {
            let _ = tick.stop_and_join().await;
        }
    }
    pub async fn shutdown(&self) {
        self.finalize_persistence().await;
    }
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn retire_generations(&self) {
        let rt = self.state.runtime_registry.read().clone();
        rt.begin_retirement();
        self.connection_pool.retire_generation(rt.generation());
    }
    #[cfg(feature = "tailscale")]
    pub async fn start_tailscale(
        self: &Arc<Self>,
    ) -> anyhow::Result<Arc<crate::tailscale::TailscaleManager>> {
        let mgr = crate::tailscale::TailscaleManager::start_all_with_outbounds(
            &self.started_config,
            self.state_db(),
            Some(self.shared_outbounds()),
            Arc::new(|name| tracing::debug!(instance = %name, "tailscale liveness changed")),
        )
        .await?;
        self.attach_tailscale(Arc::clone(&mgr)).await;
        Ok(mgr)
    }
    #[cfg(feature = "tailscale")]
    pub(crate) async fn attach_tailscale(&self, manager: Arc<crate::tailscale::TailscaleManager>) {
        use honk_group::alive::{IpVersion, ProbeDomain};
        fn report(alive: &AliveDialerSet, id: uuid::Uuid, up: bool) {
            for d in [ProbeDomain::Tcp, ProbeDomain::DataUdp] {
                for f in [IpVersion::V4, IpVersion::V6] {
                    if up {
                        alive.report_available_traffic(id, d, f);
                    } else {
                        alive.report_unavailable_forced(id, d, f);
                    }
                }
            }
        }
        manager.register_outbounds(&self.proxy_registry);
        for tailnet in self.started_config.tailscales() {
            let Some(handle) = manager.get(&tailnet.name) else {
                continue;
            };
            let (alive, id, mut ready) = (
                Arc::clone(&self.alive_set),
                tailnet.id,
                handle.readiness_watcher(),
            );
            report(&alive, id, *ready.borrow_and_update());
            tokio::spawn(async move {
                while ready.changed().await.is_ok() {
                    report(&alive, id, *ready.borrow_and_update());
                }
            });
        }
        let _reload = self.reload_lock.lock().await;
        let mut next_eps = EndpointManager::new();
        {
            let cur = self.state.endpoints.read();
            for tag in cur.tags() {
                if let Some(ep) = cur.get(tag)
                    && ep.kind() != honk_config::endpoint::EndpointType::Tailscale
                {
                    let _ = next_eps.register(ep);
                }
            }
        }
        for ts in self.started_config.tailscales() {
            if let Some(handle) = manager.get(&ts.name) {
                let ep = honk_endpoint::TailscaleEndpoint::new(ts.clone());
                ep.attach_handle(handle);
                let _ = next_eps.register(Arc::new(ep));
            }
        }
        let next_eps = Arc::new(next_eps);
        *self.state.endpoints.write() = Arc::clone(&next_eps);
        self.publish_endpoints_view(&next_eps);
        *self.tailscale.write() = Some(Arc::clone(&manager));
        self.dns
            .pool
            .read()
            .sync_tailscale_handles(|name| manager.get(name));
    }
    #[cfg(feature = "tailscale")]
    pub fn tailscale_status(&self) -> Vec<crate::tailscale::TailscaleStatusSnapshot> {
        self.tailscale
            .read()
            .as_ref()
            .map(|mgr| mgr.snapshots())
            .unwrap_or_default()
    }
}

pub(crate) fn router_needs_process_lookup(cfg: &Config, router: &Router) -> bool {
    fn uses(p: &CompiledPredicate) -> bool {
        match p {
            CompiledPredicate::RuleSet { sets, .. } => {
                sets.iter().any(|(_, s)| s.uses_process_name())
            }
            CompiledPredicate::Logical { children, .. } => children
                .iter()
                .any(|c| c.conditions.iter().any(|x| uses(&x.predicate))),
            _ => false,
        }
    }
    cfg.routing.find_process
        || router.uses_process_name()
        || router
            .compiled_routes()
            .iter()
            .flat_map(|r| &r.conditions)
            .any(|c| uses(&c.predicate))
}

#[cfg(test)]
mod router_tests;
#[cfg(test)]
mod tests;
