//! `honk-inbound`: Multi-protocol proxy server listeners built on the same
//! BoringSSL 5.2 + `quinn` stack as `honk-outbound`.

#[cfg(feature = "server_inbounds")]
mod anytls;
mod auto_redirect;
mod cloudflared;
mod direct;
#[cfg(feature = "server_inbounds")]
mod h3_stop;
#[cfg(feature = "server_inbounds")]
mod hysteria2;
mod mixed;
#[cfg(feature = "server_inbounds")]
mod mux;
#[cfg(feature = "server_inbounds")]
mod naive;
#[cfg(feature = "server_inbounds")]
mod proxy_protocol;
#[cfg(feature = "server_inbounds")]
mod reality;
mod redirect;
mod relay;
#[cfg(feature = "server_inbounds")]
mod shadow_tls;
#[cfg(feature = "server_inbounds")]
mod snell;
mod socks_addr;
#[cfg(target_os = "linux")]
mod splice;
#[cfg(feature = "server_inbounds")]
mod ss;
#[cfg(feature = "server_inbounds")]
mod ss2022;
pub mod ss_managed;
#[cfg(feature = "server_inbounds")]
mod tls;
mod tproxy;
#[cfg(feature = "server_inbounds")]
mod transport;
#[cfg(feature = "server_inbounds")]
mod trojan;
#[cfg(feature = "server_inbounds")]
mod trusttunnel;
#[cfg(feature = "server_inbounds")]
mod trusttunnel_h3;
#[cfg(feature = "server_inbounds")]
mod tuic;
pub mod tun;
mod udp_sessions;
#[cfg(feature = "server_inbounds")]
mod uot;
#[cfg(feature = "server_inbounds")]
mod vless;
#[cfg(feature = "server_inbounds")]
mod vmess;
#[cfg(feature = "server_inbounds")]
mod xhttp_h3;
#[cfg(feature = "server_inbounds")]
mod xhttp_session;

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_adapter::normalize_ip;
pub use honk_adapter::{
    BridgeGrant, BridgeVia, InboundMeta, InboundRouter, InboundStatus, TargetAddr,
};
use honk_config::inbound::InboundConfig;
use parking_lot::Mutex;
pub use relay::relay_bidirectional;
pub(crate) use relay::send_sniffed;
#[cfg(feature = "server_inbounds")]
pub(crate) use relay::{HeadBuf, copy_one_way_adaptive, relay_bidirectional_with_reply_prefix};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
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

/// Shared shutdown signal broadcast to inbound listeners and their active
/// connection tasks when [`InboundServer::shutdown`] or [`Drop`] runs.
#[derive(Clone, Debug)]
pub(crate) struct InboundShutdown {
    rx: watch::Receiver<bool>,
}

impl InboundShutdown {
    #[allow(dead_code)]
    pub(crate) fn new_pair() -> (watch::Sender<bool>, Self) {
        let (tx, rx) = watch::channel(false);
        (tx, Self { rx })
    }

    #[allow(dead_code)]
    pub(crate) fn is_triggered(&self) -> bool {
        *self.rx.borrow()
    }

