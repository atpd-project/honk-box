//! Tsubasa v2 (`v314.03`) outbound handler adapter backed by [`honk_tsubasa`].

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use honk_config::node::{Node, TsubasaConfig};
use honk_tsubasa::{
    ClientConfig, MAX_PATHS, ObfsMode, TsubasaClient, TsubasaDatagram, UdpSocketFactory,
};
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
        honk_tsubasa::tune_udp_socket(&sock);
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ClientCacheKey {
    node_id: Uuid,
    server_addr: SocketAddr,
    config_fingerprint: [u8; 32],
}

fn client_config_fingerprint(cfg: &ClientConfig) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&(cfg.password.len() as u64).to_be_bytes());
    hasher.update(cfg.password.as_bytes());
    let obfs_tag = match cfg.obfs {
        ObfsMode::None => 0u8,
        ObfsMode::Random => 1u8,
        ObfsMode::Tls => 2u8,
    };
    hasher.update(&[obfs_tag, u8::from(cfg.fec), cfg.paths]);
    let site = cfg.look_site.as_deref().unwrap_or_default();
    hasher.update(&(site.len() as u64).to_be_bytes());
    hasher.update(site.as_bytes());
    hasher.update(&cfg.mtu.to_be_bytes());
    hasher.update(&(cfg.server_ports.len() as u64).to_be_bytes());
    for &port in &cfg.server_ports {
        hasher.update(&port.to_be_bytes());
    }
    hasher.update(&(cfg.also.len() as u64).to_be_bytes());
    for addr in &cfg.also {
        match addr.ip() {
            IpAddr::V4(v4) => {
                hasher.update(&[4u8]);
                hasher.update(&v4.octets());
            }
            IpAddr::V6(v6) => {
                hasher.update(&[6u8]);
                hasher.update(&v6.octets());
            }
        }
        hasher.update(&addr.port().to_be_bytes());
    }
    *hasher.finalize().as_bytes()
}

/// Tsubasa v2 outbound handler sharing one [`TsubasaClient`] per
/// `(node.id, server_addr, config_fingerprint)`.
#[derive(Default)]
pub struct TsubasaHandler {
    clients: Mutex<HashMap<ClientCacheKey, Arc<TsubasaClient>>>,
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
        let also_addrs = resolve_also_addrs(&cfg.also, connect_timeout).await?;
        let client_cfg = build_client_config(server_addr, cfg, also_addrs, connect_timeout)?;
        let key = ClientCacheKey {
            node_id: node.id,
            server_addr,
            config_fingerprint: client_config_fingerprint(&client_cfg),
        };

        let mut guard = self.clients.lock();
        if let Some(existing) = guard.get(&key) {
            return Ok(Arc::clone(existing));
        }

        let client = Arc::new(TsubasaClient::new(
            client_cfg,
            Arc::new(MarkedUdpSocketFactory),
        ));
        guard.insert(key, Arc::clone(&client));
        Ok(client)
    }

    /// Gracefully close all cached client sessions.
    #[cfg(test)]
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

fn parse_also_entry(raw: &str) -> anyhow::Result<Result<SocketAddr, (String, u16)>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        anyhow::bail!("tsubasa outbound 'also' contains an empty endpoint");
    }
    if let Ok(sa) = trimmed.parse::<SocketAddr>() {
        if sa.port() == 0 {
            anyhow::bail!("tsubasa outbound 'also' endpoint '{trimmed}' has invalid port 0");
        }
        return Ok(Ok(sa));
    }
    let (host, port_str) = if let Some(rest) = trimmed.strip_prefix('[') {
        let Some((h, tail)) = rest.split_once(']') else {
            anyhow::bail!("tsubasa outbound 'also' endpoint '{trimmed}' is invalid");
        };
        let Some(p) = tail.strip_prefix(':') else {
            anyhow::bail!("tsubasa outbound 'also' endpoint '{trimmed}' is missing port");
        };
        (h, p)
    } else {
        let Some((h, p)) = trimmed.rsplit_once(':') else {
            anyhow::bail!("tsubasa outbound 'also' endpoint '{trimmed}' must be host:port");
        };
        (h, p)
    };
    let port: u16 = port_str.parse().map_err(|_| {
        anyhow::anyhow!("tsubasa outbound 'also' endpoint '{trimmed}' has invalid port")
    })?;
    if host.is_empty() || port == 0 {
        anyhow::bail!(
            "tsubasa outbound 'also' endpoint '{trimmed}' must have non-empty host and non-zero port"
        );
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        Ok(Ok(SocketAddr::new(ip, port)))
    } else {
        Ok(Err((host.to_owned(), port)))
    }
}

