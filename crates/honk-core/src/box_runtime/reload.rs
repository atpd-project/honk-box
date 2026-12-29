//! Overlap-safe two-phase reload components (`InboundComponent`, `EndpointComponent`),
//! bind-overlap predicates, bounded `AddrInUse` retry, and certificate provider resolution.
use super::*;
use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr};
type InboundCfg = honk_config::inbound::InboundConfig;
type EndpointCfg = honk_config::endpoint::EndpointConfig;
type EndpointMgrLock = Arc<parking_lot::RwLock<Arc<honk_endpoint::EndpointManager>>>;
type EndpointUpdateHook = Arc<dyn Fn(&Arc<honk_endpoint::EndpointManager>) + Send + Sync>;

/// Resolves `tls.certificate_provider` references on non-eBPF inbounds into concrete
/// PEM/path fields using `providers`.
pub fn resolve_inbound_certificate_providers(
    inbounds: &[InboundCfg],
    providers: &[honk_config::experimental::CertificateProviderConfig],
) -> anyhow::Result<Vec<InboundCfg>> {
    use honk_config::experimental::CertificateProviderConfig as Cp;
    let mut resolved: Vec<_> = inbounds
        .iter()
        .filter(|i| i.kind() != honk_config::inbound::InboundType::Ebpf)
        .cloned()
        .collect();
    for inbound in &mut resolved {
        let tag = inbound.tag().to_owned();
        let Some(tls) = inbound.tls_mut() else {
            continue;
        };
        let Some(cp_tag) = tls
            .certificate_provider
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let cp = providers
            .iter()
            .find(|p| p.tag() == cp_tag)
            .ok_or_else(|| {
                anyhow::anyhow!("inbound '{tag}': certificate_provider '{cp_tag}' not found")
            })?;
        match cp {
            Cp::OriginCa {
                certificate, key, ..
            } if !certificate.is_empty() && !key.is_empty() => {
                (tls.certificate, tls.key) = (certificate.clone(), key.clone());
            }
            Cp::OriginCa {
                certificate_path,
                key_path,
                ..
            }
            | Cp::Acme {
                certificate_path,
                key_path,
                ..
            } if certificate_path.is_some() && key_path.is_some() => {
                (tls.certificate_path, tls.key_path) = (certificate_path.clone(), key_path.clone());
            }
            Cp::Acme {
                domain,
                data_directory: Some(dir),
                ..
            } if !domain.is_empty() => {
                let base = std::path::Path::new(dir);
                tls.certificate_path = Some(
                    base.join(format!("{}.crt", domain[0]))
                        .to_string_lossy()
                        .into(),
                );
                tls.key_path = Some(
                    base.join(format!("{}.key", domain[0]))
                        .to_string_lossy()
                        .into(),
                );
            }
            Cp::OriginCa { .. } => anyhow::bail!(
                "inbound '{tag}': certificate_provider '{cp_tag}' has no certificate/key"
            ),
            Cp::Acme { .. } => anyhow::bail!(
                "inbound '{tag}': acme certificate_provider '{cp_tag}' requires certificate_path/key_path or data_directory+domain"
            ),
        }
        tls.certificate_provider = None;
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
    fn from_pair(tcp: bool, udp: bool) -> Option<Self> {
        match (tcp, udp) {
            (true, true) => Some(Self::TcpAndUdp),
            (true, false) => Some(Self::Tcp),
            (false, true) => Some(Self::Udp),
            (false, false) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BindDesc<'a> {
    netns: Option<&'a str>,
    proto: BindProto,
    addr: SocketAddr,
}

fn binds_overlap(a: &BindDesc<'_>, b: &BindDesc<'_>) -> bool {
    let ip_ok = match (
        honk_adapter::normalize_ip(a.addr.ip()),
        honk_adapter::normalize_ip(b.addr.ip()),
    ) {
        (x, y) if x == y => true,
        (IpAddr::V6(v6), _) | (_, IpAddr::V6(v6)) if v6.is_unspecified() => true,
        (IpAddr::V4(v4), IpAddr::V4(_)) | (IpAddr::V4(_), IpAddr::V4(v4))
            if v4.is_unspecified() =>
        {
            true
        }
        _ => false,
    };
    a.netns == b.netns
        && !matches!(
            (a.proto, b.proto),
            (BindProto::Tcp, BindProto::Udp) | (BindProto::Udp, BindProto::Tcp)
        )
        && a.addr.port() != 0
        && a.addr.port() == b.addr.port()
        && ip_ok
}

fn inbound_binds_overlap(a: &InboundCfg, b: &InboundCfg) -> bool {
    fn desc(cfg: &InboundCfg) -> Option<BindDesc<'_>> {
        if matches!(cfg, InboundCfg::Tun(_) | InboundCfg::Ebpf(_)) {
            return None;
        }
        let addr = cfg.listen_addr().ok()?;
        let proto = match cfg {
            InboundCfg::Hysteria2(_) | InboundCfg::Tuic(_) => BindProto::Udp,
            InboundCfg::Ss(c) => BindProto::from_pair(c.allows_tcp(), c.udp_enabled())?,
            InboundCfg::Direct(c) => BindProto::from_pair(c.allows_tcp(), c.allows_udp())?,
            InboundCfg::TProxy(c) => BindProto::from_pair(c.allows_tcp(), c.allows_udp())?,
            InboundCfg::Vless(c)
                if c.transport
                    .as_ref()
                    .is_some_and(|t| t.transport.trim().eq_ignore_ascii_case("xhttp"))
                    && c.tls.as_ref().is_some_and(|t| {
                        t.is_active()
                            && !t.is_reality()
                            && t.alpn.iter().any(|a| a.eq_ignore_ascii_case("h3"))
                    }) =>
            {
                BindProto::TcpAndUdp
            }
            InboundCfg::TrustTunnel(c) if c.http3 => BindProto::TcpAndUdp,
            InboundCfg::Snell(c) if c.udp && c.quic_proxy && c.version.unwrap_or(4) >= 5 => {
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
    matches!((desc(a), desc(b)), (Some(a), Some(b)) if binds_overlap(&a, &b))
}

fn endpoint_binds_overlap(a: &EndpointCfg, b: &EndpointCfg) -> bool {
    let desc = |cfg: &EndpointCfg| -> Option<BindDesc<'_>> {
        let addr = match cfg {
            EndpointCfg::Tailscale(_) => return None,
            EndpointCfg::WireGuard(wg) => wg.listen_addr().ok()?,
            EndpointCfg::Masque(mq) => mq.listen_addr().ok()?,
        };
        (addr.port() != 0).then_some(BindDesc {
            netns: None,
            proto: BindProto::Udp,
            addr,
        })
    };
    matches!((desc(a), desc(b)), (Some(a), Some(b)) if binds_overlap(&a, &b))
}

/// 10 total attempts (1 initial + 9 retries), backoff capped at 100ms, total sleep 435ms <= 500ms.
const ADDR_IN_USE_BACKOFF_MS: [u64; 9] = [10, 20, 50, 50, 50, 60, 65, 65, 65];

async fn retry_addr_in_use<T, Fut>(mut op: impl FnMut() -> Fut) -> anyhow::Result<T>
where
    Fut: Future<Output = anyhow::Result<T>>,
{
    for &ms in &ADDR_IN_USE_BACKOFF_MS {
        match op().await {
            Err(err)
                if err.chain().any(|c| {
                    c.downcast_ref::<std::io::Error>()
                        .is_some_and(|e| e.kind() == std::io::ErrorKind::AddrInUse)
                }) =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
            }
            other => return other,
        }
    }
    op().await
}

fn safe_err(err: &anyhow::Error) -> String {
    honk_adapter::redact_sensitive_lines(&format!("{err:#}"))
}

struct LiveSet<R> {
    entries: Vec<R>,
    degraded: bool,
}

impl<R> Default for LiveSet<R> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            degraded: false,
        }
    }
}

