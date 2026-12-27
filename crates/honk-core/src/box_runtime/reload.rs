//! Overlap-safe two-phase reload components (`InboundComponent`, `EndpointComponent`),
//! bind-overlap predicates, bounded `AddrInUse` retry, and certificate provider resolution.

use super::*;

/// Resolves `tls.certificate_provider` references on non-eBPF inbounds into concrete
/// PEM/path fields using `providers`.
pub fn resolve_inbound_certificate_providers(
    inbounds: &[honk_config::inbound::InboundConfig],
    providers: &[honk_config::experimental::CertificateProviderConfig],
) -> anyhow::Result<Vec<honk_config::inbound::InboundConfig>> {
    let mut resolved: Vec<_> = inbounds
        .iter()
        .filter(|i| i.kind() != honk_config::inbound::InboundType::Ebpf)
        .cloned()
        .collect();
    for inbound in &mut resolved {
        let inbound_tag = inbound.tag().to_owned();
        if let Some(tls) = inbound.tls_mut()
            && let Some(provider_tag) = tls
                .certificate_provider
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        {
            let provider_cfg = providers
                .iter()
                .find(|cp| cp.tag() == provider_tag)
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "inbound '{inbound_tag}': certificate_provider '{provider_tag}' not found"
                    )
                })?;
            match provider_cfg {
                honk_config::experimental::CertificateProviderConfig::OriginCa {
                    certificate_path,
                    key_path,
                    certificate,
                    key,
                    ..
                } => {
                    if !certificate.is_empty() && !key.is_empty() {
                        tls.certificate = certificate.clone();
                        tls.key = key.clone();
                    } else if let (Some(c), Some(k)) =
                        (certificate_path.as_deref(), key_path.as_deref())
                    {
                        tls.certificate_path = Some(c.to_owned());
                        tls.key_path = Some(k.to_owned());
                    } else {
                        anyhow::bail!(
                            "inbound '{inbound_tag}': certificate_provider '{provider_tag}' has no certificate/key"
                        );
                    }
                }
                honk_config::experimental::CertificateProviderConfig::Acme {
                    domain,
                    data_directory,
                    certificate_path,
                    key_path,
                    ..
                } => {
                    if let (Some(c), Some(k)) = (certificate_path.as_deref(), key_path.as_deref()) {
                        tls.certificate_path = Some(c.to_owned());
                        tls.key_path = Some(k.to_owned());
                    } else if let (Some(dir), Some(primary)) =
                        (data_directory.as_deref(), domain.first())
                    {
                        let base = std::path::PathBuf::from(dir);
                        tls.certificate_path = Some(
                            base.join(format!("{primary}.crt"))
                                .to_string_lossy()
                                .into_owned(),
                        );
                        tls.key_path = Some(
                            base.join(format!("{primary}.key"))
                                .to_string_lossy()
                                .into_owned(),
                        );
                    } else {
                        anyhow::bail!(
                            "inbound '{inbound_tag}': acme certificate_provider '{provider_tag}' requires certificate_path/key_path or data_directory+domain"
                        );
                    }
                }
            }
            tls.certificate_provider = None;
        }
    }
    Ok(resolved)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindProto {
    Tcp,
    Udp,
    TcpAndUdp,
}