    #[allow(dead_code)]
    pub(crate) async fn cancelled(&mut self) {
        if *self.rx.borrow() {
            return;
        }
        let _ = self.rx.wait_for(|&stopped| stopped).await;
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

/// Manages active inbound server listeners and aborts them cleanly on drop.
pub struct InboundServer {
    tasks: Vec<JoinHandle<()>>,
    /// What each TUN still holds: its device, routes and rules.
    tuns: Vec<TaskTracker>,
    shutdown_tx: watch::Sender<bool>,
}

/// How long closing waits for the TUNs to give their devices and routes back; less than the 10 s
/// the runtime allows for closing the inbounds, so that this says what hung.
const TUN_CLOSE_LIMIT: Duration = Duration::from_secs(8);

impl InboundServer {
    pub async fn start(
        inbounds: &[InboundConfig],
        router: Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Self> {
        let (shutdown_tx, shutdown) = InboundShutdown::new_pair();
        let mut server = Self {
            tasks: Vec::new(),
            tuns: Vec::new(),
            shutdown_tx,
        };
        if let Err(err) = server.start_all(inbounds, router, shutdown).await {
            server.abort_and_drain().await;
            return Err(err);
        }
        Ok(server)
    }

    async fn start_all(
        &mut self,
        inbounds: &[InboundConfig],
        router: Arc<dyn InboundRouter>,
        shutdown: InboundShutdown,
    ) -> anyhow::Result<()> {
        for cfg in inbounds {
            cfg.validate().map_err(anyhow::Error::msg)?;
            let cfg = cfg.clone();
            let router = Arc::clone(&router);
            if matches!(cfg, InboundConfig::Ebpf(_)) {
                continue;
            }
            if let InboundConfig::Tun(tun_cfg) = cfg {
                let tracker = TaskTracker::new();
                self.tuns.push(tracker.clone());
                self.tasks
                    .push(tun::spawn(*tun_cfg, router, tracker).await?);
                continue;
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
            let first_task = self.tasks.len();
            let reports = Arc::clone(&router);
            let start = async {
                match cfg {
                    InboundConfig::Mixed(c) => {
                        self.tasks.push(
                            mixed::spawn_with_mode(*c, listen, router, mixed::ProtocolMode::Mixed)
                                .await?,
                        );
                    }
                    InboundConfig::Socks(c) => {
                        self.tasks.push(
                            mixed::spawn_with_mode(
                                *c,
                                listen,
                                router,
                                mixed::ProtocolMode::SocksOnly,
                            )
                            .await?,
                        );
                    }
                    InboundConfig::Http(c) => {
                        self.tasks.push(
                            mixed::spawn_with_mode(
                                *c,
                                listen,
                                router,
                                mixed::ProtocolMode::HttpOnly,
                            )
                            .await?,
                        );
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Ss(c) => {
                        if let Some(cipher) =
                            c.method.as_deref().and_then(ss2022::Ss2022Cipher::parse)
                        {
                            self.tasks
                                .extend(ss2022::spawn(*c, listen, cipher, router).await?);
                        } else {
                            self.tasks.extend(ss::spawn(*c, listen, router).await?);
                        }
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Vless(c) => {
                        self.tasks.push(vless::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Vmess(c) => {
                        self.tasks.push(vmess::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Hysteria2(c) => {
                        self.tasks.push(hysteria2::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Trojan(c) => {
                        self.tasks.push(trojan::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::AnyTls(c) => {
                        self.tasks.push(anytls::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Tuic(c) => {
                        self.tasks.push(tuic::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Naive(c) => {
                        self.tasks
                            .push(naive::spawn(*c, listen, router, shutdown.clone()).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::TrustTunnel(c) => {
                        self.tasks
                            .push(trusttunnel::spawn(*c, listen, router, shutdown.clone()).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::Snell(c) => {
                        self.tasks.push(snell::spawn(*c, listen, router).await?);
                    }
                    #[cfg(feature = "server_inbounds")]
                    InboundConfig::ShadowTls(c) => {
                        self.tasks.push(shadow_tls::spawn(*c, listen).await?);
                    }
                    #[cfg(not(feature = "server_inbounds"))]
                    InboundConfig::Ss(_)
                    | InboundConfig::Vless(_)
                    | InboundConfig::Vmess(_)
                    | InboundConfig::Hysteria2(_)
                    | InboundConfig::Trojan(_)
                    | InboundConfig::AnyTls(_)
                    | InboundConfig::Tuic(_)
                    | InboundConfig::Naive(_)
                    | InboundConfig::TrustTunnel(_)
                    | InboundConfig::Snell(_)
                    | InboundConfig::ShadowTls(_) => {
                        anyhow::bail!(
                            "inbound '{tag}' (type '{kind_str}') requires the 'server-inbounds' Cargo feature (disabled in client-only builds)"
                        );
                    }
                    InboundConfig::Tun(_) | InboundConfig::Ebpf(_) => {
                        unreachable!("handled before listen_addr")
                    }
                    InboundConfig::Redirect(c) => {
                        self.tasks
                            .push(redirect::spawn(c, listen, router, shutdown.clone()).await?);
                    }
                    InboundConfig::TProxy(c) => {
                        self.tasks.extend(tproxy::spawn(c, listen, router).await?);
                    }
                    InboundConfig::Direct(c) => {
                        self.tasks.extend(direct::spawn(c, listen, router).await?);
                    }
                    InboundConfig::Cloudflared(c) => {
                        self.tasks
                            .push(cloudflared::spawn(c, listen, router).await?);
                    }
                }
                anyhow::Ok(())
            };
            honk_transport::netns::scope(netns, start).await?;
            let tasks: Vec<_> = self.tasks[first_task..]
                .iter()
                .map(JoinHandle::abort_handle)
                .collect();
            reports.inbound_started(InboundStatus {
                tag,
                kind: kind_str,
                listen: Some(listen),
                running: Box::new(move || !tasks.iter().any(AbortHandle::is_finished)),
                tun: None,
            });
        }
        Ok(())
    }

    fn stop_all(&mut self) {
        let _ = self.shutdown_tx.send(true);
        for task in self.tasks.drain(..) {
            task.abort();
        }
    }

    async fn abort_and_drain(&mut self) {
        let _ = self.shutdown_tx.send(true);
        for task in self.tasks.drain(..) {
            task.abort();
            let _ = task.await;
        }
        let deadline = tokio::time::Instant::now() + TUN_CLOSE_LIMIT;
        let had_tun = !self.tuns.is_empty();
        for tun in self.tuns.drain(..) {
            tun.close();
            if tokio::time::timeout_at(deadline, tun.wait()).await.is_err() {
                warn!("a TUN inbound did not give its device and routes back in time");
            }
        }
        if had_tun {
            honk_transport::bootstrap::clear_bootstrap_cache();
        }
    }

    pub fn shutdown(mut self) {
        self.stop_all();
    }

    /// Stops every listener and returns once their sockets are closed.
    pub async fn close(mut self) {
        self.abort_and_drain().await;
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

#[cfg(feature = "server_inbounds")]
pub(crate) struct TtlReplayFilter<K> {
    ttl: Duration,
    max_entries: usize,
    entries: HashMap<K, std::time::Instant>,
    order: std::collections::VecDeque<(K, std::time::Instant)>,
}

#[cfg(feature = "server_inbounds")]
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
#[cfg(all(test, feature = "server_inbounds"))]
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
        #[cfg_attr(not(feature = "server_inbounds"), allow(unused_mut))]
        let mut inbounds = vec![
            serde_json::json!({ "type": "mixed" }),
            serde_json::json!({ "type": "redirect" }),
            serde_json::json!({ "type": "tproxy", "network": ["tcp"] }),
            serde_json::json!({ "type": "tproxy", "network": ["udp"] }),
            serde_json::json!({ "type": "direct", "network": ["tcp"], "override_port": 9 }),
            serde_json::json!({ "type": "direct", "network": ["udp"], "override_port": 9 }),
        ];
        #[cfg(feature = "server_inbounds")]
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
            tasks: Vec::new(),
            tuns: vec![tun],
            shutdown_tx: InboundShutdown::new_pair().0,
        };
        server.close().await;
        assert!(teardown.is_finished());

        let stuck = || {
            let tun = TaskTracker::new();
            tun.spawn(std::future::pending::<()>());
            tun
        };
        let server = InboundServer {
            tasks: Vec::new(),
            tuns: vec![stuck(), stuck()],
            shutdown_tx: InboundShutdown::new_pair().0,
        };
        tokio::time::timeout(Duration::from_secs(9), server.close())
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
            tasks: vec![tracked_task],
            tuns: Vec::new(),
            shutdown_tx,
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
}