#[async_trait::async_trait]
trait SwapOps: Clone + Send + Sync + 'static {
    type Cfg: Clone + PartialEq + Send + Sync + 'static;
    type Entry: Send + 'static;
    const KIND: &'static str;
    const DEGRADED_CODE: &'static str;
    fn tag(cfg: &Self::Cfg) -> &str;
    fn cfg(entry: &Self::Entry) -> &Self::Cfg;
    fn overlaps(a: &Self::Cfg, b: &Self::Cfg) -> bool;
    fn prevalidate(cfg: &Self::Cfg) -> anyhow::Result<()>;
    async fn start(&self, cfg: Self::Cfg, immediate: bool) -> anyhow::Result<Self::Entry>;
    async fn close_entry(&self, entry: Self::Entry, phase4: bool);
    fn after_sync(
        &self,
        _live: &mut LiveSet<Self::Entry>,
        _immediate: &[Self::Entry],
        _stop_tags: &[String],
    ) -> Vec<String> {
        Vec::new()
    }
    fn on_sync_done(&self, _live: &mut LiveSet<Self::Entry>) {}
    fn after_unlock(&self) {}
    fn after_close_old(&self, _live: &LiveSet<Self::Entry>, _tag: &str, _replaced: &[String]) {}
    fn on_delayed_up(&self, live: &parking_lot::Mutex<LiveSet<Self::Entry>>, entry: Self::Entry) {
        live.lock().entries.push(entry);
    }
}

