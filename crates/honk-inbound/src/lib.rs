//! `honk-inbound`: Multi-protocol proxy server listeners built on the same
//! BoringSSL 5.2 + `quinn` stack as `honk-outbound`.

mod anytls;
mod auto_redirect;
#[cfg(feature = "cloudflared")]
mod cloudflared;
mod direct;
#[cfg(feature = "quic")]
mod h3_stop;
#[cfg(feature = "quic")]
mod hysteria2;
mod mixed;
mod mux;
mod naive;
mod proxy_protocol;
#[cfg(feature = "reality")]
mod reality;
#[cfg(not(feature = "reality"))]
mod reality {
    use std::io;
    use tokio::net::TcpStream;

    pub(crate) use crate::relay::PrependStream;

    const REALITY_DISABLED_MSG: &str =
        "reality is not included in this build, rebuild with --features reality";

    #[derive(Clone)]
    pub(crate) struct RealityServerConfig;

    impl RealityServerConfig {
        pub(crate) fn new(
            _dest: String,
            _private_key_raw: &str,
            _short_id_hexes: &[String],
            _server_names: Vec<String>,
        ) -> anyhow::Result<Self> {
            anyhow::bail!("{REALITY_DISABLED_MSG}")
        }

        pub(crate) fn with_max_time_diff_secs(self, _secs: i64) -> Self {
            self
        }
    }

    #[allow(dead_code)]
    pub(crate) enum RealityAcceptResult {
        Authenticated(honk_transport::tls::FastTlsStream<TcpStream>),
        FallbackHandled,
    }

    pub(crate) async fn accept(
        _stream: TcpStream,
        _cfg: &RealityServerConfig,
    ) -> io::Result<RealityAcceptResult> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            REALITY_DISABLED_MSG,
        ))
    }
}
mod redirect;
mod relay;
mod shadow_tls;
mod snell;
mod socks_addr;
#[cfg(target_os = "linux")]
mod splice;
mod ss;
mod ss2022;
pub mod ss_managed;
mod tls;
mod tproxy;
mod transport;
mod trojan;
mod trusttunnel;
#[cfg(feature = "quic")]
mod trusttunnel_h3;
#[cfg(feature = "tsubasa")]
mod tsubasa;
#[cfg(feature = "quic")]
mod tuic;
pub mod tun;
mod udp_sessions;
mod uot;
mod vless;
mod vmess;
#[cfg(feature = "quic")]
mod xhttp_h3;
mod xhttp_session;

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use honk_adapter::normalize_ip;
pub use honk_adapter::{
    BridgeGrant, BridgeVia, InboundMeta, InboundRouter, InboundStatus, TargetAddr,
};
use honk_config::inbound::InboundConfig;
use parking_lot::Mutex;
pub use relay::relay_bidirectional;
pub(crate) use relay::send_sniffed;
pub(crate) use relay::{HeadBuf, copy_one_way_adaptive, relay_bidirectional_with_reply_prefix};
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore};
use tokio::task::{AbortHandle, JoinHandle};
use tokio_util::task::TaskTracker;
use tracing::{info, warn};

/// Default handshake timeout applied to inbound TLS/protocol handshakes.
#[allow(dead_code)]
pub(crate) const DEFAULT_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// Default idle timeout for unauthenticated REALITY fallback splice tunnels.
#[allow(dead_code)]
pub(crate) const FALLBACK_SPLICE_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// Default maximum concurrent inbound connections per listener.
#[allow(dead_code)]
pub(crate) const DEFAULT_MAX_INBOUND_CONNS: usize = 4096;
/// Default maximum concurrent inbound connections from a single source IP.
#[allow(dead_code)]
pub(crate) const DEFAULT_MAX_CONNS_PER_IP: usize = 256;

/// Trigger half of [`InboundShutdown`].
#[derive(Debug)]
pub(crate) struct InboundShutdownTx {
    triggered: Arc<AtomicBool>,
    notify: Arc<Notify>,
}

impl InboundShutdownTx {
    #[allow(dead_code)]
    pub(crate) fn trigger(&self) {
        if !self.triggered.swap(true, Ordering::Release) {
            self.notify.notify_waiters();
        }
    }
}

/// Shared shutdown signal broadcast to inbound listeners and their active
/// connection tasks when [`InboundServer::shutdown`] or [`Drop`] runs.
///
/// Backed by an `AtomicBool` + `tokio::sync::Notify` instead of `watch::channel`
/// so hot accept and per-packet UDP loops can check [`Self::is_triggered`]
/// lock-free and pin [`Self::wait`] once outside the loop without contending on
/// a shared `RwLock` or registering/unlinking waiters per packet.
#[derive(Clone, Debug)]
pub(crate) struct InboundShutdown {
    triggered: Arc<AtomicBool>,
    notify: Arc<Notify>,
}

