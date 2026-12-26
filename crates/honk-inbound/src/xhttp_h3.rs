//! Server-side XHTTP over HTTP/3 (QUIC) transport demuxer.
//!
//! Binds UDP on the same address/port as the TCP listener when an inbound uses
//! `transport: xhttp` with TLS ALPN containing `"h3"` (non-REALITY), reusing
//! `crate::tls::build_quic_server_config_with_reloader` and the shared XHTTP
//! split-session helpers from `crate::transport`.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::{Buf, Bytes};
use honk_config::inbound::InboundTlsConfig;
use http::{Method, Response, StatusCode};
use parking_lot::Mutex;
use quinn::{ServerConfig, TransportConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;
use tracing::debug;

use crate::transport::{
    MAX_XHTTP_SESSIONS, ServerTransport, StreamHandler, XHTTP_SESSION_IDLE_TTL, XhttpRegisterError,
    XhttpSplitSession, check_path_match, prune_xhttp_sessions, try_register_xhttp_session,
};

const MAX_H3_HEADER_BYTES: u64 = 16 * 1024;

/// Returns the normalized XHTTP path when the inbound should also serve XHTTP over HTTP/3.
pub(crate) fn wants_xhttp_h3<'a>(
    transport: &'a ServerTransport,
    tls: Option<&InboundTlsConfig>,
) -> Option<&'a str> {
    let ServerTransport::Xhttp { path } = transport else {
        return None;
    };
    let tls = tls?;
    if !tls.enabled.unwrap_or(false) || tls.is_reality() {
        return None;
    }
    tls.alpn
        .iter()
        .any(|alpn| alpn.eq_ignore_ascii_case("h3"))
        .then_some(path.as_str())
}

/// Signals the companion HTTP/3 accept loop to close its QUIC endpoint when dropped.
pub(crate) struct XhttpH3Guard {
    shutdown_tx: tokio::sync::watch::Sender<bool>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for XhttpH3Guard {
    fn drop(&mut self) {
        let _ = self.shutdown_tx.send(true);
        self.task.abort();
    }
}

pub(crate) fn spawn_xhttp_h3(
    tls: Option<&InboundTlsConfig>,
    listen: SocketAddr,
    protocol: &'static str,
    expected_path: String,
    inbound_name: String,
    on_stream: StreamHandler,
) -> anyhow::Result<XhttpH3Guard> {
    let h3_tls = tls.cloned().map(|mut t| {
        t.alpn = vec!["h3".to_owned()];
        t
    });
    let (crypto, mut tls_reloader) =
        crate::tls::build_quic_server_config_with_reloader(h3_tls.as_ref(), protocol, &[b"h3"])?;
    let mut transport = TransportConfig::default();
    transport.max_idle_timeout(Some(Duration::from_secs(120).try_into()?));
    transport.initial_rtt(Duration::from_millis(20));
    transport.stream_receive_window((4 * 1024 * 1024u32).into());
    transport.receive_window((16 * 1024 * 1024u32).into());
    transport.send_window(16 * 1024 * 1024);
    transport.max_concurrent_bidi_streams(128u32.into());
    transport.max_concurrent_uni_streams(32u32.into());

    let transport = Arc::new(transport);
    let mut server_cfg = ServerConfig::with_crypto(Arc::new(crypto));
    server_cfg.transport_config(Arc::clone(&transport));

    let endpoint = honk_transport::quic::server_endpoint(listen, server_cfg, false)?;
    let (shutdown_tx, mut shutdown) = crate::InboundShutdown::new_pair();
    let expected_path = Arc::new(expected_path);

    let task = tokio::spawn(async move {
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
            let expected_path = Arc::clone(&expected_path);
            let on_stream = Arc::clone(&on_stream);
            let inbound_name = inbound_name.clone();
            let conn_shutdown = shutdown.clone();
            tokio::spawn(async move {
                let conn = match incoming.await {
                    Ok(c) => c,
                    Err(err) => {
                        debug!(inbound = %inbound_name, error = %err, "xhttp H3 accept failed");
                        return;
                    }
                };
                if let Err(err) =
                    serve_h3_connection(conn, &expected_path, on_stream, conn_shutdown).await
                {
                    debug!(inbound = %inbound_name, error = %err, "xhttp H3 connection ended");
                }
            });
        }
    });

