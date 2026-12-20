//! TrustTunnel HTTP/2 CONNECT outbound handler adapter.
//!
//! Phase 1 supports HTTP/2 over BoringSSL with `Basic` authentication, custom
//! `headers` (including `<random-string>` expansion), and TCP `CONNECT`.
//! HTTP/3 (QUIC) and client-side `client_random_auth_key` ClientHello injection
//! fail closed until Phase 2.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use honk_config::node::{Node, TrustTunnelConfig};
use tokio::net::TcpStream;
use tracing::debug;

use super::{AsyncReadWrite, ProbeableOutbound, ProxyStream, TcpOutbound, TunnelDialOptions};

/// TrustTunnel proxy outbound handler.
#[derive(Default)]
pub struct TrustTunnelHandler;

impl TrustTunnelHandler {
    pub fn new() -> Self {
        Self
    }
}

fn ensure_phase1_supported(config: &TrustTunnelConfig) -> anyhow::Result<()> {
    if config.quic {
        anyhow::bail!("TrustTunnel HTTP/3 (QUIC) outbound is not implemented yet (Phase 2)");
    }
    if config.client_random_auth_key.is_some() {
        anyhow::bail!(
            "TrustTunnel outbound client_random_auth_key injection is not implemented yet (Phase 2)"
        );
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
    let extra_headers: Vec<(String, String)> = config
        .headers
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let authority = format_authority(target, target_domain);

    let mut tls_node = node.clone();
    if let Some(tls) = tls_node.tls_mut() {
        tls.enabled = true;
        if tls.alpn.is_empty() {
            tls.alpn = vec!["h2".to_owned()];
        }
    }
    let connector = honk_transport::tls::build_connector(&tls_node)?;
    let sni = tls_node.tls_server_name();

    let tls_stream = tokio::time::timeout(connect_timeout, async {
        connector.connect(&sni, carrier).await
    })
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel TLS handshake timed out"))?
    .map_err(|err| anyhow::anyhow!("TrustTunnel TLS handshake failed: {err}"))?;

    let (mut sender, conn) = tokio::time::timeout(
        connect_timeout,
        h2::client::Builder::new()
            .initial_window_size(4 * 1024 * 1024)
            .initial_connection_window_size(8 * 1024 * 1024)
            .max_frame_size(64 * 1024)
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

    let stream = tokio::time::timeout(
        connect_timeout,
        honk_proto_trusttunnel::connect_tcp(&mut sender, &authority, &auth_header, &extra_headers),
    )
    .await
    .map_err(|_| anyhow::anyhow!("TrustTunnel CONNECT timed out"))?
    .map_err(|err| anyhow::anyhow!("TrustTunnel CONNECT failed: {err}"))?;

    Ok(ProxyStream {
        stream: Box::new(stream),
        target_addr: target,
        target_domain: target_domain.map(str::to_owned),
    })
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
        let config = node
            .trust_tunnel()
            .ok_or_else(|| anyhow::anyhow!("node is not configured as TrustTunnel"))?;
        ensure_phase1_supported(config)?;
        let addr = format!("{}:{}", node.host(), node.port);
        let tcp = honk_transport::dialer::OutboundDialer::from_node(node, connect_timeout)
            .connect_proxy_tcp(&addr)
            .await?;
        establish_h2_connect(node, config, tcp, target, target_domain, connect_timeout).await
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
        ensure_phase1_supported(config)?;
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
        ensure_phase1_supported(config)?;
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
impl ProbeableOutbound for TrustTunnelHandler {}
