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
use quinn::{ServerConfig, TransportConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;
use tracing::debug;

use crate::{InboundMeta, InboundRouter, TargetAddr};

pub(crate) fn spawn_h3(
    tls: Option<&InboundTlsConfig>,
    listen: SocketAddr,
    auth_headers: Arc<Vec<(String, String)>>,
    inbound_name: String,
    router: Arc<dyn InboundRouter>,
    tracker: TaskTracker,
    mut shutdown: crate::InboundShutdown,
) -> anyhow::Result<(JoinHandle<()>, quinn::Endpoint)> {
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
    transport.initial_mtu(1452);
    let mut mtud = quinn::MtuDiscoveryConfig::default();
    mtud.upper_bound(1452);
    transport.mtu_discovery_config(Some(mtud));
    transport.stream_receive_window((16 * 1024 * 1024u32).into());
    transport.receive_window((20 * 1024 * 1024u32).into());
    transport.send_window(32 * 1024 * 1024);
    transport.max_concurrent_bidi_streams(1024u32.into());
    transport.max_concurrent_uni_streams(256u32.into());
    transport.datagram_receive_buffer_size(Some(1024 * 1024));
    transport.datagram_send_buffer_size(1024 * 1024);
    transport.congestion_controller_factory(
        honk_transport::quic::congestion_factory_with_initial_window(Some("bbr"), Some(256 * 1024)),
    );

    let transport = Arc::new(transport);
    let mut server_cfg = ServerConfig::with_crypto(Arc::new(crypto));
    server_cfg.transport_config(Arc::clone(&transport));

    let endpoint = honk_transport::quic::server_endpoint(listen, server_cfg, false)?;
    let endpoint_handle = endpoint.clone();

    let accept_tracker = tracker.clone();
    let task = tracker.spawn(async move {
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
            let conn_tracker = accept_tracker.clone();
            let mut conn_shutdown = shutdown.clone();
            accept_tracker.spawn(async move {
                let conn = tokio::select! {
                    _ = conn_shutdown.cancelled() => return,
                    res = incoming => match res {
                        Ok(c) => c,
                        Err(err) => {
                            debug!(inbound = %inbound_name, error = %err, "trusttunnel H3 accept failed");
                            return;
                        }
                    },
                };
                if let Err(err) = serve_h3_connection(
                    conn,
                    auth_headers,
                    inbound_name.clone(),
                    router,
                    conn_tracker,
                    conn_shutdown,
                )
                .await
                {
                    debug!(inbound = %inbound_name, error = %err, "trusttunnel H3 connection ended");
                }
            });
        }
    });
    Ok((task, endpoint_handle))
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
    tracker: TaskTracker,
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
        let stream_tracker = tracker.clone();
        let stream_shutdown = shutdown.clone();
        tracker.spawn(async move {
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
            let opened = match connect_target {
                ConnectTarget::TcpHost(host, port) => {
                    router
                        .open_tcp(&meta, &TargetAddr::Domain(host, port))
                        .await
                }
                ConnectTarget::TcpIp(sock) => router.open_tcp(&meta, &TargetAddr::Ip(sock)).await,
                ConnectTarget::Udp2 => {
                    let (relayed, frames) = tokio::io::duplex(64 * 1024);
                    stream_tracker.spawn(crate::trusttunnel::serve_udp2_stream(
                        frames,
                        router,
                        meta,
                        stream_shutdown.clone(),
                    ));
                    Ok(Box::new(relayed) as Box<dyn honk_adapter::AsyncReadWrite>)
                }
                ConnectTarget::Icmp => {
                    send_h3_status(&mut stream, StatusCode::NOT_IMPLEMENTED).await;
                    return;
                }
            };
            let Ok(outbound) = opened else {
                send_h3_status(&mut stream, StatusCode::BAD_GATEWAY).await;
                return;
            };
            let Ok(resp) = Response::builder().status(StatusCode::OK).body(()) else {
                return;
            };
            if stream.send_response(resp).await.is_err() {
                return;
            }

            let (h3_send, h3_recv) = stream.split();
            match honk_outbound::proxy::try_unwrap_plain_tcp(outbound) {
                Ok((tcp, _guard)) => {
                    let (out_read, out_write) = tcp.into_split();
                    relay_h3_bidirectional(out_read, out_write, h3_send, h3_recv, stream_shutdown)
                        .await;
                }
                Err(outbound) => {
                    let (out_read, out_write) = tokio::io::split(outbound);
                    relay_h3_bidirectional(out_read, out_write, h3_send, h3_recv, stream_shutdown)
                        .await;
                }
            }
        });
    }
    Ok(())
}

async fn relay_h3_bidirectional<R, W>(
    mut out_read: R,
    mut out_write: W,
    mut h3_send: h3::server::RequestStream<h3_quinn::SendStream<Bytes>, Bytes>,
    mut h3_recv: h3::server::RequestStream<h3_quinn::RecvStream, Bytes>,
    mut shutdown: crate::InboundShutdown,
) where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let tx = async move {
        let mut cap = 32 * 1024;
        let mut buf = bytes::BytesMut::with_capacity(cap);
        loop {
            buf.reserve(cap);
            match out_read.read_buf(&mut buf).await {
                Ok(0) | Err(_) => {
                    let _ = h3_send.finish().await;
                    break;
                }
                Ok(n) => {
                    if n >= cap && cap < 128 * 1024 {
                        cap = 128 * 1024;
                    }
                    if h3_send.send_data(buf.split().freeze()).await.is_err() {
                        break;
                    }
                }
            }
        }
    };
    let rx = async move {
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
    };
    tokio::select! {
        biased;
        _ = shutdown.cancelled() => {}
        _ = tokio::task::coop::unconstrained(async move {
            let _ = tokio::join!(tx, rx);
        }) => {}
    }
}