impl InboundShutdown {
    #[allow(dead_code)]
    pub(crate) fn new_pair() -> (InboundShutdownTx, Self) {
        let triggered = Arc::new(AtomicBool::new(false));
        let notify = Arc::new(Notify::new());
        (
            InboundShutdownTx {
                triggered: Arc::clone(&triggered),
                notify: Arc::clone(&notify),
            },
            Self { triggered, notify },
        )
    }

    #[allow(dead_code)]
    pub(crate) fn is_triggered(&self) -> bool {
        self.triggered.load(Ordering::Acquire)
    }

    /// Shared-reference cancellation future suitable for pinning once outside a
    /// hot loop (`let cancelled = shutdown.wait(); tokio::pin!(cancelled);`).
    #[allow(dead_code)]
    pub(crate) async fn wait(&self) {
        if self.triggered.load(Ordering::Acquire) {
            return;
        }
        let notified = self.notify.notified();
        tokio::pin!(notified);
        // Register the waiter before re-checking `triggered` so a concurrent
        // `trigger()` cannot slip between the check and registration.
        notified.as_mut().enable();
        if self.triggered.load(Ordering::Acquire) {
            return;
        }
        notified.await;
    }

    #[allow(dead_code)]
    pub(crate) async fn cancelled(&mut self) {
        self.wait().await;
    }
}

/// Global + per-source-IP inbound connection concurrency limiter with RAII release.
#[derive(Clone)]
#[allow(dead_code)]
pub(crate) struct InboundConnLimiter {
    global: Arc<Semaphore>,
    per_ip: Arc<Mutex<HashMap<IpAddr, usize>>>,
    max_per_ip: usize,
}

/// RAII connection permit returned by [`InboundConnLimiter::try_acquire`].
#[allow(dead_code)]
pub(crate) struct ConnPermit {
    _global: OwnedSemaphorePermit,
    per_ip: Arc<Mutex<HashMap<IpAddr, usize>>>,
    ip: IpAddr,
}

impl Drop for ConnPermit {
    fn drop(&mut self) {
        let mut map = self.per_ip.lock();
        if let Some(count) = map.get_mut(&self.ip) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                map.remove(&self.ip);
            }
        }
    }
}

#[allow(dead_code)]
impl InboundConnLimiter {
    pub(crate) fn new(max_total: usize, max_per_ip: usize) -> Self {
        Self {
            global: Arc::new(Semaphore::new(max_total)),
            per_ip: Arc::new(Mutex::new(HashMap::new())),
            max_per_ip,
        }
    }

    pub(crate) fn default_limits() -> Self {
        Self::new(DEFAULT_MAX_INBOUND_CONNS, DEFAULT_MAX_CONNS_PER_IP)
    }

    pub(crate) fn try_acquire(&self, ip: IpAddr) -> Option<ConnPermit> {
        if self.max_per_ip == 0 {
            return None;
        }
        let global = Arc::clone(&self.global).try_acquire_owned().ok()?;
        let ip = normalize_ip(ip);
        let mut map = self.per_ip.lock();
        let count = map.entry(ip).or_insert(0);
        if *count >= self.max_per_ip {
            return None;
        }
        *count += 1;
        Some(ConnPermit {
            _global: global,
            per_ip: Arc::clone(&self.per_ip),
            ip,
        })
    }
}

fn is_transient_accept_error(err: &io::Error) -> bool {
    if matches!(
        err.kind(),
        io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::Interrupted
            | io::ErrorKind::WouldBlock
    ) {
        return true;
    }
    #[cfg(unix)]
    if let Some(code) = err.raw_os_error() {
        return matches!(
            code,
            libc::EMFILE
                | libc::ENFILE
                | libc::ENOBUFS
                | libc::ENOMEM
                | libc::ECONNABORTED
                | libc::EPROTO
        );
    }
    #[cfg(windows)]
    if let Some(code) = err.raw_os_error() {
        // WSAEMFILE (10024), WSAENOBUFS (10055)
        return matches!(code, 10024 | 10055);
    }
    false
}

/// Accepts a TCP connection with exponential backoff (5ms..500ms) on transient
/// resource/handshake errors (`EMFILE`/`ENFILE`/`ECONNABORTED`, etc.) so an
/// accept loop never spins at 100% CPU under FD exhaustion.
#[allow(dead_code)]
pub(crate) async fn accept_with_backoff(
    listener: &tokio::net::TcpListener,
) -> io::Result<(tokio::net::TcpStream, SocketAddr)> {
    const INITIAL_BACKOFF: Duration = Duration::from_millis(5);
    const MAX_BACKOFF: Duration = Duration::from_millis(500);
    let mut backoff = INITIAL_BACKOFF;
    loop {
        match listener.accept().await {
            Ok(pair) => return Ok(pair),
            Err(err) if is_transient_accept_error(&err) => {
                warn!(
                    error = %err,
                    backoff_ms = backoff.as_millis() as u64,
                    "transient TCP accept error; backing off"
                );
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(MAX_BACKOFF);
            }
            Err(err) => return Err(err),
        }
    }
}

