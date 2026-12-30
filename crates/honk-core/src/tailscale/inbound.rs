//! Inbound Tailscale subnet-router, exit-node, and native-API forwarder.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use honk_config::Config;
use honk_provider::download_route::SharedOutbounds;
use honk_tailscale::engine::TailscaleInboundHandler;
use honk_tailscale::netstack::{NetstackTcpStream, ShardedNetstack};
use ipnet::IpNet;
use parking_lot::Mutex;
use tracing::debug;

use super::transport::dial_routed;

const MAX_INBOUND_UDP_NAT: usize = 512;
const INBOUND_UDP_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const INBOUND_TCP_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

type NatKey = (SocketAddr, SocketAddr);

pub(super) struct NatEntry {
    sock: Arc<tokio::net::UdpSocket>,
    generation: u64,
    last_active: Arc<Mutex<tokio::time::Instant>>,
    reader: tokio::task::AbortHandle,
}

/// Forwards peers' subnet-router / exit-node flows like sing-box's Tailscale endpoint: through
/// honk's routing rules rather than straight out with the bypass mark.
pub(super) struct CoreInboundForwarder {
    instance: String,
    advertise_exit_node: bool,
    advertise_routes: Vec<IpNet>,
    native_api_forward: Option<SocketAddr>,
    outbounds: Option<SharedOutbounds>,
    pub(super) udp_nat: Arc<Mutex<HashMap<NatKey, NatEntry>>>,
    next_generation: std::sync::atomic::AtomicU64,
}

/// Destinations a peer must never reach through this node, whatever it advertises: the
/// host's loopback, honk's internal link and addresses that are not unicast destinations.
fn is_forbidden_forward_target(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_unspecified()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || v6.is_unicast_link_local()
                || v6.to_ipv4_mapped().is_some()
                || HONK_INTERNAL_V6.contains(&v6)
        }
    }
}

const HONK_INTERNAL_V6: ipnet::Ipv6Net =
    match ipnet::Ipv6Net::new(Ipv6Addr::new(0xfd00, 0x686f, 0x6e6b, 0, 0, 0, 0, 0), 64) {
        Ok(net) => net,
        Err(_) => panic!("valid prefix"),
    };

impl CoreInboundForwarder {
    pub(super) fn new(
        instance: String,
        advertise_exit_node: bool,
        advertise_routes: Vec<IpNet>,
        outbounds: Option<SharedOutbounds>,
    ) -> Self {
        Self {
            instance,
            advertise_exit_node,
            advertise_routes,
            native_api_forward: None,
            outbounds,
            udp_nat: Arc::new(Mutex::new(HashMap::new())),
            next_generation: std::sync::atomic::AtomicU64::new(0),
        }
    }

    pub(super) fn with_native_api_forward(mut self, target: Option<SocketAddr>) -> Self {
        self.native_api_forward = target;
        self
    }

    pub(super) fn is_permitted(&self, dst_ip: IpAddr) -> bool {
        !is_forbidden_forward_target(dst_ip)
            && (self.advertise_exit_node
                || self
                    .advertise_routes
                    .iter()
                    .any(|net| net.contains(&dst_ip)))
    }

    /// UDP follows the routing rules too; only a `direct` decision is forwarded because this
    /// path has no proxied-UDP relay.
    async fn udp_route_is_direct(&self, src: SocketAddr, dst: SocketAddr) -> bool {
        let Some(outbounds) = &self.outbounds else {
            return false;
        };
        let info = honk_router::ConnectionInfo {
            domain: None,
            dst_ip: dst.ip(),
            dst_port: dst.port(),
            src_ip: src.ip(),
            src_port: src.port(),
            protocol: "udp",
            process_name: None,
            mac: None,
            dscp: None,
            clash_mode: crate::mode::published_mode_id(),
            inbound: None,
            inbound_type: None,
            auth_user: None,
            ..Default::default()
        };
        let router = outbounds.router.read().await;
        let (action, _) = router.route_action(&info);
        action.outbound == Config::BUILTIN_DIRECT_NODE
    }
}

