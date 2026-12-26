//! TrustTunnel HTTP/2 CONNECT outbound handler adapter with per-node H2
//! connection pooling.
//!
//! Supports HTTP/2 over BoringSSL with `Basic` authentication, custom
//! `headers` (including `<random-string>` expansion), connection reuse across
//! concurrent TCP `CONNECT` streams, and TCP-only compatibility with Surge
//! servers. UDP travels in `_udp2` streams of the same sessions.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use h2::client::SendRequest;
use honk_config::node::{Node, TrustTunnelConfig};
use parking_lot::Mutex;
use tokio::net::TcpStream;
use tracing::debug;
use uuid::Uuid;

use super::{
    AsyncReadWrite, MultiTargetTransport, PacketOutbound, PacketTransport, PreparedUdpTransport,
    ProbeableOutbound, ProxyStream, SharedSourceOutbound, TcpOutbound, TunnelDialOptions,
    trusttunnel_udp::Udp2Transport,
};
use crate::runtime::flow_observation::{Milestone, milestone};

/// The server answered `CONNECT` with an error status, so its connection works.
#[derive(Debug, thiserror::Error)]
#[error("TrustTunnel CONNECT failed: {0}")]
struct ConnectRejected(std::io::Error);

struct NodeH2Pool {
    next: AtomicUsize,
    senders: Mutex<Vec<SendRequest<Bytes>>>,
}

impl NodeH2Pool {
    fn new() -> Self {
        Self {
            next: AtomicUsize::new(0),
            senders: Mutex::new(Vec::new()),
        }
    }

    fn pick(&self, max_conns: usize) -> Option<(SendRequest<Bytes>, usize)> {
        let senders = self.senders.lock();
        if senders.len() < max_conns || senders.is_empty() {
            return None;
        }
        let idx = self.next.fetch_add(1, Ordering::Relaxed) % senders.len();
        Some((senders[idx].clone(), idx))
    }

    fn insert(&self, sender: SendRequest<Bytes>, max_conns: usize) {
        let mut senders = self.senders.lock();
        if senders.len() < max_conns {
            senders.push(sender);
        } else if !senders.is_empty() {
            let idx = self.next.fetch_add(1, Ordering::Relaxed) % senders.len();
            senders[idx] = sender;
        }
    }

    fn evict(&self, idx: usize) {
        let mut senders = self.senders.lock();
        if idx < senders.len() {
            senders.swap_remove(idx);
        }
    }
}

/// TrustTunnel proxy outbound handler with per-node HTTP/2 and HTTP/3 session pooling.
#[derive(Default)]
pub struct TrustTunnelHandler {
    pools: Mutex<HashMap<Uuid, Arc<NodeH2Pool>>>,
    h3_pool: super::trusttunnel_h3::H3Pool,
}

impl TrustTunnelHandler {
    pub fn new() -> Self {
        Self {
            pools: Mutex::new(HashMap::new()),
            h3_pool: super::trusttunnel_h3::H3Pool::new(),
        }
    }

    fn pool_for(&self, id: Uuid) -> Arc<NodeH2Pool> {
        let mut map = self.pools.lock();
        Arc::clone(map.entry(id).or_insert_with(|| Arc::new(NodeH2Pool::new())))
    }

    /// A `CONNECT` stream for `authority` on a pooled session of the node.
    async fn connect(
        &self,
        node: &Node,
        authority: &str,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let config = node
            .trust_tunnel()
            .ok_or_else(|| anyhow::anyhow!("node is not configured as TrustTunnel"))?;
        let auth_header = build_auth_header(config)?;
        let extra_headers = build_extra_headers(config);

        if config.quic {
            return super::trusttunnel_h3::dial(
                &self.h3_pool,
                super::trusttunnel_h3::H3ConnectRequest {
                    node,
                    config,
                    authority,
                    auth_header: &auth_header,
                    extra_headers: &extra_headers,
                    target,
                    target_domain,
                    connect_timeout,
                },
            )
            .await;
        }
        let max_conns = config.effective_max_connections() as usize;
        let pool = self.pool_for(node.id);

        // Reuse pooled H2 sessions up to max_connections (slashes connect p50 and keeps 4-stream parallel).
        if let Some((mut sender, idx)) = pool.pick(max_conns) {
            match connect_via_sender(
                &mut sender,
                authority,
                &auth_header,
                &extra_headers,
                target,
                target_domain,
                connect_timeout,
            )
            .await
            {
                Ok(stream) => return Ok(stream),
                Err(err) if err.is::<ConnectRejected>() => return Err(err),
                Err(_) => pool.evict(idx),
            }
        }

        let addr = format!("{}:{}", node.host(), node.port);
        let tcp = honk_transport::dialer::OutboundDialer::from_node(node, connect_timeout)
            .connect_proxy_tcp(&addr)
            .await?;
        let mut sender = open_h2_session(node, tcp, connect_timeout).await?;
        let stream = connect_via_sender(
            &mut sender,
            authority,
            &auth_header,
            &extra_headers,
            target,
            target_domain,
            connect_timeout,
        )
        .await;
        if !matches!(&stream, Err(err) if !err.is::<ConnectRejected>()) {
            pool.insert(sender, max_conns);
        }
        stream
    }

