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
use honk_config::Config;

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

/// [`Lifecycle`] adapter hosting `honk_inbound::InboundServer` inside [`BoxRuntime`].
#[cfg(feature = "userspace")]
pub struct InboundComponent {
    inbounds: Vec<honk_config::inbound::InboundConfig>,
    router: Arc<dyn honk_inbound::InboundRouter>,
    server: parking_lot::Mutex<Option<honk_inbound::InboundServer>>,
}

#[cfg(feature = "userspace")]
impl InboundComponent {
    pub fn new(
        inbounds: Vec<honk_config::inbound::InboundConfig>,
        router: Arc<dyn honk_inbound::InboundRouter>,
    ) -> Self {
        Self {
            inbounds,
            router,
            server: parking_lot::Mutex::new(None),
        }
    }
}

#[cfg(feature = "userspace")]
#[async_trait::async_trait]
impl Lifecycle for InboundComponent {
    fn name(&self) -> &str {
        "inbounds"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        match stage {
            StartStage::Initialize => {
                for cfg in &self.inbounds {
                    cfg.validate().map_err(anyhow::Error::msg)?;
                }
                Ok(())
            }
            StartStage::Start => {
                let userspace: Vec<_> = self
                    .inbounds
                    .iter()
                    .filter(|c| c.kind() != honk_config::inbound::InboundType::Ebpf)
                    .cloned()
                    .collect();
                if !userspace.is_empty() {
                    let srv =
                        honk_inbound::InboundServer::start(&userspace, Arc::clone(&self.router))
                            .await?;
                    *self.server.lock() = Some(srv);
                }
                Ok(())
            }
            StartStage::PostStart | StartStage::Started => Ok(()),
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        let server = self.server.lock().take();
        if let Some(server) = server {
            server.close().await;
        }
        Ok(())
    }
}

/// [`Lifecycle`] adapter hosting `honk_endpoint::EndpointManager` inside [`BoxRuntime`].
#[cfg(feature = "userspace")]
pub struct EndpointComponent {
    manager: Arc<honk_endpoint::EndpointManager>,
    router: Arc<dyn honk_inbound::InboundRouter>,
}

#[cfg(feature = "userspace")]
impl EndpointComponent {
    pub fn new(
        manager: Arc<honk_endpoint::EndpointManager>,
        router: Arc<dyn honk_inbound::InboundRouter>,
    ) -> Self {
        Self { manager, router }
    }

    pub fn manager(&self) -> &Arc<honk_endpoint::EndpointManager> {
        &self.manager
    }
}

#[cfg(feature = "userspace")]
#[async_trait::async_trait]
impl Lifecycle for EndpointComponent {
    fn name(&self) -> &str {
        "endpoints"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        for tag in self.manager.tags() {
            if let Some(ep) = self.manager.get(tag) {
                ep.start(stage, Arc::clone(&self.router)).await?;
            }
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.manager.close_all().await
    }
}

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
