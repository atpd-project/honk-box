//! TrustTunnel HTTP/3 (QUIC) `CONNECT` outbound helper with per-node H3
//! session pooling.
//!
//! Reuses `honk_transport::quic` (BoringSSL QUIC + BBR/CUBIC/NewReno).
//! Outbound `client_random_auth_key` injection over QUIC fails closed until a
//! dedicated `quinn_proto` ClientHello fixup hook is wired.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bytes::{Buf, Bytes};
use honk_config::node::{Node, TrustTunnelConfig};
use http::header::{HeaderName, HeaderValue, PROXY_AUTHORIZATION, USER_AGENT};
use http::{Method, Request, StatusCode, Uri};
use parking_lot::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::debug;
use uuid::Uuid;

use super::ProxyStream;

type H3Sender = h3::client::SendRequest<h3_quinn::OpenStreams, Bytes>;

struct NodeH3Pool {
    next: AtomicUsize,
    senders: Mutex<Vec<H3Sender>>,
}

impl NodeH3Pool {
    fn new() -> Self {
        Self {
            next: AtomicUsize::new(0),
            senders: Mutex::new(Vec::new()),
        }
    }

    fn pick(&self, max_conns: usize) -> Option<(H3Sender, usize)> {
        let senders = self.senders.lock();
        if senders.len() < max_conns || senders.is_empty() {
            return None;
        }
        let idx = self.next.fetch_add(1, Ordering::Relaxed) % senders.len();
        Some((senders[idx].clone(), idx))
    }

    fn insert(&self, sender: H3Sender, max_conns: usize) {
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
) -> anyhow::Result<H3Sender> {
    let opts = honk_transport::quic::QuicClientOptions {
        congestion: config
            .congestion_controller
            .as_deref()
            .map(|c| honk_transport::quic::congestion_factory(Some(c))),
        keep_alive: Some(Duration::from_secs(10)),
        initial_rtt: Some(Duration::from_millis(20)),
        stream_receive_window: Some(16 * 1024 * 1024),
        conn_receive_window: Some(32 * 1024 * 1024),
        ..Default::default()
    };
    let mut quic_node = node.clone();
    if let Some(tls) = quic_node.tls_mut() {
        tls.alpn.clear();
    }
    let client_cfg = honk_transport::quic::client_config(&quic_node, &[b"h3"], opts).await?;
    let resolution = honk_transport::bootstrap::resolve(node.host());
    let (resolved, selection) =
        honk_transport::flow_observation::observe_resolution(resolution).await;
    let addrs: Vec<SocketAddr> = resolved
        .map_err(|e| anyhow::anyhow!("resolve {}:{}: {e}", node.host(), node.port))?
        .into_iter()
        .map(|ip| SocketAddr::new(ip, node.port))
        .collect();
    anyhow::ensure!(
        !addrs.is_empty(),
        "resolve {}:{}: no addresses",
        node.host(),
        node.port
    );
    let server_name = node.tls_server_name().into_owned();
    let (conn, _endpoint) =
        honk_transport::address_race::race_resolved_addrs(&addrs, |server_addr| {
            let dial_config = client_cfg.clone();
            let server_name = server_name.clone();
            let selection = selection.as_ref();
            async move {
                #[cfg(windows)]
                let endpoint = {
                    let dialer =
                        honk_transport::dialer::OutboundDialer::from_node(node, connect_timeout);
                    if dialer.has_custom_socket_options() {
                        dialer.quic_endpoint(server_addr.is_ipv6(), 1252)?
                    } else {
                        honk_transport::quic::on_quic_thread(|runtime| {
                            honk_transport::quic::client_endpoint_with_runtime(
                                server_addr.is_ipv6(),
                                1252,
                                runtime,
                            )
                        })?
                    }
                };
                #[cfg(not(windows))]
                let endpoint = {
                    let dialer =
                        honk_transport::dialer::OutboundDialer::from_node(node, connect_timeout);
                    dialer.quic_endpoint(server_addr.is_ipv6(), 1252)?
                };
                if let Some(selection) = selection {
                    selection.selected_ip(server_addr.ip());
                }
                let connecting = endpoint.connect_with(dial_config, server_addr, &server_name)?;
                let conn = tokio::time::timeout(connect_timeout, connecting)
                    .await
                    .map_err(|_| anyhow::anyhow!("TrustTunnel H3 connect timed out"))??;
                Ok::<_, anyhow::Error>((conn, endpoint))
            }
        })
        .await
        .ok_or_else(|| anyhow::anyhow!("no reachable TrustTunnel H3 address"))??;

    let (mut driver, sender) = tokio::time::timeout(
        connect_timeout,
        h3::client::new(h3_quinn::Connection::new(conn)),
    )
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel H3 handshake timed out"))??;

    let node_name = node.name.clone();
    let driver_fut = async move {
        let err = driver.wait_idle().await;
        debug!(node = %node_name, error = %err, "TrustTunnel H3 connection closed");
    };
    #[cfg(windows)]
    honk_transport::quic::quic_thread().spawn(driver_fut);
    #[cfg(not(windows))]
    tokio::spawn(driver_fut);

    Ok(sender)
}

async fn connect_via_h3(
    sender: &mut H3Sender,
    authority: &str,
    auth_header: &str,
    extra_headers: &[(String, String)],
    target: SocketAddr,
    target_domain: Option<&str>,
    connect_timeout: Duration,
) -> anyhow::Result<ProxyStream> {
    let uri: Uri = authority
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid H3 CONNECT authority"))?;
    let mut builder = Request::builder().method(Method::CONNECT).uri(uri);
    builder = builder.header(
        PROXY_AUTHORIZATION,
        HeaderValue::from_str(auth_header).map_err(|_| anyhow::anyhow!("invalid auth header"))?,
    );
    if !extra_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"))
    {
        builder = builder.header(USER_AGENT, "TrustTunnel");
    }
    for (name, value) in extra_headers {
        let header_name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| anyhow::anyhow!("invalid custom header name"))?;
        let expanded = honk_proto_trusttunnel::expand_header_value(value);
        let header_val = HeaderValue::from_str(&expanded)
            .map_err(|_| anyhow::anyhow!("invalid custom header value"))?;
        builder = builder.header(header_name, header_val);
    }
    let req = builder.body(())?;

