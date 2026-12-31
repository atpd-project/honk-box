//! Tsubasa v2 (`v314.03`) outbound handler adapter backed by [`honk_tsubasa`].

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use honk_config::node::{Node, TsubasaConfig};
use honk_tsubasa::{ClientConfig, ObfsMode, TsubasaClient, TsubasaDatagram, UdpSocketFactory};
use parking_lot::Mutex;
use tokio::net::UdpSocket;
use tracing::debug;
use uuid::Uuid;

use super::{PacketOutbound, PacketTransport, ProbeableOutbound, ProxyStream, TcpOutbound};

/// [`UdpSocketFactory`] that binds outbound UDP sockets through
/// [`crate::udp_marked_bind`] so the gateway eBPF `bypass_mark()` invariant is
/// preserved.
#[derive(Debug, Default, Clone, Copy)]
struct MarkedUdpSocketFactory;

#[async_trait]
impl UdpSocketFactory for MarkedUdpSocketFactory {
    async fn bind_udp(
        &self,
        bind_addr: SocketAddr,
        _peer: SocketAddr,
    ) -> io::Result<Arc<UdpSocket>> {
        let sock = crate::udp_marked_bind(bind_addr).await?;
        Ok(Arc::new(sock))
    }
}

/// Framed UDP packet transport backed by a multiplexed [`TsubasaDatagram`] flow.
#[derive(Debug)]
pub struct TsubasaPacketTransport {
    datagram: TsubasaDatagram,
    relay_addr: SocketAddr,
}

#[async_trait]
impl PacketTransport for TsubasaPacketTransport {
    fn relay_addr(&self) -> SocketAddr {
        self.relay_addr
    }

    async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
        self.datagram
            .send(data)
            .await
            .map_err(|err| io::Error::new(io::ErrorKind::BrokenPipe, err))
    }

    async fn recv_packet(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let pkt = self
            .datagram
            .recv()
            .await
            .map_err(|err| io::Error::new(io::ErrorKind::ConnectionReset, err))?;
        if pkt.len() > buf.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "tsubasa datagram ({} bytes) exceeds buffer ({} bytes)",
                    pkt.len(),
                    buf.len()
                ),
            ));
        }
        buf[..pkt.len()].copy_from_slice(&pkt);
        Ok((pkt.len(), self.relay_addr))
    }
}

/// Tsubasa v2 outbound handler sharing one [`TsubasaClient`] per `(node.id, server_addr)`.
#[derive(Default)]
pub struct TsubasaHandler {
    clients: Mutex<HashMap<(Uuid, SocketAddr), Arc<TsubasaClient>>>,
}

impl TsubasaHandler {
    pub fn new() -> Self {
        Self::default()
    }

    async fn client_for(
        &self,
        node: &Node,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<TsubasaClient>> {
        let cfg = node
            .tsubasa()
            .ok_or_else(|| anyhow::anyhow!("node '{}' is not configured as Tsubasa", node.name))?;
        let server_addr = resolve_server_addr(node, connect_timeout).await?;
        let key = (node.id, server_addr);

        let mut guard = self.clients.lock();
        if let Some(existing) = guard.get(&key) {
            return Ok(Arc::clone(existing));
        }

        let client_cfg = build_client_config(server_addr, cfg, connect_timeout);
        let client = Arc::new(TsubasaClient::new(
            client_cfg,
            Arc::new(MarkedUdpSocketFactory),
        ));
        guard.insert(key, Arc::clone(&client));
        Ok(client)
    }

    /// Gracefully close all cached client sessions.
    pub async fn close_all(&self) {
        let clients: Vec<Arc<TsubasaClient>> = {
            let mut guard = self.clients.lock();
            guard.drain().map(|(_, c)| c).collect()
        };
        for client in clients {
            client.close().await;
        }
    }
}

fn build_client_config(
    server_addr: SocketAddr,
    cfg: &TsubasaConfig,
    connect_timeout: Duration,
) -> ClientConfig {
    let mut client_cfg = ClientConfig::new(server_addr, cfg.password.clone());
    client_cfg.obfs = resolve_obfs_mode(cfg);
    if let Some(fec) = cfg.fec {
        client_cfg.fec = fec;
    }
    if let Some(mtu) = cfg.mtu {
        client_cfg.mtu = mtu;
    }
    client_cfg.handshake_timeout = connect_timeout;
    client_cfg
}

fn resolve_obfs_mode(cfg: &TsubasaConfig) -> ObfsMode {
    if cfg.obfs == Some(false) {
        return ObfsMode::None;
    }
    match cfg
        .obfs_prefix
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("tls") => ObfsMode::Tls,
        Some("none") => ObfsMode::None,
        Some(other) if !other.is_empty() => ObfsMode::Random,
        _ if cfg.obfs == Some(true) => ObfsMode::Random,
        _ => ObfsMode::None,
    }
}

async fn resolve_server_addr(node: &Node, timeout: Duration) -> anyhow::Result<SocketAddr> {
    let host = node.host();
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(SocketAddr::new(ip, node.port));
    }
    let mut addrs = tokio::time::timeout(timeout, tokio::net::lookup_host((host, node.port)))
        .await
        .map_err(|_| anyhow::anyhow!("tsubasa DNS resolve timed out for '{host}'"))??;
    addrs.next().ok_or_else(|| {
        anyhow::anyhow!(
            "tsubasa server '{host}:{}' resolved to no addresses",
            node.port
        )
    })
}

fn format_target(target: SocketAddr, target_domain: Option<&str>) -> String {
    match target_domain.map(str::trim).filter(|d| !d.is_empty()) {
        Some(domain) => format!("{domain}:{}", target.port()),
        None => target.to_string(),
    }
}

#[async_trait]
impl TcpOutbound for TsubasaHandler {
    async fn dial(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let client = self.client_for(node, connect_timeout).await?;
        let target_str = format_target(target, target_domain);
        let stream = tokio::time::timeout(connect_timeout, client.open_tcp(&target_str))
            .await
            .map_err(|_| {
                anyhow::anyhow!("tsubasa open_tcp timed out after {connect_timeout:?}")
            })??;
        Ok(ProxyStream {
            stream: Box::new(stream),
            target_addr: target,
            target_domain: target_domain.map(str::to_owned),
        })
    }
}

#[async_trait]
impl PacketOutbound for TsubasaHandler {
    async fn dial_udp_transport(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<dyn PacketTransport>> {
        let client = self.client_for(node, connect_timeout).await?;
        let target_str = format_target(target, target_domain);
        let datagram = tokio::time::timeout(connect_timeout, client.open_udp(&target_str))
            .await
            .map_err(|_| {
                anyhow::anyhow!("tsubasa open_udp timed out after {connect_timeout:?}")
            })??;
        Ok(Arc::new(TsubasaPacketTransport {
            datagram,
            relay_addr: target,
        }))
    }
}

#[async_trait]
impl ProbeableOutbound for TsubasaHandler {
    async fn test_connectivity(&self, node: &Node) -> bool {
        match self.client_for(node, Duration::from_secs(3)).await {
            Ok(_) => true,
            Err(err) => {
                debug!(
                    "Tsubasa connectivity test failed for {}: {}",
                    node.name, err
                );
                false
            }
        }
    }
}
