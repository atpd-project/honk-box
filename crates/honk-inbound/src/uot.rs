//! UDP over TCP (UoT v1 and v2, as in sing-box) for server inbounds.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use honk_adapter::AsyncReadWrite;
use honk_transport::tasks::AbortOnDrop;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tracing::debug;

use crate::socks_addr::read_socks_addr;
use crate::{InboundMeta, InboundRouter, TargetAddr};

const MAX_UOT_SESSIONS: usize = 256;
const UOT_SESSION_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const UOT_REPLY_QUEUE_CAP: usize = 256;
const BRIDGE_BYTES: usize = 64 * 1024;
const UOT_V1_MAGIC_HOST: &str = "sp.udp-over-tcp.arpa";
pub(crate) const UOT_V2_MAGIC_HOST: &str = "sp.v2.udp-over-tcp.arpa";

struct UotUdpSession {
    transport: Arc<dyn honk_adapter::PacketTransport>,
    reply_task: JoinHandle<()>,
    last_active_ms: Arc<AtomicU64>,
}

impl Drop for UotUdpSession {
    fn drop(&mut self) {
        self.reply_task.abort();
    }
}

fn elapsed_ms(started_at: Instant) -> u64 {
    u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn prune_idle_uot_sessions(sessions: &mut HashMap<TargetAddr, UotUdpSession>, now_ms: u64) {
    let idle_ms = u64::try_from(UOT_SESSION_IDLE_TIMEOUT.as_millis()).unwrap_or(u64::MAX);
    sessions.retain(|_, sess| {
        !sess.reply_task.is_finished()
            && now_ms.saturating_sub(sess.last_active_ms.load(Ordering::Relaxed)) < idle_ms
    });
}

fn spawn_uot_reply_task(
    udp_recv: Arc<dyn honk_adapter::PacketTransport>,
    reply_tx: mpsc::Sender<(SocketAddr, Vec<u8>)>,
    started_at: Instant,
    last_active_ms: Arc<AtomicU64>,
) -> JoinHandle<()> {
    let idle_ms = u64::try_from(UOT_SESSION_IDLE_TIMEOUT.as_millis()).unwrap_or(u64::MAX);
    tokio::spawn(async move {
        let mut buf = vec![0u8; 65535];
        loop {
            match tokio::time::timeout(UOT_SESSION_IDLE_TIMEOUT, udp_recv.recv_packet(&mut buf))
                .await
            {
                Ok(Ok((n, src))) => {
                    last_active_ms.store(elapsed_ms(started_at), Ordering::Relaxed);
                    if reply_tx.send((src, buf[..n].to_vec())).await.is_err() {
                        break;
                    }
                }
                Ok(Err(_)) => break,
                Err(_) => {
                    let now_ms = elapsed_ms(started_at);
                    if now_ms.saturating_sub(last_active_ms.load(Ordering::Relaxed)) >= idle_ms {
                        break;
                    }
                }
            }
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UotVersion {
    V1,
    V2,
}

impl UotVersion {
    /// The version whose magic host `target` is.
    pub(crate) fn of(target: &TargetAddr) -> Option<Self> {
        let TargetAddr::Domain(host, _) = target else {
            return None;
        };
        if host.eq_ignore_ascii_case(UOT_V2_MAGIC_HOST) {
            Some(Self::V2)
        } else if host.eq_ignore_ascii_case(UOT_V1_MAGIC_HOST) {
            Some(Self::V1)
        } else {
            None
        }
    }
}

/// Opens the TCP target of a client. For a UoT magic host this is a stream that carries the
/// client's UDP packets.
pub(crate) async fn open_tcp_or_uot(
    router: &Arc<dyn InboundRouter>,
    meta: &InboundMeta,
    target: &TargetAddr,
) -> io::Result<Box<dyn AsyncReadWrite>> {
    let Some(version) = UotVersion::of(target) else {
        return router.open_tcp(meta, target).await;
    };
    let (client, server) = tokio::io::duplex(BRIDGE_BYTES);
    let (meta, router) = (meta.clone(), Arc::clone(router));
    // Ends with `client`, which the relay of the inbound drops.
    tokio::spawn(async move {
        if let Err(err) = serve_uot(server, version, &meta, router).await {
            debug!(inbound = %meta.inbound_name, error = %err, "UoT stream ended");
        }
    });
    Ok(Box::new(client))
}

/// Serves the packets of a stream that was opened to a UoT magic host.
pub(crate) async fn serve_uot<S>(
    mut stream: S,
    version: UotVersion,
    meta: &InboundMeta,
    router: Arc<dyn InboundRouter>,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (is_connect, initial_target) = if version == UotVersion::V2 {
        let flag = stream.read_u8().await?;
        let dst = read_socks_addr(&mut stream).await?;
        (flag != 0, Some(dst))
    } else {
        (false, None)
    };

    if is_connect {
        let target = initial_target.ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "missing UoT v2 connect target")
        })?;
        let transport = router.open_udp(meta, &target).await?;
        let (mut r, mut w) = tokio::io::split(stream);
        let t_rx = Arc::clone(&transport);
        let up = async move {
            loop {
                let len = match r.read_u16().await {
                    Ok(n) => n as usize,
                    Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                        return Ok::<_, io::Error>(());
                    }
                    Err(e) => return Err(e),
                };
                let mut payload = vec![0u8; len];
                r.read_exact(&mut payload).await?;
                transport.send_packet(&payload).await?;
            }
        };
        let down = async move {
            let mut buf = vec![0u8; 65535];
            loop {
                let (n, _from) = t_rx.recv_packet(&mut buf).await?;
                if n > u16::MAX as usize {
                    continue;
                }
                w.write_u16(n as u16).await?;
                w.write_all(&buf[..n]).await?;
                w.flush().await?;
            }
        };
        tokio::select! {
            r = up => r,
            r = down => r,
        }
    } else {
        // Non-connect UoT: each packet carries `[UoT v1 ATYP addr][u16 BE len][payload]`
        // where UoT v1 ATYP is IPv4=0x00, IPv6=0x01, Domain=0x02.
        let (mut r, mut w) = tokio::io::split(stream);
        let (reply_tx, mut reply_rx) = mpsc::channel::<(SocketAddr, Vec<u8>)>(UOT_REPLY_QUEUE_CAP);
        let _writer_guard = AbortOnDrop(Some(
            tokio::spawn(async move {
                let mut frame = Vec::with_capacity(2048);
                while let Some((from, data)) = reply_rx.recv().await {
                    let Ok(len) = u16::try_from(data.len()) else {
                        continue;
                    };
                    frame.clear();
                    encode_uot_v1_socket_addr(from, &mut frame);
                    frame.extend_from_slice(&len.to_be_bytes());
                    frame.extend_from_slice(&data);
                    if w.write_all(&frame).await.is_err() || w.flush().await.is_err() {
                        break;
                    }
                }
            })
            .abort_handle(),
        ));

        let started_at = Instant::now();
        let mut sessions: HashMap<TargetAddr, UotUdpSession> = HashMap::new();
        let mut pkt_buf = vec![0u8; u16::MAX as usize];
        loop {
            if reply_tx.is_closed() {
                break;
            }
            let dst = match read_uot_v1_addr(&mut r).await {
                Ok(d) => d,
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(e) => return Err(e),
            };
            let len = match r.read_u16().await {
                Ok(n) => n as usize,
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(e) => return Err(e),
            };
            match r.read_exact(&mut pkt_buf[..len]).await {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(e) => return Err(e),
            }

            let now_ms = elapsed_ms(started_at);
            let transport = if let Some(sess) = sessions.get(&dst)
                && !sess.reply_task.is_finished()
            {
                sess.last_active_ms.store(now_ms, Ordering::Relaxed);
                Arc::clone(&sess.transport)
            } else {
                sessions.remove(&dst);
                prune_idle_uot_sessions(&mut sessions, now_ms);
                if sessions.len() >= MAX_UOT_SESSIONS
                    && let Some(oldest_key) = sessions
                        .iter()
                        .min_by_key(|(_, s)| s.last_active_ms.load(Ordering::Relaxed))
                        .map(|(k, _)| k.clone())
                {
                    sessions.remove(&oldest_key);
                }
                let Ok(t) = router.open_udp(meta, &dst).await else {
                    debug!(inbound = %meta.inbound_name, ?dst, "UoT open_udp failed");
                    continue;
                };
                let last_active_ms = Arc::new(AtomicU64::new(elapsed_ms(started_at)));
                let reply_task = spawn_uot_reply_task(
                    Arc::clone(&t),
                    reply_tx.clone(),
                    started_at,
                    Arc::clone(&last_active_ms),
                );
                sessions.insert(
                    dst.clone(),
                    UotUdpSession {
                        transport: Arc::clone(&t),
                        reply_task,
                        last_active_ms,
                    },
                );
                t
            };

            if transport.send_packet(&pkt_buf[..len]).await.is_err() {
                sessions.remove(&dst);
            }
        }
        Ok(())
    }
}

pub(crate) async fn read_uot_v1_addr<R: AsyncRead + Unpin>(
    reader: &mut R,
) -> io::Result<TargetAddr> {
    let atyp = reader.read_u8().await?;
    match atyp {
        0x00 => {
            let mut ip = [0u8; 4];
            reader.read_exact(&mut ip).await?;
            let port = reader.read_u16().await?;
            Ok(TargetAddr::Ip(SocketAddr::from((ip, port))))
        }
        0x01 => {
            let mut ip = [0u8; 16];
            reader.read_exact(&mut ip).await?;
            let port = reader.read_u16().await?;
            Ok(TargetAddr::Ip(SocketAddr::from((ip, port))))
        }
        0x02 => {
            let len = reader.read_u8().await? as usize;
            let mut host = vec![0u8; len];
            reader.read_exact(&mut host).await?;
            let port = reader.read_u16().await?;
            let domain = String::from_utf8(host)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UoT domain"))?;
            Ok(TargetAddr::Domain(domain, port))
        }
        other => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unsupported UoT v1 ATYP 0x{other:02x}"),
        )),
    }
}

