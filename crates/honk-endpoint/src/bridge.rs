//! Shared L3 `ShardedNetstack` bridge and packet transport adapter.

#[cfg(feature = "wireguard")]
use std::collections::HashMap;
use std::io;
#[cfg(feature = "wireguard")]
use std::net::IpAddr;
use std::net::SocketAddr;
#[cfg(feature = "wireguard")]
use std::sync::Arc;
#[cfg(feature = "wireguard")]
use std::time::{Duration, Instant};

#[cfg(feature = "wireguard")]
use bytes::Bytes;
use honk_adapter::PacketTransport;
#[cfg(feature = "wireguard")]
use honk_adapter::{InboundMeta, InboundRouter, TargetAddr};
use honk_netstack::sharded::NetstackUdpSocket;
#[cfg(feature = "wireguard")]
use honk_netstack::sharded::wire::{ipv4_header_checksum, l4_checksum};
#[cfg(feature = "wireguard")]
use honk_netstack::sharded::{
    InboundTcpConn, InboundUdpPacket, L3PacketSink, NetstackError, ShardedNetstack,
};
#[cfg(feature = "wireguard")]
use parking_lot::Mutex;
#[cfg(feature = "wireguard")]
use tokio::sync::mpsc;
#[cfg(feature = "wireguard")]
use tokio::task::JoinHandle;
#[cfg(feature = "wireguard")]
use tracing::debug;

#[cfg(feature = "wireguard")]
const NETSTACK_SHARDS: usize = 4;
#[cfg(feature = "wireguard")]
const L3_QUEUE_CAP: usize = 1024;

#[cfg(feature = "wireguard")]
struct ChannelSink {
    tx: mpsc::Sender<Bytes>,
}

#[cfg(feature = "wireguard")]
impl L3PacketSink for ChannelSink {
    fn send_packets(&self, pkts: &[Bytes]) -> Result<(), NetstackError> {
        for pkt in pkts {
            if self.tx.try_send(pkt.clone()).is_err() {
                debug!("endpoint L3 outbound queue full; dropping packet");
            }
        }
        Ok(())
    }
}

#[cfg(feature = "wireguard")]
const MAX_UDP_SESSIONS: usize = 2048;
#[cfg(feature = "wireguard")]
const UDP_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

#[cfg(feature = "wireguard")]
struct UdpEntry {
    transport: Arc<dyn PacketTransport>,
    last_active: Arc<Mutex<Instant>>,
    reply_task: JoinHandle<()>,
}

#[cfg(feature = "wireguard")]
impl Drop for UdpEntry {
    fn drop(&mut self) {
        self.reply_task.abort();
    }
}

/// Once full, drops idle and ended sessions, then the least recently used one.
#[cfg(feature = "wireguard")]
fn make_room(sessions: &mut HashMap<(SocketAddr, SocketAddr), UdpEntry>) {
    if sessions.len() < MAX_UDP_SESSIONS {
        return;
    }
    sessions.retain(|_, entry| {
        !entry.reply_task.is_finished() && entry.last_active.lock().elapsed() < UDP_IDLE_TIMEOUT
    });
    if sessions.len() >= MAX_UDP_SESSIONS
        && let Some(oldest) = sessions
            .iter()
            .min_by_key(|(_, entry)| *entry.last_active.lock())
            .map(|(&key, _)| key)
    {
        sessions.remove(&oldest);
    }
}

#[cfg(feature = "wireguard")]
pub(crate) struct L3Bridge {
    pub(crate) netstack: Arc<ShardedNetstack>,
    pub(crate) out_rx: mpsc::Receiver<Bytes>,
    tasks: Vec<JoinHandle<()>>,
}