    Ok(XhttpH3Guard { shutdown_tx, task })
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
    expected_path: &str,
    on_stream: StreamHandler,
    mut shutdown: crate::InboundShutdown,
) -> io::Result<()> {
    let mut h3 = h3::server::builder()
        .max_field_section_size(MAX_H3_HEADER_BYTES)
        .build::<_, Bytes>(h3_quinn::Connection::new(conn))
        .await
        .map_err(io::Error::other)?;

    let split_sessions: Arc<Mutex<HashMap<String, XhttpSplitSession>>> =
        Arc::new(Mutex::new(HashMap::new()));

    loop {
        let resolver = tokio::select! {
            _ = shutdown.cancelled() => return Ok(()),
            res = h3.accept() => match res {
                Ok(Some(r)) => r,
                Ok(None) => break,
                Err(err) => return Err(io::Error::other(err)),
            },
        };
        let expected_path = expected_path.to_owned();
        let on_stream = Arc::clone(&on_stream);
        let split_sessions = Arc::clone(&split_sessions);
        tokio::spawn(async move {
            let Ok((req, mut stream)) = resolver.resolve_request().await else {
                return;
            };
            let path = req.uri().path().to_owned();
            if !check_path_match(&expected_path, &path) {
                send_h3_status(&mut stream, StatusCode::NOT_FOUND).await;
                return;
            }
            let suffix = path
                .strip_prefix(&expected_path)
                .unwrap_or("")
                .trim_matches('/');

            if req.method() == Method::POST && suffix.is_empty() {
                // `stream-one`: single bidirectional H3 POST request/response body.
                let resp = Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "application/grpc")
                    .body(())
                    .expect("valid response");
                if stream.send_response(resp).await.is_err() {
                    return;
                }
                let (mut send, mut recv) = stream.split();
                let (bridge_a, bridge_b) = tokio::io::duplex(256 * 1024);
                let handler = Arc::clone(&on_stream);
                tokio::spawn(async move {
                    handler(Box::new(bridge_a)).await;
                });
                let (mut br, mut bw) = tokio::io::split(bridge_b);
                let ul = tokio::spawn(async move {
                    while let Ok(Some(mut chunk)) = recv.recv_data().await {
                        let bytes = chunk.copy_to_bytes(chunk.remaining());
                        if !bytes.is_empty() && bw.write_all(&bytes).await.is_err() {
                            break;
                        }
                    }
                    let _ = bw.shutdown().await;
                });
                let mut buf = vec![0u8; 16 * 1024];
                while let Ok(n) = br.read(&mut buf).await {
                    if n == 0 {
                        break;
                    }
                    if send
                        .send_data(Bytes::copy_from_slice(&buf[..n]))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                let _ = send.finish().await;
                ul.abort();
                let _ = ul.await;
                return;
            }

            let session_id = suffix
                .split('/')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("default")
                .to_owned();

            if req.method() == Method::GET {
                let (ul_tx, mut ul_rx) = mpsc::channel::<io::Result<Bytes>>(128);
                let register_res = {
                    let mut sessions = split_sessions.lock();
                    try_register_xhttp_session(
                        &mut sessions,
                        session_id.clone(),
                        ul_tx.clone(),
                        Instant::now(),
                        MAX_XHTTP_SESSIONS,
                        XHTTP_SESSION_IDLE_TTL,
                    )
                };
                if let Err(err) = register_res {
                    let status = match err {
                        XhttpRegisterError::Duplicate => StatusCode::CONFLICT,
                        XhttpRegisterError::CapacityExceeded => StatusCode::TOO_MANY_REQUESTS,
                    };
                    send_h3_status(&mut stream, status).await;
                    return;
                }
                let resp = Response::builder()
                    .status(StatusCode::OK)
                    .body(())
                    .expect("valid response");
                if stream.send_response(resp).await.is_err() {
                    let mut sessions = split_sessions.lock();
                    if sessions
                        .get(&session_id)
                        .is_some_and(|s| s.ul_tx.same_channel(&ul_tx))
                    {
                        sessions.remove(&session_id);
                    }
                    return;
                }
                let (bridge_a, bridge_b) = tokio::io::duplex(256 * 1024);
                let handler = Arc::clone(&on_stream);
                tokio::spawn(async move {
                    handler(Box::new(bridge_a)).await;
                });
                let (mut br, mut bw) = tokio::io::split(bridge_b);
                let ul = tokio::spawn(async move {
                    while let Some(chunk) = ul_rx.recv().await {
                        match chunk {
                            Ok(data) => {
                                if bw.write_all(&data).await.is_err() {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    let _ = bw.shutdown().await;
                });
                let mut buf = vec![0u8; 16 * 1024];
                while let Ok(n) = br.read(&mut buf).await {
                    if n == 0 {
                        break;
                    }
                    if stream
                        .send_data(Bytes::copy_from_slice(&buf[..n]))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                let _ = stream.finish().await;
                ul.abort();
                let _ = ul.await;
                let mut sessions = split_sessions.lock();
                if sessions
                    .get(&session_id)
                    .is_some_and(|s| s.ul_tx.same_channel(&ul_tx))
                {
                    sessions.remove(&session_id);
                }
            } else if req.method() == Method::POST {
                let now = Instant::now();
                let ul_tx = {
                    let mut sessions = split_sessions.lock();
                    prune_xhttp_sessions(&mut sessions, now, XHTTP_SESSION_IDLE_TTL);
                    sessions.get_mut(&session_id).map(|s| {
                        s.last_active = now;
                        s.ul_tx.clone()
                    })
                };
                if let Some(tx) = ul_tx {
                    while let Ok(Some(mut chunk)) = stream.recv_data().await {
                        let bytes = chunk.copy_to_bytes(chunk.remaining());
                        if !bytes.is_empty() && tx.send(Ok(bytes)).await.is_err() {
                            break;
                        }
                    }
                }
                send_h3_status(&mut stream, StatusCode::OK).await;
            } else {
                send_h3_status(&mut stream, StatusCode::METHOD_NOT_ALLOWED).await;
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wants_xhttp_h3_requires_xhttp_tls_non_reality_and_h3_alpn() {
        let xhttp = ServerTransport::Xhttp {
            path: "/xhttp".into(),
        };
        let raw = ServerTransport::Raw;

        assert_eq!(wants_xhttp_h3(&xhttp, None), None);

        let mut tls = InboundTlsConfig {
            enabled: Some(true),
            alpn: vec!["h2".into()],
            ..Default::default()
        };
        assert_eq!(wants_xhttp_h3(&xhttp, Some(&tls)), None);

        tls.alpn.push("h3".into());
        assert_eq!(wants_xhttp_h3(&xhttp, Some(&tls)), Some("/xhttp"));
        assert_eq!(wants_xhttp_h3(&raw, Some(&tls)), None);

        tls.enabled = Some(false);
        assert_eq!(wants_xhttp_h3(&xhttp, Some(&tls)), None);
    }
}
