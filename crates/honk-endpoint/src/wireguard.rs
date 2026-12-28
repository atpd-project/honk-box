//! WireGuard bidirectional multi-peer L3 endpoint (`WgPeerTunn` + `ShardedNetstack`).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use honk_adapter::{InboundRouter, PacketTransport};
use honk_config::endpoint::{EndpointType, WireGuardEndpointConfig};
use honk_config::node::{decode_wireguard_key, parse_wireguard_local_ip};
use honk_netstack::sharded::ShardedNetstack;
use honk_tailscale::wg::timers::{TunnResult, WgPeerTunn};
use honk_tailscale::wg::{UdpAdmission, WgRouter};
use honk_transport::ProxyStream;
use ipnet::IpNet;
use parking_lot::Mutex;
use tokio::net::UdpSocket;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;
use tracing::{debug, info, warn};

use crate::bridge::{L3Bridge, NetstackPacketTransport};
use crate::{Endpoint, EndpointStartStage};

const WG_TIMER_TICK: Duration = Duration::from_millis(250);
const WG_CLOSE_DRAIN_LIMIT: Duration = Duration::from_secs(2);

struct WgPeerState {
    tunn: WgPeerTunn,
    endpoint: Option<SocketAddr>,
    allowed_ips: Vec<IpNet>,
}

struct RunningState {
    netstack: Arc<ShardedNetstack>,
    task: JoinHandle<()>,
    tracker: TaskTracker,
    cancel: watch::Sender<bool>,
}

pub struct WireGuardEndpoint {
    cfg: WireGuardEndpointConfig,
    local_v4: Option<IpAddr>,
    local_v6: Option<IpAddr>,
    ready: AtomicBool,
    running: Mutex<Option<RunningState>>,
}

impl WireGuardEndpoint {
    pub fn new(cfg: WireGuardEndpointConfig) -> Self {
        let mut local_v4 = None;
        let mut local_v6 = None;
        for raw in &cfg.address {
            if let Some(ip) = parse_wireguard_local_ip(raw) {
                match ip {
                    IpAddr::V4(_) if local_v4.is_none() => local_v4 = Some(ip),
                    IpAddr::V6(_) if local_v6.is_none() => local_v6 = Some(ip),
                    _ => {}
                }
            }
        }
        Self {
            cfg,
            local_v4,
            local_v6,
            ready: AtomicBool::new(false),
            running: Mutex::new(None),
        }
    }

    pub fn prevalidate(&self) -> anyhow::Result<()> {
        self.cfg.validate().map_err(anyhow::Error::msg)?;
        let _ = self.cfg.listen_addr().map_err(anyhow::Error::msg)?;
        let _ = self.build_peers()?;
        Ok(())
    }

    fn select_local_ip(&self, target: SocketAddr) -> anyhow::Result<IpAddr> {
        match target.ip() {
            IpAddr::V4(_) => self.local_v4.ok_or_else(|| {
                anyhow::anyhow!(
                    "wireguard endpoint '{}' has no IPv4 local_address for {}",
                    self.cfg.tag,
                    target
                )
            }),
            IpAddr::V6(_) => self.local_v6.ok_or_else(|| {
                anyhow::anyhow!(
                    "wireguard endpoint '{}' has no IPv6 local_address for {}",
                    self.cfg.tag,
                    target
                )
            }),
        }
    }

