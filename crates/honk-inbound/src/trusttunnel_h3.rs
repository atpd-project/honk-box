//! TrustTunnel HTTP/3 (QUIC) server listener (`http3: true`).
//!
//! Binds UDP on the same address/port as the TCP HTTP/2 listener, reusing
//! `crate::tls::build_quic_server_config` with ALPN `h3`. Supports Surge
//! `h3=true` TCP-only `CONNECT` requests and `_udp2` multiplexed UDP.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use bytes::{Buf, Bytes};
use honk_config::inbound::InboundTlsConfig;
use honk_proto_trusttunnel::{ConnectTarget, parse_connect_authority, verify_request_auth};
use http::{Method, Response, StatusCode};
use quinn::{Endpoint, EndpointConfig, ServerConfig, TransportConfig};
use socket2::{Domain, Protocol, Socket, Type};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::debug;

use crate::{InboundMeta, InboundRouter, TargetAddr};

pub(crate) fn spawn_h3(
    tls: Option<&InboundTlsConfig>,
    listen: SocketAddr,
    auth_headers: Arc<Vec<(String, String)>>,
    inbound_name: String,
    router: Arc<dyn InboundRouter>,
    mut shutdown: crate::InboundShutdown,
) -> anyhow::Result<tokio::task::JoinHandle<()>> {
    let h3_tls = tls.cloned().map(|mut t| {
        t.alpn = vec!["h3".to_owned()];
        t
    });
    let (crypto, mut tls_reloader) = crate::tls::build_quic_server_config_with_reloader(
        h3_tls.as_ref(),
        "trusttunnel",
        &[b"h3"],
    )?;
    let mut transport = TransportConfig::default();
    transport.max_idle_timeout(Some(Duration::from_secs(120).try_into()?));
    transport.initial_rtt(Duration::from_millis(20));
    transport.initial_mtu(1252);
    let mut mtud = quinn::MtuDiscoveryConfig::default();
    mtud.upper_bound(1452);
    transport.mtu_discovery_config(Some(mtud));
    transport.stream_receive_window((8 * 1024 * 1024u32).into());
    transport.receive_window((16 * 1024 * 1024u32).into());
    transport.send_window(16 * 1024 * 1024);
    transport.max_concurrent_bidi_streams(256u32.into());
    transport.max_concurrent_uni_streams(256u32.into());
    transport.datagram_receive_buffer_size(Some(1024 * 1024));
    transport.datagram_send_buffer_size(1024 * 1024);
    let mut cubic = quinn::congestion::CubicConfig::default();
    cubic.initial_window(256 * 1024);
    transport.congestion_controller_factory(Arc::new(cubic));

    let transport = Arc::new(transport);
    let mut server_cfg = ServerConfig::with_crypto(Arc::new(crypto));
    server_cfg.transport_config(Arc::clone(&transport));

    let build_endpoint = |runtime: Arc<dyn quinn::Runtime>| -> std::io::Result<Endpoint> {
        let domain = if listen.is_ipv6() {
            Domain::IPV6
        } else {
            Domain::IPV4
        };
        let sock = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
        let _ = sock.set_recv_buffer_size(4 * 1024 * 1024);
        let _ = sock.set_send_buffer_size(8 * 1024 * 1024);
        sock.set_nonblocking(true)?;
        sock.bind(&listen.into())?;
        Endpoint::new(
            EndpointConfig::default(),
            Some(server_cfg),
            sock.into(),
            runtime,
        )
    };
    #[cfg(windows)]
    let endpoint = honk_transport::quic::on_quic_thread(build_endpoint)?;
    #[cfg(not(windows))]
    let endpoint = build_endpoint(Arc::new(quinn::TokioRuntime))?;

    Ok(tokio::spawn(async move {
        loop {
            let incoming = tokio::select! {
                _ = shutdown.cancelled() => {
                    endpoint.close(quinn::VarInt::from_u32(0), b"shutdown");
                    break;
                }
                next = endpoint.accept() => match next {
                    Some(inc) => {
                        if let Some(reloader) = tls_reloader.as_mut() {
                            reloader.maybe_reload(&endpoint, &transport);
                        }
                        inc
                    }
                    None => break,
                },
            };
            let auth_headers = Arc::clone(&auth_headers);
            let router = Arc::clone(&router);
            let inbound_name = inbound_name.clone();
            let conn_shutdown = shutdown.clone();
            tokio::spawn(async move {
                let conn = match incoming.await {
                    Ok(c) => c,
                    Err(err) => {
                        debug!(inbound = %inbound_name, error = %err, "trusttunnel H3 accept failed");
                        return;
                    }
                };
                if let Err(err) = serve_h3_connection(
                    conn,
                    auth_headers,
                    inbound_name.clone(),
                    router,
                    conn_shutdown,
                )
                .await
                {
                    debug!(inbound = %inbound_name, error = %err, "trusttunnel H3 connection ended");
                }
            });
        }
    }))
}