    async fn open_udp2(
        &self,
        node: &Node,
        requested: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<Udp2Transport>> {
        // A `_udp2` frame can only name an address.
        let target = match target_domain {
            Some(domain) if requested.ip().is_unspecified() => {
                let ip = honk_transport::bootstrap::resolve(domain)
                    .await?
                    .into_iter()
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("no address found for '{domain}'"))?;
                SocketAddr::new(ip, requested.port())
            }
            _ => requested,
        };
        let authority = honk_proto_trusttunnel::UDP_PSEUDO_HOST;
        let stream = self
            .connect(node, authority, target, None, connect_timeout)
            .await?
            .stream;
        milestone(Milestone::TransportReady);
        Ok(Arc::new(Udp2Transport::new(stream, requested, target)))
    }
}

fn ensure_h2_carrier(config: &TrustTunnelConfig) -> anyhow::Result<()> {
    if config.quic {
        anyhow::bail!("TrustTunnel HTTP/3 (QUIC) requires a UDP dial path, not a TCP carrier");
    }
    Ok(())
}

fn format_authority(target: SocketAddr, target_domain: Option<&str>) -> String {
    if let Some(domain) = target_domain.filter(|d| !d.trim().is_empty()) {
        if domain.contains(':') && !domain.starts_with('[') {
            format!("[{domain}]:{}", target.port())
        } else {
            format!("{domain}:{}", target.port())
        }
    } else {
        target.to_string()
    }
}

fn build_auth_header(config: &TrustTunnelConfig) -> anyhow::Result<String> {
    let username = config
        .username
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| anyhow::anyhow!("TrustTunnel requires non-empty username"))?;
    let password = config
        .password
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow::anyhow!("TrustTunnel requires non-empty password"))?;
    Ok(honk_proto_trusttunnel::encode_basic_auth(
        username, password,
    ))
}