struct PreparedSwap<O: SwapOps> {
    ops: O,
    live: Arc<parking_lot::Mutex<LiveSet<O::Entry>>>,
    immediate: Vec<O::Entry>,
    delayed: Vec<O::Cfg>,
    stop_tags: Vec<String>,
}

async fn prepare_swap<O: SwapOps>(
    ops: O,
    live: &Arc<parking_lot::Mutex<LiveSet<O::Entry>>>,
    next: &[O::Cfg],
) -> anyhow::Result<Option<Box<dyn PreparedReload>>> {
    let live_cfgs: Vec<(String, O::Cfg)> = live
        .lock()
        .entries
        .iter()
        .map(|r| (O::tag(O::cfg(r)).to_owned(), O::cfg(r).clone()))
        .collect();
    let (mut imm_cfg, mut delayed, mut retained) = (Vec::new(), Vec::new(), HashSet::new());
    for cfg in next {
        let tag = O::tag(cfg);
        if live_cfgs.iter().any(|(ot, oc)| ot == tag && oc == cfg) {
            retained.insert(tag.to_owned());
        } else if live_cfgs.iter().any(|(_, oc)| O::overlaps(cfg, oc)) {
            O::prevalidate(cfg)?;
            delayed.push(cfg.clone());
        } else {
            imm_cfg.push(cfg.clone());
        }
    }
    let stop_tags: Vec<_> = live_cfgs
        .into_iter()
        .filter(|(t, _)| !retained.contains(t))
        .map(|(t, _)| t)
        .collect();
    if imm_cfg.is_empty() && delayed.is_empty() && stop_tags.is_empty() {
        live.lock().degraded = false;
        return Ok(None);
    }
    let mut immediate = Vec::with_capacity(imm_cfg.len());
    for cfg in imm_cfg {
        match ops.start(cfg, true).await {
            Ok(entry) => immediate.push(entry),
            Err(err) => {
                for prev in immediate.into_iter().rev() {
                    ops.close_entry(prev, false).await;
                }
                return Err(err);
            }
        }
    }
    Ok(Some(Box::new(PreparedSwap {
        ops,
        live: Arc::clone(live),
        immediate,
        delayed,
        stop_tags,
    })))
}

