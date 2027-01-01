//! TrustTunnel HTTP/3 (QUIC) server listener (`http3: true`).
//!
//! Binds UDP on the same address/port as the TCP HTTP/2 listener, reusing
//! `crate::tls::build_quic_server_config` with ALPN `h3`. Uses direct `quinn`
//! RFC 9114 framing (`read_chunks` + `write_vectored` / `write_all_chunks`)
//! instead of `h3`/`h3-quinn` per-chunk framing to avoid single-connection
//! backpressure stalls. Supports Surge `h3=true` TCP-only `CONNECT` requests
//! and `_udp2` multiplexed UDP.

use std::io::{self, IoSlice};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use bytes::{Bytes, BytesMut};
use honk_config::inbound::InboundTlsConfig;
use honk_proto_trusttunnel::{ConnectTarget, parse_connect_authority, verify_request_auth};
use honk_transport::h3_wire::h3::{
    H3_STREAM_QPACK_DECODER, H3_STREAM_QPACK_ENCODER, client_preface, h3_headers_frame,
    qpack_encode_response_fields, read_h3_response_headers,
};
use honk_transport::h3_wire::varint::write_varint;
use honk_transport::tasks::AbortOnDrop;
use http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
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

async fn send_h3_status(send: &mut quinn::SendStream, status: StatusCode, finish: bool) -> bool {
    let fields = qpack_encode_response_fields(&[(":status", status.as_str())]);
    let frame = h3_headers_frame(&fields);
    if send.write_all(&frame).await.is_err() {
        return false;
    }
    if finish {
        let _ = send.finish();
    }
    true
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

    // RFC 9114 §6.2 server connection preface: control stream with SETTINGS
    // (QPACK dynamic table capacity = 0, blocked streams = 0) + QPACK uni streams.
    let mut control = conn.open_uni().await.map_err(io::Error::other)?;
    control
        .write_all(&client_preface())
        .await
        .map_err(io::Error::other)?;
    let mut qpack_enc = conn.open_uni().await.map_err(io::Error::other)?;
    qpack_enc
        .write_all(&[H3_STREAM_QPACK_ENCODER as u8])
        .await
        .map_err(io::Error::other)?;
    let mut qpack_dec = conn.open_uni().await.map_err(io::Error::other)?;
    qpack_dec
        .write_all(&[H3_STREAM_QPACK_DECODER as u8])
        .await
        .map_err(io::Error::other)?;

    let uni_conn = conn.clone();
    let _uni_drain = AbortOnDrop(honk_transport::tasks::spawn_owned(async move {
        while let Ok(mut recv) = uni_conn.accept_uni().await {
            let mut buf = [0u8; 512];
            while matches!(recv.read(&mut buf).await, Ok(Some(_))) {}
        }
    }));

    loop {
        let (mut send, mut recv) = tokio::select! {
            _ = shutdown.cancelled() => return Ok(()),
            res = conn.accept_bi() => match res {
                Ok(pair) => pair,
                Err(_) => break,
            },
        };
        let auth_headers = Arc::clone(&auth_headers);
        let router = Arc::clone(&router);
        let inbound_name = inbound_name.clone();
        let stream_tracker = tracker.clone();
        let stream_shutdown = shutdown.clone();
        tracker.spawn(async move {
            let Ok(fields) = read_h3_response_headers(&mut recv).await else {
                return;
            };
            let mut method: Option<String> = None;
            let mut authority: Option<String> = None;
            let mut headers = HeaderMap::new();
            for (name, value) in fields {
                if name == ":method" {
                    method = Some(value);
                } else if name == ":authority" {
                    authority = Some(value);
                } else if !name.starts_with(':')
                    && let (Ok(hn), Ok(hv)) = (
                        HeaderName::from_bytes(name.as_bytes()),
                        HeaderValue::from_str(&value),
                    )
                {
                    headers.append(hn, hv);
                }
            }
            if method.as_deref() != Some("CONNECT") {
                send_h3_status(&mut send, StatusCode::METHOD_NOT_ALLOWED, true).await;
                return;
            }
            let Some(user_name) = verify_request_auth(&headers, &auth_headers) else {
                send_h3_status(&mut send, StatusCode::PROXY_AUTHENTICATION_REQUIRED, true).await;
                return;
            };
            let Some(authority) = authority.as_deref() else {
                send_h3_status(&mut send, StatusCode::BAD_REQUEST, true).await;
                return;
            };
            let Ok(connect_target) = parse_connect_authority(authority) else {
                send_h3_status(&mut send, StatusCode::BAD_REQUEST, true).await;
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
                    send_h3_status(&mut send, StatusCode::NOT_IMPLEMENTED, true).await;
                    return;
                }
            };
            let Ok(outbound) = opened else {
                send_h3_status(&mut send, StatusCode::BAD_GATEWAY, true).await;
                return;
            };
            if !send_h3_status(&mut send, StatusCode::OK, false).await {
                return;
            }

            match honk_transport::stream::try_unwrap_plain_tcp(outbound) {
                Ok((tcp, _guard)) => {
                    let (out_read, out_write) = tcp.into_split();
                    relay_h3_direct_quinn(send, recv, out_read, out_write, stream_shutdown).await;
                }
                Err(outbound) => {
                    let (out_read, out_write) = tokio::io::split(outbound);
                    relay_h3_direct_quinn(send, recv, out_read, out_write, stream_shutdown).await;
                }
            }
        });
    }
    drop((control, qpack_enc, qpack_dec));
    Ok(())
}

