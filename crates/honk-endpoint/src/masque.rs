//! MASQUE (RFC 9484 `CONNECT-IP`) HTTP/3 server endpoint.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use honk_adapter::{InboundRouter, PacketTransport};
use honk_config::endpoint::{EndpointType, MasqueEndpointConfig};
use honk_proto_masque::server::MasqueServerPool;
use honk_transport::ProxyStream;
use honk_transport::h3_wire::{
    h3_headers_frame, qpack_decode_field_section, qpack_encode_response_fields, read_varint_stream,
    write_varint,
};
use honk_transport::quic::boring::BoringQuicServerConfig;
use honk_transport::quic::congestion_factory;
use parking_lot::Mutex;
use quinn::{Endpoint as QuicEndpoint, ServerConfig, TransportConfig};
use tokio::sync::{Semaphore, mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;
use tracing::{info, warn};

use crate::bridge::L3Bridge;
use crate::{Endpoint, EndpointStartStage};

const H3_FRAME_DATA: u64 = 0x00;
const H3_FRAME_HEADERS: u64 = 0x01;
const H3_STREAM_CONTROL: u64 = 0x00;
const H3_FRAME_SETTINGS: u64 = 0x04;
const H3_SETTINGS_ENABLE_CONNECT_PROTOCOL: u64 = 0x08;
const H3_SETTINGS_H3_DATAGRAM: u64 = 0x33;
const CAPSULE_DATAGRAM: u64 = 0x00;
const MAX_CAPSULE_PAYLOAD: u64 = 65_536;
const PEER_TX_QUEUE: usize = 256;
const MAX_MASQUE_SESSIONS: usize = 256;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const MASQUE_CLOSE_DRAIN_LIMIT: Duration = Duration::from_secs(2);
const AUTH_FAILURE_THRESHOLD: u32 = 5;
const AUTH_WINDOW: Duration = Duration::from_secs(60);
const AUTH_BASE_LOCKOUT: Duration = Duration::from_secs(15);
const AUTH_MAX_LOCKOUT: Duration = Duration::from_secs(300);
const AUTH_LOG_INTERVAL: Duration = Duration::from_secs(30);
const MAX_AUTH_TRACKED_IPS: usize = 1024;

#[derive(Debug, Clone)]
struct AuthPeerEntry {
    failures: u32,
    window_start: Instant,
    last_seen: Instant,
    blocked_until: Option<Instant>,
    lockout_level: u32,
    last_logged: Option<Instant>,
    suppressed_logs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AuthThrottleOutcome {
    failures: u32,
    locked_out_secs: u64,
    should_log: bool,
    suppressed: u32,
}

#[derive(Debug, Default)]
struct AuthRateLimiter {
    entries: Mutex<HashMap<IpAddr, AuthPeerEntry>>,
}

impl AuthRateLimiter {
    fn check_at(&self, ip: IpAddr, now: Instant) -> Result<(), AuthThrottleOutcome> {
        let mut entries = self.entries.lock();
        let Some(entry) = entries.get_mut(&ip) else {
            return Ok(());
        };
        let Some(until) = entry.blocked_until else {
            return Ok(());
        };
        if now >= until {
            return Ok(());
        }
        entry.last_seen = now;
        let remaining = until.saturating_duration_since(now).as_secs().max(1);
        let (should_log, suppressed) = Self::consume_log_budget(entry, now);
        Err(AuthThrottleOutcome {
            failures: entry.failures,
            locked_out_secs: remaining,
            should_log,
            suppressed,
        })
    }

    fn record_failure_at(&self, ip: IpAddr, now: Instant) -> AuthThrottleOutcome {
        let mut entries = self.entries.lock();
        if !entries.contains_key(&ip) && entries.len() >= MAX_AUTH_TRACKED_IPS {
            entries.retain(|_, e| {
                e.blocked_until.is_some_and(|u| now < u)
                    || now.saturating_duration_since(e.last_seen) < AUTH_WINDOW
            });
            if entries.len() >= MAX_AUTH_TRACKED_IPS {
                let oldest_ip = entries
                    .iter()
                    .min_by_key(|(_, e)| e.last_seen)
                    .map(|(&ip, _)| ip);
                if let Some(oldest_ip) = oldest_ip {
                    entries.remove(&oldest_ip);
                }
            }
        }
        let entry = entries.entry(ip).or_insert_with(|| AuthPeerEntry {
            failures: 0,
            window_start: now,
            last_seen: now,
            blocked_until: None,
            lockout_level: 0,
            last_logged: None,
            suppressed_logs: 0,
        });
        if entry.blocked_until.is_none_or(|u| now >= u)
            && now.saturating_duration_since(entry.window_start) >= AUTH_WINDOW
        {
            entry.failures = 0;
            entry.window_start = now;
            entry.blocked_until = None;
            entry.lockout_level = 0;
        }
        entry.failures = entry.failures.saturating_add(1);
        entry.last_seen = now;
        let mut locked_out_secs = 0;
        if entry.failures >= AUTH_FAILURE_THRESHOLD {
            let shift = entry.lockout_level.min(5);
            let lockout = AUTH_BASE_LOCKOUT
                .saturating_mul(1u32 << shift)
                .min(AUTH_MAX_LOCKOUT);
            entry.blocked_until = Some(now + lockout);
            entry.lockout_level = entry.lockout_level.saturating_add(1);
            locked_out_secs = lockout.as_secs();
        }
        let (should_log, suppressed) = Self::consume_log_budget(entry, now);
        AuthThrottleOutcome {
            failures: entry.failures,
            locked_out_secs,
            should_log,
            suppressed,
        }
    }

    fn record_success(&self, ip: IpAddr) {
        self.entries.lock().remove(&ip);
    }

    fn consume_log_budget(entry: &mut AuthPeerEntry, now: Instant) -> (bool, u32) {
        if entry
            .last_logged
            .is_none_or(|t| now.saturating_duration_since(t) >= AUTH_LOG_INTERVAL)
        {
            let suppressed = entry.suppressed_logs;
            entry.suppressed_logs = 0;
            entry.last_logged = Some(now);
            (true, suppressed)
        } else {
            entry.suppressed_logs = entry.suppressed_logs.saturating_add(1);
            (false, 0)
        }
    }
}

type PeerTable = Arc<Mutex<HashMap<IpAddr, mpsc::Sender<Vec<u8>>>>>;

struct PeerGuard {
    peers: PeerTable,
    ips: Vec<IpAddr>,
    tx: mpsc::Sender<Vec<u8>>,
}

impl Drop for PeerGuard {
    fn drop(&mut self) {
        let mut table = self.peers.lock();
        for ip in &self.ips {
            // Only remove the entry if it still belongs to this connection.
            if table.get(ip).is_some_and(|cur| cur.same_channel(&self.tx)) {
                table.remove(ip);
            }
        }
    }
}

async fn send_l3_packet(
    conn: &quinn::Connection,
    send: &mut quinn::SendStream,
    dgram_prefix: &[u8],
    l3_out: &[u8],
) -> bool {
    let mut dgram = Vec::with_capacity(dgram_prefix.len() + l3_out.len());
    dgram.extend_from_slice(dgram_prefix);
    dgram.extend_from_slice(l3_out);
    if conn.max_datagram_size().is_some_and(|m| dgram.len() <= m) {
        conn.send_datagram(Bytes::from(dgram)).is_ok()
    } else {
        let mut cap = Vec::with_capacity(16 + l3_out.len());
        write_varint(&mut cap, CAPSULE_DATAGRAM);
        write_varint(&mut cap, (1 + l3_out.len()) as u64);
        cap.push(0x00);
        cap.extend_from_slice(l3_out);
        let mut frame = Vec::with_capacity(8 + cap.len());
        write_varint(&mut frame, H3_FRAME_DATA);
        write_varint(&mut frame, cap.len() as u64);
        frame.extend_from_slice(&cap);
        send.write_all(&frame).await.is_ok()
    }
}

pub struct MasqueEndpoint {
    cfg: MasqueEndpointConfig,
    ready: AtomicBool,
    task: Mutex<Option<JoinHandle<()>>>,
    tracker: Mutex<Option<TaskTracker>>,
    endpoint: Mutex<Option<QuicEndpoint>>,
    cancel: Mutex<Option<watch::Sender<bool>>>,
}

impl MasqueEndpoint {
    pub fn new(cfg: MasqueEndpointConfig) -> Self {
        Self {
            cfg,
            ready: AtomicBool::new(false),
            task: Mutex::new(None),
            tracker: Mutex::new(None),
            endpoint: Mutex::new(None),
            cancel: Mutex::new(None),
        }
    }

    pub fn prevalidate(&self) -> anyhow::Result<()> {
        self.cfg.validate().map_err(anyhow::Error::msg)?;
        let _ = self.cfg.listen_addr().map_err(anyhow::Error::msg)?;
        let cert_path = self
            .cfg
            .tls_cert()
            .ok_or_else(|| anyhow::anyhow!("masque endpoint requires tls.certificate_path"))?;
        let key_path = self
            .cfg
            .tls_key()
            .ok_or_else(|| anyhow::anyhow!("masque endpoint requires tls.key_path"))?;
        let cert_path = honk_config::paths::resolve_dependency_path(cert_path);
        let key_path = honk_config::paths::resolve_dependency_path(key_path);
        let _ = BoringQuicServerConfig::from_pem_files(
            &cert_path.to_string_lossy(),
            &key_path.to_string_lossy(),
            &[b"h3"],
        )?;
        let _ = MasqueServerPool::from_config(&self.cfg).map_err(anyhow::Error::msg)?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl Endpoint for MasqueEndpoint {
    fn tag(&self) -> &str {
        &self.cfg.tag
    }

    fn kind(&self) -> EndpointType {
        EndpointType::Masque
    }

    fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    fn config(&self) -> Option<honk_config::endpoint::EndpointConfig> {
        Some(honk_config::endpoint::EndpointConfig::Masque(
            self.cfg.clone(),
        ))
    }

    async fn start(
        &self,
        stage: EndpointStartStage,
        router: Arc<dyn InboundRouter>,
    ) -> anyhow::Result<()> {
        match stage {
            EndpointStartStage::Initialize => self.prevalidate(),
            EndpointStartStage::Start => {
                let listen = self.cfg.listen_addr().map_err(anyhow::Error::msg)?;
                let cert_path = self.cfg.tls_cert().ok_or_else(|| {
                    anyhow::anyhow!("masque endpoint requires tls.certificate_path")
                })?;
                let key_path = self
                    .cfg
                    .tls_key()
                    .ok_or_else(|| anyhow::anyhow!("masque endpoint requires tls.key_path"))?;

                let cert_path = honk_config::paths::resolve_dependency_path(cert_path);
                let key_path = honk_config::paths::resolve_dependency_path(key_path);
                let crypto = BoringQuicServerConfig::from_pem_files(
                    &cert_path.to_string_lossy(),
                    &key_path.to_string_lossy(),
                    &[b"h3"],
                )?;
                let mut transport = TransportConfig::default();
                transport.max_idle_timeout(Some(Duration::from_secs(120).try_into()?));
                transport.keep_alive_interval(Some(Duration::from_secs(15)));
                transport.datagram_receive_buffer_size(Some(2 * 1024 * 1024));
                transport.datagram_send_buffer_size(2 * 1024 * 1024);
                // Keep QUIC payload large enough for default 1280 B IP packets + H3 datagram header
                // so normal traffic stays on datagrams instead of falling back to the capsule stream.
                let upper_mtu = self
                    .cfg
                    .effective_mtu()
                    .saturating_add(64)
                    .clamp(1350, 1452);
                transport.initial_mtu(upper_mtu);
                let mut mtud = quinn::MtuDiscoveryConfig::default();
                mtud.upper_bound(upper_mtu);
                transport.mtu_discovery_config(Some(mtud));
                transport.congestion_controller_factory(congestion_factory(Some("bbr")));

                let mut server_cfg = ServerConfig::with_crypto(Arc::new(crypto));
                server_cfg.transport_config(Arc::new(transport));

                let pool =
                    Arc::new(MasqueServerPool::from_config(&self.cfg).map_err(anyhow::Error::msg)?);
                let peers: PeerTable = Arc::new(Mutex::new(HashMap::new()));
                let auth_limiter = Arc::new(AuthRateLimiter::default());
                let conn_limit = Arc::new(Semaphore::new(MAX_MASQUE_SESSIONS));
                let (cancel_tx, mut cancel_rx) = watch::channel(false);
                let tracker = TaskTracker::new();
                let endpoint = QuicEndpoint::server(server_cfg, listen)?;
                let endpoint_handle = endpoint.clone();
                let cfg = Arc::new(self.cfg.clone());
                info!(
                    endpoint = %cfg.tag,
                    kind = "masque",
                    %listen,
                    "Starting bidirectional L3 endpoint"
                );

                let accept_tracker = tracker.clone();
                let task = tracker.spawn(async move {
                    loop {
                        let incoming = tokio::select! {
                            _ = async { let _ = cancel_rx.wait_for(|&c| c).await; } => break,
                            next = endpoint.accept() => match next {
                                Some(inc) => inc,
                                None => break,
                            },
                        };
                        let Ok(permit) = Arc::clone(&conn_limit).try_acquire_owned() else {
                            warn!(endpoint = %cfg.tag, "masque session limit reached; dropping connection");
                            drop(incoming);
                            continue;
                        };
                        let cfg = Arc::clone(&cfg);
                        let pool = Arc::clone(&pool);
                        let peers = Arc::clone(&peers);
                        let auth_limiter = Arc::clone(&auth_limiter);
                        let router = Arc::clone(&router);
                        let mut cancel_rx = cancel_rx.clone();
                        let conn_tracker = accept_tracker.clone();
                        accept_tracker.spawn(async move {
                            let _permit = permit;
                            let accepted = tokio::select! {
                                _ = async { let _ = cancel_rx.wait_for(|&c| c).await; } => return,
                                res = tokio::time::timeout(HANDSHAKE_TIMEOUT, incoming) => res,
                            };
                            if let Ok(Ok(conn)) = accepted {
                                handle_masque_conn(
                                    conn,
                                    cfg,
                                    pool,
                                    peers,
                                    auth_limiter,
                                    router,
                                    cancel_rx,
                                    conn_tracker,
                                )
                                .await;
                            }
                        });
                    }
                });

                *self.cancel.lock() = Some(cancel_tx);
                *self.endpoint.lock() = Some(endpoint_handle);
                *self.tracker.lock() = Some(tracker);
                *self.task.lock() = Some(task);
                self.ready.store(true, Ordering::Release);
                Ok(())
            }
            EndpointStartStage::PostStart | EndpointStartStage::Started => Ok(()),
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.ready.store(false, Ordering::Release);
        if let Some(cancel) = self.cancel.lock().take() {
            let _ = cancel.send(true);
        }
        let endpoint = self.endpoint.lock().take();
        if let Some(ep) = &endpoint {
            ep.close(quinn::VarInt::from_u32(0), b"reload");
        }
        let task = self.task.lock().take();
        honk_adapter::stop_task(task).await;
        let tracker = self.tracker.lock().take();
        if let Some(t) = &tracker {
            t.close();
        }
        let _ = tokio::time::timeout(MASQUE_CLOSE_DRAIN_LIMIT, async move {
            if let Some(ep) = endpoint {
                ep.wait_idle().await;
            }
            if let Some(t) = tracker {
                t.wait().await;
            }
        })
        .await;
        Ok(())
    }

    async fn dial_tcp(
        &self,
        _target: SocketAddr,
        _connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        anyhow::bail!(
            "masque server endpoint '{}' does not support outbound TCP dialing",
            self.cfg.tag
        )
    }

    async fn dial_udp(&self, _target: SocketAddr) -> anyhow::Result<Arc<dyn PacketTransport>> {
        anyhow::bail!(
            "masque server endpoint '{}' does not support outbound UDP dialing",
            self.cfg.tag
        )
    }
}

impl Drop for MasqueEndpoint {
    fn drop(&mut self) {
        self.ready.store(false, Ordering::Release);
        if let Some(cancel) = self.cancel.lock().take() {
            let _ = cancel.send(true);
        }
        if let Some(ep) = self.endpoint.lock().take() {
            ep.close(quinn::VarInt::from_u32(0), b"reload");
        }
        if let Some(task) = self.task.lock().take() {
            task.abort();
        }
    }
}

fn h3_masque_server_preface() -> Vec<u8> {
    let mut payload = Vec::new();
    for (id, val) in [
        (H3_SETTINGS_ENABLE_CONNECT_PROTOCOL, 1u64),
        (H3_SETTINGS_H3_DATAGRAM, 1u64),
    ] {
        write_varint(&mut payload, id);
        write_varint(&mut payload, val);
    }
    let mut out = Vec::with_capacity(8 + payload.len());
    write_varint(&mut out, H3_STREAM_CONTROL);
    write_varint(&mut out, H3_FRAME_SETTINGS);
    write_varint(&mut out, payload.len() as u64);
    out.extend_from_slice(&payload);
    out
}

#[allow(clippy::too_many_arguments)]
async fn handle_masque_conn(
    conn: quinn::Connection,
    cfg: Arc<MasqueEndpointConfig>,
    pool: Arc<MasqueServerPool>,
    peers: PeerTable,
    auth_limiter: Arc<AuthRateLimiter>,
    router: Arc<dyn InboundRouter>,
    mut cancel_rx: watch::Receiver<bool>,
    tracker: TaskTracker,
) {
    let _control = match conn.open_uni().await {
        Ok(mut send) => {
            if send.write_all(&h3_masque_server_preface()).await.is_ok() {
                Some(send)
            } else {
                None
            }
        }
        Err(_) => None,
    };

    let uni_conn = conn.clone();
    let uni_tracker = tracker.clone();
    let mut uni_cancel = cancel_rx.clone();
    let uni_task = tracker.spawn(async move {
        loop {
            let mut recv = tokio::select! {
                _ = async { let _ = uni_cancel.wait_for(|&c| c).await; } => break,
                res = uni_conn.accept_uni() => match res {
                    Ok(recv) => recv,
                    Err(_) => break,
                },
            };
            let mut stream_cancel = uni_cancel.clone();
            uni_tracker.spawn(async move {
                let mut buf = [0u8; 1024];
                loop {
                    tokio::select! {
                        _ = async { let _ = stream_cancel.wait_for(|&c| c).await; } => break,
                        res = recv.read(&mut buf) => {
                            if !matches!(res, Ok(Some(_))) {
                                break;
                            }
                        }
                    }
                }
            });
        }
    });

    if let Ok(Ok((mut send, mut recv))) =
        tokio::time::timeout(HANDSHAKE_TIMEOUT, conn.accept_bi()).await
    {
        let quarter_stream_id = u64::from(send.id()) / 4;
        if let Ok(Ok(H3_FRAME_HEADERS)) =
            tokio::time::timeout(HANDSHAKE_TIMEOUT, read_varint_stream(&mut recv)).await
            && let Ok(Ok(len)) =
                tokio::time::timeout(HANDSHAKE_TIMEOUT, read_varint_stream(&mut recv)).await
            && len <= 64 * 1024
        {
            let mut payload = vec![0u8; len as usize];
            if matches!(
                tokio::time::timeout(HANDSHAKE_TIMEOUT, recv.read_exact(&mut payload)).await,
                Ok(Ok(()))
            ) && let Ok(fields) = qpack_decode_field_section(&payload)
            {
                let get = |name: &str| {
                    fields
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(name))
                        .map(|(_, v)| v.as_str())
                };
                let path_ok =
                    cfg.path
                        .as_deref()
                        .filter(|p| !p.is_empty())
                        .is_none_or(|expected| {
                            get(":path").is_some_and(|p| {
                                p == expected || p.starts_with(&format!("{expected}?"))
                            })
                        });
                let method_ok = get(":method") == Some("CONNECT")
                    && get(":protocol") == Some("connect-ip")
                    && path_ok;
                let peer_ip = conn.remote_address().ip();
                if pool.requires_auth()
                    && let Err(throttled) = auth_limiter.check_at(peer_ip, Instant::now())
                {
                    if throttled.should_log {
                        warn!(
                            endpoint = %cfg.tag,
                            peer = %conn.remote_address(),
                            failures = throttled.failures,
                            retry_after_secs = throttled.locked_out_secs,
                            suppressed = throttled.suppressed,
                            "masque authentication throttled"
                        );
                    }
                    let retry_after = throttled.locked_out_secs.to_string();
                    let sec = qpack_encode_response_fields(&[
                        (":status", "429"),
                        ("retry-after", retry_after.as_str()),
                    ]);
                    let _ = send.write_all(&h3_headers_frame(&sec)).await;
                    let _ = send.finish();
                    uni_task.abort();
                    return;
                }
                let auth_res = pool.authenticate(get("authorization"));

                if !method_ok || auth_res.is_err() {
                    if auth_res.is_err() {
                        let outcome = auth_limiter.record_failure_at(peer_ip, Instant::now());
                        if outcome.should_log {
                            warn!(
                                endpoint = %cfg.tag,
                                peer = %conn.remote_address(),
                                failures = outcome.failures,
                                locked_out_secs = outcome.locked_out_secs,
                                suppressed = outcome.suppressed,
                                "masque authentication failed"
                            );
                        }
                    }
                    let fields: Vec<(&str, &str)> = if auth_res.is_err() {
                        vec![
                            (":status", "401"),
                            ("www-authenticate", "Basic realm=\"masque\""),
                        ]
                    } else {
                        vec![(":status", "400")]
                    };
                    let sec = qpack_encode_response_fields(&fields);
                    let _ = send.write_all(&h3_headers_frame(&sec)).await;
                    let _ = send.finish();
                    uni_task.abort();
                    return;
                }
                if pool.requires_auth() {
                    auth_limiter.record_success(peer_ip);
                }
                let username = auth_res.ok().flatten();
                let lease = if cfg.address.is_empty() {
                    None
                } else {
                    match pool.allocate(username.as_deref()) {
                        Ok(lease) => Some(lease),
                        Err(_) => {
                            let sec = qpack_encode_response_fields(&[(":status", "503")]);
                            let _ = send.write_all(&h3_headers_frame(&sec)).await;
                            let _ = send.finish();
                            uni_task.abort();
                            return;
                        }
                    }
                };

                let sec =
                    qpack_encode_response_fields(&[(":status", "200"), ("capsule-protocol", "?1")]);
                if send.write_all(&h3_headers_frame(&sec)).await.is_err() {
                    uni_task.abort();
                    return;
                }

                if let Some(lease) = &lease {
                    let assign_capsule = lease.address_assign_capsule();
                    let mut frame = Vec::with_capacity(8 + assign_capsule.len());
                    write_varint(&mut frame, H3_FRAME_DATA);
                    write_varint(&mut frame, assign_capsule.len() as u64);
                    frame.extend_from_slice(&assign_capsule);
                    let _ = send.write_all(&frame).await;
                }
                let routes_capsule = pool.route_advertisement_capsule();
                let mut routes_frame = Vec::with_capacity(8 + routes_capsule.len());
                write_varint(&mut routes_frame, H3_FRAME_DATA);
                write_varint(&mut routes_frame, routes_capsule.len() as u64);
                routes_frame.extend_from_slice(&routes_capsule);
                let _ = send.write_all(&routes_frame).await;

                let (peer_tx, mut peer_rx) = mpsc::channel::<Vec<u8>>(PEER_TX_QUEUE);
                let _peer_guard = lease.as_ref().map(|lease| {
                    let ips: Vec<IpAddr> = lease.addresses().iter().map(|&(ip, _)| ip).collect();
                    let mut table = peers.lock();
                    for &ip in &ips {
                        table.insert(ip, peer_tx.clone());
                    }
                    PeerGuard {
                        peers: Arc::clone(&peers),
                        ips,
                        tx: peer_tx.clone(),
                    }
                });

                let allowed_srcs: &[(IpAddr, u8)] = lease.as_ref().map_or(&[], |l| l.addresses());
                let mut bridge = L3Bridge::spawn(
                    cfg.effective_mtu(),
                    cfg.tag.clone(),
                    "masque-endpoint",
                    router,
                );
                let mut dgram_prefix = Vec::with_capacity(8);
                write_varint(&mut dgram_prefix, quarter_stream_id);
                write_varint(&mut dgram_prefix, 0);

                // Own `recv` in a dedicated task so `tokio::select!` never cancels mid-frame.
                let (cap_tx, mut cap_rx) = mpsc::channel::<Vec<u8>>(64);
                let mut cap_cancel = cancel_rx.clone();
                let cap_task = tracker.spawn(async move {
                    loop {
                        let item = tokio::select! {
                            _ = async { let _ = cap_cancel.wait_for(|&c| c).await; } => break,
                            res = read_capsule_packet(&mut recv) => match res {
                                Ok(item) => item,
                                Err(_) => break,
                            },
                        };
                        if let Some(ip_pkt) = item
                            && cap_tx.send(ip_pkt).await.is_err()
                        {
                            break;
                        }
                    }
                });

                loop {
                    tokio::select! {
                        _ = cancel_rx.changed() => {
                            if *cancel_rx.borrow() {
                                break;
                            }
                        }
                        dgram = conn.read_datagram() => {
                            let Ok(bytes) = dgram else { break };
                            if let Some((qsid, ctx, ip_pkt)) = decode_h3_datagram(&bytes)
                                && qsid == quarter_stream_id
                                && ctx == 0
                            {
                                forward_inbound_packet(
                                    ip_pkt,
                                    &cfg,
                                    &pool,
                                    &peers,
                                    allowed_srcs,
                                    &bridge.netstack,
                                );
                            }
                        }
                        maybe_cap = cap_rx.recv() => {
                            let Some(ip_pkt) = maybe_cap else { break };
                            forward_inbound_packet(
                                &ip_pkt,
                                &cfg,
                                &pool,
                                &peers,
                                allowed_srcs,
                                &bridge.netstack,
                            );
                        }
                        maybe_peer = peer_rx.recv() => {
                            let Some(l3_out) = maybe_peer else { break };
                            if !send_l3_packet(&conn, &mut send, &dgram_prefix, &l3_out).await {
                                break;
                            }
                        }
                        maybe_out = bridge.out_rx.recv() => {
                            let Some(l3_out) = maybe_out else { break };
                            if !send_l3_packet(&conn, &mut send, &dgram_prefix, &l3_out).await {
                                break;
                            }
                        }
                    }
                }
                cap_task.abort();
                bridge.netstack.shutdown().await;
            }
        }
    }
    uni_task.abort();
}

fn forward_inbound_packet(
    ip_pkt: &[u8],
    cfg: &MasqueEndpointConfig,
    pool: &MasqueServerPool,
    peers: &PeerTable,
    allowed_srcs: &[(IpAddr, u8)],
    netstack: &honk_netstack::sharded::ShardedNetstack,
) {
    let Some(dst) = pool.validate_packet_for_lease(ip_pkt, allowed_srcs) else {
        return;
    };
    let peer_dst = cfg
        .allow_peer_forward
        .then(|| {
            let table = peers.lock();
            table.get(&dst).cloned()
        })
        .flatten();
    if let Some(tx) = peer_dst {
        // Bounded try_send drops excess packets rather than blocking or OOMing.
        let _ = tx.try_send(ip_pkt.to_vec());
    } else {
        netstack.deliver_inbound(ip_pkt);
    }
}

async fn read_capsule_packet(recv: &mut quinn::RecvStream) -> std::io::Result<Option<Vec<u8>>> {
    let frame_type = read_varint_stream(recv).await?;
    let frame_len = read_varint_stream(recv).await?;
    if frame_len > MAX_CAPSULE_PAYLOAD + 16 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "MASQUE H3 frame exceeds limit",
        ));
    }
    let mut frame = vec![0u8; frame_len as usize];
    recv.read_exact(&mut frame)
        .await
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, e))?;
    if frame_type != H3_FRAME_DATA {
        return Ok(None);
    }
    let mut cursor = frame.as_slice();
    let Some(cap_type) = read_varint_slice(&mut cursor) else {
        return Ok(None);
    };
    let Some(cap_len) = read_varint_slice(&mut cursor) else {
        return Ok(None);
    };
    if cap_type != CAPSULE_DATAGRAM
        || cap_len > MAX_CAPSULE_PAYLOAD
        || cursor.len() < cap_len as usize
    {
        return Ok(None);
    }
    let mut cap = &cursor[..cap_len as usize];
    let Some(ctx) = read_varint_slice(&mut cap) else {
        return Ok(None);
    };
    if ctx != 0 || cap.is_empty() {
        return Ok(None);
    }
    Ok(Some(cap.to_vec()))
}