async fn send_h3_status(
    stream: &mut h3::server::RequestStream<h3_quinn::BidiStream<Bytes>, Bytes>,
    status: StatusCode,
) {
    if let Ok(resp) = Response::builder().status(status).body(()) {
        let _ = stream.send_response(resp).await;
        let _ = stream.finish().await;
    }
}

async fn serve_h3_connection(
    conn: quinn::Connection,
    auth_headers: Arc<Vec<(String, String)>>,
    inbound_name: String,
    router: Arc<dyn InboundRouter>,
    mut shutdown: crate::InboundShutdown,
) -> io::Result<()> {
    let peer = conn.remote_address();
    let mut h3 = h3::server::builder()
        .build::<_, Bytes>(h3_quinn::Connection::new(conn))
        .await
        .map_err(io::Error::other)?;

    loop {
        let resolver = tokio::select! {
            _ = shutdown.cancelled() => return Ok(()),
            res = h3.accept() => match res {
                Ok(Some(r)) => r,
                Ok(None) => break,
                Err(err) => return Err(io::Error::other(err)),
            },
        };
        let auth_headers = Arc::clone(&auth_headers);
        let router = Arc::clone(&router);
        let inbound_name = inbound_name.clone();
        let mut stream_shutdown = shutdown.clone();
        tokio::spawn(async move {
            let Ok((req, mut stream)) = resolver.resolve_request().await else {
                return;
            };
            if req.method() != Method::CONNECT {
                send_h3_status(&mut stream, StatusCode::METHOD_NOT_ALLOWED).await;
                return;
            }
            let Some(user_name) = verify_request_auth(req.headers(), &auth_headers) else {
                send_h3_status(&mut stream, StatusCode::PROXY_AUTHENTICATION_REQUIRED).await;
                return;
            };
            let Some(authority) = req.uri().authority().map(|a| a.as_str()) else {
                send_h3_status(&mut stream, StatusCode::BAD_REQUEST).await;
                return;
            };
            let Ok(connect_target) = parse_connect_authority(authority) else {
                send_h3_status(&mut stream, StatusCode::BAD_REQUEST).await;
                return;
            };
            let meta = InboundMeta {
                inbound_name: inbound_name.clone(),
                inbound_type: "trusttunnel",
                protocol: "trusttunnel",
                auth_user: Some(user_name),
                src_addr: peer,
            };
            let target = match connect_target {
                ConnectTarget::TcpHost(host, port) => TargetAddr::Domain(host, port),
                ConnectTarget::TcpIp(sock) => TargetAddr::Ip(sock),
                ConnectTarget::Udp2 => {
                    send_h3_status(&mut stream, StatusCode::NOT_IMPLEMENTED).await;
                    return;
                }
                ConnectTarget::Icmp => {
                    send_h3_status(&mut stream, StatusCode::NOT_IMPLEMENTED).await;
                    return;
                }
            };
            let Ok(outbound) = router.open_tcp(&meta, &target).await else {
                send_h3_status(&mut stream, StatusCode::BAD_GATEWAY).await;
                return;
            };
            let Ok(resp) = Response::builder().status(StatusCode::OK).body(()) else {
                return;
            };
            if stream.send_response(resp).await.is_err() {
                return;
            }

            let (mut out_read, mut out_write) = tokio::io::split(outbound);
            let (mut h3_send, mut h3_recv) = stream.split();

            let tx_task = tokio::spawn(async move {
                let mut buf = bytes::BytesMut::with_capacity(128 * 1024);
                loop {
                    buf.reserve(128 * 1024);
                    match out_read.read_buf(&mut buf).await {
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
            });
            let rx_task = tokio::spawn(async move {
                while let Ok(Some(mut chunk)) = h3_recv.recv_data().await {
                    while chunk.has_remaining() {
                        let slice = chunk.chunk();
                        if out_write.write_all(slice).await.is_err() {
                            return;
                        }
                        let n = slice.len();
                        chunk.advance(n);
                    }
                }
                let _ = out_write.shutdown().await;
            });

            let tx_abort = tx_task.abort_handle();
            let rx_abort = rx_task.abort_handle();
            tokio::select! {
                _ = stream_shutdown.cancelled() => {
                    tx_abort.abort();
                    rx_abort.abort();
                }
                _ = async {
                    let _ = tokio::join!(tx_task, rx_task);
                } => {}
            }
        });
    }
    Ok(())
}
