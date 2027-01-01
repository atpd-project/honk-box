//! Unified cross-platform 4-stage lifecycle orchestrator mirroring `sing-box/box.go`.
//!
//! Coordinates orthogonal managers (`HttpClientManager`, `CertificateProviderManager`,
//! `ProviderManager`, `ServiceManager`, optional `EndpointManager`, and platform
//! components such as Linux eBPF/daens or Windows Wintun) across:
//! `Initialize -> Start -> PostStart -> Started`, rolling back via `close()` on
//! any stage failure.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use honk_adapter::{HttpClientSpec, Lifecycle, StartStage};
pub use honk_adapter::{PostCommitReport, PostCommitTask, PreparedReload, Reloadable};
use honk_config::Config;
pub use honk_service::{CertificateProviderManager, ServiceManager};

#[path = "runtime/compiled.rs"]
mod compiled;
pub(crate) use compiled::CompiledFeatures;
mod managers;
pub use managers::{HttpClientManager, ProviderManager};

/// Refuses a configuration that needs a Cargo feature this build lacks.
pub fn admit_compiled_features(config: &Config) -> anyhow::Result<()> {
    CompiledFeatures::THIS_BUILD.admit(config)
}

/// Refuses Clash API settings in a build without the `clash_api` feature.
pub fn admit_clash_api(config: &Config) -> anyhow::Result<()> {
    CompiledFeatures::THIS_BUILD.admit_clash_api(config)
}

/// Refuses heavy protocol inbounds/outbounds whose Cargo feature is not compiled in.
/// Naive *inbounds* are always compiled; only naive *outbounds* require `naive_outbound`.
pub fn admit_protocol_features(config: &Config) -> anyhow::Result<()> {
    admit_protocol_features_with(
        config,
        cfg!(feature = "quic"),
        cfg!(feature = "naive_outbound"),
        cfg!(feature = "acme"),
    )
}

pub(crate) fn admit_protocol_features_with(
    config: &Config,
    quic: bool,
    naive_outbound: bool,
    acme: bool,
) -> anyhow::Result<()> {
    for inbound in &config.inbounds {
        if matches!(
            inbound.kind(),
            honk_config::inbound::InboundType::Hysteria2 | honk_config::inbound::InboundType::Tuic
        ) {
            anyhow::ensure!(
                quic,
                "inbound '{}' ({}): quic is not included in this build, rebuild with --features quic",
                inbound.tag(),
                inbound.kind().as_str()
            );
        }
    }
    for node in config.nodes() {
        match node.protocol() {
            honk_config::types::NodeProtocol::Hysteria2
            | honk_config::types::NodeProtocol::Tuic => {
                anyhow::ensure!(
                    quic,
                    "outbound '{}' ({}): quic is not included in this build, rebuild with --features quic",
                    node.name,
                    node.protocol().as_str()
                );
            }
            honk_config::types::NodeProtocol::Naive => {
                anyhow::ensure!(
                    naive_outbound,
                    "outbound '{}' ({}): naive_outbound is not included in this build, rebuild with --features naive_outbound",
                    node.name,
                    node.protocol().as_str()
                );
            }
            _ => {}
        }
    }
    for cp in &config.certificate_providers {
        if matches!(
            cp,
            honk_config::experimental::CertificateProviderConfig::Acme { .. }
        ) {
            anyhow::ensure!(
                acme,
                "acme is not included in this build, rebuild with --features acme"
            );
        }
    }
    Ok(())
}

/// Combined Phase-3 / rollback handle across all reloadable components in [`BoxRuntime`].
pub struct PreparedBoxReload {
    items: Vec<Box<dyn PreparedReload>>,
}

impl PreparedBoxReload {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Commit all prepared components synchronously (zero `.await`) and merge any
    /// Phase 4 post-commit tasks into a single future.
    pub fn commit(self) -> Option<PostCommitTask> {
        let tasks: Vec<PostCommitTask> = self
            .items
            .into_iter()
            .filter_map(PreparedReload::commit)
            .collect();
        if tasks.is_empty() {
            return None;
        }
        Some(Box::pin(async move {
            let mut report = PostCommitReport::default();
            for task in tasks {
                report.degradations.extend(task.await.degradations);
            }
            report
        }))
    }

    /// Roll back all prepared components in reverse registration order.
    pub async fn rollback(self) {
        for item in self.items.into_iter().rev() {
            item.rollback().await;
        }
    }
}

type PreCloseDrain = Box<dyn FnOnce() -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>> + Send>;

/// Top-level unified cross-platform runtime container mirroring `sing-box` `Box`.
pub struct BoxRuntime {
    pub http_clients: HttpClientManager,
    pub certificate_providers: CertificateProviderManager,
    pub providers: ProviderManager,
    pub services: ServiceManager,
    components: Vec<Arc<dyn Lifecycle>>,
    /// How many leading `components` are past `StartStage::Start`.
    started: AtomicUsize,
    pre_close_drain: parking_lot::Mutex<Option<PreCloseDrain>>,
}

impl Default for BoxRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl BoxRuntime {
    pub fn new() -> Self {
        Self {
            http_clients: HttpClientManager::new(),
            certificate_providers: CertificateProviderManager::new(),
            providers: ProviderManager::new(),
            services: ServiceManager::new(),
            components: Vec::new(),
            started: AtomicUsize::new(0),
            pre_close_drain: parking_lot::Mutex::new(None),
        }
    }

    /// Register a drain future invoked before reverse `close()` if `start()` fails,
    /// executing outside `close_within_limit`.
    pub fn set_pre_close_drain(
        &self,
        hook: impl FnOnce() -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>> + Send + 'static,
    ) {
        *self.pre_close_drain.lock() = Some(Box::new(hook));
    }

    /// Populate orthogonal managers from a parsed [`Config`].
    pub fn from_config(cfg: &Config) -> anyhow::Result<Self> {
        // Startup derives this too; `check` gets here without starting.
        honk_dns::policy::PolicyId::from_config(&cfg.dns)?;
        let mut rt = Self::new();
        for entry in &cfg.http_clients {
            rt.http_clients.register(HttpClientSpec {
                tag: entry.tag.clone(),
                detour: entry.detour.clone(),
                disable_http3: entry.disable_http3,
                timeout_ms: entry.timeout_ms,
                idle_timeout_ms: entry.idle_timeout_ms,
            })?;
        }
        for cp in &cfg.certificate_providers {
            #[cfg(not(feature = "acme"))]
            if matches!(
                cp,
                honk_config::experimental::CertificateProviderConfig::Acme { .. }
            ) {
                anyhow::bail!("acme is not included in this build, rebuild with --features acme");
            }
            rt.certificate_providers
                .register(honk_service::cert_provider::build_provider(cp.clone()))?;
        }
        for svc in &cfg.services {
            match svc {
                #[cfg(feature = "mcp")]
                honk_config::experimental::SystemServiceConfig::Mcp(_) => {}
                #[cfg(not(feature = "mcp"))]
                honk_config::experimental::SystemServiceConfig::Mcp(_) => {
                    anyhow::bail!("mcp is not included in this build, rebuild with --features mcp")
                }
                // The Clash API or v2ray API component runs it.
                #[cfg(feature = "v2ray_api")]
                honk_config::experimental::SystemServiceConfig::Api(_) => {}
                #[cfg(not(feature = "v2ray_api"))]
                honk_config::experimental::SystemServiceConfig::Api(_) => anyhow::bail!(
                    "v2ray_api is not included in this build, rebuild with --features v2ray_api"
                ),
                honk_config::experimental::SystemServiceConfig::OomKiller {
                    tag,
                    memory_limit,
                    check_interval_secs,
                    kill_on_exceed,
                } => {
                    rt.services.register(Arc::new(
                        honk_service::oomkiller::OomKillerService::new(
                            tag.clone(),
                            *memory_limit,
                            *check_interval_secs,
                            *kill_on_exceed,
                        ),
                    ))?;
                }
                honk_config::experimental::SystemServiceConfig::SsmApi {
                    tag,
                    listen,
                    secret,
                    servers,
                } => {
                    rt.services
                        .register(Arc::new(honk_service::ssmapi::SsmApiService::new(
                            tag.clone(),
                            listen.clone(),
                            secret.clone(),
                            servers.clone(),
                            Arc::new(InboundSsmRegistry),
                        )))?;
                }
                honk_config::experimental::SystemServiceConfig::Derp {
                    tag,
                    listen,
                    stun_port,
                    verify_client_url,
                    ..
                } => {
                    rt.services.register(Arc::new(
                        honk_service::derp::DerpService::new(
                            tag.clone(),
                            listen.clone(),
                            *stun_port,
                        )
                        .with_verify_client_url(verify_client_url.clone()),
                    ))?;
                }
                honk_config::experimental::SystemServiceConfig::Resolved { tag, listen } => {
                    rt.services.register(Arc::new(
                        honk_service::resolved::ResolvedService::new(tag.clone(), listen.clone()),
                    ))?;
                }
            }
        }
        Ok(rt)
    }