#[cfg(feature = "wireguard")]
impl L3Bridge {
    pub(crate) fn spawn(
        mtu: u16,
        endpoint_name: String,
        protocol: &'static str,
        router: Arc<dyn InboundRouter>,
    ) -> Self {
        let (out_tx, out_rx) = mpsc::channel::<Bytes>(L3_QUEUE_CAP);
        let (tcp_tx, mut tcp_rx) = mpsc::channel::<InboundTcpConn>(256);
        let (udp_tx, mut udp_rx) = mpsc::channel::<InboundUdpPacket>(512);

        let sink = Arc::new(ChannelSink { tx: out_tx.clone() });
        let netstack =
            ShardedNetstack::new_with_inbound(mtu, NETSTACK_SHARDS, sink, tcp_tx, udp_tx);

        let tcp_router = Arc::clone(&router);
        let tcp_name = endpoint_name.clone();
        let tcp_task = tokio::spawn(async move {
            while let Some(conn) = tcp_rx.recv().await {
                let router = Arc::clone(&tcp_router);
                let name = tcp_name.clone();
                tokio::spawn(async move {
                    let meta = InboundMeta {
                        inbound_name: name.clone(),
                        inbound_type: protocol,
                        protocol,
                        auth_user: None,
                        src_addr: conn.src,
                    };
                    let target = TargetAddr::Ip(conn.dst);
                    match router.open_tcp(&meta, &target).await {
                        Ok(mut upstream) => {
                            let mut stream = conn.stream;
                            let _ = tokio::io::copy_bidirectional(&mut stream, &mut upstream).await;
                        }
                        Err(err) => {
                            debug!(
                                endpoint = %name,
                                dst = %conn.dst,
                                error = %err,
                                "endpoint TCP dial failed"
                            );
                        }
                    }
                });
            }
        });

        let udp_router = router;
        let udp_name = endpoint_name;
        let udp_out = out_tx;
        let udp_task = tokio::spawn(async move {
            let mut sessions: HashMap<(SocketAddr, SocketAddr), UdpEntry> = HashMap::new();
            while let Some(pkt) = udp_rx.recv().await {
                let key = (pkt.src, pkt.dst);
                // A session whose reply task ended was closed or lost its transport.
                let transport = sessions
                    .get(&key)
                    .filter(|entry| !entry.reply_task.is_finished())
                    .map(|entry| {
                        *entry.last_active.lock() = Instant::now();
                        Arc::clone(&entry.transport)
                    });

                let transport = match transport {
                    Some(t) => t,
                    None => {
                        let meta = InboundMeta {
                            inbound_name: udp_name.clone(),
                            inbound_type: protocol,
                            protocol,
                            auth_user: None,
                            src_addr: pkt.src,
                        };
                        let target = TargetAddr::Ip(pkt.dst);
                        let Ok(t) = udp_router.open_udp(&meta, &target).await else {
                            continue;
                        };
                        let last_active = Arc::new(Mutex::new(Instant::now()));
                        let reply_t = Arc::clone(&t);
                        let reply_out = udp_out.clone();
                        let reply_active = Arc::clone(&last_active);
                        let client_src = pkt.src;
                        let reply_task = tokio::spawn(async move {
                            let mut buf = vec![0u8; 65535];
                            while let Ok((n, remote_src)) = reply_t.recv_packet(&mut buf).await {
                                *reply_active.lock() = Instant::now();
                                if let Some(l3) =
                                    encode_l3_udp_packet(remote_src, client_src, &buf[..n])
                                {
                                    let _ = reply_out.try_send(Bytes::from(l3));
                                }
                            }
                        });
                        make_room(&mut sessions);
                        sessions.insert(
                            key,
                            UdpEntry {
                                transport: Arc::clone(&t),
                                last_active,
                                reply_task,
                            },
                        );
                        t
                    }
                };
                let _ = transport.send_packet(&pkt.payload).await;
            }
        });

        Self {
            netstack,
            out_rx,
            tasks: vec![tcp_task, udp_task],
        }
    }
}

#[cfg(feature = "wireguard")]
impl Drop for L3Bridge {
    fn drop(&mut self) {
        for t in self.tasks.drain(..) {
            t.abort();
        }
    }
}

/// Adapts an outbound [`NetstackUdpSocket`] to [`PacketTransport`].
pub(crate) struct NetstackPacketTransport {
    sock: NetstackUdpSocket,
}

impl NetstackPacketTransport {
    pub(crate) fn new(sock: NetstackUdpSocket) -> Self {
        Self { sock }
    }
}

impl std::fmt::Debug for NetstackPacketTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetstackPacketTransport")
            .field("remote", &self.sock.remote_addr())
            .finish()
    }
}

#[async_trait::async_trait]
impl PacketTransport for NetstackPacketTransport {
    fn relay_addr(&self) -> SocketAddr {
        self.sock.remote_addr()
    }

    async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
        self.sock
            .send(data)
            .await
            .map_err(|e| io::Error::other(e.to_string()))
    }

    async fn recv_packet(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let pkt =
            self.sock.recv().await.ok_or_else(|| {
                io::Error::new(io::ErrorKind::UnexpectedEof, "netstack UDP closed")
            })?;
        let n = pkt.len().min(buf.len());
        buf[..n].copy_from_slice(&pkt[..n]);
        Ok((n, self.sock.remote_addr()))
    }
}

#[cfg(feature = "wireguard")]
pub(crate) fn encode_l3_udp_packet(
    src: SocketAddr,
    dst: SocketAddr,
    payload: &[u8],
) -> Option<Vec<u8>> {
    let udp_len = u16::try_from(8 + payload.len()).ok()?;
    let mut udp = Vec::with_capacity(udp_len as usize);
    udp.extend_from_slice(&src.port().to_be_bytes());
    udp.extend_from_slice(&dst.port().to_be_bytes());
    udp.extend_from_slice(&udp_len.to_be_bytes());
    udp.extend_from_slice(&[0, 0]);
    udp.extend_from_slice(payload);

    let csum = l4_checksum(src.ip(), dst.ip(), 17, &udp);
    let csum = if csum == 0 { 0xffff } else { csum };
    udp[6..8].copy_from_slice(&csum.to_be_bytes());

    match (src.ip(), dst.ip()) {
        (IpAddr::V4(s), IpAddr::V4(d)) => {
            let total_len = u16::try_from(20 + udp.len()).ok()?;
            let mut pkt = Vec::with_capacity(total_len as usize);
            pkt.extend_from_slice(&[
                0x45,
                0x00,
                (total_len >> 8) as u8,
                total_len as u8,
                0x00,
                0x00,
                0x40,
                0x00,
                64,
                17,
                0x00,
                0x00,
            ]);
            pkt.extend_from_slice(&s.octets());
            pkt.extend_from_slice(&d.octets());
            let hdr_csum = ipv4_header_checksum(&pkt[..20]);
            pkt[10..12].copy_from_slice(&hdr_csum.to_be_bytes());
            pkt.extend_from_slice(&udp);
            Some(pkt)
        }
        (IpAddr::V6(s), IpAddr::V6(d)) => {
            let mut pkt = Vec::with_capacity(40 + udp.len());
            pkt.extend_from_slice(&[
                0x60,
                0x00,
                0x00,
                0x00,
                (udp_len >> 8) as u8,
                udp_len as u8,
                17,
                64,
            ]);
            pkt.extend_from_slice(&s.octets());
            pkt.extend_from_slice(&d.octets());
            pkt.extend_from_slice(&udp);
            Some(pkt)
        }
        _ => None,
    }
}
