//! TrustTunnel HTTP/2 CONNECT server inbound with Basic Auth, `_udp2`
//! multiplexed UDP forwarding, and optional `client_random_auth_key`
//! ClientHello anti-probing fallback splice.
//!
//! Compatible with Surge `trust-tunnel` clients (TCP-only `CONNECT`, custom
//! `headers`, `max-streams`, HTTP/2 `PING`). HTTP/3 (QUIC) listener is planned
//! for Phase 2.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::{Buf, Bytes, BytesMut};
use honk_config::inbound::TrustTunnelInboundConfig;
use honk_proto_trusttunnel::{
    ClientRandomAuthKey, ConnectTarget, decode_udp_frame_from, encode_udp_reply,
    parse_client_hello_random_sni, parse_connect_authority, send_connect_ok, send_status,
    verify_client_random_auth_key, verify_request_auth,
};
use http::{Method, StatusCode};
use parking_lot::Mutex;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;
use tracing::debug;
#[cfg(feature = "quic")]
use tracing::info;

use crate::udp_sessions::{UdpSession, UdpSessions};
use crate::{InboundMeta, InboundRouter, TargetAddr, relay_bidirectional};

/// Per `_udp2` stream.
const MAX_UDP_SESSIONS: usize = 1024;
const UDP_IDLE_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_CLIENT_HELLO_PEEK: usize = 16 * 1024 + 512;

pub(crate) async fn spawn(
    cfg: TrustTunnelInboundConfig,
    listen: SocketAddr,
    router: Arc<dyn InboundRouter>,
    tracker: TaskTracker,
    mut shutdown: crate::InboundShutdown,
) -> anyhow::Result<(Vec<JoinHandle<()>>, Option<quinn::Endpoint>)> {
    let auth_headers: Arc<Vec<(String, String)>> = Arc::new(
        cfg.effective_users()
            .into_iter()
            .map(|u| {
                let header = honk_proto_trusttunnel::encode_basic_auth(&u.name, &u.credential);
                (u.name, header)
            })
            .collect(),
    );
    if auth_headers.is_empty() {
        anyhow::bail!("trusttunnel inbound requires at least one user");
    }
    let client_random_key: Option<Arc<ClientRandomAuthKey>> = match cfg
        .client_random_auth_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => Some(Arc::new(ClientRandomAuthKey::from_hex(raw).map_err(
            |err| anyhow::anyhow!("invalid client_random_auth_key: {err}"),
        )?)),
        None => None,
    };
    let fallback_dest: Option<SocketAddr> = match cfg
        .fallback_dest
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => Some(
            raw.parse::<SocketAddr>()
                .map_err(|err| anyhow::anyhow!("invalid fallback_dest '{raw}': {err}"))?,
        ),
        None => None,
    };
    let tls_acceptor =
        crate::tls::ServerTlsAcceptor::from_tls_config(cfg.tls.as_ref(), "trusttunnel")?;
    let listener = crate::bind_tcp_listener(listen).await?;
    let mut tasks = Vec::new();
    let h3_endpoint = if cfg.http3 {
        #[cfg(feature = "quic")]
        {
            let (handle, endpoint) = crate::trusttunnel_h3::spawn_h3(
                cfg.tls.as_ref(),
                listen,
                Arc::clone(&auth_headers),
                cfg.tag.clone(),
                Arc::clone(&router),
                tracker.clone(),
                shutdown.clone(),
            )?;
            info!(inbound = %cfg.tag, %listen, "trusttunnel HTTP/3 (QUIC) listener started");
            tasks.push(handle);
            Some(endpoint)
        }
        #[cfg(not(feature = "quic"))]
        {
            let _ = listen;
            anyhow::bail!("quic is not included in this build, rebuild with --features quic");
        }
    } else {
        None
    };
    let limiter = crate::InboundConnLimiter::default_limits();
    let name = cfg.tag.clone();

    tasks.push(tracker.spawn(async move {
        loop {
            let (stream, peer) = tokio::select! {
                _ = shutdown.cancelled() => break,
                res = crate::accept_with_backoff(&listener) => match res {
                    Ok(pair) => pair,
                    Err(err) => {
                        debug!(inbound = %name, error = %err, "trusttunnel accept error");
                        break;
                    }
                },
            };
            let Some(permit) = limiter.try_acquire(peer.ip()) else {
                debug!(inbound = %name, %peer, "trusttunnel connection limit reached; dropping");
                continue;
            };
            let _ = stream.set_nodelay(true);
            let tls_acceptor = tls_acceptor.clone();
            let auth_headers = Arc::clone(&auth_headers);
            let client_random_key = client_random_key.clone();
            let router = Arc::clone(&router);
            let name = name.clone();
            let mut conn_shutdown = shutdown.clone();
            tokio::spawn(async move {
                let _permit = permit;
                if let Some(key) = client_random_key {
                    let authed = tokio::select! {
                        _ = conn_shutdown.cancelled() => return,
                        res = tokio::time::timeout(
                            crate::DEFAULT_HANDSHAKE_TIMEOUT,
                            check_client_random(&stream, &key),
                        ) => matches!(res, Ok(true)),
                    };
                    if !authed {
                        if let Some(dest) = fallback_dest {
                            splice_fallback(stream, dest, &name, peer).await;
                        } else {
                            debug!(inbound = %name, %peer, "trusttunnel client_random_auth_key rejected");
                        }
                        return;
                    }
                }
                let carrier: Box<dyn honk_adapter::AsyncReadWrite> = match tls_acceptor {
                    Some(acceptor) => {
                        let accept_res = tokio::select! {
                            _ = conn_shutdown.cancelled() => return,
                            res = tokio::time::timeout(
                                crate::DEFAULT_HANDSHAKE_TIMEOUT,
                                acceptor.accept(stream),
                            ) => res,
                        };
                        match accept_res {
                            Ok(Ok(Some(crate::tls::AcceptedTlsStream::Standard(s)))) => Box::new(s),
                            Ok(Ok(Some(crate::tls::AcceptedTlsStream::Reality(s)))) => Box::new(s),
                            Ok(Ok(None)) => return,
                            Ok(Err(err)) => {
                                debug!(inbound = %name, %peer, error = %err, "trusttunnel TLS accept failed");
                                return;
                            }
                            Err(_) => {
                                debug!(inbound = %name, %peer, "trusttunnel TLS handshake timed out");
                                return;
                            }
                        }
                    }
                    None => Box::new(stream),
                };
                if let Err(err) = serve_h2_connection(
                    carrier,
                    peer,
                    auth_headers,
                    name.clone(),
                    router,
                    conn_shutdown,
                )
                .await
                {
                    debug!(inbound = %name, %peer, error = %err, "trusttunnel H2 connection ended");
                }
            });
        }
    }));
    Ok((tasks, h3_endpoint))
}

