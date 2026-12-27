//! Unified cross-platform 4-stage lifecycle orchestrator mirroring `sing-box/box.go`.
//!
//! Coordinates orthogonal managers (`HttpClientManager`, `CertificateProviderManager`,
//! `ProviderManager`, `ServiceManager`, optional `EndpointManager`, and platform
//! components such as Linux eBPF/daens or Windows Wintun) across:
//! `Initialize -> Start -> PostStart -> Started`, rolling back via `close()` on
//! any stage failure.

use std::sync::Arc;

use honk_adapter::{
    CertificateProviderManager, HttpClientManager, HttpClientSpec, Lifecycle, ProviderManager,
    ServiceManager, StartStage,
};
pub use honk_adapter::{PostCommitReport, PostCommitTask, PreparedReload, Reloadable};
use honk_config::Config;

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

/// Top-level unified cross-platform runtime container mirroring `sing-box` `Box`.
pub struct BoxRuntime {
    pub http_clients: HttpClientManager,
    pub certificate_providers: CertificateProviderManager,
    pub providers: ProviderManager,
    pub services: ServiceManager,
    components: Vec<Arc<dyn Lifecycle>>,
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
        }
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
            rt.certificate_providers
                .register(honk_service::cert_provider::build_provider(cp.clone()))?;
        }
        for svc in &cfg.services {
            match svc {
                honk_config::experimental::SystemServiceConfig::Mcp(_) => {}
                // The Clash API component runs it.
                #[cfg(feature = "clash_api")]
                honk_config::experimental::SystemServiceConfig::Api(_) => {}
                #[cfg(not(feature = "clash_api"))]
                honk_config::experimental::SystemServiceConfig::Api(_) => anyhow::bail!(
                    "services has an entry of type 'api', but this build was compiled without the clash-api feature"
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
                #[cfg(feature = "userspace")]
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
                        )))?;
                }
                #[cfg(not(feature = "userspace"))]
                honk_config::experimental::SystemServiceConfig::SsmApi { .. } => {}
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

    /// Phase 1 reload preparation across all registered [`Reloadable`] components.
    ///
    /// If component `i` fails, components `i - 1..=0` are rolled back immediately in
    /// reverse order before returning the error.
    pub async fn prepare_reload(
        &self,
        current: &Config,
        next: &Config,
    ) -> anyhow::Result<PreparedBoxReload> {
        let mut items = Vec::new();
        for component in &self.components {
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
    /// managers and registered components, rolling back on any failure.
    pub async fn start(&self) -> anyhow::Result<()> {
        for stage in StartStage::ALL {
            if let Err(err) = self.start_stage(stage).await {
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
        for component in &self.components {
            component.start(stage).await?;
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

mod reload;
pub use reload::{EndpointComponent, InboundComponent, resolve_inbound_certificate_providers};

/// Cross-platform background URLTest/Score health-check lifecycle component.
#[cfg(feature = "userspace")]
pub struct HealthCheckComponent {
    alive: Arc<honk_group::alive::AliveDialerSet>,
    interval: std::time::Duration,
    timeout: std::time::Duration,
    task: parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

#[cfg(feature = "userspace")]
impl HealthCheckComponent {
    pub fn new(
        alive: Arc<honk_group::alive::AliveDialerSet>,
        interval: std::time::Duration,
        timeout: std::time::Duration,
    ) -> Self {
        Self {
            alive,
            interval,
            timeout,
            task: parking_lot::Mutex::new(None),
        }
    }
}

#[cfg(feature = "userspace")]
#[async_trait::async_trait]
impl Lifecycle for HealthCheckComponent {
    fn name(&self) -> &str {
        "health_check"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage == StartStage::Started {
            let handle = self
                .alive
                .spawn_health_check_loop(self.interval, self.timeout);
            *self.task.lock() = Some(handle);
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        let task = self.task.lock().take();
        honk_adapter::stop_task(task).await;
        Ok(())
    }
}

/// Cross-platform Tailscale/Headscale runtime lifecycle component for [`BoxRuntime`].
#[cfg(all(feature = "userspace", feature = "tailscale"))]
pub struct TailscaleComponent {
    userspace: Arc<crate::userspace::UserspaceRouter>,
    manager: tokio::sync::Mutex<Option<Arc<crate::tailscale::TailscaleManager>>>,
}

#[cfg(all(feature = "userspace", feature = "tailscale"))]
impl TailscaleComponent {
    pub fn new(userspace: Arc<crate::userspace::UserspaceRouter>) -> Self {
        Self {
            userspace,
            manager: tokio::sync::Mutex::new(None),
        }
    }
}

#[cfg(all(feature = "userspace", feature = "tailscale"))]
#[async_trait::async_trait]
impl Lifecycle for TailscaleComponent {
    fn name(&self) -> &str {
        "tailscale"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        // The TUN opens at `Start`; the engines' sockets have to know its address.
        if stage == StartStage::PostStart {
            *self.manager.lock().await = Some(self.userspace.start_tailscale().await?);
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

#[cfg(feature = "userspace")]
type FailedFetches = Arc<parking_lot::Mutex<std::collections::HashSet<String>>>;

/// Cross-platform subscription fetch & periodic refresh lifecycle component.
#[cfg(feature = "userspace")]
pub struct SubscriptionRefreshComponent {
    userspace: Arc<crate::userspace::UserspaceRouter>,
    /// Names of the subscriptions whose last fetch failed.
    failed: FailedFetches,
    task: parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

#[cfg(feature = "userspace")]
impl SubscriptionRefreshComponent {
    pub fn new(userspace: Arc<crate::userspace::UserspaceRouter>) -> Self {
        Self {
            userspace,
            failed: FailedFetches::default(),
            task: parking_lot::Mutex::new(None),
        }
    }

    /// Fetches the subscriptions of the configuration loaded last, or with
    /// `missing` only those that failed last time or have no nodes yet.
    async fn refresh_once(
        userspace: &crate::userspace::UserspaceRouter,
        failed: &FailedFetches,
        missing: bool,
    ) -> anyhow::Result<usize> {
        let mut subscriptions = userspace.subscriptions();
        subscriptions.retain(|sub| {
            !missing
                || sub.update_interval > 0
                    && (failed.lock().contains(&sub.name)
                        || !userspace.has_subscription_nodes(&sub.name))
        });
        if subscriptions.is_empty() {
            return Ok(0);
        }
        let mgr = honk_provider::subscription::SubscriptionManager::new()?;
        let mut fetched = std::collections::HashMap::new();
        for sub in subscriptions.into_iter().map(Self::fetchable) {
            match mgr.fetch(&sub).await {
                Ok(nodes) => {
                    failed.lock().remove(&sub.name);
                    fetched.insert(sub.name, nodes);
                }
                Err(err) => {
                    if failed.lock().insert(sub.name.clone()) {
                        tracing::warn!(subscription = %sub.name, error = %err, "subscription fetch failed");
                    } else {
                        tracing::debug!(subscription = %sub.name, error = %err, "subscription fetch retry failed");
                    }
                    if !userspace.has_subscription_nodes(&sub.name)
                        && let Some(nodes) =
                            honk_provider::subscription::load_initial_nodes(&sub, &mut Vec::new())
                                .await
                    {
                        fetched.insert(sub.name, nodes);
                    }
                }
            }
        }
        userspace.set_subscription_nodes(fetched)
    }

    fn fetchable(
        mut sub: honk_config::subscription::Subscription,
    ) -> honk_config::subscription::Subscription {
        // This router cannot carry a download yet, so the default, which
        // follows the routing rules on the gateway, goes direct.
        if matches!(sub.download_detour.as_str(), "" | "routing") {
            sub.download_detour = "direct".to_owned();
        }
        // Applied when the nodes are merged, so a reload can change it.
        sub.override_dialer = None;
        sub
    }

    /// Fetches the enabled subscription `name` now and returns how many nodes it has. A failed
    /// fetch leaves its nodes as they are.
    pub async fn refresh_named(
        userspace: &crate::userspace::UserspaceRouter,
        name: &str,
    ) -> anyhow::Result<usize> {
        let sub = userspace
            .subscriptions()
            .into_iter()
            .find(|sub| sub.name == name)
            .ok_or_else(|| anyhow::anyhow!("no enabled subscription has this name"))?;
        let nodes = honk_provider::subscription::SubscriptionManager::new()?
            .fetch(&Self::fetchable(sub))
            .await?;
        let count = nodes.len();
        userspace.set_subscription_nodes([(name.to_owned(), nodes)].into())?;
        Ok(count)
    }
}

#[cfg(feature = "userspace")]
#[async_trait::async_trait]
impl Lifecycle for SubscriptionRefreshComponent {
    fn name(&self) -> &str {
        "subscriptions"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage == StartStage::Initialize {
            match Self::refresh_once(&self.userspace, &self.failed, false).await {
                Ok(added) if added > 0 => {
                    tracing::info!(added, "initial cross-platform subscription nodes loaded");
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!(error = %err, "initial subscription refresh failed");
                }
            }
        } else if stage == StartStage::Started {
            let userspace = Arc::clone(&self.userspace);
            let failed = Arc::clone(&self.failed);
            let handle = tokio::spawn(async move {
                let mut waited = 0u64;
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                    waited += 60;
                    // Read every time: a reload may have changed the subscriptions.
                    let interval = userspace
                        .subscriptions()
                        .iter()
                        .filter(|s| s.update_interval > 0)
                        .map(|s| s.update_interval)
                        .min();
                    let due = interval.is_some_and(|interval| waited >= interval);
                    if due {
                        waited = 0;
                    }
                    if let Err(err) = Self::refresh_once(&userspace, &failed, !due).await {
                        tracing::warn!(error = %err, "periodic subscription refresh failed");
                    }
                }
            });
            *self.task.lock() = Some(handle);
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        let task = self.task.lock().take();
        honk_adapter::stop_task(task).await;
        Ok(())
    }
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

        struct StatusRouter {
            statuses:
                Arc<parking_lot::Mutex<Vec<(&'static str, String, Option<std::net::SocketAddr>)>>>,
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
        let mut current = Config::default();
        current.inbounds = vec![mixed(port1)];
        let mut next = Config::default();
        next.inbounds = vec![mixed(port2)];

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

        let mut base = Config::default();
        base.inbounds = vec![
            direct("a", "127.0.0.1", port1),
            direct("b", "127.0.0.1", port2),
        ];
        let router: Arc<dyn honk_inbound::InboundRouter> = Arc::new(NoopRouter);
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::new(InboundComponent::new(
            base.inbounds.clone(),
            Arc::clone(&router),
        )));
        rt.start().await.unwrap();

        // Block `0.0.0.0:port2` via `127.0.0.2:port2` while leaving `127.0.0.1:port1` free.
        let blocker = std::net::UdpSocket::bind(("127.0.0.2", port2)).unwrap();
        let mut swapped = Config::default();
        swapped.inbounds = vec![
            direct("a", "0.0.0.0", port2),
            direct("b", "127.0.0.1", port1),
        ];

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
        let mixed_port = free_tcp.local_addr().unwrap().port();
        drop(free_tcp);
        let free_udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let udp_port = free_udp.local_addr().unwrap().port();
        drop(free_udp);
        let free_wg = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let wg_port = free_wg.local_addr().unwrap().port();
        drop(free_wg);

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

        #[cfg(feature = "server")]
        let (tuic_port, tuic_cert, tuic_key) = {
            use boring::asn1::Asn1Time;
            use boring::ec::{EcGroup, EcKey};
            use boring::hash::MessageDigest;
            use boring::nid::Nid;
            use boring::pkey::PKey;
            use boring::x509::{X509Builder, X509NameBuilder};

            let free = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
            let port = free.local_addr().unwrap().port();
            drop(free);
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
                port,
                String::from_utf8(cert.build().to_pem().unwrap()).unwrap(),
                String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap(),
            )
        };
        #[cfg(feature = "server")]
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

        let mut base = Config::default();
        base.inbounds = vec![mixed_cfg.clone(), direct_cfg("127.0.0.1", 53)];
        #[cfg(feature = "server")]
        base.inbounds.push(tuic_cfg("secret-1"));
        base.endpoints = vec![wg_cfg("127.0.0.1", 1280)];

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

        // On server builds, also hold an active TUIC QUIC session across the overlap reload.
        #[cfg(feature = "server")]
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
        #[cfg(feature = "server")]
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
        #[cfg(feature = "server")]
        {
            tokio::time::timeout(std::time::Duration::from_secs(2), quic_conn.closed())
                .await
                .expect("old TUIC QUIC session must close on reload");
        }
        // Unchanged sibling TCP listener stays reachable.
        tokio::net::TcpStream::connect(("127.0.0.1", mixed_port))
            .await
            .expect("sibling mixed listener must remain live");

        // 2. Induce Phase-4 bind degradation via external 127.0.0.2 blockers and heal via live diff.
        let udp_blocker = std::net::UdpSocket::bind(("127.0.0.2", udp_port)).unwrap();
        let wg_blocker = std::net::UdpSocket::bind(("127.0.0.2", wg_port)).unwrap();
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

    #[cfg(feature = "userspace")]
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
        let seed = directory.path().join("nodes.txt");
        std::fs::write(&seed, "socks5://127.0.0.1:1081#seeded").unwrap();
        let local = directory.path().join("nodes.json");
        std::fs::write(
            &local,
            r#"{"outbounds": [{"type": "socks", "tag": "filed", "server": "127.0.0.1", "server_port": 1083}]}"#,
        )
        .unwrap();
        let config = Config::from_json_str(
            &serde_json::json!({
                "providers": [
                    {"type": "remote", "tag": "a", "url": format!("http://{address}/sub")},
                    {"type": "remote", "tag": "b", "url": "http://127.0.0.1:1/sub",
                     "initial_path": seed},
                    {"type": "local", "tag": "c", "path": local}
                ],
                "experimental": {"runtime": {"data_dir": directory.path()}}
            })
            .to_string(),
        )
        .unwrap();
        let userspace =
            Arc::new(crate::userspace::UserspaceRouter::from_config(&config, None, None).unwrap());

        let failed = FailedFetches::default();
        let added = SubscriptionRefreshComponent::refresh_once(&userspace, &failed, false)
            .await
            .unwrap();
        server.await.unwrap();
        assert_eq!(added, 3);
        assert!(failed.lock().iter().eq(["b"]));

        // A retry leaves alone what was fetched, whose server is gone by now.
        SubscriptionRefreshComponent::refresh_once(&userspace, &failed, true)
            .await
            .unwrap();
        assert!(failed.lock().iter().eq(["b"]));
        let nodes = userspace.nodes();
        for name in ["fetched", "seeded", "filed"] {
            assert!(nodes.contains_key(name), "{name}");
        }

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
        for (config, detour) in [(&overridden, Some("front")), (&config, None)] {
            userspace.reload(config).unwrap();
            assert_eq!(
                userspace.nodes()["fetched"].dialer.detour.as_deref(),
                detour
            );
        }
    }
}