    fn build_peers(&self) -> anyhow::Result<Vec<WgPeerState>> {
        let priv_raw = decode_wireguard_key(self.cfg.private_key.as_deref().unwrap_or_default())
            .ok_or_else(|| anyhow::anyhow!("invalid wireguard private_key"))?;

        let mut peers = Vec::with_capacity(self.cfg.peers.len());
        for peer in &self.cfg.peers {
            let pub_raw = decode_wireguard_key(&peer.public_key)
                .ok_or_else(|| anyhow::anyhow!("invalid wireguard peer public_key"))?;
            let psk = peer.preshared_key.as_deref().and_then(decode_wireguard_key);
            let endpoint = match peer.effective_endpoint() {
                Some(raw) => {
                    if let Ok(addr) = raw.parse::<SocketAddr>() {
                        Some(addr)
                    } else {
                        use std::net::ToSocketAddrs;
                        let resolved = raw.to_socket_addrs().map_err(|e| {
                            anyhow::anyhow!(
                                "wireguard endpoint '{}': failed to resolve peer endpoint '{raw}': {e}",
                                self.cfg.tag
                            )
                        })?.next().ok_or_else(|| {
                            anyhow::anyhow!(
                                "wireguard endpoint '{}': peer endpoint '{raw}' resolved to no addresses",
                                self.cfg.tag
                            )
                        })?;
                        Some(resolved)
                    }
                }
                None => None,
            };
            let mut allowed_ips = Vec::with_capacity(peer.allowed_ips.len());
            for raw in &peer.allowed_ips {
                let net = raw.parse::<IpNet>().map_err(|e| {
                    anyhow::anyhow!(
                        "wireguard endpoint '{}': invalid peer allowed_ips CIDR '{raw}': {e}",
                        self.cfg.tag
                    )
                })?;
                allowed_ips.push(net);
            }
            peers.push(WgPeerState {
                tunn: WgPeerTunn::from_raw_keys(
                    priv_raw,
                    pub_raw,
                    psk,
                    peer.persistent_keepalive,
                    false,
                ),
                endpoint,
                allowed_ips,
            });
        }
        // With a single peer there is nobody else to route to or to impersonate.
        if let [only] = peers.as_mut_slice()
            && only.allowed_ips.is_empty()
        {
            only.allowed_ips = vec![
                IpNet::new_assert(Ipv4Addr::UNSPECIFIED.into(), 0),
                IpNet::new_assert(Ipv6Addr::UNSPECIFIED.into(), 0),
            ];
        }
        Ok(peers)
    }
}

#[async_trait::async_trait]
impl Endpoint for WireGuardEndpoint {
    fn tag(&self) -> &str {
        &self.cfg.tag
    }

    fn kind(&self) -> EndpointType {
        EndpointType::WireGuard
    }

    fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    fn config(&self) -> Option<honk_config::endpoint::EndpointConfig> {
        Some(honk_config::endpoint::EndpointConfig::WireGuard(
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
                let mut peers = self.build_peers()?;
                let socket = Arc::new(UdpSocket::bind(listen).await?);
                honk_transport::util::mark_direct_udp(&socket)?;
                let mtu = self.cfg.effective_mtu();
                for (peer, cfg) in peers.iter().zip(&self.cfg.peers) {
                    if peer.allowed_ips.is_empty() {
                        warn!(
                            endpoint = %self.cfg.tag,
                            peer = %cfg.public_key,
                            "WireGuard peer has no allowed_ips, so no traffic passes in either direction"
                        );
                    }
                }
                let private_key =
                    decode_wireguard_key(self.cfg.private_key.as_deref().unwrap_or_default())
                        .ok_or_else(|| anyhow::anyhow!("invalid wireguard private_key"))?;
                // Only its handshake admission is used; the sessions live in `peers`.
                let admission = WgRouter::new(private_key, mtu);
                let name = self.cfg.tag.clone();
                info!(
                    endpoint = %name,
                    kind = "wireguard",
                    %listen,
                    "Starting bidirectional L3 endpoint"
                );

                let mut bridge = L3Bridge::spawn(mtu, name, "wireguard-endpoint", router);
                let netstack = Arc::clone(&bridge.netstack);
                let (cancel_tx, mut cancel_rx) = watch::channel(false);
                let tracker = TaskTracker::new();

                let task = tracker.spawn(async move {
                    let mut recv_buf = vec![0u8; 65535];
                    let mut timer = tokio::time::interval(WG_TIMER_TICK);

                    loop {
                        tokio::select! {
                            _ = async { let _ = cancel_rx.wait_for(|&c| c).await; } => break,
                            recv_res = socket.recv_from(&mut recv_buf) => {
                                let Ok((n, peer_addr)) = recv_res else { continue };
                                let pkt = &recv_buf[..n];
                                match admission.admit_udp(peer_addr, pkt) {
                                    UdpAdmission::Accept => {}
                                    UdpAdmission::Reply(cookie) => {
                                        let _ = socket.send_to(&cookie, peer_addr).await;
                                        continue;
                                    }
                                    UdpAdmission::Drop => continue,
                                }
                                for idx in 0..peers.len() {
                                    match peers[idx].tunn.handle_incoming_packet(pkt) {
                                        TunnResult::WriteToNetwork(reply) => {
                                            peers[idx].endpoint = Some(peer_addr);
                                            let _ = socket.send_to(&reply, peer_addr).await;
                                            for queued in peers[idx].tunn.drain_queued_packets() {
                                                let _ = socket.send_to(&queued, peer_addr).await;
                                            }
                                            break;
                                        }
                                        TunnResult::WriteToTunnel(l3) => {
                                            peers[idx].endpoint = Some(peer_addr);
                                            let src = extract_src_ip(&l3);
                                            if src.and_then(|ip| peer_for_ip(&peers, ip)) == Some(idx) {
                                                bridge.netstack.deliver_inbound(&l3);
                                            } else if !l3.is_empty() {
                                                debug!(
                                                    %peer_addr,
                                                    ?src,
                                                    "dropping WireGuard packet from outside the peer's allowed_ips"
                                                );
                                            }
                                            break;
                                        }
                                        TunnResult::Done => {
                                            peers[idx].endpoint = Some(peer_addr);
                                            break;
                                        }
                                        TunnResult::Err(_) => {}
                                    }
                                }
                            }
                            maybe_out = bridge.out_rx.recv() => {
                                let Some(l3_out) = maybe_out else { break };
                                if let Some(idx) = extract_dst_ip(&l3_out)
                                    .and_then(|ip| peer_for_ip(&peers, ip))
                                    && let Some(ep) = peers[idx].endpoint
                                    && let Some(enc) = peers[idx].tunn.handle_outgoing_packet(l3_out)
                                {
                                    let _ = socket.send_to(&enc, ep).await;
                                }
                            }
                            _ = timer.tick() => {
                                // Resets the handshake counters.
                                admission.update_timers();
                                for peer in &mut peers {
                                    if let Ok(Some(pkt)) = peer.tunn.update_timers()
                                        && let Some(ep) = peer.endpoint
                                    {
                                        let _ = socket.send_to(&pkt, ep).await;
                                    }
                                }
                            }
                        }
                    }
                    bridge.netstack.shutdown().await;
                });

                *self.running.lock() = Some(RunningState {
                    netstack,
                    task,
                    tracker,
                    cancel: cancel_tx,
                });
                self.ready.store(true, Ordering::Release);
                Ok(())
            }
            EndpointStartStage::PostStart | EndpointStartStage::Started => Ok(()),
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.ready.store(false, Ordering::Release);
        let state = self.running.lock().take();
        if let Some(state) = state {
            let _ = state.cancel.send(true);
            state.tracker.close();
            if tokio::time::timeout(WG_CLOSE_DRAIN_LIMIT, state.tracker.wait())
                .await
                .is_err()
            {
                state.task.abort();
                let _ = state.task.await;
            }
            state.netstack.shutdown().await;
        }
        Ok(())
    }

    async fn dial_tcp(
        &self,
        target: SocketAddr,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let src_ip = self.select_local_ip(target)?;
        let netstack = self
            .running
            .lock()
            .as_ref()
            .map(|s| Arc::clone(&s.netstack))
            .ok_or_else(|| {
                anyhow::anyhow!("wireguard endpoint '{}' is not started", self.cfg.tag)
            })?;
        let stream = netstack.dial_tcp(src_ip, target, connect_timeout).await?;
        Ok(ProxyStream {
            stream: Box::new(stream),
            target_addr: target,
            target_domain: None,
        })
    }

    async fn dial_udp(&self, target: SocketAddr) -> anyhow::Result<Arc<dyn PacketTransport>> {
        let src_ip = self.select_local_ip(target)?;
        let netstack = self
            .running
            .lock()
            .as_ref()
            .map(|s| Arc::clone(&s.netstack))
            .ok_or_else(|| {
                anyhow::anyhow!("wireguard endpoint '{}' is not started", self.cfg.tag)
            })?;
        let sock = netstack
            .open_udp(src_ip, target)
            .map_err(|e| anyhow::anyhow!("wireguard endpoint open_udp failed: {e}"))?;
        Ok(Arc::new(NetstackPacketTransport::new(sock)))
    }
}

impl Drop for WireGuardEndpoint {
    fn drop(&mut self) {
        self.ready.store(false, Ordering::Release);
        if let Some(state) = self.running.lock().take() {
            let _ = state.cancel.send(true);
            state.task.abort();
        }
    }
}

/// The peer whose `allowed_ips` hold the longest prefix for `ip`: the only one
/// that may send from it and the only one that receives packets for it.
fn peer_for_ip(peers: &[WgPeerState], ip: IpAddr) -> Option<usize> {
    peers
        .iter()
        .enumerate()
        .flat_map(|(idx, peer)| peer.allowed_ips.iter().map(move |net| (net, idx)))
        .filter(|(net, _)| net.contains(&ip))
        .max_by_key(|(net, _)| net.prefix_len())
        .map(|(_, idx)| idx)
}

fn extract_src_ip(pkt: &[u8]) -> Option<IpAddr> {
    match pkt.first()? >> 4 {
        4 if pkt.len() >= 20 => Some(IpAddr::V4(Ipv4Addr::new(
            pkt[12], pkt[13], pkt[14], pkt[15],
        ))),
        6 if pkt.len() >= 40 => {
            let bytes: [u8; 16] = pkt[8..24].try_into().ok()?;
            Some(IpAddr::V6(Ipv6Addr::from(bytes)))
        }
        _ => None,
    }
}

fn extract_dst_ip(pkt: &[u8]) -> Option<IpAddr> {
    match pkt.first()? >> 4 {
        4 if pkt.len() >= 20 => Some(IpAddr::V4(Ipv4Addr::new(
            pkt[16], pkt[17], pkt[18], pkt[19],
        ))),
        6 if pkt.len() >= 40 => {
            let bytes: [u8; 16] = pkt[24..40].try_into().ok()?;
            Some(IpAddr::V6(Ipv6Addr::from(bytes)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use honk_adapter::{AsyncReadWrite, InboundMeta, TargetAddr};
    use honk_config::endpoint::EndpointPeer;
    use std::io;
    use tokio::sync::mpsc;

    /// Reports the flows peers open and never answers them.
    struct Opened(mpsc::UnboundedSender<SocketAddr>);

    #[async_trait::async_trait]
    impl InboundRouter for Opened {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn AsyncReadWrite>> {
            Err(io::ErrorKind::Unsupported.into())
        }

        async fn open_udp(
            &self,
            meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Arc<dyn PacketTransport>> {
            let _ = self.0.send(meta.src_addr);
            Err(io::ErrorKind::Unsupported.into())
        }
    }

    const SERVER: [u8; 32] = [7; 32];

    fn public(private: [u8; 32]) -> [u8; 32] {
        WgRouter::new(private, 1420).local_public_bytes()
    }

    fn peer(private: [u8; 32], allowed_ips: &[&str]) -> EndpointPeer {
        EndpointPeer {
            public_key: base64::engine::general_purpose::STANDARD.encode(public(private)),
            preshared_key: None,
            endpoint: None,
            address: None,
            port: None,
            allowed_ips: allowed_ips.iter().map(|net| (*net).to_owned()).collect(),
            persistent_keepalive: None,
        }
    }

    fn endpoint(listen: SocketAddr, peers: Vec<EndpointPeer>) -> WireGuardEndpoint {
        WireGuardEndpoint::new(WireGuardEndpointConfig {
            tag: "wg".into(),
            listen: Some(listen.to_string()),
            listen_port: None,
            address: vec!["10.66.0.1/24".into()],
            private_key: Some(base64::engine::general_purpose::STANDARD.encode(SERVER)),
            peers,
            mtu: None,
            advertise_routes: Vec::new(),
        })
    }

    #[test]
    fn allowed_ips_pick_the_peer_and_have_no_fallback() {
        let listen = "127.0.0.1:0".parse().unwrap();
        let peers = endpoint(
            listen,
            vec![
                peer([1; 32], &["10.66.0.0/24"]),
                peer([2; 32], &["10.66.0.3/32"]),
                peer([3; 32], &[]),
            ],
        )
        .build_peers()
        .unwrap();
        let pick = |ip: &str| peer_for_ip(&peers, ip.parse().unwrap());
        assert_eq!(pick("10.66.0.2"), Some(0));
        assert_eq!(pick("10.66.0.3"), Some(1));
        assert_eq!(pick("192.0.2.1"), None);
        assert_eq!(pick("fd00::1"), None);

        let only = endpoint(listen, vec![peer([1; 32], &[])])
            .build_peers()
            .unwrap();
        assert_eq!(peer_for_ip(&only, "192.0.2.1".parse().unwrap()), Some(0));
        assert_eq!(peer_for_ip(&only, "fd00::1".parse().unwrap()), Some(0));
    }

    #[tokio::test]
    async fn a_peer_cannot_send_from_the_address_of_another() {
        let listen = {
            let free = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
            free.local_addr().unwrap()
        };
        let server = endpoint(
            listen,
            vec![
                peer([1; 32], &["10.66.0.2/32"]),
                peer([2; 32], &["10.66.0.3/32"]),
            ],
        );
        let (tx, mut opened) = mpsc::unbounded_channel();
        let router: Arc<dyn InboundRouter> = Arc::new(Opened(tx));
        server
            .start(EndpointStartStage::Start, router)
            .await
            .unwrap();

        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        socket.connect(listen).await.unwrap();
        let mut tunn = WgPeerTunn::from_raw_keys([1; 32], public(SERVER), None, None, false);
        let init = tunn.format_handshake_initiation(false).unwrap();
        socket.send(&init).await.unwrap();
        let mut buf = [0; 2048];
        let n = tokio::time::timeout(Duration::from_secs(5), socket.recv(&mut buf))
            .await
            .expect("handshake response")
            .unwrap();
        let TunnResult::WriteToNetwork(confirm) = tunn.handle_incoming_packet(&buf[..n]) else {
            panic!("the handshake completes");
        };
        socket.send(&confirm).await.unwrap();

        // UDP on loopback keeps the order, so the forged packet is handled first.
        for src in ["10.66.0.3:1000", "10.66.0.2:1000"] {
            let packet = crate::bridge::encode_l3_udp_packet(
                src.parse().unwrap(),
                "192.0.2.1:53".parse().unwrap(),
                b"ping",
            )
            .unwrap();
            let sealed = tunn.handle_outgoing_packet(packet.into()).unwrap();
            socket.send(&sealed).await.unwrap();
        }
        let first = tokio::time::timeout(Duration::from_secs(5), opened.recv())
            .await
            .expect("the peer's own address passes")
            .unwrap();
        assert_eq!(first, "10.66.0.2:1000".parse().unwrap());
        assert!(opened.try_recv().is_err());
        server.close().await.unwrap();
    }
}