#[async_trait::async_trait]
impl<O: SwapOps> PreparedReload for PreparedSwap<O> {
    fn commit(self: Box<Self>) -> Option<PostCommitTask> {
        let mut live = self.live.lock();
        let (mut to_stop, mut keep) = (Vec::new(), Vec::with_capacity(live.entries.len()));
        for item in live.entries.drain(..) {
            if self.stop_tags.iter().any(|t| t == O::tag(O::cfg(&item))) {
                to_stop.push(item);
            } else {
                keep.push(item);
            }
        }
        let replaced = self
            .ops
            .after_sync(&mut live, &self.immediate, &self.stop_tags);
        keep.extend(self.immediate);
        live.entries = keep;
        self.ops.on_sync_done(&mut live);
        let done_now = to_stop.is_empty() && self.delayed.is_empty();
        if done_now {
            live.degraded = false;
        }
        drop(live);
        self.ops.after_unlock();
        if done_now {
            return None;
        }
        let (ops, live, delayed) = (self.ops, self.live, self.delayed);
        Some(Box::pin(async move {
            let mut old_cfgs = Vec::with_capacity(to_stop.len());
            for old in to_stop {
                let cfg = O::cfg(&old).clone();
                let tag = O::tag(&cfg).to_owned();
                ops.close_entry(old, true).await;
                ops.after_close_old(&live.lock(), &tag, &replaced);
                old_cfgs.push((tag, cfg));
            }
            let mut report = PostCommitReport::default();
            let mut failed = Vec::new();
            for new_cfg in delayed {
                let tag = O::tag(&new_cfg).to_owned();
                match retry_addr_in_use(|| ops.start(new_cfg.clone(), false)).await {
                    Ok(entry) => ops.on_delayed_up(&live, entry),
                    Err(err) => {
                        live.lock().degraded = true;
                        report.degradations.push((
                            O::DEGRADED_CODE,
                            format!("{} '{tag}' failed to rebind: {}", O::KIND, safe_err(&err)),
                        ));
                        failed.push(new_cfg);
                    }
                }
            }
            if failed.is_empty() {
                live.lock().degraded = false;
                return report;
            }
            let mut active: Vec<O::Cfg> = live
                .lock()
                .entries
                .iter()
                .map(|r| O::cfg(r).clone())
                .collect();
            for f in failed {
                let tag = O::tag(&f);
                let Some(pos) = old_cfgs
                    .iter()
                    .position(|(t, _)| t == tag)
                    .or_else(|| old_cfgs.iter().position(|(_, old)| O::overlaps(&f, old)))
                else {
                    continue;
                };
                let old_cfg = old_cfgs.swap_remove(pos).1;
                let old_tag = O::tag(&old_cfg).to_owned();
                if active
                    .iter()
                    .any(|a| O::tag(a) == old_tag || O::overlaps(&old_cfg, a))
                {
                    tracing::warn!(target_tag = %old_tag, kind = O::KIND, "skipping restore due to overlapping active bind");
                    continue;
                }
                match retry_addr_in_use(|| ops.start(old_cfg.clone(), false)).await {
                    Ok(restored) => {
                        active.push(old_cfg);
                        ops.on_delayed_up(&live, restored);
                    }
                    Err(err) => {
                        tracing::warn!(target_tag = %old_tag, kind = O::KIND, error = %safe_err(&err), "failed to restore previous listener");
                    }
                }
            }
            report
        }))
    }
    async fn rollback(self: Box<Self>) {
        for entry in self.immediate.into_iter().rev() {
            self.ops.close_entry(entry, false).await;
        }
    }
}

type RunningInbound = (InboundCfg, honk_inbound::InboundEntry);

#[derive(Clone)]
struct InboundOps(Arc<dyn honk_inbound::InboundRouter>);

#[async_trait::async_trait]
impl SwapOps for InboundOps {
    type Cfg = InboundCfg;
    type Entry = RunningInbound;
    const KIND: &'static str = "inbound";
    const DEGRADED_CODE: &'static str = "inbound_reload_degraded";
    fn tag(cfg: &InboundCfg) -> &str {
        cfg.tag()
    }
    fn cfg(entry: &RunningInbound) -> &InboundCfg {
        &entry.0
    }
    fn overlaps(a: &InboundCfg, b: &InboundCfg) -> bool {
        inbound_binds_overlap(a, b)
    }
    fn prevalidate(cfg: &InboundCfg) -> anyhow::Result<()> {
        honk_inbound::prevalidate(cfg)
    }
    async fn start(&self, config: InboundCfg, immediate: bool) -> anyhow::Result<RunningInbound> {
        let entry = if immediate {
            honk_inbound::InboundEntry::start_one_unreported(&config, Arc::clone(&self.0)).await?
        } else {
            honk_inbound::InboundEntry::start_one(&config, Arc::clone(&self.0)).await?
        };
        Ok((config, entry))
    }
    async fn close_entry(&self, running: RunningInbound, phase4: bool) {
        let tag = running.0.tag().to_owned();
        running.1.close().await;
        if phase4 {
            self.0.inbound_stopped(&tag);
        }
    }
    fn after_sync(
        &self,
        _live: &mut LiveSet<RunningInbound>,
        immediate: &[RunningInbound],
        stop_tags: &[String],
    ) -> Vec<String> {
        let mut replaced = Vec::new();
        for r in immediate {
            if stop_tags.iter().any(|t| t == r.0.tag()) {
                replaced.push(r.0.tag().to_owned());
            } else {
                r.1.report_started(&self.0);
            }
        }
        replaced
    }
    fn after_close_old(&self, live: &LiveSet<RunningInbound>, tag: &str, replaced: &[String]) {
        if replaced.iter().any(|t| t == tag)
            && let Some(r) = live.entries.iter().find(|r| r.0.tag() == tag)
        {
            r.1.report_started(&self.0);
        }
    }
}