/// How long closing waits for a non-TUN inbound's tracked tasks and QUIC endpoints to drain.
const ENTRY_DRAIN_LIMIT: Duration = Duration::from_secs(2);
/// How long closing waits for the TUNs to give their devices and routes back; less than the 10 s
/// the runtime allows for closing the inbounds, so that this says what hung.
const TUN_CLOSE_LIMIT: Duration = Duration::from_secs(8);

/// Validates an [`InboundConfig`] without binding any sockets (Phase-1 reload pre-check).
pub fn prevalidate(cfg: &InboundConfig) -> anyhow::Result<()> {
    cfg.validate().map_err(anyhow::Error::msg)?;
    if matches!(cfg, InboundConfig::Ebpf(_)) {
        return Ok(());
    }
    if matches!(cfg, InboundConfig::Tun(_)) {
        return Ok(());
    }
    let _ = cfg.listen_addr().map_err(anyhow::Error::msg)?;
    let netns = cfg.netns();
    anyhow::ensure!(
        netns.is_none() || cfg!(any(target_os = "linux", target_os = "android")),
        "inbound '{}': netns is only supported on Linux",
        cfg.tag()
    );
    match cfg {
        InboundConfig::Ss(c) => {
            if let Some(cipher) = c.method.as_deref().and_then(ss2022::Ss2022Cipher::parse) {
                ss2022::prevalidate(c, cipher)?;
            } else {
                ss::prevalidate(c)?;
            }
        }
        InboundConfig::Vless(c) => {
            let _ = tls::ServerTlsAcceptor::from_tls_config(c.tls.as_ref(), "vless")?;
            let _ = transport::ServerTransport::from_config(c.transport.as_ref())?;
            let _ = proxy_protocol::ProxyProtocol::new(&c.proxy_protocol_trusted)?;
        }
        InboundConfig::Vmess(c) => {
            let _ = tls::ServerTlsAcceptor::from_tls_config(c.tls.as_ref(), "vmess")?;
            let _ = transport::ServerTransport::from_config(c.transport.as_ref())?;
            let _ = proxy_protocol::ProxyProtocol::new(&c.proxy_protocol_trusted)?;
        }
        #[cfg(feature = "quic")]
        InboundConfig::Hysteria2(c) => {
            hysteria2::prevalidate(c)?;
        }
        #[cfg(not(feature = "quic"))]
        InboundConfig::Hysteria2(_) => {
            anyhow::bail!("quic is not included in this build, rebuild with --features quic");
        }
        InboundConfig::Trojan(c) => {
            let _ = tls::ServerTlsAcceptor::from_tls_config(c.tls.as_ref(), "trojan")?;
            let _ = transport::ServerTransport::from_config(c.transport.as_ref())?;
            let _ = proxy_protocol::ProxyProtocol::new(&c.proxy_protocol_trusted)?;
        }
        InboundConfig::AnyTls(c) => {
            let _ = tls::ServerTlsAcceptor::from_tls_config(c.tls.as_ref(), "anytls")?;
            let _ = proxy_protocol::ProxyProtocol::new(&c.proxy_protocol_trusted)?;
        }
        #[cfg(feature = "quic")]
        InboundConfig::Tuic(c) => {
            tuic::prevalidate(c)?;
        }
        #[cfg(not(feature = "quic"))]
        InboundConfig::Tuic(_) => {
            anyhow::bail!("quic is not included in this build, rebuild with --features quic");
        }
        InboundConfig::Naive(c) => {
            let _ = tls::ServerTlsAcceptor::from_tls_config(c.tls.as_ref(), "naive")?;
        }
        InboundConfig::TrustTunnel(c) => {
            let _ = tls::ServerTlsAcceptor::from_tls_config(c.tls.as_ref(), "trusttunnel")?;
            if c.http3 {
                #[cfg(feature = "quic")]
                {
                    let h3_tls = c.tls.clone().map(|mut t| {
                        t.alpn = vec!["h3".to_owned()];
                        t
                    });
                    let _ =
                        tls::build_quic_server_config(h3_tls.as_ref(), "trusttunnel", &[b"h3"])?;
                }
                #[cfg(not(feature = "quic"))]
                anyhow::bail!("quic is not included in this build, rebuild with --features quic");
            }
        }
        InboundConfig::Snell(c) => {
            snell::prevalidate(c)?;
        }
        #[cfg(feature = "tsubasa")]
        InboundConfig::Tsubasa(c) => {
            tsubasa::prevalidate(c)?;
        }
        #[cfg(not(feature = "tsubasa"))]
        InboundConfig::Tsubasa(_) => {
            anyhow::bail!("tsubasa is not included in this build, rebuild with --features tsubasa");
        }
        InboundConfig::ShadowTls(_) => {}
        InboundConfig::TProxy(_) => {
            anyhow::ensure!(
                cfg!(target_os = "linux"),
                "tproxy inbound is only supported on Linux"
            );
        }
        InboundConfig::Mixed(_)
        | InboundConfig::Socks(_)
        | InboundConfig::Http(_)
        | InboundConfig::Redirect(_)
        | InboundConfig::Direct(_) => {}
        #[cfg(feature = "cloudflared")]
        InboundConfig::Cloudflared(_) => {}
        #[cfg(not(feature = "cloudflared"))]
        InboundConfig::Cloudflared(_) => {
            anyhow::bail!(
                "cloudflared is not included in this build, rebuild with --features cloudflared"
            );
        }
        InboundConfig::Tun(_) | InboundConfig::Ebpf(_) => {
            unreachable!("handled before listen_addr")
        }
    }
    Ok(())
}