impl BindProto {
    fn overlaps(self, other: Self) -> bool {
        !matches!(
            (self, other),
            (Self::Tcp, Self::Udp) | (Self::Udp, Self::Tcp)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BindDesc<'a> {
    netns: Option<&'a str>,
    proto: BindProto,
    addr: std::net::SocketAddr,
}

fn ip_overlaps(a: std::net::IpAddr, b: std::net::IpAddr) -> bool {
    use std::net::IpAddr;
    let a = honk_adapter::normalize_ip(a);
    let b = honk_adapter::normalize_ip(b);
    match (a, b) {
        (x, y) if x == y => true,
        (IpAddr::V6(v6), _) if v6.is_unspecified() => true,
        (_, IpAddr::V6(v6)) if v6.is_unspecified() => true,
        (IpAddr::V4(v4), IpAddr::V4(_)) if v4.is_unspecified() => true,
        (IpAddr::V4(_), IpAddr::V4(v4)) if v4.is_unspecified() => true,
        _ => false,
    }
}

fn binds_overlap(a: &BindDesc<'_>, b: &BindDesc<'_>) -> bool {
    a.netns == b.netns
        && a.proto.overlaps(b.proto)
        && a.addr.port() != 0
        && a.addr.port() == b.addr.port()
        && ip_overlaps(a.addr.ip(), b.addr.ip())
}

fn inbound_bind_desc(cfg: &honk_config::inbound::InboundConfig) -> Option<BindDesc<'_>> {
    use honk_config::inbound::InboundConfig;
    if matches!(cfg, InboundConfig::Tun(_) | InboundConfig::Ebpf(_)) {
        return None;
    }
    let addr = cfg.listen_addr().ok()?;
    let proto = match cfg {
        InboundConfig::Hysteria2(_) | InboundConfig::Tuic(_) => BindProto::Udp,
        InboundConfig::Ss(c) => match (c.allows_tcp(), c.udp_enabled()) {
            (true, true) => BindProto::TcpAndUdp,
            (true, false) => BindProto::Tcp,
            (false, true) => BindProto::Udp,
            (false, false) => return None,
        },
        InboundConfig::Direct(c) => match (c.allows_tcp(), c.allows_udp()) {
            (true, true) => BindProto::TcpAndUdp,
            (true, false) => BindProto::Tcp,
            (false, true) => BindProto::Udp,
            (false, false) => return None,
        },
        InboundConfig::TProxy(c) => match (c.allows_tcp(), c.allows_udp()) {
            (true, true) => BindProto::TcpAndUdp,
            (true, false) => BindProto::Tcp,
            (false, true) => BindProto::Udp,
            (false, false) => return None,
        },
        InboundConfig::Vless(c) => {
            let xhttp_h3 = c
                .transport
                .as_ref()
                .is_some_and(|t| t.transport.trim().eq_ignore_ascii_case("xhttp"))
                && c.tls.as_ref().is_some_and(|tls| {
                    tls.is_active()
                        && !tls.is_reality()
                        && tls.alpn.iter().any(|a| a.eq_ignore_ascii_case("h3"))
                });
            if xhttp_h3 {
                BindProto::TcpAndUdp
            } else {
                BindProto::Tcp
            }
        }
        InboundConfig::TrustTunnel(c) if c.http3 => BindProto::TcpAndUdp,
        InboundConfig::Snell(c) if c.udp && c.quic_proxy && c.version.unwrap_or(4) >= 5 => {
            BindProto::TcpAndUdp
        }
        _ => BindProto::Tcp,
    };
    Some(BindDesc {
        netns: cfg.netns(),
        proto,
        addr,
    })
}

fn inbound_binds_overlap(
    a: &honk_config::inbound::InboundConfig,
    b: &honk_config::inbound::InboundConfig,
) -> bool {
    match (inbound_bind_desc(a), inbound_bind_desc(b)) {
        (Some(a), Some(b)) => binds_overlap(&a, &b),
        _ => false,
    }
}

fn endpoint_bind_desc(cfg: &honk_config::endpoint::EndpointConfig) -> Option<BindDesc<'_>> {
    use honk_config::endpoint::EndpointConfig;
    match cfg {
        EndpointConfig::Tailscale(_) => None,
        EndpointConfig::WireGuard(wg) => {
            let addr = wg.listen_addr().ok()?;
            (addr.port() != 0).then_some(BindDesc {
                netns: None,
                proto: BindProto::Udp,
                addr,
            })
        }
        EndpointConfig::Masque(mq) => {
            let addr = mq.listen_addr().ok()?;
            (addr.port() != 0).then_some(BindDesc {
                netns: None,
                proto: BindProto::Udp,
                addr,
            })
        }
    }
}

fn endpoint_binds_overlap(
    a: &honk_config::endpoint::EndpointConfig,
    b: &honk_config::endpoint::EndpointConfig,
) -> bool {
    match (endpoint_bind_desc(a), endpoint_bind_desc(b)) {
        (Some(a), Some(b)) => binds_overlap(&a, &b),
        _ => false,
    }
}

/// 10 total attempts (1 initial + 9 retries), backoff capped at 100ms, total sleep 435ms <= 500ms.
const ADDR_IN_USE_BACKOFF_MS: [u64; 9] = [10, 20, 50, 50, 50, 60, 65, 65, 65];

fn is_addr_in_use(err: &anyhow::Error) -> bool {
    err.chain().any(|cause| {
        cause
            .downcast_ref::<std::io::Error>()
            .is_some_and(|io_err| io_err.kind() == std::io::ErrorKind::AddrInUse)
    })
}