/// Peek the initial TLS ClientHello without consuming bytes from the socket and
/// validate `client_random_auth_key` against the parsed SNI.
async fn check_client_random(stream: &TcpStream, key: &ClientRandomAuthKey) -> bool {
    let mut buf = vec![0u8; MAX_CLIENT_HELLO_PEEK];
    loop {
        match stream.peek(&mut buf).await {
            Ok(0) => return false,
            Ok(n) => match parse_client_hello_random_sni(&buf[..n]) {
                Ok(Some(info)) => {
                    let server_name = info.sni.as_deref().unwrap_or("");
                    return verify_client_random_auth_key(
                        key.as_bytes(),
                        server_name,
                        &info.random,
                    );
                }
                Ok(None) => {
                    if n == buf.len() {
                        return false;
                    }
                    tokio::task::yield_now().await;
                }
                Err(_) => return false,
            },
            Err(_) => return false,
        }
    }
}

async fn splice_fallback(mut client: TcpStream, dest: SocketAddr, inbound: &str, peer: SocketAddr) {
    let Ok(Ok(mut backend)) =
        tokio::time::timeout(crate::DEFAULT_HANDSHAKE_TIMEOUT, TcpStream::connect(dest)).await
    else {
        debug!(inbound, %peer, %dest, "trusttunnel fallback connect failed");
        return;
    };
    let _ = backend.set_nodelay(true);
    let _ = tokio::time::timeout(
        crate::FALLBACK_SPLICE_IDLE_TIMEOUT,
        tokio::io::copy_bidirectional(&mut client, &mut backend),
    )
    .await;
}