/// Handle for one running inbound listener (or TUN) supporting independent
/// deterministic socket drain and shutdown without disrupting sibling listeners.
pub struct InboundEntry {
    tag: String,
    kind: &'static str,
    listen: Option<SocketAddr>,
    tasks: Vec<JoinHandle<()>>,
    tracker: TaskTracker,
    endpoints: Vec<quinn::Endpoint>,
    shutdown_tx: InboundShutdownTx,
    is_tun: bool,
}

impl InboundEntry {
    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn listen(&self) -> Option<SocketAddr> {
        self.listen
    }

    pub fn report_started(&self, router: &Arc<dyn InboundRouter>) {
        if self.is_tun {
            return;
        }
        let tasks: Vec<_> = self.tasks.iter().map(JoinHandle::abort_handle).collect();
        router.inbound_started(InboundStatus {
            tag: self.tag.clone(),
            kind: self.kind,
            listen: self.listen,
            running: Box::new(move || !tasks.iter().any(AbortHandle::is_finished)),
            tun: None,
        });
    }

    pub async fn start_one(
        cfg: &InboundConfig,
        router: Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Self> {
        let entry = Self::start_one_unreported(cfg, Arc::clone(&router)).await?;
        entry.report_started(&router);
        Ok(entry)
    }

    /// Starts one inbound listener without calling [`InboundRouter::inbound_started`],
    /// allowing Phase-1 reload rollback to close it without leaving ghost router status.
    pub async fn start_one_unreported(
        cfg: &InboundConfig,
        router: Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Self> {
        cfg.validate().map_err(anyhow::Error::msg)?;
        let cfg = cfg.clone();
        if matches!(cfg, InboundConfig::Ebpf(_)) {
            anyhow::bail!(
                "inbound '{}' (ebpf) requires a registered datapath factory",
                cfg.tag()
            );
        }
        let (shutdown_tx, shutdown) = InboundShutdown::new_pair();
        let tracker = TaskTracker::new();
        if let InboundConfig::Tun(tun_cfg) = cfg {
            let tag = tun_cfg.tag.clone();
            let task = tun::spawn(*tun_cfg, router, tracker.clone()).await?;
            return Ok(Self {
                tag,
                kind: "tun",
                listen: None,
                tasks: vec![task],
                tracker,
                endpoints: Vec::new(),
                shutdown_tx,
                is_tun: true,
            });
        }
        let listen = cfg.listen_addr().map_err(anyhow::Error::msg)?;
        let netns: Option<Arc<str>> = cfg.netns().map(Arc::from);
        anyhow::ensure!(
            netns.is_none() || cfg!(any(target_os = "linux", target_os = "android")),
            "inbound '{}': netns is only supported on Linux",
            cfg.tag()
        );
        let tag = cfg.tag().to_owned();
        let kind_str = cfg.kind().as_str();
        info!(
            inbound = %tag,
            kind = kind_str,
            %listen,
            "Starting inbound listener"
        );
        let mut entry = Self {
            tag: tag.clone(),
            kind: kind_str,
            listen: Some(listen),
            tasks: Vec::new(),
            tracker: tracker.clone(),
            endpoints: Vec::new(),
            shutdown_tx,
            is_tun: false,
        };
        let start = async {
            match cfg {
                InboundConfig::Mixed(c) => {
                    entry.tasks.push(
                        mixed::spawn_with_mode(*c, listen, router, mixed::ProtocolMode::Mixed)
                            .await?,
                    );
                }
                InboundConfig::Socks(c) => {
                    entry.tasks.push(
                        mixed::spawn_with_mode(*c, listen, router, mixed::ProtocolMode::SocksOnly)
                            .await?,
                    );
                }
                InboundConfig::Http(c) => {
                    entry.tasks.push(
                        mixed::spawn_with_mode(*c, listen, router, mixed::ProtocolMode::HttpOnly)
                            .await?,
                    );
                }
                InboundConfig::Ss(c) => {
                    if let Some(cipher) = c.method.as_deref().and_then(ss2022::Ss2022Cipher::parse)
                    {
                        entry.tasks.extend(
                            ss2022::spawn(*c, listen, cipher, router, tracker, shutdown).await?,
                        );
                    } else {
                        entry
                            .tasks
                            .extend(ss::spawn(*c, listen, router, tracker, shutdown).await?);
                    }
                }
                InboundConfig::Vless(c) => {
                    let (tasks, endpoint) =
                        vless::spawn(*c, listen, router, tracker, shutdown).await?;
                    entry.tasks.extend(tasks);
                    if let Some(ep) = endpoint {
                        entry.endpoints.push(ep);
                    }
                }
                InboundConfig::Vmess(c) => {
                    entry.tasks.push(vmess::spawn(*c, listen, router).await?);
                }
                #[cfg(feature = "quic")]
                InboundConfig::Hysteria2(c) => {
                    let (task, endpoint) =
                        hysteria2::spawn(*c, listen, router, tracker, shutdown).await?;
                    entry.tasks.push(task);
                    entry.endpoints.push(endpoint);
                }
                #[cfg(not(feature = "quic"))]
                InboundConfig::Hysteria2(_) => {
                    anyhow::bail!(
                        "quic is not included in this build, rebuild with --features quic"
                    );
                }
                InboundConfig::Trojan(c) => {
                    entry.tasks.push(trojan::spawn(*c, listen, router).await?);
                }
                InboundConfig::AnyTls(c) => {
                    entry.tasks.push(anytls::spawn(*c, listen, router).await?);
                }
                #[cfg(feature = "quic")]
                InboundConfig::Tuic(c) => {
                    let (task, endpoint) =
                        tuic::spawn(*c, listen, router, tracker, shutdown).await?;
                    entry.tasks.push(task);
                    entry.endpoints.push(endpoint);
                }
                #[cfg(not(feature = "quic"))]
                InboundConfig::Tuic(_) => {
                    anyhow::bail!(
                        "quic is not included in this build, rebuild with --features quic"
                    );
                }
                InboundConfig::Naive(c) => {
                    entry
                        .tasks
                        .push(naive::spawn(*c, listen, router, shutdown).await?);
                }
                InboundConfig::TrustTunnel(c) => {
                    let (tasks, endpoint) =
                        trusttunnel::spawn(*c, listen, router, tracker, shutdown).await?;
                    entry.tasks.extend(tasks);
                    if let Some(ep) = endpoint {
                        entry.endpoints.push(ep);
                    }
                }
                InboundConfig::Snell(c) => {
                    entry
                        .tasks
                        .push(snell::spawn(*c, listen, router, tracker, shutdown).await?);
                }
                #[cfg(feature = "tsubasa")]
                InboundConfig::Tsubasa(c) => {
                    entry
                        .tasks
                        .push(tsubasa::spawn(*c, listen, router, tracker, shutdown).await?);
                }
                #[cfg(not(feature = "tsubasa"))]
                InboundConfig::Tsubasa(_) => {
                    anyhow::bail!(
                        "tsubasa is not included in this build, rebuild with --features tsubasa"
                    );
                }
                InboundConfig::ShadowTls(c) => {
                    entry.tasks.push(shadow_tls::spawn(*c, listen).await?);
                }
                InboundConfig::Tun(_) | InboundConfig::Ebpf(_) => {
                    unreachable!("handled before listen_addr")
                }
                InboundConfig::Redirect(c) => {
                    entry
                        .tasks
                        .push(redirect::spawn(c, listen, router, shutdown).await?);
                }
                InboundConfig::TProxy(c) => {
                    entry
                        .tasks
                        .extend(tproxy::spawn(c, listen, router, tracker, shutdown).await?);
                }
                InboundConfig::Direct(c) => {
                    entry
                        .tasks
                        .extend(direct::spawn(c, listen, router, tracker, shutdown).await?);
                }
                #[cfg(feature = "cloudflared")]
                InboundConfig::Cloudflared(c) => {
                    entry
                        .tasks
                        .push(cloudflared::spawn(c, listen, router).await?);
                }
                #[cfg(not(feature = "cloudflared"))]
                InboundConfig::Cloudflared(_) => {
                    anyhow::bail!(
                        "cloudflared is not included in this build, rebuild with --features cloudflared"
                    );
                }
            }
            anyhow::Ok(())
        };
        if let Err(err) = honk_transport::netns::scope(netns, start).await {
            entry.close().await;
            return Err(err);
        }
        Ok(entry)
    }

    pub fn abort_now(&mut self) {
        self.shutdown_tx.trigger();
        for ep in self.endpoints.drain(..) {
            ep.close(quinn::VarInt::from_u32(0), b"reload");
        }
        for task in self.tasks.drain(..) {
            task.abort();
        }
    }

    /// Stops this listener, closes any QUIC endpoints, and awaits tracked tasks
    /// within the bounded drain limit so overlapping sockets are released cleanly.
    pub async fn close(mut self) {
        self.shutdown_tx.trigger();
        for ep in &self.endpoints {
            ep.close(quinn::VarInt::from_u32(0), b"reload");
        }
        for task in self.tasks.drain(..) {
            task.abort();
            let _ = task.await;
        }
        let endpoints = std::mem::take(&mut self.endpoints);
        let tracker = self.tracker.clone();
        tracker.close();
        let limit = if self.is_tun {
            TUN_CLOSE_LIMIT
        } else {
            ENTRY_DRAIN_LIMIT
        };
        if tokio::time::timeout(limit, async move {
            for ep in &endpoints {
                ep.wait_idle().await;
            }
            tracker.wait().await;
        })
        .await
        .is_err()
        {
            if self.is_tun {
                warn!(inbound = %self.tag, "a TUN inbound did not give its device and routes back in time");
            } else {
                warn!(inbound = %self.tag, "inbound did not finish draining tracked tasks in time");
            }
        }
        if self.is_tun {
            honk_transport::bootstrap::clear_bootstrap_cache();
        }
    }
}

impl Drop for InboundEntry {
    fn drop(&mut self) {
        self.abort_now();
    }
}

/// Manages active inbound server listeners and aborts them cleanly on drop.
pub struct InboundServer {
    entries: Vec<InboundEntry>,
}

impl InboundServer {
    pub async fn start(
        inbounds: &[InboundConfig],
        router: Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Self> {
        let mut server = Self {
            entries: Vec::new(),
        };
        for cfg in inbounds {
            cfg.validate().map_err(anyhow::Error::msg)?;
            match InboundEntry::start_one(cfg, Arc::clone(&router)).await {
                Ok(entry) => server.entries.push(entry),
                Err(err) => {
                    server.close_entries().await;
                    return Err(err);
                }
            }
        }
        Ok(server)
    }

    fn stop_all(&mut self) {
        for entry in &mut self.entries {
            entry.abort_now();
        }
    }

    async fn close_entries(&mut self) {
        for entry in self.entries.drain(..) {
            entry.close().await;
        }
    }

    pub fn shutdown(mut self) {
        self.stop_all();
    }

    /// Stops every listener and returns once their sockets are closed.
    pub async fn close(mut self) {
        self.close_entries().await;
    }
}

impl Drop for InboundServer {
    fn drop(&mut self) {
        self.stop_all();
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) async fn bind_tcp_listener(
    listen: std::net::SocketAddr,
) -> io::Result<tokio::net::TcpListener> {
    honk_transport::netns::bind_tcp(listen).await
}

#[cfg(target_os = "windows")]
pub(crate) async fn bind_tcp_listener(
    listen: std::net::SocketAddr,
) -> io::Result<tokio::net::TcpListener> {
    let domain = if listen.is_ipv6() {
        socket2::Domain::IPV6
    } else {
        socket2::Domain::IPV4
    };
    let sock = socket2::Socket::new(domain, socket2::Type::STREAM, None)?;
    // Set SO_RCVBUF before listen() so accepted loopback sockets inherit a
    // larger TCP receive window during the 3-way handshake, avoiding 64 KiB
    // AFD stalls on single-stream bulk transfers without disabling dynamic send
    // buffering (SO_SNDBUF stays untouched).
    let _ = sock.set_recv_buffer_size(honk_transport::util::WINDOWS_TCP_RECV_BUF);
    sock.set_nonblocking(true)?;
    sock.bind(&listen.into())?;
    sock.listen(1024)?;
    tokio::net::TcpListener::from_std(sock.into())
}

pub(crate) struct TtlReplayFilter<K> {
    ttl: Duration,
    max_entries: usize,
    entries: HashMap<K, std::time::Instant>,
    order: std::collections::VecDeque<(K, std::time::Instant)>,
}

impl<K: Copy + Eq + std::hash::Hash> TtlReplayFilter<K> {
    pub(crate) fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            ttl,
            max_entries: max_entries.max(1),
            entries: HashMap::new(),
            order: std::collections::VecDeque::new(),
        }
    }

    pub(crate) fn check_and_insert(&mut self, key: K, now: std::time::Instant) -> bool {
        while let Some(&(_, inserted_at)) = self.order.front() {
            if now.saturating_duration_since(inserted_at) >= self.ttl {
                if let Some((old_key, old_ts)) = self.order.pop_front()
                    && self.entries.get(&old_key) == Some(&old_ts)
                {
                    self.entries.remove(&old_key);
                }
            } else {
                break;
            }
        }

        if let Some(&inserted_at) = self.entries.get(&key)
            && now.saturating_duration_since(inserted_at) < self.ttl
        {
            return false;
        }

        while self.entries.len() >= self.max_entries {
            let Some((old_key, old_ts)) = self.order.pop_front() else {
                self.entries.clear();
                break;
            };
            if self.entries.get(&old_key) == Some(&old_ts) {
                self.entries.remove(&old_key);
            }
        }

        self.entries.insert(key, now);
        self.order.push_back((key, now));
        true
    }
}

/// A self-signed certificate for `localhost` and its key, as PEM.
#[cfg(test)]
pub(crate) fn test_certificate() -> (String, String) {
    use boring::asn1::Asn1Time;
    use boring::ec::{EcGroup, EcKey};
    use boring::x509::{X509Builder, X509NameBuilder};

    let group = EcGroup::from_curve_name(boring::nid::Nid::X9_62_PRIME256V1).unwrap();
    let key = boring::pkey::PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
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
    cert.sign(&key, boring::hash::MessageDigest::sha256())
        .unwrap();
    (
        String::from_utf8(cert.build().to_pem().unwrap()).unwrap(),
        String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap(),
    )
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    use async_trait::async_trait;
    use honk_adapter::AsyncReadWrite;
    use honk_config::inbound::MixedInboundConfig;
    use tokio::net::TcpListener;

    struct NoopRouter;

    #[async_trait]
    impl InboundRouter for NoopRouter {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn AsyncReadWrite>> {
            Err(io::Error::new(io::ErrorKind::Unsupported, "unused"))
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Arc<dyn honk_adapter::PacketTransport>> {
            Err(io::Error::new(io::ErrorKind::Unsupported, "unused"))
        }
    }

    #[tokio::test]
    async fn start_rolls_back_previous_listeners_on_partial_failure() {
        let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port1 = probe.local_addr().unwrap().port();
        drop(probe);

        let blocker = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port2 = blocker.local_addr().unwrap().port();

        let inbounds = vec![
            InboundConfig::Mixed(Box::new(MixedInboundConfig {
                tag: "m1".to_owned(),
                listen: Some("127.0.0.1".to_owned()),
                listen_port: Some(port1),
                udp: false,
                ..Default::default()
            })),
            InboundConfig::Mixed(Box::new(MixedInboundConfig {
                tag: "m2".to_owned(),
                listen: Some("127.0.0.1".to_owned()),
                listen_port: Some(port2),
                udp: false,
                ..Default::default()
            })),
        ];

        let res = InboundServer::start(&inbounds, Arc::new(NoopRouter)).await;
        assert!(res.is_err(), "second inbound should fail on port conflict");

        let rebound = TcpListener::bind(("127.0.0.1", port1)).await;
        assert!(
            rebound.is_ok(),
            "first listener must be aborted and its port rebound immediately after rollback"
        );
        drop(blocker);
    }

    /// Needs no rights: a listener in the wrong place would start.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn no_inbound_listens_outside_its_missing_namespace() {
        #[cfg_attr(not(feature = "quic"), allow(unused_mut))]
        let mut inbounds = vec![
            serde_json::json!({ "type": "mixed" }),
            serde_json::json!({ "type": "redirect" }),
            serde_json::json!({ "type": "tproxy", "network": ["tcp"] }),
            serde_json::json!({ "type": "tproxy", "network": ["udp"] }),
            serde_json::json!({ "type": "direct", "network": ["tcp"], "override_port": 9 }),
            serde_json::json!({ "type": "direct", "network": ["udp"], "override_port": 9 }),
        ];
        #[cfg(feature = "quic")]
        {
            let (certificate, key) = test_certificate();
            inbounds.push(serde_json::json!({
                "type": "tuic",
                "uuid": "550e8400-e29b-41d4-a716-446655440000",
                "password": "secret-pw",
                "tls": { "enabled": true, "certificate": [certificate], "key": [key] }
            }));
        }
        for mut inbound in inbounds {
            inbound["tag"] = "in".into();
            inbound["listen"] = "127.0.0.1:0".into();
            inbound["netns"] = "honk-test-absent".into();
            let parsed: InboundConfig = serde_json::from_value(inbound.clone()).unwrap();
            let Err(error) = InboundServer::start(&[parsed], Arc::new(NoopRouter)).await else {
                panic!("{inbound} started");
            };
            let error = format!("{error:#}");
            assert!(error.contains("honk-test-absent"), "{inbound}: {error}");
        }
    }

    #[test]
    fn conn_limiter_enforces_global_and_per_ip_caps_with_raii_release() {
        let limiter = InboundConnLimiter::new(3, 2);
        let ip_a: IpAddr = "127.0.0.1".parse().unwrap();
        let ip_a_v6_mapped: IpAddr = "::ffff:127.0.0.1".parse().unwrap();
        let ip_b: IpAddr = "127.0.0.2".parse().unwrap();

        let p1 = limiter.try_acquire(ip_a).expect("first permit for ip_a");
        let p2 = limiter.try_acquire(ip_a).expect("second permit for ip_a");
        assert!(
            limiter.try_acquire(ip_a).is_none(),
            "per-IP cap must reject 3rd permit for ip_a"
        );
        assert!(
            limiter.try_acquire(ip_a_v6_mapped).is_none(),
            "IPv4-mapped IPv6 must share ip_a per-IP bucket"
        );

        let p3 = limiter.try_acquire(ip_b).expect("first permit for ip_b");
        assert!(
            limiter.try_acquire(ip_b).is_none(),
            "global cap (3) must reject 4th total permit"
        );

        drop(p1);
        let p4 = limiter
            .try_acquire(ip_a)
            .expect("dropping p1 must release both global and per-IP capacity");
        assert!(limiter.try_acquire(ip_b).is_none());

        drop(p2);
        drop(p3);
        drop(p4);
        assert!(
            limiter.per_ip.lock().is_empty(),
            "per-IP map must clean up zero-count entries on drop"
        );
        assert_eq!(limiter.global.available_permits(), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn closing_waits_until_a_tun_gave_its_routes_back() {
        let tun = TaskTracker::new();
        let teardown = tun.spawn(tokio::time::sleep(Duration::from_secs(3)));
        let server = InboundServer {
            entries: vec![InboundEntry {
                tag: "tun-ok".into(),
                kind: "tun",
                listen: None,
                tasks: Vec::new(),
                tracker: tun,
                endpoints: Vec::new(),
                shutdown_tx: InboundShutdown::new_pair().0,
                is_tun: true,
            }],
        };
        server.close().await;
        assert!(teardown.is_finished());

        let stuck = |tag: &str| {
            let tun = TaskTracker::new();
            tun.spawn(std::future::pending::<()>());
            InboundEntry {
                tag: tag.into(),
                kind: "tun",
                listen: None,
                tasks: Vec::new(),
                tracker: tun,
                endpoints: Vec::new(),
                shutdown_tx: InboundShutdown::new_pair().0,
                is_tun: true,
            }
        };
        let server = InboundServer {
            entries: vec![stuck("tun-1"), stuck("tun-2")],
        };
        tokio::time::timeout(Duration::from_secs(17), server.close())
            .await
            .expect("stuck TUNs must not hold up the exit");
    }

    #[tokio::test]
    async fn shutdown_signals_cancellation_and_aborts_tracked_tasks() {
        let (shutdown_tx, mut child_shutdown) = InboundShutdown::new_pair();
        let (child_done_tx, child_done_rx) = tokio::sync::oneshot::channel();
        let child_task = tokio::spawn(async move {
            child_shutdown.cancelled().await;
            assert!(child_shutdown.is_triggered());
            let _ = child_done_tx.send(());
        });

        let (tracked_dropped_tx, tracked_dropped_rx) = tokio::sync::oneshot::channel();
        struct DropSignal(Option<tokio::sync::oneshot::Sender<()>>);
        impl Drop for DropSignal {
            fn drop(&mut self) {
                if let Some(tx) = self.0.take() {
                    let _ = tx.send(());
                }
            }
        }
        let tracked_task = tokio::spawn(async move {
            let _guard = DropSignal(Some(tracked_dropped_tx));
            std::future::pending::<()>().await;
        });
        tokio::task::yield_now().await;

        let server = InboundServer {
            entries: vec![InboundEntry {
                tag: "test-in".into(),
                kind: "mixed",
                listen: None,
                tasks: vec![tracked_task],
                tracker: TaskTracker::new(),
                endpoints: Vec::new(),
                shutdown_tx,
                is_tun: false,
            }],
        };
        server.shutdown();

        tokio::time::timeout(Duration::from_secs(2), child_done_rx)
            .await
            .expect("child task should observe shutdown cancellation promptly")
            .unwrap();
        tokio::time::timeout(Duration::from_secs(2), tracked_dropped_rx)
            .await
            .expect("tracked listener task should be aborted promptly")
            .unwrap();
        child_task.await.unwrap();
    }

    #[tokio::test]
    async fn inbound_shutdown_wait_is_lock_free_reusable_and_idempotent() {
        let (tx, shutdown) = InboundShutdown::new_pair();
        assert!(!shutdown.is_triggered());

        let waiter1_sd = shutdown.clone();
        let waiter2_sd = shutdown.clone();
        let w1 = tokio::spawn(async move {
            let cancelled = waiter1_sd.wait();
            tokio::pin!(cancelled);
            let mut ticks = 0u32;
            loop {
                if waiter1_sd.is_triggered() {
                    break;
                }
                tokio::select! {
                    biased;
                    () = tokio::task::yield_now(), if ticks < 2 => {
                        ticks += 1;
                    }
                    () = &mut cancelled => break,
                }
            }
            assert!(waiter1_sd.is_triggered());
        });
        let w2 = tokio::spawn(async move {
            waiter2_sd.wait().await;
            assert!(waiter2_sd.is_triggered());
        });

        tokio::task::yield_now().await;
        tx.trigger();
        tx.trigger();

        tokio::time::timeout(Duration::from_secs(2), async {
            w1.await.unwrap();
            w2.await.unwrap();
        })
        .await
        .expect("pinned waiters must wake promptly on trigger");

        tokio::time::timeout(Duration::from_secs(1), shutdown.wait())
            .await
            .expect("already-triggered shutdown must resolve immediately");
    }
}