async fn retry_addr_in_use<T, F, Fut>(mut op: F) -> anyhow::Result<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    let mut attempt = 0usize;
    loop {
        match op().await {
            Ok(val) => return Ok(val),
            Err(err) if is_addr_in_use(&err) && attempt < ADDR_IN_USE_BACKOFF_MS.len() => {
                tokio::time::sleep(std::time::Duration::from_millis(
                    ADDR_IN_USE_BACKOFF_MS[attempt],
                ))
                .await;
                attempt += 1;
            }
            Err(err) => return Err(err),
        }
    }
}

fn safe_reload_error(err: &anyhow::Error) -> String {
    honk_adapter::redact_sensitive_lines(&format!("{err:#}"))
}

fn pick_restore_config<C>(
    new_cfg: &C,
    old_cfgs: &mut Vec<(String, C)>,
    new_tag: &str,
    overlaps: impl Fn(&C, &C) -> bool,
) -> Option<C> {
    if let Some(pos) = old_cfgs.iter().position(|(tag, _)| tag == new_tag) {
        return Some(old_cfgs.swap_remove(pos).1);
    }
    let pos = old_cfgs
        .iter()
        .position(|(_, old)| overlaps(new_cfg, old))?;
    Some(old_cfgs.swap_remove(pos).1)
}

fn can_restore_config<C>(
    candidate: &C,
    active_cfgs: &[C],
    tag_of: impl Fn(&C) -> &str,
    overlaps: impl Fn(&C, &C) -> bool,
) -> bool {
    let candidate_tag = tag_of(candidate);
    !active_cfgs
        .iter()
        .any(|active| tag_of(active) == candidate_tag || overlaps(candidate, active))
}

struct RunningInbound {
    config: honk_config::inbound::InboundConfig,
    entry: honk_inbound::InboundEntry,
}

#[derive(Default)]
struct InboundLiveState {
    entries: Vec<RunningInbound>,
    degraded: bool,
}

/// [`Lifecycle`] and [`Reloadable`] adapter hosting individual `honk_inbound::InboundEntry`
/// listeners inside [`BoxRuntime`].
pub struct InboundComponent {
    inbounds: Vec<honk_config::inbound::InboundConfig>,
    certificate_providers: Vec<honk_config::experimental::CertificateProviderConfig>,
    router: Arc<dyn honk_inbound::InboundRouter>,
    live: Arc<parking_lot::Mutex<InboundLiveState>>,
}

impl InboundComponent {
    pub fn new(
        inbounds: Vec<honk_config::inbound::InboundConfig>,
        router: Arc<dyn honk_inbound::InboundRouter>,
    ) -> Self {
        Self {
            inbounds,
            certificate_providers: Vec::new(),
            router,
            live: Arc::new(parking_lot::Mutex::new(InboundLiveState::default())),
        }
    }

    pub fn with_certificate_providers(
        mut self,
        providers: Vec<honk_config::experimental::CertificateProviderConfig>,
    ) -> Self {
        self.certificate_providers = providers;
        self
    }
}

struct PreparedInboundReload {
    live: Arc<parking_lot::Mutex<InboundLiveState>>,
    router: Arc<dyn honk_inbound::InboundRouter>,
    immediate_started: Vec<RunningInbound>,
    delayed_new: Vec<honk_config::inbound::InboundConfig>,
    stop_tags: Vec<String>,
}