    /// Register a platform or subsystem [`Lifecycle`] component (e.g. eBPF datapath,
    /// TUN inbound server, DNS router, or API listener).
    ///
    /// Register [`Reloadable`] components before any control API: a reload skips the
    /// components that start after the API that accepted it.
    pub fn register_component(&mut self, component: Arc<dyn Lifecycle>) {
        self.components.push(component);
    }

    /// Whether any registered reloadable component currently has an unhealed Phase 4
    /// delayed-bind degradation. When `true`, reload MUST NOT take the `Noop` fast path.
    pub fn has_reload_degradation(&self) -> bool {
        self.components.iter().any(|component| {
            component
                .as_reloadable()
                .is_some_and(Reloadable::has_reload_degradation)
        })
    }

    /// Phase 1 reload preparation across all started [`Reloadable`] components.
    ///
    /// Startup merges cached subscriptions before the listeners open. Preparing a
    /// component that has not started would open its listeners twice.
    ///
    /// If component `i` fails, components `i - 1..=0` are rolled back immediately in
    /// reverse order before returning the error.
    pub async fn prepare_reload(
        &self,
        current: &Config,
        next: &Config,
    ) -> anyhow::Result<PreparedBoxReload> {
        let mut items = Vec::new();
        let started = self.started.load(Ordering::Acquire);
        for component in &self.components[..started] {
            let Some(reloadable) = component.as_reloadable() else {
                continue;
            };
            match reloadable.prepare_reload(current, next).await {
                Ok(Some(item)) => items.push(item),
                Ok(None) => {}
                Err(err) => {
                    for earlier in items.into_iter().rev() {
                        earlier.rollback().await;
                    }
                    return Err(err);
                }
            }
        }
        Ok(PreparedBoxReload { items })
    }

    /// Run `Initialize -> Start -> PostStart -> Started` atomically across all
    /// managers and registered components, draining and rolling back on any failure.
    pub async fn start(&self) -> anyhow::Result<()> {
        for stage in StartStage::ALL {
            if let Err(err) = self.start_stage(stage).await {
                let drain = self.pre_close_drain.lock().take();
                if let Some(drain) = drain {
                    drain().await;
                }
                if let Err(error) = self.close().await {
                    tracing::warn!(%error, "startup rollback was incomplete");
                }
                return Err(err);
            }
        }
        Ok(())
    }

    async fn start_stage(&self, stage: StartStage) -> anyhow::Result<()> {
        self.certificate_providers.start_stage(stage).await?;
        self.providers.start_stage(stage).await?;
        for tag in self.services.tags() {
            if let Some(svc) = self.services.get(tag) {
                svc.start(stage).await?;
            }
        }
        for (index, component) in self.components.iter().enumerate() {
            component.start(stage).await?;
            if stage == StartStage::Start {
                self.started.store(index + 1, Ordering::Release);
            }
        }
        Ok(())
    }

    /// Shut down all components and managers in reverse registration order.
    ///
    /// Every one of them is closed, even after another failed or hung; the error
    /// names each that did not close.
    pub async fn close(&self) -> anyhow::Result<()> {
        let mut result = Ok(());
        for component in self.components.iter().rev() {
            close_within_limit(component.name(), component.close(), &mut result).await;
        }
        close_within_limit("services", self.services.close_all(), &mut result).await;
        close_within_limit("providers", self.providers.close_all(), &mut result).await;
        close_within_limit(
            "certificate_providers",
            self.certificate_providers.close_all(),
            &mut result,
        )
        .await;
        result
    }
}

async fn close_within_limit(
    name: &str,
    close: impl Future<Output = anyhow::Result<()>>,
    result: &mut anyhow::Result<()>,
) {
    const LIMIT: std::time::Duration = std::time::Duration::from_secs(10);
    let closed = tokio::time::timeout(LIMIT, close)
        .await
        .unwrap_or_else(|_| Err(anyhow::anyhow!("timed out")));
    honk_adapter::record_close(name, closed, result);
}

mod inbound_handle;
mod reload;
pub use inbound_handle::{InboundFactory, InboundHandle};
pub use reload::{EndpointComponent, InboundComponent, resolve_inbound_certificate_providers};

/// Cross-platform Tailscale/Headscale runtime lifecycle component for [`BoxRuntime`].
#[cfg(feature = "tailscale")]
pub struct TailscaleComponent {
    core: Arc<crate::engine::EngineCore>,
    manager: tokio::sync::Mutex<Option<Arc<crate::tailscale::TailscaleManager>>>,
}

#[cfg(feature = "tailscale")]
impl TailscaleComponent {
    pub fn new(core: Arc<crate::engine::EngineCore>) -> Self {
        Self {
            core,
            manager: tokio::sync::Mutex::new(None),
        }
    }
}

#[cfg(feature = "tailscale")]
#[async_trait::async_trait]
impl Lifecycle for TailscaleComponent {
    fn name(&self) -> &str {
        "tailscale"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        // The TUN opens at `Start`; the engines' sockets have to know its address.
        if stage == StartStage::PostStart {
            *self.manager.lock().await = Some(self.core.start_tailscale().await?);
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        if let Some(mgr) = self.manager.lock().await.take() {
            mgr.shutdown().await;
        }
        Ok(())
    }
}

/// Cross-platform background component owning cache init, health checks, and subscriptions.
pub struct EngineBackgroundComponent {
    core: Arc<crate::engine::EngineCore>,
    health_task: parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>,
    merge_task: parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>,
    supervisor: tokio::sync::Mutex<Option<honk_provider::subscription::SubscriptionSupervisor>>,
    external_startup: bool,
}

impl EngineBackgroundComponent {
    pub fn new(core: Arc<crate::engine::EngineCore>) -> Self {
        Self {
            core,
            health_task: parking_lot::Mutex::new(None),
            merge_task: parking_lot::Mutex::new(None),
            supervisor: tokio::sync::Mutex::new(None),
            external_startup: false,
        }
    }

    /// Construct when startup already prepared `supervisor` and the gateway eBPF inbound owns health checks.
    pub fn with_prepared_supervisor(
        core: Arc<crate::engine::EngineCore>,
        supervisor: honk_provider::subscription::SubscriptionSupervisor,
    ) -> Self {
        Self {
            core,
            health_task: parking_lot::Mutex::new(None),
            merge_task: parking_lot::Mutex::new(None),
            supervisor: tokio::sync::Mutex::new(Some(supervisor)),
            external_startup: true,
        }
    }