fn read_varint_slice(buf: &mut &[u8]) -> Option<u64> {
    let &first = buf.first()?;
    let len = 1usize << (first >> 6);
    if buf.len() < len {
        return None;
    }
    let mut val = u64::from(first & 0x3f);
    for &b in &buf[1..len] {
        val = (val << 8) | u64::from(b);
    }
    *buf = &buf[len..];
    Some(val)
}

fn decode_h3_datagram(mut buf: &[u8]) -> Option<(u64, u64, &[u8])> {
    let qsid = read_varint_slice(&mut buf)?;
    let ctx = read_varint_slice(&mut buf)?;
    if buf.is_empty() {
        return None;
    }
    Some((qsid, ctx, buf))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn auth_rate_limiter_locks_out_and_backs_off_per_ip() {
        let limiter = AuthRateLimiter::default();
        let ip1 = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 10));
        let ip2 = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 11));
        let t0 = Instant::now();

        for i in 1..AUTH_FAILURE_THRESHOLD {
            assert!(limiter.check_at(ip1, t0).is_ok());
            let out = limiter.record_failure_at(ip1, t0);
            assert_eq!(out.failures, i);
            assert_eq!(out.locked_out_secs, 0);
            assert_eq!(out.should_log, i == 1);
        }

        // Hitting threshold activates base lockout.
        let trip = limiter.record_failure_at(ip1, t0);
        assert_eq!(trip.failures, AUTH_FAILURE_THRESHOLD);
        assert_eq!(trip.locked_out_secs, AUTH_BASE_LOCKOUT.as_secs());
        assert!(!trip.should_log);

        // Locked out during window, while other IPs remain unaffected.
        let blocked = limiter
            .check_at(ip1, t0 + Duration::from_secs(5))
            .expect_err("ip1 must be locked out");
        assert!(blocked.locked_out_secs > 0);
        assert!(limiter.check_at(ip2, t0 + Duration::from_secs(5)).is_ok());

        // After base lockout expires, another failure escalates lockout (2x).
        let t_after = t0 + AUTH_BASE_LOCKOUT + Duration::from_secs(1);
        assert!(limiter.check_at(ip1, t_after).is_ok());
        let escalated = limiter.record_failure_at(ip1, t_after);
        assert_eq!(escalated.locked_out_secs, AUTH_BASE_LOCKOUT.as_secs() * 2);

        // Log throttling releases after AUTH_LOG_INTERVAL with suppressed count.
        let t_log = t0 + AUTH_LOG_INTERVAL + Duration::from_secs(1);
        let logged = limiter
            .check_at(ip1, t_log)
            .expect_err("still in escalated lockout");
        assert!(logged.should_log);
        assert!(logged.suppressed >= 1);

        // Successful auth clears lockout and failure streak.
        limiter.record_success(ip1);
        assert!(limiter.check_at(ip1, t_log).is_ok());
        let fresh = limiter.record_failure_at(ip1, t_log);
        assert_eq!(fresh.failures, 1);
        assert_eq!(fresh.locked_out_secs, 0);
        assert!(fresh.should_log);
    }

    #[test]
    fn auth_rate_limiter_bounds_tracked_ip_memory() {
        let limiter = AuthRateLimiter::default();
        let t0 = Instant::now();
        for idx in 0..(MAX_AUTH_TRACKED_IPS + 64) {
            let ip = IpAddr::V4(Ipv4Addr::from(0x0a00_0000u32 + idx as u32));
            let _ = limiter.record_failure_at(ip, t0 + Duration::from_millis(idx as u64));
        }
        assert!(limiter.entries.lock().len() <= MAX_AUTH_TRACKED_IPS);
    }
}