#[async_trait::async_trait]
impl PreparedReload for PreparedInboundReload {
    fn commit(self: Box<Self>) -> Option<PostCommitTask> {
        let mut live = self.live.lock();
        let mut to_stop = Vec::new();
        let mut keep = Vec::with_capacity(live.entries.len());
        for running in live.entries.drain(..) {
            if self.stop_tags.iter().any(|t| t == running.config.tag()) {
                to_stop.push(running);
            } else {
                keep.push(running);
            }
        }
        let mut replaced_immediate_tags = Vec::new();
        for running in &self.immediate_started {
            if self.stop_tags.iter().any(|t| t == running.config.tag()) {
                replaced_immediate_tags.push(running.config.tag().to_owned());
            } else {
                // Brand-new tags have no old entry in `to_stop`, so report them at commit.
                running.entry.report_started(&self.router);
            }
        }
        keep.extend(self.immediate_started);
        live.entries = keep;
        if to_stop.is_empty() && self.delayed_new.is_empty() {
            live.degraded = false;
            return None;
        }
        drop(live);
        let live = Arc::clone(&self.live);
        let router = Arc::clone(&self.router);
        let delayed_new = self.delayed_new;
        Some(Box::pin(async move {
            let mut old_cfgs: Vec<(String, honk_config::inbound::InboundConfig)> =
                Vec::with_capacity(to_stop.len());
            for old in to_stop {
                let tag = old.config.tag().to_owned();
                let cfg = old.config;
                old.entry.close().await;
                router.inbound_stopped(&tag);
                if replaced_immediate_tags.iter().any(|t| t == &tag) {
                    let guard = live.lock();
                    if let Some(running) = guard.entries.iter().find(|r| r.config.tag() == tag) {
                        running.entry.report_started(&router);
                    }
                }
                old_cfgs.push((tag, cfg));
            }
            let mut report = PostCommitReport::default();
            let mut had_error = false;
            let mut failed_new = Vec::new();
            // Attempt all delayed new binds before any best-effort restore so a failed
            // swap or wildcard split cannot cascade AddrInUse onto sibling targets.
            for new_cfg in delayed_new {
                let tag = new_cfg.tag().to_owned();
                match retry_addr_in_use(|| {
                    honk_inbound::InboundEntry::start_one(&new_cfg, Arc::clone(&router))
                })
                .await
                {
                    Ok(entry) => {
                        live.lock().entries.push(RunningInbound {
                            config: new_cfg,
                            entry,
                        });
                    }
                    Err(err) => {
                        had_error = true;
                        live.lock().degraded = true;
                        report.degradations.push((
                            "inbound_reload_degraded",
                            format!(
                                "inbound '{tag}' failed to rebind: {}",
                                safe_reload_error(&err)
                            ),
                        ));
                        failed_new.push(new_cfg);
                    }
                }
            }
            if !failed_new.is_empty() {
                let mut active_cfgs: Vec<_> = live
                    .lock()
                    .entries
                    .iter()
                    .map(|r| r.config.clone())
                    .collect();
                for failed_cfg in failed_new {
                    let tag = failed_cfg.tag();
                    let Some(old_cfg) =
                        pick_restore_config(&failed_cfg, &mut old_cfgs, tag, inbound_binds_overlap)
                    else {
                        continue;
                    };
                    let old_tag = old_cfg.tag().to_owned();
                    if !can_restore_config(
                        &old_cfg,
                        &active_cfgs,
                        honk_config::inbound::InboundConfig::tag,
                        inbound_binds_overlap,
                    ) {
                        tracing::warn!(
                            inbound = %old_tag,
                            "skipping restore of previous inbound because its bind overlaps an active listener"
                        );
                        continue;
                    }
                    match retry_addr_in_use(|| {
                        honk_inbound::InboundEntry::start_one(&old_cfg, Arc::clone(&router))
                    })
                    .await
                    {
                        Ok(restored) => {
                            active_cfgs.push(old_cfg.clone());
                            live.lock().entries.push(RunningInbound {
                                config: old_cfg,
                                entry: restored,
                            });
                        }
                        Err(restore_err) => {
                            tracing::warn!(
                                inbound = %old_tag,
                                error = %safe_reload_error(&restore_err),
                                "failed to restore previous inbound after reload bind failure"
                            );
                        }
                    }
                }
            }
            if !had_error {
                live.lock().degraded = false;
            }
            report
        }))
    }

    async fn rollback(self: Box<Self>) {
        // Phase-1 immediate entries are started unreported, so closing them leaves
        // FlowRouter untouched with zero ghost entries.
        for running in self.immediate_started.into_iter().rev() {
            running.entry.close().await;
        }
    }
}