#[async_trait::async_trait]
impl TailscaleInboundHandler for CoreInboundForwarder {
    async fn handle_tcp(&self, src: SocketAddr, dst: SocketAddr, stream: NetstackTcpStream) {
        if let Some(target) = self.native_api_forward
            && dst.port() == target.port()
            && honk_config::experimental::is_tailscale_ip(dst.ip())
        {
            match tokio::time::timeout(
                INBOUND_TCP_CONNECT_TIMEOUT,
                tokio::net::TcpStream::connect(target),
            )
            .await
            {
                Ok(Ok(upstream)) => {
                    if let Err(err) = crate::relay::relay_tcp(stream, upstream, src, dst).await {
                        debug!(
                            tailscale = %self.instance,
                            %src,
                            %dst,
                            error = %err,
                            "inbound Tailscale native API TCP relay ended"
                        );
                    }
                }
                Ok(Err(err)) => {
                    debug!(
                        tailscale = %self.instance,
                        %src,
                        %dst,
                        %target,
                        error = %err,
                        "inbound Tailscale native API connect failed"
                    );
                }
                Err(_) => {
                    debug!(
                        tailscale = %self.instance,
                        %src,
                        %dst,
                        %target,
                        "inbound Tailscale native API connect timed out"
                    );
                }
            }
            return;
        }
        if !self.is_permitted(dst.ip()) {
            debug!(tailscale = %self.instance, %src, %dst, "rejected unauthorized inbound Tailscale TCP target");
            return;
        }
        let Some(outbounds) = &self.outbounds else {
            debug!(tailscale = %self.instance, %src, %dst, "inbound Tailscale TCP dropped: routing unavailable");
            return;
        };
        let upstream = match dial_routed(
            outbounds,
            None,
            &|name| name == self.instance.as_str(),
            "tailscale.inbound",
            "tailscale inbound",
            dst,
            INBOUND_TCP_CONNECT_TIMEOUT,
        )
        .await
        {
            Ok(upstream) => upstream,
            Err(err) => {
                debug!(tailscale = %self.instance, %src, %dst, error = %err, "inbound Tailscale TCP dial failed");
                return;
            }
        };
        if let Err(err) = crate::relay::relay_tcp(stream, upstream, src, dst).await {
            debug!(tailscale = %self.instance, %src, %dst, error = %err, "inbound Tailscale TCP relay ended");
        }
    }

    async fn handle_udp(
        &self,
        src: SocketAddr,
        dst: SocketAddr,
        payload: Bytes,
        netstack: Arc<ShardedNetstack>,
    ) {
        if !self.is_permitted(dst.ip()) {
            debug!(tailscale = %self.instance, %src, %dst, "rejected unauthorized inbound Tailscale UDP target");
            return;
        }
        let key = (src, dst);
        let existing = self.udp_nat.lock().get(&key).map(|e| {
            *e.last_active.lock() = tokio::time::Instant::now();
            e.sock.clone()
        });
        let sock = match existing {
            Some(sock) => sock,
            None => {
                if !self.udp_route_is_direct(src, dst).await {
                    debug!(tailscale = %self.instance, %src, %dst, "inbound Tailscale UDP dropped: route is not direct");
                    return;
                }
                let Ok(bind_addr) = honk_transport::util::udp_bind_addr(dst) else {
                    return;
                };
                let Ok(bound) = honk_transport::util::udp_marked_bind(bind_addr).await else {
                    return;
                };
                self.insert_nat(key, Arc::new(bound), netstack)
            }
        };
        let _ = sock.send_to(&payload, dst).await;
    }

    fn shutdown(&self) {
        for (_, entry) in self.udp_nat.lock().drain() {
            entry.reader.abort();
        }
    }
}

impl CoreInboundForwarder {
    fn insert_nat(
        &self,
        key: NatKey,
        sock: Arc<tokio::net::UdpSocket>,
        netstack: Arc<ShardedNetstack>,
    ) -> Arc<tokio::net::UdpSocket> {
        let (src, dst) = key;
        let mut guard = self.udp_nat.lock();
        if let Some(prev) = guard.get(&key) {
            return prev.sock.clone();
        }
        if guard.len() >= MAX_INBOUND_UDP_NAT
            && let Some(oldest) = guard
                .iter()
                .min_by_key(|(_, e)| *e.last_active.lock())
                .map(|(k, _)| *k)
            && let Some(evicted) = guard.remove(&oldest)
        {
            evicted.reader.abort();
        }
        let generation = self
            .next_generation
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let last_active = Arc::new(Mutex::new(tokio::time::Instant::now()));
        let nat_map = Arc::clone(&self.udp_nat);
        let reader_sock = Arc::clone(&sock);
        let reader_active = Arc::clone(&last_active);
        let reader = tokio::spawn(async move {
            let mut buf = vec![0u8; 65_535];
            loop {
                let deadline = *reader_active.lock() + INBOUND_UDP_IDLE_TIMEOUT;
                match tokio::time::timeout_at(deadline, reader_sock.recv_from(&mut buf)).await {
                    Ok(Ok((n, from))) => {
                        // A marked unconnected socket also hears other senders; only the target replies.
                        if from != dst {
                            continue;
                        }
                        *reader_active.lock() = tokio::time::Instant::now();
                        if netstack.send_udp_packet(dst, src, &buf[..n]).is_err() {
                            break;
                        }
                    }
                    // Windows reports the ICMP answer to an earlier send here.
                    Ok(Err(error)) if error.kind() == io::ErrorKind::ConnectionReset => {}
                    Ok(Err(_)) => break,
                    Err(_)
                        if *reader_active.lock() + INBOUND_UDP_IDLE_TIMEOUT
                            > tokio::time::Instant::now() => {}
                    Err(_) => break,
                }
            }
            let mut map = nat_map.lock();
            if map.get(&key).is_some_and(|e| e.generation == generation) {
                map.remove(&key);
            }
        })
        .abort_handle();
        guard.insert(
            key,
            NatEntry {
                sock: sock.clone(),
                generation,
                last_active,
                reader,
            },
        );
        sock
    }
}