pub(crate) fn encode_uot_v1_socket_addr(addr: SocketAddr, out: &mut Vec<u8>) {
    match addr {
        SocketAddr::V4(v4) => {
            out.push(0x00);
            out.extend_from_slice(&v4.ip().octets());
            out.extend_from_slice(&v4.port().to_be_bytes());
        }
        SocketAddr::V6(v6) => {
            out.push(0x01);
            out.extend_from_slice(&v6.ip().octets());
            out.extend_from_slice(&v6.port().to_be_bytes());
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use async_trait::async_trait;
    use tokio::sync::Mutex;

    use super::*;

    /// Refuses TCP; every UDP flow answers `echo:` and the payload.
    pub(crate) struct UdpEchoRouter;

    struct UdpEcho {
        target: SocketAddr,
        sent: mpsc::UnboundedSender<Vec<u8>>,
        replies: Mutex<mpsc::UnboundedReceiver<Vec<u8>>>,
    }

    impl std::fmt::Debug for UdpEcho {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("UdpEcho").finish_non_exhaustive()
        }
    }

    #[async_trait]
    impl honk_adapter::PacketTransport for UdpEcho {
        fn relay_addr(&self) -> SocketAddr {
            self.target
        }
        async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
            let _ = self.sent.send([b"echo:", data].concat());
            Ok(())
        }
        async fn recv_packet(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
            let reply = self.replies.lock().await.recv().await.unwrap();
            buf[..reply.len()].copy_from_slice(&reply);
            Ok((reply.len(), self.target))
        }
    }

    #[async_trait]
    impl InboundRouter for UdpEchoRouter {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn AsyncReadWrite>> {
            Err(io::ErrorKind::ConnectionRefused.into())
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            target: &TargetAddr,
        ) -> io::Result<Arc<dyn honk_adapter::PacketTransport>> {
            let TargetAddr::Ip(target) = *target else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            let (sent, replies) = mpsc::unbounded_channel();
            Ok(Arc::new(UdpEcho {
                target,
                sent,
                replies: Mutex::new(replies),
            }))
        }
    }

    const TARGET: ([u8; 4], u16) = ([192, 0, 2, 1], 53);

    /// What a client sends after it opened [`UOT_V2_MAGIC_HOST`]: the request, then a packet.
    pub(crate) fn uot_v2_ping() -> Vec<u8> {
        let mut data = vec![0, 1, 0, 0, 0, 0, 0, 0];
        encode_uot_v1_socket_addr(TARGET.into(), &mut data);
        data.extend_from_slice(&4u16.to_be_bytes());
        data.extend_from_slice(b"ping");
        data
    }

    /// What [`UdpEchoRouter`] makes the server answer.
    pub(crate) fn uot_v2_pong() -> Vec<u8> {
        let mut data = Vec::new();
        encode_uot_v1_socket_addr(TARGET.into(), &mut data);
        data.extend_from_slice(&9u16.to_be_bytes());
        data.extend_from_slice(b"echo:ping");
        data
    }

    #[tokio::test]
    async fn only_magic_hosts_open_a_uot_stream() {
        let router: Arc<dyn InboundRouter> = Arc::new(UdpEchoRouter);
        let meta = InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "vless",
            protocol: "vless",
            auth_user: None,
            src_addr: "127.0.0.1:40000".parse().unwrap(),
        };
        let host = |host: &str| TargetAddr::Domain(host.into(), 0);
        let other = open_tcp_or_uot(&router, &meta, &host("example.com")).await;
        assert_eq!(other.unwrap_err().kind(), io::ErrorKind::ConnectionRefused);
        for (name, request) in [
            (UOT_V1_MAGIC_HOST, &uot_v2_ping()[8..]),
            (UOT_V2_MAGIC_HOST, &uot_v2_ping()[..]),
        ] {
            let mut stream = open_tcp_or_uot(&router, &meta, &host(name)).await.unwrap();
            stream.write_all(request).await.unwrap();
            let mut reply = vec![0; uot_v2_pong().len()];
            tokio::time::timeout(Duration::from_secs(5), stream.read_exact(&mut reply))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(reply, uot_v2_pong(), "{name}");
            // The client is done, so the stream ends.
            stream.shutdown().await.unwrap();
            let end = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut reply)).await;
            assert_eq!(end.unwrap().unwrap(), 0);
        }
    }
}