async fn serve_h2_connection<S>(
    carrier: S,
    peer: SocketAddr,
    auth_headers: Arc<Vec<(String, String)>>,
    inbound_name: String,
    router: Arc<dyn InboundRouter>,
    mut shutdown: crate::InboundShutdown,
) -> io::Result<()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let handshake = h2::server::Builder::new()
        .initial_window_size(16 * 1024 * 1024)
        .initial_connection_window_size(32 * 1024 * 1024)
        .max_frame_size(64 * 1024)
        .max_concurrent_streams(1024)
        .handshake::<S, Bytes>(carrier);
    let mut conn = tokio::select! {
        _ = shutdown.cancelled() => return Ok(()),
        res = tokio::time::timeout(crate::DEFAULT_HANDSHAKE_TIMEOUT, handshake) => {
            res.map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "trusttunnel H2 handshake timed out"))?
                .map_err(io::Error::other)?
        }
    };

    loop {
        let next = tokio::select! {
            _ = shutdown.cancelled() => return Ok(()),
            res = conn.accept() => res,
        };
        let Some(res) = next else {
            break;
        };
        let (req, mut respond) = match res {
            Ok(pair) => pair,
            Err(err) => return Err(io::Error::other(err)),
        };
        let auth_headers = Arc::clone(&auth_headers);
        let router = Arc::clone(&router);
        let inbound_name = inbound_name.clone();
        let mut stream_shutdown = shutdown.clone();
        tokio::spawn(async move {
            if req.method() != Method::CONNECT {
                send_status(&mut respond, StatusCode::METHOD_NOT_ALLOWED);
                return;
            }
            let Some(user_name) = verify_request_auth(req.headers(), &auth_headers) else {
                send_status(&mut respond, StatusCode::PROXY_AUTHENTICATION_REQUIRED);
                return;
            };
            let Some(authority) = req.uri().authority().map(|a| a.as_str()) else {
                send_status(&mut respond, StatusCode::BAD_REQUEST);
                return;
            };
            let Ok(connect_target) = parse_connect_authority(authority) else {
                send_status(&mut respond, StatusCode::BAD_REQUEST);
                return;
            };
            let meta = InboundMeta {
                inbound_name: inbound_name.clone(),
                inbound_type: "trusttunnel",
                protocol: "trusttunnel",
                auth_user: Some(user_name),
                src_addr: peer,
            };
            match connect_target {
                ConnectTarget::TcpHost(host, port) => {
                    let target = TargetAddr::Domain(host, port);
                    let Ok(outbound) = router.open_tcp(&meta, &target).await else {
                        send_status(&mut respond, StatusCode::BAD_GATEWAY);
                        return;
                    };
                    let Ok(client_stream) = send_connect_ok(&mut respond, req.into_body()) else {
                        return;
                    };
                    tokio::select! {
                        _ = stream_shutdown.cancelled() => {}
                        _ = relay_bidirectional(client_stream, outbound, &inbound_name) => {}
                    }
                }
                ConnectTarget::TcpIp(sock) => {
                    let target = TargetAddr::Ip(sock);
                    let Ok(outbound) = router.open_tcp(&meta, &target).await else {
                        send_status(&mut respond, StatusCode::BAD_GATEWAY);
                        return;
                    };
                    let Ok(client_stream) = send_connect_ok(&mut respond, req.into_body()) else {
                        return;
                    };
                    tokio::select! {
                        _ = stream_shutdown.cancelled() => {}
                        _ = relay_bidirectional(client_stream, outbound, &inbound_name) => {}
                    }
                }
                ConnectTarget::Udp2 => {
                    let Ok(client_stream) = send_connect_ok(&mut respond, req.into_body()) else {
                        return;
                    };
                    serve_udp2_stream(client_stream, router, meta, stream_shutdown).await;
                }
                ConnectTarget::Icmp => {
                    send_status(&mut respond, StatusCode::NOT_IMPLEMENTED);
                }
            }
        });
    }
    Ok(())
}