fn build_extra_headers(config: &TrustTunnelConfig) -> Vec<(String, String)> {
    config
        .headers
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

async fn open_h2_session<S>(
    node: &Node,
    carrier: S,
    connect_timeout: Duration,
) -> anyhow::Result<SendRequest<Bytes>>
where
    S: AsyncReadWrite + Unpin + Send + 'static,
{
    let mut tls_node = node.clone();
    if let Some(tls) = tls_node.tls_mut() {
        tls.enabled = true;
        if tls.alpn.is_empty() {
            tls.alpn = vec!["h2".to_owned()];
        }
    }
    let connector = honk_transport::tls::build_connector(&tls_node)?;
    let sni = tls_node.tls_server_name();
    let client_random = match node
        .trust_tunnel()
        .and_then(|tt| tt.client_random_auth_key.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(hex) => Some(
            honk_proto_trusttunnel::ClientRandomAuthKey::from_hex(hex)
                .map_err(|err| anyhow::anyhow!("invalid client_random_auth_key: {err}"))?
                .generate_client_random(&sni),
        ),
        None => None,
    };

    let tls_stream = tokio::time::timeout(connect_timeout, async {
        match client_random {
            Some(random) => {
                connector
                    .connect_with_client_random(&sni, carrier, random)
                    .await
            }
            None => connector.connect(&sni, carrier).await,
        }
    })
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel TLS handshake timed out"))?
    .map_err(|err| anyhow::anyhow!("TrustTunnel TLS handshake failed: {err}"))?;

    let (sender, conn) = tokio::time::timeout(
        connect_timeout,
        h2::client::Builder::new()
            .initial_window_size(16 * 1024 * 1024)
            .initial_connection_window_size(32 * 1024 * 1024)
            .max_frame_size(64 * 1024)
            .max_send_buffer_size(2 * 1024 * 1024)
            .handshake::<_, Bytes>(tls_stream),
    )
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel H2 handshake timed out"))?
    .map_err(|err| anyhow::anyhow!("TrustTunnel H2 handshake failed: {err}"))?;

    let node_name = node.name.clone();
    tokio::spawn(async move {
        if let Err(err) = conn.await {
            debug!(node = %node_name, error = %err, "TrustTunnel H2 connection closed");
        }
    });

    Ok(sender)
}

async fn connect_via_sender(
    sender: &mut SendRequest<Bytes>,
    authority: &str,
    auth_header: &str,
    extra_headers: &[(String, String)],
    target: SocketAddr,
    target_domain: Option<&str>,
    connect_timeout: Duration,
) -> anyhow::Result<ProxyStream> {
    let mut ready = tokio::time::timeout(connect_timeout, sender.clone().ready())
        .await
        .map_err(|_| anyhow::anyhow!("TrustTunnel H2 sender ready timed out"))?
        .map_err(|err| anyhow::anyhow!("TrustTunnel H2 sender closed: {err}"))?;
    let stream = tokio::time::timeout(
        connect_timeout,
        honk_proto_trusttunnel::connect_tcp(&mut ready, authority, auth_header, extra_headers),
    )
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel CONNECT timed out"))?
    .map_err(|err| match err.kind() {
        std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::PermissionDenied => {
            ConnectRejected(err).into()
        }
        _ => anyhow::anyhow!("TrustTunnel CONNECT failed: {err}"),
    })?;

    Ok(ProxyStream {
        stream: Box::new(stream),
        target_addr: target,
        target_domain: target_domain.map(str::to_owned),
    })
}

async fn establish_h2_connect<S>(
    node: &Node,
    config: &TrustTunnelConfig,
    carrier: S,
    target: SocketAddr,
    target_domain: Option<&str>,
    connect_timeout: Duration,
) -> anyhow::Result<ProxyStream>
where
    S: AsyncReadWrite + Unpin + Send + 'static,
{
    let auth_header = build_auth_header(config)?;
    let extra_headers = build_extra_headers(config);
    let authority = format_authority(target, target_domain);
    let mut sender = open_h2_session(node, carrier, connect_timeout).await?;
    connect_via_sender(
        &mut sender,
        &authority,
        &auth_header,
        &extra_headers,
        target,
        target_domain,
        connect_timeout,
    )
    .await
}

#[async_trait]
impl TcpOutbound for TrustTunnelHandler {
    fn confirms_target_on_open(&self) -> bool {
        true
    }

    async fn dial(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let authority = format_authority(target, target_domain);
        self.connect(node, &authority, target, target_domain, connect_timeout)
            .await
    }

    async fn dial_with_tcp(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        tcp: TcpStream,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let config = node
            .trust_tunnel()
            .ok_or_else(|| anyhow::anyhow!("node is not configured as TrustTunnel"))?;
        ensure_h2_carrier(config)?;
        establish_h2_connect(node, config, tcp, target, target_domain, connect_timeout).await
    }

    async fn dial_over(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        carrier: Box<dyn AsyncReadWrite>,
        target: SocketAddr,
        target_domain: Option<&str>,
        options: TunnelDialOptions,
    ) -> anyhow::Result<ProxyStream> {
        let node = runtime.node.as_ref();
        let config = node
            .trust_tunnel()
            .ok_or_else(|| anyhow::anyhow!("node is not configured as TrustTunnel"))?;
        ensure_h2_carrier(config)?;
        establish_h2_connect(
            node,
            config,
            carrier,
            target,
            target_domain,
            options.connect_timeout,
        )
        .await
    }
}

#[async_trait]
impl PacketOutbound for TrustTunnelHandler {
    async fn dial_udp_transport(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<dyn PacketTransport>> {
        let transport = self
            .open_udp2(node, target, target_domain, connect_timeout)
            .await?;
        Ok(transport)
    }
}

#[async_trait]
impl SharedSourceOutbound for TrustTunnelHandler {
    async fn prepare_shared_source(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
        _speculative: bool,
    ) -> anyhow::Result<PreparedUdpTransport<dyn MultiTargetTransport>> {
        let transport = self
            .open_udp2(&runtime.node, target, target_domain, connect_timeout)
            .await?;
        Ok(PreparedUdpTransport::ready(
            transport as Arc<dyn MultiTargetTransport>,
        ))
    }
}

#[async_trait]
impl ProbeableOutbound for TrustTunnelHandler {}