/// [`Lifecycle`] and [`Reloadable`] adapter hosting socket/TUN listeners and the
/// optional singleton eBPF datapath inbound handle.
pub struct InboundComponent {
    inbounds: Vec<InboundCfg>,
    certificate_providers: Vec<honk_config::experimental::CertificateProviderConfig>,
    router: Arc<dyn honk_inbound::InboundRouter>,
    ebpf_factory: Option<Arc<dyn InboundFactory>>,
    ebpf_configured: Option<honk_config::inbound::EbpfInboundConfig>,
    ebpf_live: parking_lot::Mutex<Option<Arc<dyn InboundHandle>>>,
    live: Arc<parking_lot::Mutex<LiveSet<RunningInbound>>>,
}

impl InboundComponent {
    pub fn new(inbounds: Vec<InboundCfg>, router: Arc<dyn honk_inbound::InboundRouter>) -> Self {
        let ebpf_configured = inbounds.iter().find_map(InboundCfg::as_ebpf).cloned();
        Self {
            inbounds,
            certificate_providers: Vec::new(),
            router,
            ebpf_factory: None,
            ebpf_configured,
            ebpf_live: parking_lot::Mutex::new(None),
            live: Arc::default(),
        }
    }
    pub fn with_certificate_providers(
        mut self,
        providers: Vec<honk_config::experimental::CertificateProviderConfig>,
    ) -> Self {
        self.certificate_providers = providers;
        self
    }
    pub fn with_ebpf_factory(mut self, factory: Option<Arc<dyn InboundFactory>>) -> Self {
        self.ebpf_factory = factory;
        self
    }
    /// Drain the singleton eBPF inbound handle before reverse `close()`,
    /// without holding `ebpf_live`'s lock across `.await`.
    pub async fn pre_close_drain(&self, fatal: bool) -> anyhow::Result<()> {
        let handle = self.ebpf_live.lock().clone();
        if let Some(handle) = handle {
            handle.pre_close_drain(fatal).await?;
        }
        Ok(())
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
                let mut ebpf_count = 0usize;
                for cfg in &resolved {
                    if cfg.kind() == honk_config::inbound::InboundType::Ebpf {
                        ebpf_count += 1;
                        cfg.validate().map_err(anyhow::Error::msg)?;
                    } else {
                        honk_inbound::prevalidate(cfg)?;
                    }
                }
                anyhow::ensure!(
                    ebpf_count <= 1,
                    "duplicate-ebpf-inbound: at most one ebpf inbound is allowed"
                );
                if ebpf_count == 1 && self.ebpf_factory.is_none() {
                    anyhow::bail!("eBPF inbound is not included in this build");
                }
                Ok(())
            }
            StartStage::Start => {
                let resolved = resolve_inbound_certificate_providers(
                    &self.inbounds,
                    &self.certificate_providers,
                )?;
                // Prepare singleton eBPF inbound first (or userspace_only control fallback on gateway).
                let ebpf_cfg = resolved
                    .iter()
                    .find(|i| i.kind() == honk_config::inbound::InboundType::Ebpf);
                let prepared_ebpf = if let Some(cfg) = ebpf_cfg {
                    let factory = self.ebpf_factory.as_ref().ok_or_else(|| {
                        anyhow::anyhow!("eBPF inbound is not included in this build")
                    })?;
                    Some(factory.create_and_prepare(cfg, &self.router).await?)
                } else if let Some(factory) = self.ebpf_factory.as_ref() {
                    factory.prepare_control_fallback(&self.router).await?
                } else {
                    None
                };
                if let Some(handle) = prepared_ebpf {
                    *self.ebpf_live.lock() = Some(handle);
                }
                let ops = InboundOps(Arc::clone(&self.router));
                let userspace_inbounds: Vec<_> = resolved
                    .into_iter()
                    .filter(|i| i.kind() != honk_config::inbound::InboundType::Ebpf)
                    .collect();
                let mut started = Vec::with_capacity(userspace_inbounds.len());
                for cfg in userspace_inbounds {
                    match ops.start(cfg, false).await {
                        Ok(entry) => started.push(entry),
                        Err(err) => {
                            for prev in started.into_iter().rev() {
                                ops.close_entry(prev, true).await;
                            }
                            return Err(err);
                        }
                    }
                }
                self.live.lock().entries = started;
                Ok(())
            }
            StartStage::PostStart => Ok(()),
            StartStage::Started => {
                let handle = self.ebpf_live.lock().clone();
                if let Some(handle) = handle {
                    handle.open(&self.router).await?;
                }
                Ok(())
            }
        }
    }
    async fn close(&self) -> anyhow::Result<()> {
        let ops = InboundOps(Arc::clone(&self.router));
        let entries = std::mem::take(&mut self.live.lock().entries);
        for r in entries.into_iter().rev() {
            ops.close_entry(r, true).await;
        }
        let ebpf = self.ebpf_live.lock().take();
        if let Some(handle) = ebpf {
            handle.close().await?;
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
        let next_ebpfs: Vec<_> = next_inbounds
            .iter()
            .filter_map(InboundCfg::as_ebpf)
            .collect();
        anyhow::ensure!(
            next_ebpfs.len() <= 1,
            "duplicate-ebpf-inbound: at most one ebpf inbound is allowed"
        );
        let ebpf_changed = match (self.ebpf_configured.as_ref(), next_ebpfs.first().copied()) {
            (None, None) => false,
            (Some(old), Some(new)) => !old.structural_eq(new),
            _ => true,
        };
        anyhow::ensure!(
            !ebpf_changed,
            "changing inbounds.ebpf requires restarting honk"
        );
        let next_userspace: Vec<_> = next_inbounds
            .into_iter()
            .filter(|i| i.kind() != honk_config::inbound::InboundType::Ebpf)
            .collect();
        let next_tuns: Vec<_> = next_userspace
            .iter()
            .filter_map(InboundCfg::as_tun)
            .collect();
        anyhow::ensure!(
            self.live
                .lock()
                .entries
                .iter()
                .filter_map(|r| r.0.as_tun())
                .eq(next_tuns),
            "changing inbounds.tun requires restarting honk"
        );
        prepare_swap(
            InboundOps(Arc::clone(&self.router)),
            &self.live,
            &next_userspace,
        )
        .await
    }
}

