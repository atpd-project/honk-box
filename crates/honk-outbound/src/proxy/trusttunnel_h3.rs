//! TrustTunnel HTTP/3 (QUIC) `CONNECT` outbound helper with per-node H3
//! session pooling and zero-`duplex` direct [`honk_proto_http::H3ConnectStream`].
//!
//! Reuses `honk_transport::quic` (BoringSSL QUIC + BBR/CUBIC/NewReno) and
//! `honk_proto_http`'s minimal RFC 9114 HTTP/3 `CONNECT` framing to avoid
//! `tokio::io::duplex` and per-stream bridge tasks. Outbound
//! `client_random_auth_key` injection over QUIC fails closed until a
//! dedicated `quinn_proto` ClientHello fixup hook is wired.

use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use honk_config::node::{Node, TrustTunnelConfig};
use honk_proto_http::{
    H3ConnectRejected, H3Session, dial_h3_session_with_options, open_h3_connect_stream,
};
use parking_lot::Mutex;
use uuid::Uuid;

use super::ProxyStream;

struct NodeH3Pool {
    next: AtomicUsize,
    sessions: Mutex<Vec<Arc<H3Session>>>,
    connect_lock: tokio::sync::Mutex<()>,
}

impl NodeH3Pool {
    fn new() -> Self {
        Self {
            next: AtomicUsize::new(0),
            sessions: Mutex::new(Vec::new()),
            connect_lock: tokio::sync::Mutex::new(()),
        }
    }

    fn pick(&self, max_conns: usize) -> Option<Arc<H3Session>> {
        let sessions = self.sessions.lock();
        if sessions.len() < max_conns || sessions.is_empty() {
            return None;
        }
        let idx = self.next.fetch_add(1, Ordering::Relaxed) % sessions.len();
        Some(Arc::clone(&sessions[idx]))
    }

    fn insert(&self, session: Arc<H3Session>, max_conns: usize) {
        let mut sessions = self.sessions.lock();
        if sessions.len() < max_conns {
            sessions.push(session);
        } else if !sessions.is_empty() {
            let idx = self.next.fetch_add(1, Ordering::Relaxed) % sessions.len();
            sessions[idx] = session;
        }
    }

    fn evict(&self, target: &Arc<H3Session>) {
        let mut sessions = self.sessions.lock();
        if let Some(pos) = sessions.iter().position(|s| Arc::ptr_eq(s, target)) {
            sessions.swap_remove(pos);
        }
    }
}

#[derive(Default)]
pub(super) struct H3Pool {
    pools: Mutex<HashMap<Uuid, Arc<NodeH3Pool>>>,
}

impl H3Pool {
    pub(super) fn new() -> Self {
        Self {
            pools: Mutex::new(HashMap::new()),
        }
    }

    fn pool_for(&self, id: Uuid) -> Arc<NodeH3Pool> {
        let mut map = self.pools.lock();
        Arc::clone(map.entry(id).or_insert_with(|| Arc::new(NodeH3Pool::new())))
    }
}

async fn open_h3_session(
    node: &Node,
    config: &TrustTunnelConfig,
    connect_timeout: Duration,
) -> anyhow::Result<Arc<H3Session>> {
    let opts = honk_transport::quic::QuicClientOptions {
        congestion: Some(
            honk_transport::quic::congestion_factory_with_initial_window(
                config.congestion_controller.as_deref().or(Some("bbr")),
                Some(256 * 1024),
            ),
        ),
        keep_alive: Some(Duration::from_secs(10)),
        initial_rtt: Some(Duration::from_millis(20)),
        max_udp_payload_size: Some(1452),
        stream_receive_window: Some(16 * 1024 * 1024),
        conn_receive_window: Some(32 * 1024 * 1024),
        ..Default::default()
    };
    let mut quic_node = node.clone();
    if let Some(tls) = quic_node.tls_mut() {
        tls.alpn.clear();
    }
    dial_h3_session_with_options(&quic_node, opts, connect_timeout).await
}

async fn connect_via_h3(
    session: &Arc<H3Session>,
    authority: &str,
    auth_header: &str,
    extra_headers: &[(String, String)],
    target: SocketAddr,
    target_domain: Option<&str>,
    connect_timeout: Duration,
) -> anyhow::Result<ProxyStream> {
    let mut headers = BTreeMap::new();
    let has_ua = extra_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"));
    if !has_ua {
        headers.insert("user-agent".to_owned(), "TrustTunnel".to_owned());
    }
    for (name, value) in extra_headers {
        headers.insert(
            name.to_ascii_lowercase(),
            honk_proto_trusttunnel::expand_header_value(value),
        );
    }

    let (_, stream) = tokio::time::timeout(
        connect_timeout,
        open_h3_connect_stream(session, authority, Some(auth_header), &headers, &[]),
    )
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel H3 CONNECT timed out"))??;

    Ok(ProxyStream {
        stream: Box::new(stream),
        target_addr: target,
        target_domain: target_domain.map(str::to_owned),
    })
}

pub(super) struct H3ConnectRequest<'a> {
    pub(super) node: &'a Node,
    pub(super) config: &'a TrustTunnelConfig,
    pub(super) authority: &'a str,
    pub(super) auth_header: &'a str,
    pub(super) extra_headers: &'a [(String, String)],
    pub(super) target: SocketAddr,
    pub(super) target_domain: Option<&'a str>,
    pub(super) connect_timeout: Duration,
}

pub(super) async fn dial(pool: &H3Pool, req: H3ConnectRequest<'_>) -> anyhow::Result<ProxyStream> {
    if req.config.client_random_auth_key.is_some() {
        anyhow::bail!(
            "TrustTunnel outbound client_random_auth_key is not yet supported over HTTP/3 (QUIC)"
        );
    }
    // QUIC multiplexes streams without TCP head-of-line blocking; default to 1
    // pooled QUIC session (like hy2/tuic) unless `max_connections` is explicitly set.
    let max_conns = req
        .config
        .max_connections
        .map_or(1, |n| (n as usize).clamp(1, 64));
    let node_pool = pool.pool_for(req.node.id);
    if let Some(session) = node_pool.pick(max_conns) {
        match connect_via_h3(
            &session,
            req.authority,
            req.auth_header,
            req.extra_headers,
            req.target,
            req.target_domain,
            req.connect_timeout,
        )
        .await
        {
            Ok(stream) => return Ok(stream),
            Err(err) if err.is::<H3ConnectRejected>() => return Err(err),
            Err(_) => node_pool.evict(&session),
        }
    }

    // Singleflight session creation so concurrent streams (e.g. `iperf3 -P 8`)
    // share one QUIC endpoint/connection instead of thundering-herding N endpoints.
    let session = {
        let _guard = node_pool.connect_lock.lock().await;
        if let Some(existing) = node_pool.pick(max_conns) {
            existing
        } else {
            let opened = open_h3_session(req.node, req.config, req.connect_timeout)
                .await
                .inspect_err(|err| {
                    tracing::warn!(node = %req.node.name, error = %err, "TrustTunnel H3 session open failed");
                })?;
            node_pool.insert(Arc::clone(&opened), max_conns);
            opened
        }
    };
    let stream = connect_via_h3(
        &session,
        req.authority,
        req.auth_header,
        req.extra_headers,
        req.target,
        req.target_domain,
        req.connect_timeout,
    )
    .await
    .inspect_err(|err| {
        tracing::warn!(node = %req.node.name, error = %err, "TrustTunnel H3 CONNECT failed");
    });
    if matches!(&stream, Err(err) if !err.is::<H3ConnectRejected>()) {
        node_pool.evict(&session);
    }
    stream
}