    let mut stream = tokio::time::timeout(connect_timeout, sender.send_request(req))
        .await
        .map_err(|_| anyhow::anyhow!("TrustTunnel H3 CONNECT send timed out"))??;
    let resp = tokio::time::timeout(connect_timeout, stream.recv_response())
        .await
        .map_err(|_| anyhow::anyhow!("TrustTunnel H3 CONNECT response timed out"))??;
    match resp.status() {
        StatusCode::OK => {}
        StatusCode::PROXY_AUTHENTICATION_REQUIRED => {
            anyhow::bail!("TrustTunnel H3 proxy authentication failed (407)");
        }
        status => {
            anyhow::bail!("TrustTunnel H3 CONNECT rejected with status {status}");
        }
    }

    let (client_io, server_io) = tokio::io::duplex(1024 * 1024);
    let (mut app_read, mut app_write) = tokio::io::split(server_io);
    let (mut h3_send, mut h3_recv) = stream.split();

    let tx_fut = async move {
        let mut buf = bytes::BytesMut::with_capacity(128 * 1024);
        loop {
            buf.reserve(128 * 1024);
            match app_read.read_buf(&mut buf).await {
                Ok(0) | Err(_) => {
                    let _ = h3_send.finish().await;
                    break;
                }
                Ok(_) => {
                    if h3_send.send_data(buf.split().freeze()).await.is_err() {
                        break;
                    }
                }
            }
        }
    };
    let rx_fut = async move {
        while let Ok(Some(mut chunk)) = h3_recv.recv_data().await {
            let bytes = chunk.copy_to_bytes(chunk.remaining());
            if app_write.write_all(&bytes).await.is_err() {
                break;
            }
        }
        let _ = app_write.shutdown().await;
    };
    #[cfg(windows)]
    {
        let handle = honk_transport::quic::quic_thread();
        handle.spawn(tx_fut);
        handle.spawn(rx_fut);
    }
    #[cfg(not(windows))]
    {
        tokio::spawn(tx_fut);
        tokio::spawn(rx_fut);
    }

    Ok(ProxyStream {
        stream: Box::new(client_io),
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
    let max_conns = req.config.effective_max_connections() as usize;
    let node_pool = pool.pool_for(req.node.id);
    if let Some((mut sender, idx)) = node_pool.pick(max_conns) {
        if let Ok(stream) = connect_via_h3(
            &mut sender,
            req.authority,
            req.auth_header,
            req.extra_headers,
            req.target,
            req.target_domain,
            req.connect_timeout,
        )
        .await
        {
            return Ok(stream);
        }
        node_pool.evict(idx);
    }

    let mut sender = open_h3_session(req.node, req.config, req.connect_timeout)
        .await
        .inspect_err(|err| {
            tracing::warn!(node = %req.node.name, error = %err, "TrustTunnel H3 session open failed");
        })?;
    let stream = connect_via_h3(
        &mut sender,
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
    })?;
    node_pool.insert(sender, max_conns);
    Ok(stream)
}