type RunningEndpoint = (EndpointCfg, Arc<dyn honk_endpoint::Endpoint>);

fn publish_endpoint_manager(
    manager: &EndpointMgrLock,
    live_entries: &[RunningEndpoint],
) -> Option<Arc<honk_endpoint::EndpointManager>> {
    let current = Arc::clone(&manager.read());
    let mut mgr = honk_endpoint::EndpointManager::new();
    let built = (|| -> anyhow::Result<_> {
        for tag in current.tags() {
            if let Some(ep) = current.get(tag)
                && ep.kind() == honk_config::endpoint::EndpointType::Tailscale
            {
                mgr.register(ep)?;
            }
        }
        for r in live_entries {
            mgr.register(Arc::clone(&r.1))?;
        }
        Ok(Arc::new(mgr))
    })();
    match built {
        Ok(next) => {
            *manager.write() = Arc::clone(&next);
            Some(next)
        }
        Err(err) => {
            tracing::warn!(error = %safe_err(&err), "failed to rebuild EndpointManager");
            None
        }
    }
}

#[derive(Clone)]
struct EndpointOps {
    manager: EndpointMgrLock,
    router: Arc<dyn honk_inbound::InboundRouter>,
    on_updated: Option<EndpointUpdateHook>,
    sync_published: Arc<parking_lot::Mutex<Option<Arc<honk_endpoint::EndpointManager>>>>,
}