#[async_trait::async_trait]
impl Lifecycle for InboundComponent {
    fn name(&self) -> &str {
        "inbounds"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        match stage {
            StartStage::Initialize => {
                let resolved = resolve_inbound_certificate_providers(
                    &self.inbounds,
                    &self.certificate_providers,
                )?;
                for cfg in &resolved {
                    honk_inbound::prevalidate(cfg)?;
                }
                Ok(())
            }
            StartStage::Start => {
                let resolved = resolve_inbound_certificate_providers(
                    &self.inbounds,
                    &self.certificate_providers,
                )?;
                let mut started = Vec::with_capacity(resolved.len());
                for cfg in resolved {
                    match honk_inbound::InboundEntry::start_one(&cfg, Arc::clone(&self.router))
                        .await
                    {
                        Ok(entry) => started.push(RunningInbound { config: cfg, entry }),
                        Err(err) => {
                            for prev in started.into_iter().rev() {
                                let tag = prev.config.tag().to_owned();
                                prev.entry.close().await;
                                self.router.inbound_stopped(&tag);
                            }
                            return Err(err);
                        }
                    }
                }
                self.live.lock().entries = started;
                Ok(())
            }
            StartStage::PostStart | StartStage::Started => Ok(()),
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        let entries: Vec<_> = self.live.lock().entries.drain(..).collect();
        for running in entries.into_iter().rev() {
            let tag = running.config.tag().to_owned();
            running.entry.close().await;
            self.router.inbound_stopped(&tag);
        }
        Ok(())
    }

    fn as_reloadable(&self) -> Option<&dyn Reloadable> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl Reloadable for InboundComponent {
    fn has_reload_degradation(&self) -> bool {
        self.live.lock().degraded
    }

    async fn prepare_reload(
        &self,
        _current: &Config,
        next: &Config,
    ) -> anyhow::Result<Option<Box<dyn PreparedReload>>> {
        let next_inbounds =
            resolve_inbound_certificate_providers(&next.inbounds, &next.certificate_providers)?;
        let live_configs: Vec<(String, honk_config::inbound::InboundConfig)> = self
            .live
            .lock()
            .entries
            .iter()
            .map(|r| (r.config.tag().to_owned(), r.config.clone()))
            .collect();

        let live_tuns: Vec<_> = live_configs
            .iter()
            .filter_map(|(_, c)| c.as_tun())
            .collect();
        let next_tuns: Vec<_> = next_inbounds
            .iter()
            .filter_map(honk_config::inbound::InboundConfig::as_tun)
            .collect();
        anyhow::ensure!(
            live_tuns == next_tuns,
            "changing inbounds.tun requires restarting honk"
        );

        let mut immediate_new = Vec::new();
        let mut delayed_new = Vec::new();
        let mut retained_tags = std::collections::HashSet::new();

        for next_cfg in &next_inbounds {
            let tag = next_cfg.tag();
            if live_configs
                .iter()
                .any(|(old_tag, old_cfg)| old_tag == tag && old_cfg == next_cfg)
            {
                retained_tags.insert(tag.to_owned());
                continue;
            }
            if live_configs
                .iter()
                .any(|(_, old_cfg)| inbound_binds_overlap(next_cfg, old_cfg))
            {
                honk_inbound::prevalidate(next_cfg)?;
                delayed_new.push(next_cfg.clone());
            } else {
                immediate_new.push(next_cfg.clone());
            }
        }

        let stop_tags: Vec<String> = live_configs
            .iter()
            .filter(|(tag, _)| !retained_tags.contains(tag))
            .map(|(tag, _)| tag.clone())
            .collect();

        if immediate_new.is_empty() && delayed_new.is_empty() && stop_tags.is_empty() {
            self.live.lock().degraded = false;
            return Ok(None);
        }

        let mut immediate_started = Vec::with_capacity(immediate_new.len());
        for cfg in immediate_new {
            match honk_inbound::InboundEntry::start_one_unreported(&cfg, Arc::clone(&self.router))
                .await
            {
                Ok(entry) => immediate_started.push(RunningInbound { config: cfg, entry }),
                Err(err) => {
                    for prev in immediate_started.into_iter().rev() {
                        prev.entry.close().await;
                    }
                    return Err(err);
                }
            }
        }

        Ok(Some(Box::new(PreparedInboundReload {
            live: Arc::clone(&self.live),
            router: Arc::clone(&self.router),
            immediate_started,
            delayed_new,
            stop_tags,
        })))
    }
}

struct RunningEndpoint {
    config: honk_config::endpoint::EndpointConfig,
    endpoint: Arc<dyn honk_endpoint::Endpoint>,
}

#[derive(Default)]
struct EndpointLiveState {
    entries: Vec<RunningEndpoint>,
    degraded: bool,
}

type EndpointUpdateHook = Arc<dyn Fn(&Arc<honk_endpoint::EndpointManager>) + Send + Sync>;

fn build_endpoint(cfg: &honk_config::endpoint::EndpointConfig) -> Arc<dyn honk_endpoint::Endpoint> {
    use honk_config::endpoint::EndpointConfig;
    match cfg {
        EndpointConfig::WireGuard(wg) => {
            Arc::new(honk_endpoint::WireGuardEndpoint::new(wg.clone()))
        }
        EndpointConfig::Masque(mq) => Arc::new(honk_endpoint::MasqueEndpoint::new(mq.clone())),
        EndpointConfig::Tailscale(ts) => {
            Arc::new(honk_endpoint::TailscaleEndpoint::new((**ts).clone()))
        }
    }
}

async fn start_single_endpoint(
    cfg: &honk_config::endpoint::EndpointConfig,
    router: &Arc<dyn honk_inbound::InboundRouter>,
) -> anyhow::Result<Arc<dyn honk_endpoint::Endpoint>> {
    let ep = build_endpoint(cfg);
    for stage in StartStage::ALL {
        if let Err(err) = ep.start(stage, Arc::clone(router)).await {
            let _ = ep.close().await;
            return Err(err);
        }
    }
    Ok(ep)
}

fn rebuild_endpoint_manager(
    current: &honk_endpoint::EndpointManager,
    live_entries: &[RunningEndpoint],
) -> anyhow::Result<Arc<honk_endpoint::EndpointManager>> {
    let mut mgr = honk_endpoint::EndpointManager::new();
    for tag in current.tags() {
        if let Some(ep) = current.get(tag)
            && ep.kind() == honk_config::endpoint::EndpointType::Tailscale
        {
            mgr.register(ep)?;
        }
    }
    for running in live_entries {
        mgr.register(Arc::clone(&running.endpoint))?;
    }
    Ok(Arc::new(mgr))
}

/// [`Lifecycle`] and [`Reloadable`] adapter hosting `honk_endpoint::EndpointManager`
/// inside [`BoxRuntime`].
pub struct EndpointComponent {
    manager: Arc<parking_lot::RwLock<Arc<honk_endpoint::EndpointManager>>>,
    live: Arc<parking_lot::Mutex<EndpointLiveState>>,
    router: Arc<dyn honk_inbound::InboundRouter>,
    on_updated: Option<EndpointUpdateHook>,
}

impl EndpointComponent {
    pub fn new(
        manager: Arc<honk_endpoint::EndpointManager>,
        router: Arc<dyn honk_inbound::InboundRouter>,
    ) -> Self {
        Self::with_shared_manager(Arc::new(parking_lot::RwLock::new(manager)), router)
    }

    pub fn with_shared_manager(
        manager: Arc<parking_lot::RwLock<Arc<honk_endpoint::EndpointManager>>>,
        router: Arc<dyn honk_inbound::InboundRouter>,
    ) -> Self {
        Self {
            manager,
            live: Arc::new(parking_lot::Mutex::new(EndpointLiveState::default())),
            router,
            on_updated: None,
        }
    }

    pub fn with_update_hook(mut self, on_updated: EndpointUpdateHook) -> Self {
        self.on_updated = Some(on_updated);
        self
    }

    pub fn manager(&self) -> Arc<honk_endpoint::EndpointManager> {
        Arc::clone(&self.manager.read())
    }

    fn snapshot_live_from_manager(&self) {
        let mgr = self.manager();
        let mut live = self.live.lock();
        if !live.entries.is_empty() {
            return;
        }
        for tag in mgr.tags() {
            if let Some(ep) = mgr.get(tag)
                && ep.kind() != honk_config::endpoint::EndpointType::Tailscale
                && let Some(cfg) = ep.config()
            {
                live.entries.push(RunningEndpoint {
                    config: cfg,
                    endpoint: ep,
                });
            }
        }
    }
}

struct PreparedEndpointReload {
    manager: Arc<parking_lot::RwLock<Arc<honk_endpoint::EndpointManager>>>,
    live: Arc<parking_lot::Mutex<EndpointLiveState>>,
    router: Arc<dyn honk_inbound::InboundRouter>,
    on_updated: Option<EndpointUpdateHook>,
    immediate_started: Vec<RunningEndpoint>,
    delayed_new: Vec<honk_config::endpoint::EndpointConfig>,
    stop_tags: Vec<String>,
}

fn publish_endpoint_manager(
    manager: &Arc<parking_lot::RwLock<Arc<honk_endpoint::EndpointManager>>>,
    live_entries: &[RunningEndpoint],
) -> Option<Arc<honk_endpoint::EndpointManager>> {
    let current = Arc::clone(&manager.read());
    match rebuild_endpoint_manager(&current, live_entries) {
        Ok(next) => {
            *manager.write() = Arc::clone(&next);
            Some(next)
        }
        Err(err) => {
            tracing::warn!(error = %safe_reload_error(&err), "failed to rebuild EndpointManager");
            None
        }
    }
}

#[async_trait::async_trait]
impl PreparedReload for PreparedEndpointReload {
    fn commit(self: Box<Self>) -> Option<PostCommitTask> {
        let mut live = self.live.lock();
        let mut to_stop = Vec::new();
        let mut keep = Vec::with_capacity(live.entries.len());
        for running in live.entries.drain(..) {
            if self.stop_tags.iter().any(|t| t == running.config.tag()) {
                to_stop.push(running);
            } else {
                keep.push(running);
            }
        }
        keep.extend(self.immediate_started);
        live.entries = keep;
        let published = publish_endpoint_manager(&self.manager, &live.entries);
        let done_now = to_stop.is_empty() && self.delayed_new.is_empty();
        if done_now {
            live.degraded = false;
        }
        drop(live);
        if let (Some(next_mgr), Some(hook)) = (published, self.on_updated.as_ref()) {
            hook(&next_mgr);
        }
        if done_now {
            return None;
        }
        let manager = Arc::clone(&self.manager);
        let live = Arc::clone(&self.live);
        let router = Arc::clone(&self.router);
        let on_updated = self.on_updated;
        let delayed_new = self.delayed_new;
        Some(Box::pin(async move {
            let mut old_cfgs: Vec<(String, honk_config::endpoint::EndpointConfig)> =
                Vec::with_capacity(to_stop.len());
            for old in to_stop {
                let tag = old.config.tag().to_owned();
                let cfg = old.config;
                if let Err(err) = old.endpoint.close().await {
                    tracing::warn!(endpoint = %tag, error = %safe_reload_error(&err), "endpoint close error during reload");
                }
                old_cfgs.push((tag, cfg));
            }
            let mut report = PostCommitReport::default();
            let mut had_error = false;
            let mut failed_new = Vec::new();
            // Attempt all delayed new binds before any best-effort restore so a failed
            // swap or wildcard split cannot cascade AddrInUse onto sibling targets.
            for new_cfg in delayed_new {
                let tag = new_cfg.tag().to_owned();
                match retry_addr_in_use(|| start_single_endpoint(&new_cfg, &router)).await {
                    Ok(endpoint) => {
                        let published = {
                            let mut guard = live.lock();
                            guard.entries.push(RunningEndpoint {
                                config: new_cfg,
                                endpoint,
                            });
                            publish_endpoint_manager(&manager, &guard.entries)
                        };
                        if let (Some(next_mgr), Some(hook)) = (published, on_updated.as_ref()) {
                            hook(&next_mgr);
                        }
                    }
                    Err(err) => {
                        had_error = true;
                        live.lock().degraded = true;
                        report.degradations.push((
                            "endpoint_reload_degraded",
                            format!(
                                "endpoint '{tag}' failed to rebind: {}",
                                safe_reload_error(&err)
                            ),
                        ));
                        failed_new.push(new_cfg);
                    }
                }
            }
            if !failed_new.is_empty() {
                let mut active_cfgs: Vec<_> = live
                    .lock()
                    .entries
                    .iter()
                    .map(|r| r.config.clone())
                    .collect();
                for failed_cfg in failed_new {
                    let tag = failed_cfg.tag();
                    let Some(old_cfg) = pick_restore_config(
                        &failed_cfg,
                        &mut old_cfgs,
                        tag,
                        endpoint_binds_overlap,
                    ) else {
                        continue;
                    };
                    let old_tag = old_cfg.tag().to_owned();
                    if !can_restore_config(
                        &old_cfg,
                        &active_cfgs,
                        honk_config::endpoint::EndpointConfig::tag,
                        endpoint_binds_overlap,
                    ) {
                        tracing::warn!(
                            endpoint = %old_tag,
                            "skipping restore of previous endpoint because its bind overlaps an active endpoint"
                        );
                        continue;
                    }
                    match retry_addr_in_use(|| start_single_endpoint(&old_cfg, &router)).await {
                        Ok(restored) => {
                            active_cfgs.push(old_cfg.clone());
                            let published = {
                                let mut guard = live.lock();
                                guard.entries.push(RunningEndpoint {
                                    config: old_cfg,
                                    endpoint: restored,
                                });
                                publish_endpoint_manager(&manager, &guard.entries)
                            };
                            if let (Some(next_mgr), Some(hook)) = (published, on_updated.as_ref()) {
                                hook(&next_mgr);
                            }
                        }
                        Err(restore_err) => {
                            tracing::warn!(
                                endpoint = %old_tag,
                                error = %safe_reload_error(&restore_err),
                                "failed to restore previous endpoint after reload bind failure"
                            );
                        }
                    }
                }
            }
            if !had_error {
                live.lock().degraded = false;
            }
            report
        }))
    }

    async fn rollback(self: Box<Self>) {
        for running in self.immediate_started.into_iter().rev() {
            let _ = running.endpoint.close().await;
        }
    }
}

#[async_trait::async_trait]
impl Lifecycle for EndpointComponent {
    fn name(&self) -> &str {
        "endpoints"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        let mgr = self.manager();
        for tag in mgr.tags() {
            if let Some(ep) = mgr.get(tag) {
                ep.start(stage, Arc::clone(&self.router)).await?;
            }
        }
        if stage == StartStage::Start {
            self.snapshot_live_from_manager();
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.live.lock().entries.clear();
        self.manager().close_all().await
    }

    fn as_reloadable(&self) -> Option<&dyn Reloadable> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl Reloadable for EndpointComponent {
    fn has_reload_degradation(&self) -> bool {
        self.live.lock().degraded
    }

    async fn prepare_reload(
        &self,
        _current: &Config,
        next: &Config,
    ) -> anyhow::Result<Option<Box<dyn PreparedReload>>> {
        self.snapshot_live_from_manager();
        let next_non_ts: Vec<_> = next
            .endpoints
            .iter()
            .filter(|e| e.kind() != honk_config::endpoint::EndpointType::Tailscale)
            .cloned()
            .collect();
        let live_configs: Vec<(String, honk_config::endpoint::EndpointConfig)> = self
            .live
            .lock()
            .entries
            .iter()
            .map(|r| (r.config.tag().to_owned(), r.config.clone()))
            .collect();

        let mut immediate_new = Vec::new();
        let mut delayed_new = Vec::new();
        let mut retained_tags = std::collections::HashSet::new();

        for next_cfg in &next_non_ts {
            let tag = next_cfg.tag();
            if live_configs
                .iter()
                .any(|(old_tag, old_cfg)| old_tag == tag && old_cfg == next_cfg)
            {
                retained_tags.insert(tag.to_owned());
                continue;
            }
            if live_configs
                .iter()
                .any(|(_, old_cfg)| endpoint_binds_overlap(next_cfg, old_cfg))
            {
                honk_endpoint::prevalidate(next_cfg)?;
                delayed_new.push(next_cfg.clone());
            } else {
                immediate_new.push(next_cfg.clone());
            }
        }

        let stop_tags: Vec<String> = live_configs
            .iter()
            .filter(|(tag, _)| !retained_tags.contains(tag))
            .map(|(tag, _)| tag.clone())
            .collect();

        if immediate_new.is_empty() && delayed_new.is_empty() && stop_tags.is_empty() {
            self.live.lock().degraded = false;
            return Ok(None);
        }

        let mut immediate_started = Vec::with_capacity(immediate_new.len());
        for cfg in immediate_new {
            match start_single_endpoint(&cfg, &self.router).await {
                Ok(endpoint) => immediate_started.push(RunningEndpoint {
                    config: cfg,
                    endpoint,
                }),
                Err(err) => {
                    for prev in immediate_started.into_iter().rev() {
                        let _ = prev.endpoint.close().await;
                    }
                    return Err(err);
                }
            }
        }

        Ok(Some(Box::new(PreparedEndpointReload {
            manager: Arc::clone(&self.manager),
            live: Arc::clone(&self.live),
            router: Arc::clone(&self.router),
            on_updated: self.on_updated.clone(),
            immediate_started,
            delayed_new,
            stop_tags,
        })))
    }
}