    async fn prepare_supervisor(
        &self,
        cfg: &mut Config,
    ) -> anyhow::Result<honk_provider::subscription::SubscriptionSupervisor> {
        if !self.external_startup {
            for sub in &mut cfg.subscriptions {
                if matches!(sub.download_detour.as_str(), "" | "routing") {
                    sub.download_detour = "direct".to_owned();
                }
            }
        }
        let mut sup = honk_provider::subscription::SubscriptionSupervisor::prepare(
            cfg,
            self.core.subscriptions.store.clone(),
            Vec::new(),
        )
        .await?;
        let startup = sup.take_startup_diagnostics();
        if !startup.static_diagnostics.is_empty() || !startup.providers.is_empty() {
            let mut diags = self.core.diagnostics.write();
            diags
                .buckets
                .static_diagnostics
                .extend(startup.static_diagnostics);
            for (id, body) in startup.providers {
                diags.buckets.replace_provider(id, body);
            }
        }
        sup.route_through(self.core.download_router());
        Ok(sup)
    }
}

#[async_trait::async_trait]
impl Lifecycle for EngineBackgroundComponent {
    fn name(&self) -> &str {
        "engine_background"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        let mut sup = self.supervisor.lock().await;
        match stage {
            StartStage::Initialize => {
                if self.external_startup {
                    return Ok(());
                }
                self.core.start_dns_cache_and_tick().await;
                let mut cfg = self.core.state.config.read().await.as_ref().clone();
                if cfg.has_enabled_subscription() {
                    let s = self.prepare_supervisor(&mut cfg).await?;
                    for e in self.core.committed_subscriptions(&cfg.subscriptions) {
                        let nodes: Vec<_> = cfg
                            .nodes()
                            .filter(|n| n.subscription_id == Some(e.subscription.id))
                            .cloned()
                            .collect();
                        if !nodes.is_empty() {
                            let _ = self
                                .core
                                .merge_authorized_subscription(
                                    e.subscription.id,
                                    e.revision,
                                    nodes,
                                    Vec::new(),
                                )
                                .await;
                        }
                    }
                    *sup = Some(s);
                }
            }
            StartStage::Started => {
                if !self.external_startup {
                    let (interval, timeout) = self.core.check_schedule();
                    *self.health_task.lock() = Some(
                        self.core
                            .alive_set
                            .spawn_health_check_loop(interval, timeout),
                    );
                }
                if sup.is_none() {
                    let mut cfg = self.core.state.config.read().await.as_ref().clone();
                    *sup = Some(self.prepare_supervisor(&mut cfg).await?);
                }
                if let Some(supervisor) = sup.as_mut() {
                    if self.external_startup {
                        supervisor.route_through(self.core.download_router());
                    }
                    let (tx, mut rx) = tokio::sync::mpsc::channel::<
                        honk_provider::subscription::MergeSubscriptionCommand,
                    >(32);
                    supervisor.start(tx);
                    let handle = supervisor.handle();
                    self.core.set_supervisor_handle(Some(handle.clone()));
                    let core = Arc::clone(&self.core);
                    *self.merge_task.lock() = Some(tokio::spawn(async move {
                        while let Some(cmd) = rx.recv().await {
                            let _ = cmd.result.send(
                                core.merge_authorized_subscription(
                                    cmd.subscription_id,
                                    cmd.revision,
                                    cmd.nodes,
                                    cmd.diagnostics,
                                )
                                .await,
                            );
                        }
                    }));
                    let authorized = self.core.committed_subscriptions(
                        &self.core.state.config.read().await.subscriptions,
                    );
                    if let Err(error) = handle.reconcile(authorized).await {
                        tracing::warn!(%error, "initial subscription reconcile failed");
                    }
                }
            }
            StartStage::Start | StartStage::PostStart => {}
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.core.set_supervisor_handle(None);
        let health = self.health_task.lock().take();
        honk_adapter::stop_task(health).await;
        if let Some(supervisor) = self.supervisor.lock().await.take()
            && let Err(error) = supervisor.shutdown().await
        {
            tracing::warn!(%error, "subscription supervisor shutdown failed");
        }
        let merge = self.merge_task.lock().take();
        honk_adapter::stop_task(merge).await;
        self.core.shutdown().await;
        Ok(())
    }
}

/// Runtime-specific slots supplied to [`assemble_box_runtime`].
pub struct RuntimeAssembly {
    pub core: Arc<crate::engine::EngineCore>,
    pub inbound_router: Arc<dyn honk_inbound::InboundRouter>,
    pub ebpf_factory: Option<Arc<dyn InboundFactory>>,
    pub background: EngineBackgroundComponent,
}

/// Assemble a [`BoxRuntime`] with components registered in exact `[0..=4]` order (N8, N9).
pub fn assemble_box_runtime(
    config: &Config,
    assembly: RuntimeAssembly,
) -> anyhow::Result<BoxRuntime> {
    Ok(assemble_box_runtime_into(
        BoxRuntime::from_config(config)?,
        config,
        assembly,
    ))
}

pub(crate) fn assemble_box_runtime_into(
    mut rt: BoxRuntime,
    config: &Config,
    assembly: RuntimeAssembly,
) -> BoxRuntime {
    // [0] Before subscriptions and listeners whose TLS depends on system time.
    if let Some(ntp) = config.ntp.clone() {
        let outbounds = assembly.core.shared_outbounds();
        rt.register_component(Arc::new(crate::ntp::NtpComponent::new(ntp, move || {
            outbounds.clone()
        })));
    }
    // [1] Inbounds (registered unconditionally so reloads can add listeners; singleton eBPF via factory).
    let inbounds_comp = Arc::new(
        InboundComponent::new(
            config.inbounds.clone(),
            Arc::clone(&assembly.inbound_router),
        )
        .with_certificate_providers(config.certificate_providers.clone())
        .with_ebpf_factory(assembly.ebpf_factory),
    );
    {
        let inbounds_drain = Arc::clone(&inbounds_comp);
        rt.set_pre_close_drain(move || {
            Box::pin(async move {
                if let Err(err) = inbounds_drain.pre_close_drain(true).await {
                    tracing::warn!(%err, "startup inbound pre_close_drain was incomplete");
                }
            })
        });
    }
    rt.register_component(inbounds_comp);
    // [2] Tailscale stays at PostStart (N8).
    #[cfg(feature = "tailscale")]
    if config.has_tailscales() {
        rt.register_component(Arc::new(TailscaleComponent::new(Arc::clone(
            &assembly.core,
        ))));
    }
    // [3] Endpoints sharing EngineCore's live manager slot.
    rt.register_component(Arc::new(
        EndpointComponent::with_shared_manager(
            Arc::clone(assembly.core.endpoints_handle()),
            Arc::clone(&assembly.inbound_router),
        )
        .with_update_hook({
            let core = Arc::clone(&assembly.core);
            Arc::new(move |mgr| core.publish_endpoints_view(mgr))
        }),
    ));
    // [4] Cache init, health checks, and subscription supervisor.
    rt.register_component(Arc::new(assembly.background));
    rt
}

struct InboundSsmHandle(Arc<honk_inbound::ss_managed::ManagedShadowsocksHandle>);

impl honk_service::ssmapi::SsmServerHandle for InboundSsmHandle {
    fn users(&self) -> Vec<(String, String)> {
        self.0.users()
    }

    fn update_users(&self, users: Vec<(String, String)>) {
        self.0.update_users(users);
    }

    fn snapshot_traffic(
        &self,
        clear: bool,
    ) -> std::collections::HashMap<String, honk_service::ssmapi::SsmUserTraffic> {
        self.0
            .snapshot_traffic(clear)
            .into_iter()
            .map(|(user, t)| {
                (
                    user,
                    honk_service::ssmapi::SsmUserTraffic {
                        uplink_bytes: t.uplink_bytes,
                        downlink_bytes: t.downlink_bytes,
                        tcp_sessions: t.tcp_sessions,
                        udp_sessions: t.udp_sessions,
                    },
                )
            })
            .collect()
    }
}

struct InboundSsmRegistry;

impl honk_service::ssmapi::SsmServerRegistry for InboundSsmRegistry {
    fn list_tags(&self) -> Vec<String> {
        honk_inbound::ss_managed::managed_registry().list_tags()
    }

    fn get(&self, tag: &str) -> Option<Arc<dyn honk_service::ssmapi::SsmServerHandle>> {
        honk_inbound::ss_managed::managed_registry()
            .get(tag)
            .map(|h| {
                Arc::new(InboundSsmHandle(h)) as Arc<dyn honk_service::ssmapi::SsmServerHandle>
            })
    }
}

/// A runtime whose one component never heals its delayed-bind degradation.
#[cfg(test)]
pub(crate) fn degraded_runtime() -> Arc<BoxRuntime> {
    struct Degraded;

    #[async_trait::async_trait]
    impl Lifecycle for Degraded {
        fn name(&self) -> &str {
            "degraded"
        }
        async fn start(&self, _: StartStage) -> anyhow::Result<()> {
            Ok(())
        }
        async fn close(&self) -> anyhow::Result<()> {
            Ok(())
        }
        fn as_reloadable(&self) -> Option<&dyn Reloadable> {
            Some(self)
        }
    }

    #[async_trait::async_trait]
    impl Reloadable for Degraded {
        async fn prepare_reload(
            &self,
            _: &Config,
            _: &Config,
        ) -> anyhow::Result<Option<Box<dyn PreparedReload>>> {
            Ok(None)
        }
        fn has_reload_degradation(&self) -> bool {
            true
        }
    }

    let mut runtime = BoxRuntime::new();
    runtime.register_component(Arc::new(Degraded));
    Arc::new(runtime)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parking_lot::Mutex;

    struct RecordingComponent {
        name: String,
        fail_on: Option<StartStage>,
        fail_close: bool,
        log: Arc<Mutex<Vec<(String, &'static str)>>>,
    }

    #[async_trait::async_trait]
    impl Lifecycle for RecordingComponent {
        fn name(&self) -> &str {
            &self.name
        }

        async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
            let label = match stage {
                StartStage::Initialize => "init",
                StartStage::Start => "start",
                StartStage::PostStart => "post",
                StartStage::Started => "started",
            };
            self.log.lock().push((self.name.clone(), label));
            if self.fail_on == Some(stage) {
                anyhow::bail!("injected failure in {} at {label}", self.name);
            }
            Ok(())
        }

        async fn close(&self) -> anyhow::Result<()> {
            self.log.lock().push((self.name.clone(), "close"));
            anyhow::ensure!(!self.fail_close, "stuck");
            Ok(())
        }
    }

    #[tokio::test]
    async fn box_runtime_runs_four_stages_and_rolls_back_in_reverse() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(RecordingComponent {
            name: "dns".into(),
            fail_on: None,
            fail_close: false,
            log: Arc::clone(&log),
        }));
        rt.register_component(Arc::new(RecordingComponent {
            name: "datapath".into(),
            fail_on: None,
            fail_close: false,
            log: Arc::clone(&log),
        }));