#[async_trait::async_trait]
impl SwapOps for EndpointOps {
    type Cfg = EndpointCfg;
    type Entry = RunningEndpoint;
    const KIND: &'static str = "endpoint";
    const DEGRADED_CODE: &'static str = "endpoint_reload_degraded";
    fn tag(cfg: &EndpointCfg) -> &str {
        cfg.tag()
    }
    fn cfg(entry: &RunningEndpoint) -> &EndpointCfg {
        &entry.0
    }
    fn overlaps(a: &EndpointCfg, b: &EndpointCfg) -> bool {
        endpoint_binds_overlap(a, b)
    }
    fn prevalidate(cfg: &EndpointCfg) -> anyhow::Result<()> {
        honk_endpoint::prevalidate(cfg)
    }
    #[cfg_attr(
        not(any(feature = "wireguard", feature = "tailscale")),
        allow(unreachable_code)
    )]
    async fn start(
        &self,
        config: EndpointCfg,
        _immediate: bool,
    ) -> anyhow::Result<RunningEndpoint> {
        let endpoint: Arc<dyn honk_endpoint::Endpoint> = match &config {
            #[cfg(feature = "wireguard")]
            EndpointCfg::WireGuard(wg) => {
                Arc::new(honk_endpoint::WireGuardEndpoint::new(wg.clone()))
            }
            #[cfg(not(feature = "wireguard"))]
            EndpointCfg::WireGuard(_) => {
                anyhow::bail!(
                    "wireguard is not included in this build, rebuild with --features wireguard"
                );
            }
            #[cfg(feature = "wireguard")]
            EndpointCfg::Masque(mq) => Arc::new(honk_endpoint::MasqueEndpoint::new(mq.clone())),
            #[cfg(not(feature = "wireguard"))]
            EndpointCfg::Masque(mq) => {
                anyhow::bail!(
                    "endpoint '{}' (masque) needs the 'wireguard' feature (shared netstack/Noise engine), rebuild with --features wireguard",
                    mq.tag
                );
            }
            #[cfg(feature = "tailscale")]
            EndpointCfg::Tailscale(ts) => {
                Arc::new(honk_endpoint::TailscaleEndpoint::new((**ts).clone()))
            }
            #[cfg(not(feature = "tailscale"))]
            EndpointCfg::Tailscale(_) => {
                anyhow::bail!(
                    "tailscale is not included in this build, rebuild with --features tailscale"
                );
            }
        };
        for stage in StartStage::ALL {
            if let Err(err) = endpoint.start(stage, Arc::clone(&self.router)).await {
                let _ = endpoint.close().await;
                return Err(err);
            }
        }
        Ok((config, endpoint))
    }
    async fn close_entry(&self, running: RunningEndpoint, phase4: bool) {
        if let Err(err) = running.1.close().await
            && phase4
        {
            tracing::warn!(endpoint = %running.0.tag(), error = %safe_err(&err), "endpoint close error during reload");
        }
    }
    fn on_sync_done(&self, live: &mut LiveSet<RunningEndpoint>) {
        *self.sync_published.lock() = publish_endpoint_manager(&self.manager, &live.entries);
    }
    fn after_unlock(&self) {
        if let (Some(next), Some(hook)) =
            (self.sync_published.lock().take(), self.on_updated.as_ref())
        {
            hook(&next);
        }
    }
    fn on_delayed_up(
        &self,
        live: &parking_lot::Mutex<LiveSet<RunningEndpoint>>,
        entry: RunningEndpoint,
    ) {
        let published = {
            let mut g = live.lock();
            g.entries.push(entry);
            publish_endpoint_manager(&self.manager, &g.entries)
        };
        if let (Some(next), Some(hook)) = (published, self.on_updated.as_ref()) {
            hook(&next);
        }
    }
}

/// [`Lifecycle`] and [`Reloadable`] adapter hosting `honk_endpoint::EndpointManager`.
pub struct EndpointComponent {
    manager: EndpointMgrLock,
    live: Arc<parking_lot::Mutex<LiveSet<RunningEndpoint>>>,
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
        manager: EndpointMgrLock,
        router: Arc<dyn honk_inbound::InboundRouter>,
    ) -> Self {
        Self {
            manager,
            live: Arc::default(),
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
            if let Some(endpoint) = mgr.get(tag)
                && endpoint.kind() != honk_config::endpoint::EndpointType::Tailscale
                && let Some(config) = endpoint.config()
            {
                live.entries.push((config, endpoint));
            }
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
        let ops = EndpointOps {
            manager: Arc::clone(&self.manager),
            router: Arc::clone(&self.router),
            on_updated: self.on_updated.clone(),
            sync_published: Arc::default(),
        };
        prepare_swap(ops, &self.live, &next_non_ts).await
    }
}