pub(crate) async fn serve_udp2_stream(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    router: Arc<dyn InboundRouter>,
    meta: InboundMeta,
    mut shutdown: crate::InboundShutdown,
) {
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(128);
    let mut sessions = UdpSessions::new(MAX_UDP_SESSIONS, UDP_IDLE_TIMEOUT);
    let mut read_buf = BytesMut::with_capacity(8192);
    let mut chunk = [0u8; 4096];

    loop {
        tokio::select! {
            _ = shutdown.cancelled() => break,
            Some(frame) = rx.recv() => {
                if stream.write_all(&frame).await.is_err() {
                    break;
                }
            }
            res = stream.read(&mut chunk) => {
                let n = match res {
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                read_buf.extend_from_slice(&chunk[..n]);
                loop {
                    let (decoded, consumed) = match decode_udp_frame_from(&read_buf) {
                        Ok(Some(pair)) => pair,
                        Ok(None) => break,
                        Err(_) => return,
                    };
                    read_buf.advance(consumed);
                    let src = decoded.src;
                    let dst = decoded.dst;
                    let key = (src, dst);
                    let transport = match sessions.live(&key) {
                        Some(t) => t,
                        None => {
                            let target = TargetAddr::Ip(dst);
                            let Ok(t) = router.open_udp(&meta, &target).await else {
                                continue;
                            };
                            let last_active = Arc::new(Mutex::new(Instant::now()));
                            let reply_active = Arc::clone(&last_active);
                            let tx_reply = tx.clone();
                            let t_recv = Arc::clone(&t);
                            let reply_task = tokio::spawn(async move {
                                let mut recv_buf = vec![0u8; 65535];
                                let mut frame_buf = BytesMut::with_capacity(2048);
                                while let Ok((len, from)) = t_recv.recv_packet(&mut recv_buf).await {
                                    *reply_active.lock() = Instant::now();
                                    frame_buf.clear();
                                    if encode_udp_reply(from, src, &recv_buf[..len], &mut frame_buf).is_ok()
                                        && tx_reply.send(frame_buf.to_vec()).await.is_err()
                                    {
                                        break;
                                    }
                                }
                            });
                            sessions.insert(
                                key,
                                UdpSession {
                                    transport: Arc::clone(&t),
                                    last_active,
                                    reply_task,
                                },
                            );
                            t
                        }
                    };
                    let _ = transport.send_packet(&decoded.payload).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_adapter::PacketTransport;
    use honk_outbound::proxy::trusttunnel::TrustTunnelHandler;
    use honk_outbound::proxy::{PacketOutbound, SharedSourceOutbound, TcpOutbound};
    use honk_outbound::runtime::OutboundRuntimeRegistry;

    /// Carries UDP and refuses TCP, noting the connection each refused request came on.
    #[derive(Default)]
    struct UdpRouter {
        refused: Mutex<Vec<SocketAddr>>,
    }

    #[async_trait::async_trait]
    impl InboundRouter for UdpRouter {
        async fn open_tcp(
            &self,
            meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            self.refused.lock().push(meta.src_addr);
            Err(io::Error::from(io::ErrorKind::Unsupported))
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            target: &TargetAddr,
        ) -> io::Result<Arc<dyn PacketTransport>> {
            let TargetAddr::Ip(target) = target else {
                return Err(io::Error::from(io::ErrorKind::Unsupported));
            };
            let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
            Ok(Arc::new(honk_adapter::UdpSocketTransport::new(
                Arc::new(socket),
                *target,
            )))
        }
    }

    /// #297: honk's client and server carry UDP over both HTTP versions, for several
    /// destinations in one stream, and a refused connection does not cost the session.
    #[cfg(feature = "quic")]
    #[tokio::test]
    async fn udp_round_trip_over_h2_and_h3() {
        let mut echoes = Vec::new();
        for _ in 0..2 {
            let echo = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            echoes.push(echo.local_addr().unwrap());
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                loop {
                    let (len, from) = echo.recv_from(&mut buf).await.unwrap();
                    echo.send_to(&buf[..len], from).await.unwrap();
                }
            });
        }
        let [echo_addr, other_addr] = echoes[..] else {
            unreachable!()
        };

        let (certificate, key) = crate::test_certificate();
        let inbound = TrustTunnelInboundConfig {
            tag: "in".into(),
            users: vec![honk_config::inbound::InboundUser {
                name: "alice".into(),
                credential: "secret".into(),
                flow: None,
            }],
            tls: Some(honk_config::inbound::InboundTlsConfig {
                enabled: Some(true),
                certificate: vec![certificate],
                key: vec![key],
                ..Default::default()
            }),
            ..Default::default()
        };
        let (_stop, shutdown) = crate::InboundShutdown::new_pair();
        let router = Arc::new(UdpRouter::default());
        // Another test can hold the UDP port of a free TCP port.
        let mut started = None;
        for _ in 0..10 {
            let listen = std::net::TcpListener::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
                .unwrap();
            let router = Arc::clone(&router) as Arc<dyn InboundRouter>;
            if let Ok((server, h3_endpoint)) = spawn(
                inbound.clone(),
                listen,
                router,
                TaskTracker::new(),
                shutdown.clone(),
            )
            .await
            {
                started = Some((listen, server, h3_endpoint));
                break;
            }
        }
        let (listen, server, h3_endpoint) = started.unwrap();

        for h3 in [false, true] {
            let config = honk_config::Config::from_json_str(&format!(
                r#"{{"outbounds": [{{
                    "tag": "tt", "type": "trusttunnel", "server": "127.0.0.1",
                    "server_port": {}, "username": "alice", "password": "secret",
                    "h3": {h3}, "max_connections": 1, "sni": "localhost", "skip-cert-verify": true
                }}]}}"#,
                listen.port()
            ))
            .unwrap();
            let node = config.nodes().next().unwrap();
            let runtimes = OutboundRuntimeRegistry::build(std::slice::from_ref(node)).unwrap();
            let handler = TrustTunnelHandler::new();
            for _ in 0..3 {
                handler
                    .dial(node, echo_addr, None, Duration::from_secs(10))
                    .await
                    .map(drop)
                    .unwrap_err();
            }
            let refused = std::mem::take(&mut *router.refused.lock());
            assert_eq!(refused, [refused[0]; 3], "one connection, h3: {h3}");

            let transport = handler
                .dial_udp_transport(node, echo_addr, None, Duration::from_secs(10))
                .await
                .unwrap();
            let mut buf = [0u8; 2048];
            for payload in [vec![1u8; 1200], b"ping".to_vec()] {
                transport.send_packet(&payload).await.unwrap();
                let (len, from) =
                    tokio::time::timeout(Duration::from_secs(10), transport.recv_packet(&mut buf))
                        .await
                        .unwrap_or_else(|_| panic!("no reply, h3: {h3}"))
                        .unwrap();
                assert_eq!((&buf[..len], from), (&payload[..], echo_addr), "h3: {h3}");
            }
            transport
                .send_packet_checked(b"withdrawn", &|| false)
                .await
                .unwrap_err();
            transport
                .send_packet_checked(b"admitted", &|| true)
                .await
                .unwrap();
            let (len, _) =
                tokio::time::timeout(Duration::from_secs(10), transport.recv_packet(&mut buf))
                    .await
                    .unwrap()
                    .unwrap();
            assert_eq!(&buf[..len], b"admitted", "h3: {h3}");

            let runtime = runtimes.get(&node.id).unwrap();
            let shared = handler
                .prepare_shared_source(runtime, echo_addr, None, Duration::from_secs(10), false)
                .await
                .unwrap()
                .commit()
                .await
                .unwrap();
            for target in [echo_addr, other_addr] {
                shared
                    .send_to(target, None, b"shared", false, None)
                    .await
                    .unwrap();
                let (len, from) =
                    tokio::time::timeout(Duration::from_secs(10), shared.recv_packet(&mut buf))
                        .await
                        .unwrap()
                        .unwrap();
                assert_eq!((&buf[..len], from), (&b"shared"[..], target), "h3: {h3}");
            }
        }
        if let Some(ep) = h3_endpoint {
            ep.close(quinn::VarInt::from_u32(0), b"test");
        }
        for task in server {
            task.abort();
        }
    }
}