async fn resolve_also_addrs(
    entries: &[String],
    timeout: Duration,
) -> anyhow::Result<Vec<SocketAddr>> {
    let mut resolved = Vec::with_capacity(entries.len());
    for entry in entries {
        match parse_also_entry(entry)? {
            Ok(sa) => resolved.push(sa),
            Err((host, port)) => {
                let mut addrs =
                    tokio::time::timeout(timeout, tokio::net::lookup_host((host.as_str(), port)))
                        .await
                        .map_err(|_| {
                            anyhow::anyhow!(
                                "tsubasa 'also' DNS resolve timed out for '{host}:{port}'"
                            )
                        })??;
                let addr = addrs.next().ok_or_else(|| {
                    anyhow::anyhow!(
                        "tsubasa 'also' endpoint '{host}:{port}' resolved to no addresses"
                    )
                })?;
                resolved.push(addr);
            }
        }
    }
    Ok(resolved)
}

fn build_client_config(
    server_addr: SocketAddr,
    cfg: &TsubasaConfig,
    also_addrs: Vec<SocketAddr>,
    connect_timeout: Duration,
) -> anyhow::Result<ClientConfig> {
    if let Some(transport) = cfg
        .transport
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && !transport.eq_ignore_ascii_case("udp")
    {
        anyhow::bail!(
            "tsubasa outbound transport '{transport}' is not supported yet (only 'udp' is supported)"
        );
    }
    if let Some(look) = cfg
        .look
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"))
        && !look.eq_ignore_ascii_case("quic")
    {
        anyhow::bail!("tsubasa outbound option 'look' ('{look}') is not supported yet");
    }
    let look_site = look_site(cfg)?;
    for (field, value) in [
        ("sni", cfg.sni.as_deref().filter(|_| look_site.is_none())),
        ("hello", cfg.hello.as_deref()),
        ("via", cfg.via.as_deref()),
        ("max_rate", cfg.max_rate.as_deref()),
        ("ip", cfg.ip.as_deref()),
    ] {
        if value.map(str::trim).is_some_and(|v| !v.is_empty()) {
            anyhow::bail!("tsubasa outbound option '{field}' is not supported yet");
        }
    }
    if cfg.streams == Some(false) {
        anyhow::bail!("tsubasa outbound 'streams: false' is not supported yet");
    }

    let mut client_cfg = ClientConfig::new(server_addr, cfg.password.clone());
    if let Some(paths) = cfg.paths {
        if paths == 0 || usize::from(paths) > MAX_PATHS {
            anyhow::bail!("tsubasa outbound 'paths' ({paths}) must be in 1..={MAX_PATHS}");
        }
        client_cfg.paths = paths;
    }
    for &port in &cfg.server_ports {
        if port == 0 {
            anyhow::bail!("tsubasa outbound 'server_ports' contains invalid port 0");
        }
    }
    client_cfg.server_ports = cfg.server_ports.clone();
    client_cfg.also = also_addrs;
    client_cfg.obfs = resolve_obfs_mode(cfg);
    client_cfg.look_site = look_site;
    if client_cfg.look_site.is_some() {
        if client_cfg.obfs.is_enabled() {
            anyhow::bail!("tsubasa outbound 'look: quic' takes the place of 'obfs'; set one only");
        }
        if client_cfg.paths > 1
            || !client_cfg.server_ports.is_empty()
            || !client_cfg.also.is_empty()
        {
            anyhow::bail!(
                "tsubasa outbound 'look: quic' is not supported yet with 'paths' above 1, \
                 'server_ports' or 'also'"
            );
        }
    }
    if let Some(fec) = cfg.fec {
        client_cfg.fec = fec;
    }
    if let Some(mtu) = cfg.mtu {
        client_cfg.mtu = mtu;
    }
    client_cfg.handshake_timeout = connect_timeout;
    Ok(client_cfg)
}