#[inline]
fn decode_varint_prefix(buf: &[u8]) -> Option<u64> {
    let first = *buf.first()?;
    let need = 1usize << (first >> 6);
    if buf.len() < need {
        return None;
    }
    let mut val = u64::from(first & 0x3f);
    for &b in &buf[1..need] {
        val = (val << 8) | u64::from(b);
    }
    Some(val)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum H3FrameState {
    Header {
        is_data: Option<bool>,
        stage: [u8; 8],
        len: usize,
    },
    Data(u64),
    Skip(u64),
}

impl H3FrameState {
    const START: Self = Self::header(None);

    const fn header(is_data: Option<bool>) -> Self {
        Self::Header {
            is_data,
            stage: [0u8; 8],
            len: 0,
        }
    }

    #[inline]
    fn header_byte(self, byte: u8) -> Self {
        let Self::Header {
            is_data,
            mut stage,
            mut len,
        } = self
        else {
            return self;
        };
        stage[len] = byte;
        len += 1;
        match (decode_varint_prefix(&stage[..len]), is_data) {
            (None, _) => Self::Header {
                is_data,
                stage,
                len,
            },
            (Some(frame_type), None) => Self::header(Some(frame_type == 0)),
            (Some(0), Some(_)) => Self::START,
            (Some(length), Some(true)) => Self::Data(length),
            (Some(length), Some(false)) => Self::Skip(length),
        }
    }

    /// Extracts zero-copy `DATA` payload slices from `chunk` into `out`.
    fn strip_chunk(&mut self, chunk: &Bytes, out: &mut Vec<Bytes>) {
        let mut off = 0usize;
        let total = chunk.len();
        while off < total {
            match *self {
                Self::Data(rem) => {
                    let take = rem.min((total - off) as u64) as usize;
                    out.push(chunk.slice(off..off + take));
                    off += take;
                    let left = rem - take as u64;
                    *self = if left == 0 {
                        Self::START
                    } else {
                        Self::Data(left)
                    };
                }
                Self::Skip(rem) => {
                    let take = rem.min((total - off) as u64) as usize;
                    off += take;
                    let left = rem - take as u64;
                    *self = if left == 0 {
                        Self::START
                    } else {
                        Self::Skip(left)
                    };
                }
                Self::Header { .. } => {
                    *self = self.header_byte(chunk[off]);
                    off += 1;
                }
            }
        }
    }
}

#[inline]
fn encode_h3_data_header(len: usize) -> Bytes {
    let mut hdr = Vec::with_capacity(9);
    hdr.push(0x00); // H3_FRAME_DATA
    write_varint(&mut hdr, len as u64);
    Bytes::from(hdr)
}

async fn write_all_chunks<W: tokio::io::AsyncWrite + Unpin>(
    writer: &mut W,
    chunks: &[Bytes],
) -> io::Result<()> {
    let mut idx = 0;
    let mut off = 0;
    while idx < chunks.len() {
        while idx < chunks.len() && off == chunks[idx].len() {
            idx += 1;
            off = 0;
        }
        if idx >= chunks.len() {
            break;
        }
        if writer.is_write_vectored() {
            let mut slices = std::array::from_fn::<_, 32, _>(|_| IoSlice::new(&[]));
            let mut count = 0;
            slices[count] = IoSlice::new(&chunks[idx][off..]);
            count += 1;
            for chunk in &chunks[idx + 1..] {
                if count == slices.len() {
                    break;
                }
                if !chunk.is_empty() {
                    slices[count] = IoSlice::new(chunk);
                    count += 1;
                }
            }
            let n = writer.write_vectored(&slices[..count]).await?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            let mut rem = n;
            while rem > 0 && idx < chunks.len() {
                let avail = chunks[idx].len() - off;
                if rem >= avail {
                    rem -= avail;
                    idx += 1;
                    off = 0;
                } else {
                    off += rem;
                    rem = 0;
                }
            }
        } else {
            writer.write_all(&chunks[idx][off..]).await?;
            idx += 1;
            off = 0;
        }
    }
    Ok(())
}

async fn relay_h3_direct_quinn<R, W>(
    mut send: quinn::SendStream,
    mut recv: quinn::RecvStream,
    mut out_read: R,
    mut out_write: W,
    mut shutdown: crate::InboundShutdown,
) where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    const MIN_U2C_BUF: usize = 32 * 1024;
    const MAX_U2C_BUF: usize = 256 * 1024;
    const SLAB_U2C_BUF: usize = 512 * 1024;

    let c2u = async move {
        let mut chunks = [const { Bytes::new() }; 32];
        let mut state = H3FrameState::START;
        let mut payload = Vec::with_capacity(32);
        loop {
            match recv.read_chunks(&mut chunks).await {
                Ok(Some(count)) => {
                    payload.clear();
                    for chunk in &chunks[..count] {
                        state.strip_chunk(chunk, &mut payload);
                    }
                    if !payload.is_empty() {
                        write_all_chunks(&mut out_write, &payload).await?;
                    }
                }
                Ok(None) => break,
                Err(err) => return Err(io::Error::other(err)),
            }
        }
        let _ = out_write.shutdown().await;
        Ok::<(), io::Error>(())
    };

    let u2c = async move {
        let mut cap = MIN_U2C_BUF;
        let mut buf = BytesMut::new();
        loop {
            if buf.capacity() < cap {
                let alloc_cap = if cap == MAX_U2C_BUF {
                    SLAB_U2C_BUF
                } else {
                    cap
                };
                buf = BytesMut::with_capacity(alloc_cap);
            }
            let read_cap = buf.capacity();
            let n = out_read.read_buf(&mut buf).await?;
            if n == 0 {
                break;
            }
            if n == read_cap && cap < MAX_U2C_BUF {
                cap = (cap * 2).min(MAX_U2C_BUF);
            }
            let chunk = buf.split().freeze();
            let hdr = encode_h3_data_header(chunk.len());
            let mut bufs = [hdr, chunk];
            send.write_all_chunks(&mut bufs)
                .await
                .map_err(io::Error::other)?;
        }
        let _ = send.finish();
        Ok::<(), io::Error>(())
    };

    tokio::select! {
        biased;
        _ = shutdown.cancelled() => {}
        _ = tokio::task::coop::unconstrained(async move {
            let _ = tokio::try_join!(c2u, u2c);
        }) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h3_frame_stripper_handles_split_varints_and_skips_non_data() {
        let mut wire = Vec::new();
        // DATA frame: "hello" (5 bytes)
        wire.push(0x00);
        write_varint(&mut wire, 5);
        wire.extend_from_slice(b"hello");
        // Unknown/GREASE frame (type 0x21, len 3) to skip
        write_varint(&mut wire, 0x21);
        write_varint(&mut wire, 3);
        wire.extend_from_slice(b"XYZ");
        // DATA frame: 200 bytes (2-byte varint length)
        wire.push(0x00);
        write_varint(&mut wire, 200);
        wire.extend_from_slice(&[b'A'; 200]);

        // Feed 1 byte at a time to stress header/payload splitting.
        let mut state = H3FrameState::START;
        let mut collected = Vec::new();
        for &b in &wire {
            let mut out = Vec::new();
            state.strip_chunk(&Bytes::copy_from_slice(&[b]), &mut out);
            for slice in out {
                collected.extend_from_slice(&slice);
            }
        }
        assert_eq!(&collected[..5], b"hello");
        assert_eq!(collected.len(), 205);
        assert!(collected[5..].iter().all(|&b| b == b'A'));
        assert_eq!(state, H3FrameState::START);
    }
}