        rt.start().await.unwrap();
        rt.close().await.unwrap();

        assert_eq!(
            *log.lock(),
            vec![
                ("dns".into(), "init"),
                ("datapath".into(), "init"),
                ("dns".into(), "start"),
                ("datapath".into(), "start"),
                ("dns".into(), "post"),
                ("datapath".into(), "post"),
                ("dns".into(), "started"),
                ("datapath".into(), "started"),
                ("datapath".into(), "close"),
                ("dns".into(), "close"),
            ]
        );
    }

    #[tokio::test]
    async fn box_runtime_rolls_back_on_stage_failure() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(RecordingComponent {
            name: "a".into(),
            fail_on: None,
            fail_close: false,
            log: Arc::clone(&log),
        }));
        rt.register_component(Arc::new(RecordingComponent {
            name: "b".into(),
            fail_on: Some(StartStage::PostStart),
            fail_close: false,
            log: Arc::clone(&log),
        }));

        assert!(rt.start().await.is_err());
        let events = log.lock().clone();
        assert!(events.contains(&("a".into(), "close")));
        assert!(events.contains(&("b".into(), "close")));
    }

    #[tokio::test]
    async fn close_reports_a_failure_and_still_closes_the_rest() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut rt = BoxRuntime::new();
        for (name, fail_close) in [("first", false), ("second", true)] {
            rt.register_component(Arc::new(RecordingComponent {
                name: name.into(),
                fail_on: None,
                fail_close,
                log: Arc::clone(&log),
            }));
        }
        let error = rt.close().await.unwrap_err().to_string();
        assert!(error.contains("'second'") && !error.contains("'first'"));
        assert_eq!(
            *log.lock(),
            vec![("second".into(), "close"), ("first".into(), "close")]
        );
    }

    #[test]
    fn box_runtime_populates_http_clients_from_config() {
        let json = r#"{
            "http_clients": [
                { "tag": "direct-http", "disable_http3": true },
                { "tag": "proxy-http", "detour": "direct" }
            ],
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" }
        }"#;
        let cfg = Config::from_json_str(json).expect("parse config");
        let rt = BoxRuntime::from_config(&cfg).expect("build BoxRuntime");
        assert_eq!(rt.http_clients.len(), 2);
        assert_eq!(rt.http_clients.default_client().unwrap().tag, "direct-http");
        assert!(rt.http_clients.get("direct-http").unwrap().disable_http3);
        assert_eq!(
            rt.http_clients.get("proxy-http").unwrap().detour.as_deref(),
            Some("direct")
        );
    }

    #[tokio::test]
    async fn box_runtime_prepare_reload_rolls_back_earlier_components_on_failure() {
        use std::sync::atomic::{AtomicBool, Ordering};

        struct RollbackProbe {
            name: &'static str,
            fail_prepare: bool,
            rolled_back: Arc<AtomicBool>,
        }

        struct ProbePrepared(Arc<AtomicBool>);

        #[async_trait::async_trait]
        impl PreparedReload for ProbePrepared {
            fn commit(self: Box<Self>) -> Option<PostCommitTask> {
                None
            }

            async fn rollback(self: Box<Self>) {
                self.0.store(true, Ordering::Release);
            }
        }

        #[async_trait::async_trait]
        impl Lifecycle for RollbackProbe {
            fn name(&self) -> &str {
                self.name
            }

            async fn start(&self, _stage: StartStage) -> anyhow::Result<()> {
                Ok(())
            }

            async fn close(&self) -> anyhow::Result<()> {
                Ok(())
            }

            fn as_reloadable(&self) -> Option<&dyn Reloadable> {
                Some(self)
            }
        }

        #[async_trait::async_trait]
        impl Reloadable for RollbackProbe {
            async fn prepare_reload(
                &self,
                _current: &Config,
                _next: &Config,
            ) -> anyhow::Result<Option<Box<dyn PreparedReload>>> {
                if self.fail_prepare {
                    anyhow::bail!("injected prepare failure");
                }
                Ok(Some(Box::new(ProbePrepared(Arc::clone(&self.rolled_back)))))
            }
        }

        type StatusList =
            Arc<parking_lot::Mutex<Vec<(&'static str, String, Option<std::net::SocketAddr>)>>>;

        struct StatusRouter {
            statuses: StatusList,
        }

        #[async_trait::async_trait]
        impl honk_inbound::InboundRouter for StatusRouter {
            async fn open_tcp(
                &self,
                _meta: &honk_inbound::InboundMeta,
                _target: &honk_inbound::TargetAddr,
            ) -> std::io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "unused",
                ))
            }

            async fn open_udp(
                &self,
                _meta: &honk_inbound::InboundMeta,
                _target: &honk_inbound::TargetAddr,
            ) -> std::io::Result<Arc<dyn honk_adapter::PacketTransport>> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "unused",
                ))
            }

            fn inbound_started(&self, s: honk_inbound::InboundStatus) {
                let mut list = self.statuses.lock();
                list.retain(|k| (k.0, &k.1, k.2) != (s.kind, &s.tag, s.listen));
                list.push((s.kind, s.tag, s.listen));
            }

            fn inbound_stopped(&self, tag: &str) {
                self.statuses.lock().retain(|k| k.1 != tag);
            }
        }

        let probe1 = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port1 = probe1.local_addr().unwrap().port();
        drop(probe1);
        let probe2 = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port2 = probe2.local_addr().unwrap().port();
        drop(probe2);

        let mixed = |port: u16| {
            honk_config::inbound::InboundConfig::Mixed(Box::new(
                honk_config::inbound::MixedInboundConfig {
                    tag: "in1".into(),
                    listen: Some(format!("127.0.0.1:{port}")),
                    udp: false,
                    ..Default::default()
                },
            ))
        };

        let statuses = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let router: Arc<dyn honk_inbound::InboundRouter> = Arc::new(StatusRouter {
            statuses: Arc::clone(&statuses),
        });
        let current = Config {
            inbounds: vec![mixed(port1)],
            ..Default::default()
        };
        let next = Config {
            inbounds: vec![mixed(port2)],
            ..Default::default()
        };

        let rolled_back = Arc::new(AtomicBool::new(false));
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(InboundComponent::new(
            current.inbounds.clone(),
            Arc::clone(&router),
        )));
        rt.register_component(Arc::new(RollbackProbe {
            name: "first",
            fail_prepare: false,
            rolled_back: Arc::clone(&rolled_back),
        }));
        rt.register_component(Arc::new(RollbackProbe {
            name: "second",
            fail_prepare: true,
            rolled_back: Arc::new(AtomicBool::new(false)),
        }));
        rt.start().await.unwrap();

        assert!(rt.prepare_reload(&current, &next).await.is_err());
        assert!(
            rolled_back.load(Ordering::Acquire),
            "earlier prepared component must be rolled back immediately on failure"
        );
        assert_eq!(
            *statuses.lock(),
            vec![(
                "mixed",
                "in1".to_owned(),
                Some(std::net::SocketAddr::from(([127, 0, 0, 1], port1))),
            )],
            "rolling back a moved non-overlapping inbound must leave zero ghost status"
        );
        let rebound = std::net::TcpListener::bind(("127.0.0.1", port2));
        assert!(rebound.is_ok(), "rolled-back moved port must be free");
        drop(rebound);
        rt.close().await.unwrap();
    }

    #[tokio::test]
    async fn prepare_reload_leaves_components_that_have_not_started_alone() {
        let cfg = Config::from_json_str(
            &serde_json::json!({
                "inbounds": [{
                    "type": "mixed", "tag": "in", "listen": "127.0.0.1",
                    "listen_port": free_loopback_port()
                }]
            })
            .to_string(),
        )
        .unwrap();
        let core =
            crate::engine::EngineCore::build_with_options(&cfg, None, None, None, false, None)
                .unwrap();
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(InboundComponent::new(
            cfg.inbounds.clone(),
            core.flow_router(),
        )));
        let early = rt.prepare_reload(&cfg, &cfg).await.unwrap();
        assert!(early.is_empty(), "start() opens these listeners itself");
        rt.start().await.unwrap();
        let removed = Config::default();
        let late = rt.prepare_reload(&cfg, &removed).await.unwrap();
        assert!(!late.is_empty(), "a started component takes part");
        late.rollback().await;
        rt.close().await.unwrap();
    }

    #[tokio::test]
    async fn overlap_port_swap_does_not_cascade_restore_onto_sibling_target() {
        use honk_config::inbound::{DirectInboundConfig, InboundConfig};

        struct NoopRouter;

        #[async_trait::async_trait]
        impl honk_inbound::InboundRouter for NoopRouter {
            async fn open_tcp(
                &self,
                _meta: &honk_inbound::InboundMeta,
                _target: &honk_inbound::TargetAddr,
            ) -> std::io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "unused",
                ))
            }

            async fn open_udp(
                &self,
                _meta: &honk_inbound::InboundMeta,
                _target: &honk_inbound::TargetAddr,
            ) -> std::io::Result<Arc<dyn honk_adapter::PacketTransport>> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "unused",
                ))
            }
        }

        let free1 = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let port1 = free1.local_addr().unwrap().port();
        drop(free1);
        let free2 = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let port2 = free2.local_addr().unwrap().port();
        drop(free2);

        let direct = |tag: &str, host: &str, port: u16| {
            InboundConfig::Direct(DirectInboundConfig {
                tag: tag.into(),
                listen: Some(format!("{host}:{port}")),
                network: vec!["udp".into()],
                override_address: Some("198.51.100.1".into()),
                override_port: Some(53),
                ..Default::default()
            })
        };

        let base = Config {
            inbounds: vec![
                direct("a", "127.0.0.1", port1),
                direct("b", "127.0.0.1", port2),
            ],
            ..Default::default()
        };
        let router: Arc<dyn honk_inbound::InboundRouter> = Arc::new(NoopRouter);
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(InboundComponent::new(
            base.inbounds.clone(),
            Arc::clone(&router),
        )));
        rt.start().await.unwrap();

        // Block `0.0.0.0:port2` while leaving `127.0.0.1:port1` free (on Windows,
        // `127.0.0.2:port2` does not block `0.0.0.0:port2`, whereas `0.0.0.0:port2` does).
        let blocker_ip = if cfg!(windows) {
            "0.0.0.0"
        } else {
            "127.0.0.2"
        };
        let blocker = std::net::UdpSocket::bind((blocker_ip, port2)).unwrap();
        let swapped = Config {
            inbounds: vec![
                direct("a", "0.0.0.0", port2),
                direct("b", "127.0.0.1", port1),
            ],
            ..Default::default()
        };

        let prep = rt.prepare_reload(&base, &swapped).await.unwrap();
        let report = prep.commit().expect("phase-4 swap task").await;
        // `a@0.0.0.0:port2` fails, but MUST NOT restore `a@127.0.0.1:port1` before `b@127.0.0.1:port1` binds.
        assert_eq!(report.degradations.len(), 1, "{:?}", report.degradations);
        assert!(
            report.degradations[0].1.contains("'a'"),
            "{:?}",
            report.degradations
        );
        assert!(rt.has_reload_degradation());

        // Release blocker and retry against live state; `a` heals cleanly and `b` stays live.
        drop(blocker);
        let heal = rt.prepare_reload(&swapped, &swapped).await.unwrap();
        assert!(!heal.is_empty());
        if let Some(task) = heal.commit() {
            let heal_report = task.await;
            assert!(
                heal_report.degradations.is_empty(),
                "{:?}",
                heal_report.degradations
            );
        }
        assert!(!rt.has_reload_degradation());
        rt.close().await.unwrap();
    }

    #[tokio::test]
    async fn overlap_reload_hands_over_fixed_port_endpoint_and_quic_inbound_with_live_session_and_heals_degradation()
     {
        use honk_config::endpoint::{EndpointConfig, EndpointPeer, WireGuardEndpointConfig};
        use honk_config::inbound::{DirectInboundConfig, InboundConfig, MixedInboundConfig};
        use std::sync::atomic::{AtomicBool, Ordering};

        #[derive(Debug)]
        struct LiveUdpTransport {
            relay: std::net::SocketAddr,
            started: Arc<tokio::sync::Notify>,
            dropped: Arc<AtomicBool>,
        }

        impl Drop for LiveUdpTransport {
            fn drop(&mut self) {
                self.dropped.store(true, Ordering::Release);
            }
        }

        #[async_trait::async_trait]
        impl honk_adapter::PacketTransport for LiveUdpTransport {
            fn relay_addr(&self) -> std::net::SocketAddr {
                self.relay
            }

            async fn send_packet(&self, _data: &[u8]) -> std::io::Result<()> {
                Ok(())
            }

            async fn recv_packet(
                &self,
                _buf: &mut [u8],
            ) -> std::io::Result<(usize, std::net::SocketAddr)> {
                self.started.notify_waiters();
                std::future::pending().await
            }
        }

        struct OverlapRouter {
            udp_started: Arc<tokio::sync::Notify>,
            udp_dropped: Arc<AtomicBool>,
        }

        #[async_trait::async_trait]
        impl honk_inbound::InboundRouter for OverlapRouter {
            async fn open_tcp(
                &self,
                _meta: &honk_inbound::InboundMeta,
                _target: &honk_inbound::TargetAddr,
            ) -> std::io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "unused",
                ))
            }

            async fn open_udp(
                &self,
                _meta: &honk_inbound::InboundMeta,
                target: &honk_inbound::TargetAddr,
            ) -> std::io::Result<Arc<dyn honk_adapter::PacketTransport>> {
                let relay = match target {
                    honk_inbound::TargetAddr::Ip(addr) => *addr,
                    honk_inbound::TargetAddr::Domain(_, port) => {
                        std::net::SocketAddr::from(([198, 51, 100, 1], *port))
                    }
                };
                Ok(Arc::new(LiveUdpTransport {
                    relay,
                    started: Arc::clone(&self.udp_started),
                    dropped: Arc::clone(&self.udp_dropped),
                }))
            }
        }

        let free_tcp = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let free_udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let free_wg = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        #[cfg(feature = "quic")]
        let free_tuic = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let mixed_port = free_tcp.local_addr().unwrap().port();
        let udp_port = free_udp.local_addr().unwrap().port();
        let wg_port = free_wg.local_addr().unwrap().port();
        #[cfg(feature = "quic")]
        let tuic_port = free_tuic.local_addr().unwrap().port();
        #[cfg(feature = "quic")]
        drop(free_tuic);
        drop((free_tcp, free_udp, free_wg));

        let mixed_cfg = InboundConfig::Mixed(Box::new(MixedInboundConfig {
            tag: "sibling-mixed".into(),
            listen: Some(format!("127.0.0.1:{mixed_port}")),
            udp: false,
            ..Default::default()
        }));
        let direct_cfg = |host: &str, override_port: u16| {
            InboundConfig::Direct(DirectInboundConfig {
                tag: "udp-direct".into(),
                listen: Some(format!("{host}:{udp_port}")),
                network: vec!["udp".into()],
                override_address: Some("198.51.100.1".into()),
                override_port: Some(override_port),
                ..Default::default()
            })
        };
        let wg_cfg = |host: &str, mtu: u16| {
            EndpointConfig::WireGuard(WireGuardEndpointConfig {
                tag: "wg-fixed".into(),
                listen: Some(format!("{host}:{wg_port}")),
                listen_port: None,
                address: vec!["10.66.0.1/24".into()],
                private_key: Some("AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=".into()),
                peers: vec![EndpointPeer {
                    public_key: "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=".into(),
                    preshared_key: None,
                    endpoint: None,
                    address: None,
                    port: None,
                    allowed_ips: vec!["10.66.0.2/32".into()],
                    persistent_keepalive: None,
                }],
                mtu: Some(mtu),
                advertise_routes: Vec::new(),
            })
        };

        #[cfg(feature = "quic")]
        let (tuic_cert, tuic_key) = {
            use boring::asn1::Asn1Time;
            use boring::ec::{EcGroup, EcKey};
            use boring::hash::MessageDigest;
            use boring::nid::Nid;
            use boring::pkey::PKey;
            use boring::x509::{X509Builder, X509NameBuilder};

            let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
            let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
            let mut name = X509NameBuilder::new().unwrap();
            name.append_entry_by_text("CN", "localhost").unwrap();
            let name = name.build();
            let mut cert = X509Builder::new().unwrap();
            cert.set_version(2).unwrap();
            cert.set_subject_name(&name).unwrap();
            cert.set_issuer_name(&name).unwrap();
            cert.set_pubkey(&key).unwrap();
            cert.set_not_before(&Asn1Time::days_from_now(0).unwrap())
                .unwrap();
            cert.set_not_after(&Asn1Time::days_from_now(30).unwrap())
                .unwrap();
            cert.sign(&key, MessageDigest::sha256()).unwrap();
            (
                String::from_utf8(cert.build().to_pem().unwrap()).unwrap(),
                String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap(),
            )
        };
        #[cfg(feature = "quic")]
        let tuic_cfg = |password: &str| {
            InboundConfig::Tuic(Box::new(honk_config::inbound::TuicInboundConfig {
                tag: "tuic-fixed".into(),
                listen: Some(format!("127.0.0.1:{tuic_port}")),
                uuid: Some("550e8400-e29b-41d4-a716-446655440000".into()),
                password: Some(password.into()),
                congestion_control: Some("bbr".into()),
                tls: Some(honk_config::inbound::InboundTlsConfig {
                    enabled: Some(true),
                    certificate: vec![tuic_cert.clone()],
                    key: vec![tuic_key.clone()],
                    ..Default::default()
                }),
                ..Default::default()
            }))
        };

        let base = Config {
            inbounds: vec![
                mixed_cfg.clone(),
                direct_cfg("127.0.0.1", 53),
                #[cfg(feature = "quic")]
                tuic_cfg("secret-1"),
            ],
            endpoints: vec![wg_cfg("127.0.0.1", 1280)],
            ..Default::default()
        };

        let udp_started = Arc::new(tokio::sync::Notify::new());
        let udp_dropped = Arc::new(AtomicBool::new(false));
        let router: Arc<dyn honk_inbound::InboundRouter> = Arc::new(OverlapRouter {
            udp_started: Arc::clone(&udp_started),
            udp_dropped: Arc::clone(&udp_dropped),
        });

        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(InboundComponent::new(
            base.inbounds.clone(),
            Arc::clone(&router),
        )));
        rt.register_component(Arc::new(EndpointComponent::new(
            Arc::new(honk_endpoint::EndpointManager::from_configs(&base.endpoints).unwrap()),
            Arc::clone(&router),
        )));
        rt.start().await.unwrap();

        // Trigger a live UDP reply_task holding a clone of the Direct listener Arc<UdpSocket>.
        let client_udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let started_wait = udp_started.notified();
        client_udp
            .send_to(b"hello", ("127.0.0.1", udp_port))
            .await
            .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(2), started_wait)
            .await
            .expect("direct UDP reply_task should start");

        // When QUIC is enabled, also hold an active TUIC QUIC session across the overlap reload.
        #[cfg(feature = "quic")]
        let (_client_ep, quic_conn) = {
            use honk_transport::quic::boring::{BoringQuicClientConfig, BoringQuicOptions};
            let crypto = BoringQuicClientConfig::new(BoringQuicOptions {
                alpn_wire: b"\x02h3".to_vec(),
                skip_cert_verify: true,
                ..Default::default()
            })
            .unwrap();
            let mut ep = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
            ep.set_default_client_config(quinn::ClientConfig::new(Arc::new(crypto)));
            let conn = ep
                .connect(
                    std::net::SocketAddr::from(([127, 0, 0, 1], tuic_port)),
                    "localhost",
                )
                .unwrap()
                .await
                .unwrap();
            (ep, conn)
        };

        // 1. Hot-replace overlapping fixed-port entries while live sessions are active.
        let mut rotated = base.clone();
        rotated.inbounds[1] = direct_cfg("127.0.0.1", 5353);
        #[cfg(feature = "quic")]
        {
            rotated.inbounds[2] = tuic_cfg("secret-2");
        }
        rotated.endpoints[0] = wg_cfg("127.0.0.1", 1320);
        let prepared = rt.prepare_reload(&base, &rotated).await.unwrap();
        assert!(!prepared.is_empty());
        let report = prepared.commit().expect("phase-4 task").await;
        assert!(
            report.degradations.is_empty(),
            "unexpected degradations: {:?}",
            report.degradations
        );
        assert!(!rt.has_reload_degradation());
        assert!(
            udp_dropped.load(Ordering::Acquire),
            "tracked UDP reply_task must drain before overlapping rebind"
        );
        #[cfg(feature = "quic")]
        {
            tokio::time::timeout(std::time::Duration::from_secs(2), quic_conn.closed())
                .await
                .expect("old TUIC QUIC session must close on reload");
        }
        // Unchanged sibling TCP listener stays reachable.
        tokio::net::TcpStream::connect(("127.0.0.1", mixed_port))
            .await
            .expect("sibling mixed listener must remain live");

        // 2. Induce Phase-4 bind degradation via external blockers and heal via live diff.
        let blocker_ip = if cfg!(windows) {
            "0.0.0.0"
        } else {
            "127.0.0.2"
        };
        let udp_blocker = std::net::UdpSocket::bind((blocker_ip, udp_port)).unwrap();
        let wg_blocker = std::net::UdpSocket::bind((blocker_ip, wg_port)).unwrap();
        let mut widened = rotated.clone();
        widened.inbounds[1] = direct_cfg("0.0.0.0", 5353);
        widened.endpoints[0] = wg_cfg("0.0.0.0", 1320);
        let degraded_prep = rt.prepare_reload(&rotated, &widened).await.unwrap();
        assert!(!degraded_prep.is_empty());
        let degraded_report = degraded_prep.commit().expect("phase-4 task").await;
        let codes: Vec<_> = degraded_report
            .degradations
            .iter()
            .map(|(code, _)| *code)
            .collect();
        assert!(codes.contains(&"inbound_reload_degraded"), "{codes:?}");
        assert!(codes.contains(&"endpoint_reload_degraded"), "{codes:?}");
        assert!(rt.has_reload_degradation());

        // Release blockers and retry passing `widened` as BOTH `current` and `next` (C2).
        drop(udp_blocker);
        drop(wg_blocker);
        assert!(rt.has_reload_degradation());
        let heal_prep = rt.prepare_reload(&widened, &widened).await.unwrap();
        assert!(
            !heal_prep.is_empty(),
            "prepare_reload must diff against live state, not committed current"
        );
        let heal_report = heal_prep.commit().expect("phase-4 heal task").await;
        assert!(
            heal_report.degradations.is_empty(),
            "unexpected heal degradations: {:?}",
            heal_report.degradations
        );
        assert!(!rt.has_reload_degradation());

        rt.close().await.unwrap();
    }

    #[tokio::test]
    async fn userspace_loads_a_provider_without_a_detour_and_falls_back_to_its_initial_path() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = stream.read(&mut [0_u8; 4096]).await.unwrap();
            let body = "socks5://127.0.0.1:1080#fetched";
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).await.unwrap();
        });
        let directory = tempfile::tempdir().unwrap();
        let config = Config::from_json_str(
            &serde_json::json!({
                "providers": [
                    {"type": "remote", "tag": "a", "url": format!("http://{address}/sub")}
                ],
                "experimental": {"runtime": {"data_dir": directory.path()}}
            })
            .to_string(),
        )
        .unwrap();
        let core =
            crate::engine::EngineCore::build_with_options(&config, None, None, None, true, None)
                .unwrap();
        let added = core.refresh_subscription("a").await.unwrap();
        server.await.unwrap();
        assert_eq!(added, 1);
        let node_by_name =
            |name: &str| core.view().config.nodes().find(|n| n.name == name).cloned();
        assert!(node_by_name("fetched").is_some());

        let mut overridden = config.clone();
        let front = Config::from_json_str(
            r#"{"outbounds": [{"type": "socks", "tag": "front", "server": "127.0.0.1", "server_port": 1082}]}"#,
        )
        .unwrap();
        overridden.extend_nodes(front.nodes().cloned());
        overridden.subscriptions[0].override_dialer =
            Some(honk_config::subscription::DialerOverride {
                detour: Some("front".into()),
                ..Default::default()
            });
        let fetched = node_by_name("fetched").unwrap();
        for (config, detour) in [(&overridden, Some("front")), (&config, None)] {
            assert!(
                core.reload_config(config.clone(), Vec::new())
                    .await
                    .unwrap()
                    .accepted()
            );
            let (sub, rev) = core.authorized_subscription("a").unwrap().unwrap();
            let mut nodes = vec![fetched.clone()];
            if let Some(dialer) = &sub.override_dialer {
                nodes.retain_mut(|node| dialer.apply_to_node(node));
            }
            assert!(
                core.merge_authorized_subscription(sub.id, rev, nodes, Vec::new())
                    .await
                    .outcome
                    .accepted()
            );
            assert_eq!(
                node_by_name("fetched").unwrap().dialer.detour.as_deref(),
                detour
            );
        }
    }

    #[tokio::test]
    async fn failed_later_component_start_runs_ebpf_drain_and_retire_before_cleanup() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(RecordingComponent {
            name: "ebpf_inbound".into(),
            fail_on: None,
            fail_close: false,
            log: Arc::clone(&log),
        }));
        rt.register_component(Arc::new(RecordingComponent {
            name: "later_inbound".into(),
            fail_on: Some(StartStage::Start),
            fail_close: false,
            log: Arc::clone(&log),
        }));
        let drain_log = Arc::clone(&log);
        rt.set_pre_close_drain(move || {
            Box::pin(async move {
                drain_log
                    .lock()
                    .push(("ebpf_inbound".into(), "drain_and_retire"));
            })
        });

        assert!(rt.start().await.is_err());
        let events = log.lock().clone();
        let drain_idx = events
            .iter()
            .position(|e| e == &("ebpf_inbound".into(), "drain_and_retire"))
            .expect("pre-close drain_and_retire must run on failed later component start");
        let later_close_idx = events
            .iter()
            .position(|e| e == &("later_inbound".into(), "close"))
            .expect("later component must close");
        let ebpf_close_idx = events
            .iter()
            .position(|e| e == &("ebpf_inbound".into(), "close"))
            .expect("ebpf component cleanup close must run");
        assert!(drain_idx < later_close_idx);
        assert!(later_close_idx < ebpf_close_idx);
    }

    #[tokio::test]
    async fn unprivileged_box_starts_without_ebpf_and_missing_factory_fails_closed() {
        let cfg = Config::default();
        assert!(!cfg.has_ebpf_inbound());
        let rt = BoxRuntime::from_config(&cfg).expect("build unprivileged BoxRuntime");
        rt.start().await.expect("start without ebpf inbound");
        rt.close().await.expect("close without ebpf inbound");

        let directory = tempfile::tempdir().unwrap();
        let base_cfg = Config::from_json_str(
            &serde_json::json!({
                "experimental": {"runtime": {"data_dir": directory.path()}}
            })
            .to_string(),
        )
        .unwrap();
        let core =
            crate::engine::EngineCore::build_with_options(&base_cfg, None, None, None, true, None)
                .unwrap();
        let inbound_router: Arc<dyn honk_inbound::InboundRouter> = core.flow_router();
        let mut ebpf_cfg = base_cfg.clone();
        ebpf_cfg
            .inbounds
            .push(honk_config::inbound::InboundConfig::from_ebpf(
                "ebpf-in".into(),
                honk_config::inbound::EbpfInboundConfig::default(),
            ));
        let stub_rt = assemble_box_runtime(
            &ebpf_cfg,
            RuntimeAssembly {
                core: Arc::clone(&core),
                inbound_router,
                ebpf_factory: None,
                background: EngineBackgroundComponent::new(core),
            },
        )
        .expect("assemble without factory");
        let err = stub_rt
            .start()
            .await
            .expect_err("missing factory must fail closed on explicit ebpf inbound");
        assert!(
            err.to_string()
                .contains("eBPF inbound is not included in this build"),
            "{err:#}"
        );
    }

    #[tokio::test]
    async fn assemble_box_runtime_registers_components_in_order() {
        let directory = tempfile::tempdir().unwrap();
        let base_cfg = Config::from_json_str(
            &serde_json::json!({
                "experimental": {"runtime": {"data_dir": directory.path()}}
            })
            .to_string(),
        )
        .unwrap();
        let mut cfg = base_cfg.clone();
        cfg.ntp = Some(honk_config::ntp::NtpConfig::default());
        #[cfg(feature = "tailscale")]
        cfg.push_tailscale(honk_config::tailscale::TailscaleConfig::default());

        let core =
            crate::engine::EngineCore::build_with_options(&base_cfg, None, None, None, true, None)
                .unwrap();
        let inbound_router: Arc<dyn honk_inbound::InboundRouter> = core.flow_router();

        let with_optional = assemble_box_runtime(
            &cfg,
            RuntimeAssembly {
                core: Arc::clone(&core),
                inbound_router: Arc::clone(&inbound_router),
                ebpf_factory: None,
                background: EngineBackgroundComponent::new(Arc::clone(&core)),
            },
        )
        .expect("assemble with optional components");
        let names: Vec<&str> = with_optional.components.iter().map(|c| c.name()).collect();
        let expected: &[&str] = if cfg!(feature = "tailscale") {
            &[
                "ntp",
                "inbounds",
                "tailscale",
                "endpoints",
                "engine_background",
            ]
        } else {
            &["ntp", "inbounds", "endpoints", "engine_background"]
        };
        assert_eq!(names, expected);

        let minimal = assemble_box_runtime(
            &base_cfg,
            RuntimeAssembly {
                core: Arc::clone(&core),
                inbound_router,
                ebpf_factory: None,
                background: EngineBackgroundComponent::new(core),
            },
        )
        .expect("assemble without optional components");
        let minimal_names: Vec<&str> = minimal.components.iter().map(|c| c.name()).collect();
        assert_eq!(
            minimal_names,
            ["inbounds", "endpoints", "engine_background"]
        );
    }

    struct MockEbpfHandle {
        tag: String,
        fail_open: bool,
        log: Arc<Mutex<Vec<&'static str>>>,
        drain_count: Arc<std::sync::atomic::AtomicUsize>,
        close_count: Arc<std::sync::atomic::AtomicUsize>,
        drained: std::sync::atomic::AtomicBool,
        closed: std::sync::atomic::AtomicBool,
        router: parking_lot::Mutex<Option<Arc<dyn honk_inbound::InboundRouter>>>,
    }

    #[async_trait::async_trait]
    impl InboundHandle for MockEbpfHandle {
        fn tag(&self) -> &str {
            &self.tag
        }
        fn kind(&self) -> &'static str {
            "ebpf"
        }
        async fn open(&self, router: &Arc<dyn honk_inbound::InboundRouter>) -> anyhow::Result<()> {
            self.log.lock().push("ebpf_open");
            if self.fail_open {
                anyhow::bail!("injected ebpf open_epoch failure");
            }
            *self.router.lock() = Some(Arc::clone(router));
            router.inbound_started(honk_adapter::InboundStatus {
                tag: self.tag.clone(),
                kind: "ebpf",
                listen: None,
                running: Box::new(|| true),
                tun: None,
            });
            Ok(())
        }
        async fn pre_close_drain(&self, _fatal: bool) -> anyhow::Result<()> {
            if !self.drained.swap(true, std::sync::atomic::Ordering::AcqRel) {
                self.drain_count
                    .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                self.log.lock().push("ebpf_drain");
            }
            Ok(())
        }
        async fn close(&self) -> anyhow::Result<()> {
            self.pre_close_drain(true).await?;
            if let Some(router) = self.router.lock().take() {
                router.inbound_stopped(&self.tag);
            }
            if !self.closed.swap(true, std::sync::atomic::Ordering::AcqRel) {
                self.close_count
                    .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                self.log.lock().push("ebpf_close");
            }
            Ok(())
        }
    }

    struct MockEbpfFactory {
        handle: Arc<MockEbpfHandle>,
        taken: std::sync::atomic::AtomicBool,
    }

    #[async_trait::async_trait]
    impl InboundFactory for MockEbpfFactory {
        async fn create_and_prepare(
            &self,
            _cfg: &honk_config::inbound::InboundConfig,
            _router: &Arc<dyn honk_inbound::InboundRouter>,
        ) -> anyhow::Result<Arc<dyn InboundHandle>> {
            anyhow::ensure!(
                !self.taken.swap(true, std::sync::atomic::Ordering::AcqRel),
                "ebpf inbound factory was already consumed; recovering or adding an ebpf inbound requires restarting honk-box"
            );
            Ok(Arc::clone(&self.handle) as Arc<dyn InboundHandle>)
        }
    }

    fn free_loopback_port() -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    }

    #[tokio::test]
    async fn open_failure_unwinds_prepared_ebpf_and_started_sockets() {
        let directory = tempfile::tempdir().unwrap();
        let socks_port = free_loopback_port();
        let cfg = Config::from_json_str(
            &serde_json::json!({
                "experimental": {"runtime": {"data_dir": directory.path()}},
                "inbounds": [
                    {"type": "ebpf", "tag": "ebpf-in", "nfqueue_enable": false},
                    {"type": "socks", "tag": "socks-in", "listen": "127.0.0.1", "listen_port": socks_port}
                ]
            })
            .to_string(),
        )
        .unwrap();
        let core =
            crate::engine::EngineCore::build_with_options(&cfg, None, None, None, true, None)
                .unwrap();
        let flow_router = core.flow_router();
        let log = Arc::new(Mutex::new(Vec::new()));
        let drain_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let close_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let handle = Arc::new(MockEbpfHandle {
            tag: "ebpf-in".into(),
            fail_open: true,
            log: Arc::clone(&log),
            drain_count: Arc::clone(&drain_count),
            close_count: Arc::clone(&close_count),
            drained: std::sync::atomic::AtomicBool::new(false),
            closed: std::sync::atomic::AtomicBool::new(false),
            router: parking_lot::Mutex::new(None),
        });
        let factory = Arc::new(MockEbpfFactory {
            handle,
            taken: std::sync::atomic::AtomicBool::new(false),
        });
        let rt = assemble_box_runtime(
            &cfg,
            RuntimeAssembly {
                core: Arc::clone(&core),
                inbound_router: Arc::clone(&flow_router) as Arc<dyn honk_inbound::InboundRouter>,
                ebpf_factory: Some(factory),
                background: EngineBackgroundComponent::new(core),
            },
        )
        .unwrap();

        let err = rt.start().await.expect_err("open failure must unwind");
        assert!(err.to_string().contains("injected ebpf open_epoch failure"));
        assert_eq!(*log.lock(), vec!["ebpf_open", "ebpf_drain", "ebpf_close"]);
        assert_eq!(drain_count.load(std::sync::atomic::Ordering::Acquire), 1);
        assert_eq!(close_count.load(std::sync::atomic::Ordering::Acquire), 1);
        assert!(flow_router.inbounds().is_empty());
        // Socket port must be released cleanly after rollback.
        let _rebound = std::net::TcpListener::bind(("127.0.0.1", socks_port))
            .expect("socks socket must be closed on open-fail unwind");
    }

    #[tokio::test]
    async fn double_close_and_abort_close_race_are_idempotent() {
        let drain_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let close_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let handle = Arc::new(MockEbpfHandle {
            tag: "ebpf-in".into(),
            fail_open: false,
            log: Arc::new(Mutex::new(Vec::new())),
            drain_count: Arc::clone(&drain_count),
            close_count: Arc::clone(&close_count),
            drained: std::sync::atomic::AtomicBool::new(false),
            closed: std::sync::atomic::AtomicBool::new(false),
            router: parking_lot::Mutex::new(None),
        });
        let (r1, r2, r3) =
            tokio::join!(handle.pre_close_drain(true), handle.close(), handle.close(),);
        r1.unwrap();
        r2.unwrap();
        r3.unwrap();
        assert_eq!(drain_count.load(std::sync::atomic::Ordering::Acquire), 1);
        assert_eq!(close_count.load(std::sync::atomic::Ordering::Acquire), 1);
    }

    #[tokio::test]
    async fn failed_reload_leaves_live_ebpf_and_sockets_untouched() {
        let directory = tempfile::tempdir().unwrap();
        let socks_port = free_loopback_port();
        let cfg = Config::from_json_str(
            &serde_json::json!({
                "experimental": {"runtime": {"data_dir": directory.path()}},
                "inbounds": [
                    {"type": "ebpf", "tag": "ebpf-in", "nfqueue_enable": false, "dial_mode": "domain"},
                    {"type": "socks", "tag": "socks-in", "listen": "127.0.0.1", "listen_port": socks_port}
                ]
            })
            .to_string(),
        )
        .unwrap();
        let core =
            crate::engine::EngineCore::build_with_options(&cfg, None, None, None, true, None)
                .unwrap();
        let flow_router = core.flow_router();
        let handle = Arc::new(MockEbpfHandle {
            tag: "ebpf-in".into(),
            fail_open: false,
            log: Arc::new(Mutex::new(Vec::new())),
            drain_count: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            close_count: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            drained: std::sync::atomic::AtomicBool::new(false),
            closed: std::sync::atomic::AtomicBool::new(false),
            router: parking_lot::Mutex::new(None),
        });
        let factory = Arc::new(MockEbpfFactory {
            handle,
            taken: std::sync::atomic::AtomicBool::new(false),
        });
        let rt = assemble_box_runtime(
            &cfg,
            RuntimeAssembly {
                core: Arc::clone(&core),
                inbound_router: Arc::clone(&flow_router) as Arc<dyn honk_inbound::InboundRouter>,
                ebpf_factory: Some(factory),
                background: EngineBackgroundComponent::new(core),
            },
        )
        .unwrap();
        rt.start().await.unwrap();

        // Structural change must fail closed.
        let mut bad = cfg.clone();
        bad.ebpf_inbound_mut().tproxy_port += 1;
        let err = match rt.prepare_reload(&cfg, &bad).await {
            Ok(_) => panic!("structural ebpf change must be rejected"),
            Err(err) => err,
        };
        assert!(err.to_string().contains("inbounds.ebpf"), "{err:#}");

        // Removal must fail closed.
        let mut removed = cfg.clone();
        removed
            .inbounds
            .retain(|i| i.kind() != honk_config::inbound::InboundType::Ebpf);
        let err = match rt.prepare_reload(&cfg, &removed).await {
            Ok(_) => panic!("removing ebpf inbound must be rejected"),
            Err(err) => err,
        };
        assert!(err.to_string().contains("inbounds.ebpf"), "{err:#}");

        // dial_mode-only change is hot-reloadable.
        let mut dial_only = cfg.clone();
        dial_only.ebpf_inbound_mut().dial_mode = "ip".into();
        assert!(
            rt.prepare_reload(&cfg, &dial_only)
                .await
                .unwrap()
                .is_empty()
        );

        // Live ebpf and socks inbounds stay registered after rejected reloads.
        let tags: Vec<_> = flow_router
            .inbounds()
            .into_iter()
            .map(|i| i.tag.clone())
            .collect();
        assert!(tags.contains(&"ebpf-in".to_owned()), "{tags:?}");
        assert!(tags.contains(&"socks-in".to_owned()), "{tags:?}");
        rt.close().await.unwrap();
    }

    #[tokio::test]
    async fn duplicate_ebpf_inbound_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let mut cfg = Config::from_json_str(
            &serde_json::json!({
                "experimental": {"runtime": {"data_dir": directory.path()}}
            })
            .to_string(),
        )
        .unwrap();
        for tag in ["ebpf-1", "ebpf-2"] {
            cfg.inbounds
                .push(honk_config::inbound::InboundConfig::from_ebpf(
                    tag.into(),
                    honk_config::inbound::EbpfInboundConfig::default(),
                ));
        }
        let core =
            crate::engine::EngineCore::build_with_options(&cfg, None, None, None, true, None)
                .unwrap();
        let router: Arc<dyn honk_inbound::InboundRouter> = core.flow_router();
        let comp = InboundComponent::new(cfg.inbounds, router);
        let err = comp
            .start(StartStage::Initialize)
            .await
            .expect_err("duplicate ebpf inbound must fail Initialize");
        assert!(
            err.to_string().contains("duplicate-ebpf-inbound"),
            "{err:#}"
        );
    }

    #[test]
    fn inbound_ssm_registry_bridges_managed_shadowsocks_handles() {
        use honk_service::ssmapi::{SsmServerRegistry, SsmUserTraffic};

        let tag = "ss-ssm-bridge-test";
        let handle = Arc::new(honk_inbound::ss_managed::ManagedShadowsocksHandle::new(
            vec![("alice".into(), "pw1".into())],
        ));
        handle.record_tcp_session("alice");
        handle.record_traffic("alice", 128, 512);
        honk_inbound::ss_managed::managed_registry().register(tag, Arc::clone(&handle));

        let reg = InboundSsmRegistry;
        assert!(reg.list_tags().contains(&tag.to_owned()));
        let bridged = reg.get(tag).expect("registered tag must be returned");
        assert_eq!(bridged.users(), vec![("alice".into(), "pw1".into())]);
        bridged.update_users(vec![("bob".into(), "pw2".into())]);
        assert_eq!(handle.users(), vec![("bob".into(), "pw2".into())]);

        let snap = bridged.snapshot_traffic(true);
        assert_eq!(
            snap.get("alice"),
            Some(&SsmUserTraffic {
                uplink_bytes: 128,
                downlink_bytes: 512,
                tcp_sessions: 1,
                udp_sessions: 0,
            })
        );
        assert!(bridged.snapshot_traffic(false).is_empty());

        honk_inbound::ss_managed::managed_registry().unregister(tag);
        assert!(reg.get(tag).is_none());
    }
}