/// The site that `look: quic` names in its hello.
fn look_site(cfg: &TsubasaConfig) -> anyhow::Result<Option<String>> {
    if !(cfg.look.as_deref()).is_some_and(|look| look.trim().eq_ignore_ascii_case("quic")) {
        return Ok(None);
    }
    let name = cfg.sni.as_deref().map_or("", str::trim);
    let label = |l: &str| {
        (1..=63).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    let valid = name.contains('.')
        && name.len() <= 253
        && name.split('.').all(label)
        && name.parse::<IpAddr>().is_err();
    if !valid {
        anyhow::bail!(
            "tsubasa outbound 'look: quic' requires 'sni', the host name of a site that speaks \
             HTTP/3"
        );
    }
    Ok(Some(name.to_ascii_lowercase()))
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
        let timeout = Duration::from_secs(3);
        let client = match self.client_for(node, timeout).await {
            Ok(c) => c,
            Err(err) => {
                debug!(
                    "Tsubasa connectivity test failed for {}: {}",
                    node.name, err
                );
                return false;
            }
        };
        match tokio::time::timeout(timeout, client.open_tcp("1.1.1.1:80")).await {
            Ok(Ok(_stream)) => true,
            Ok(Err(err)) => {
                debug!(
                    "Tsubasa connectivity handshake failed for {}: {}",
                    node.name, err
                );
                false
            }
            Err(_) => {
                debug!("Tsubasa connectivity test timed out for {}", node.name);
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_cfg() -> TsubasaConfig {
        TsubasaConfig {
            password: "secret".to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn build_client_config_accepts_supported_m1_and_m2_fields() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let also_addr: SocketAddr = "127.0.0.2:8443".parse().unwrap();
        let mut cfg = base_cfg();
        cfg.transport = Some("udp".to_owned());
        cfg.look = Some("none".to_owned());
        cfg.paths = Some(4);
        cfg.server_ports = vec![443, 8443];
        cfg.also = vec![also_addr.to_string()];
        cfg.streams = Some(true);
        cfg.obfs = Some(true);
        cfg.obfs_prefix = Some("tls".to_owned());
        cfg.fec = Some(false);
        cfg.mtu = Some(1280);

        let built =
            build_client_config(addr, &cfg, vec![also_addr], Duration::from_secs(5)).unwrap();
        assert_eq!(built.obfs, ObfsMode::Tls);
        assert!(!built.fec);
        assert_eq!(built.mtu, 1280);
        assert_eq!(built.paths, 4);
        assert_eq!(built.server_ports, vec![443, 8443]);
        assert_eq!(built.also, vec![also_addr]);
    }

    #[test]
    fn parse_also_entry_validates_ip_domain_and_rejects_invalid() {
        assert_eq!(
            parse_also_entry("127.0.0.1:8443").unwrap(),
            Ok("127.0.0.1:8443".parse().unwrap())
        );
        assert_eq!(
            parse_also_entry("[::1]:8443").unwrap(),
            Ok("[::1]:8443".parse().unwrap())
        );
        assert_eq!(
            parse_also_entry("alt.example.com:8443").unwrap(),
            Err(("alt.example.com".to_owned(), 8443))
        );
        assert!(parse_also_entry("").is_err());
        assert!(parse_also_entry("missing-port").is_err());
        assert!(parse_also_entry("127.0.0.1:0").is_err());
    }

    #[test]
    fn build_client_config_fails_closed_on_unsupported_fields() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        type Case = (&'static str, fn(&mut TsubasaConfig));
        let cases: &[Case] = &[
            ("transport=faketcp", |c| {
                c.transport = Some("faketcp".to_owned())
            }),
            ("look=tls", |c| c.look = Some("tls".to_owned())),
            ("sni", |c| c.sni = Some("cdn.example.com".to_owned())),
            ("hello", |c| c.hello = Some("browser".to_owned())),
            ("via", |c| c.via = Some("hop-secret".to_owned())),
            ("max_rate", |c| c.max_rate = Some("100mbps".to_owned())),
            ("ip", |c| c.ip = Some("10.0.0.2/24".to_owned())),
            ("streams=false", |c| c.streams = Some(false)),
        ];

        for &(label, mutate) in cases {
            let mut cfg = base_cfg();
            mutate(&mut cfg);
            let err = build_client_config(addr, &cfg, Vec::new(), Duration::from_secs(5))
                .expect_err(&format!("expected fail-closed rejection for {label}"));
            assert!(
                err.to_string().contains("not supported"),
                "unexpected error for {label}: {err}"
            );
        }

        let mut bad_paths_zero = base_cfg();
        bad_paths_zero.paths = Some(0);
        assert!(
            build_client_config(addr, &bad_paths_zero, Vec::new(), Duration::from_secs(5)).is_err()
        );

        let mut bad_paths_hi = base_cfg();
        bad_paths_hi.paths = Some((MAX_PATHS as u8) + 1);
        assert!(
            build_client_config(addr, &bad_paths_hi, Vec::new(), Duration::from_secs(5)).is_err()
        );

        let mut bad_port = base_cfg();
        bad_port.server_ports = vec![0];
        assert!(build_client_config(addr, &bad_port, Vec::new(), Duration::from_secs(5)).is_err());
    }

    #[test]
    fn look_quic_needs_a_site_and_nothing_that_it_replaces() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let build = |mutate: fn(&mut TsubasaConfig)| {
            let mut cfg = base_cfg();
            cfg.look = Some("quic".to_owned());
            cfg.sni = Some("WWW.Example.com".to_owned());
            mutate(&mut cfg);
            let also = if cfg.also.is_empty() {
                vec![]
            } else {
                vec![addr]
            };
            build_client_config(addr, &cfg, also, Duration::from_secs(5))
        };
        let built = build(|_| {}).unwrap();
        assert_eq!(built.look_site.as_deref(), Some("www.example.com"));
        assert!(build(|c| c.paths = Some(1)).is_ok());
        let plain =
            build_client_config(addr, &base_cfg(), Vec::new(), Duration::from_secs(5)).unwrap();
        assert_ne!(
            client_config_fingerprint(&built),
            client_config_fingerprint(&plain)
        );
        let other = build(|c| c.sni = Some("www.example.net".to_owned())).unwrap();
        assert_ne!(
            client_config_fingerprint(&built),
            client_config_fingerprint(&other)
        );
        let refused: [fn(&mut TsubasaConfig); 9] = [
            |c| c.sni = None,
            |c| c.sni = Some("192.0.2.1".to_owned()),
            |c| c.sni = Some("localhost".to_owned()),
            |c| c.sni = Some("a b.example".to_owned()),
            |c| c.sni = Some("a..example".to_owned()),
            |c| c.obfs = Some(true),
            |c| c.paths = Some(2),
            |c| c.server_ports = vec![443],
            |c| c.also = vec!["127.0.0.1:443".to_owned()],
        ];
        for (i, mutate) in refused.into_iter().enumerate() {
            assert!(build(mutate).is_err(), "{i}");
        }
    }

    #[test]
    fn client_config_fingerprint_changes_with_credentials_and_options() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let a = build_client_config(addr, &base_cfg(), Vec::new(), Duration::from_secs(5)).unwrap();
        let mut b = a.clone();
        b.password = "rotated-secret".to_owned();
        let mut c = a.clone();
        c.obfs = ObfsMode::Tls;
        let mut d = a.clone();
        d.fec = !a.fec;
        let mut e = a.clone();
        e.mtu = 1200;
        let mut f = a.clone();
        f.paths = 4;
        let mut g = a.clone();
        g.server_ports = vec![443, 8443];
        let mut h = a.clone();
        h.also = vec!["127.0.0.2:8443".parse().unwrap()];

        let fa = client_config_fingerprint(&a);
        assert_ne!(fa, client_config_fingerprint(&b));
        assert_ne!(fa, client_config_fingerprint(&c));
        assert_ne!(fa, client_config_fingerprint(&d));
        assert_ne!(fa, client_config_fingerprint(&e));
        assert_ne!(fa, client_config_fingerprint(&f));
        assert_ne!(fa, client_config_fingerprint(&g));
        assert_ne!(fa, client_config_fingerprint(&h));
    }
}
