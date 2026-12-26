//! AnyTLS v2 multiplexed TLS server inbound (BoringSSL 5.2, TCP + UoT v2).

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use bytes::{Buf, Bytes, BytesMut};
use honk_adapter::constant_time_eq;
use honk_config::inbound::AnyTlsInboundConfig;
use md5::Md5;
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::sync::PollSender;
use tracing::debug;

#[cfg(test)]
use crate::socks_addr::encode_socket_addr;
use crate::socks_addr::read_socks_addr;
use crate::uot::{UotVersion, serve_uot};
use crate::{InboundMeta, InboundRouter, relay_bidirectional};

const CMD_WASTE: u8 = 0;
const CMD_SYN: u8 = 1;
const CMD_PSH: u8 = 2;
const CMD_FIN: u8 = 3;
const CMD_SETTINGS: u8 = 4;
const CMD_UPDATE_PADDING_SCHEME: u8 = 6;
const CMD_SYNACK: u8 = 7;
const CMD_HEART_REQUEST: u8 = 8;
const CMD_HEART_RESPONSE: u8 = 9;
const CMD_SERVER_SETTINGS: u8 = 10;

const MAX_FRAME_PAYLOAD: usize = 64 * 1024 - 7;
const WRITER_QUEUE_CAP: usize = 256;
const STREAM_QUEUE_CAP: usize = 64;
struct OutboundFrame {
    cmd: u8,
    sid: u32,
    payload: Bytes,
}

#[derive(Clone)]
struct ServerPaddingScheme {
    md5_hex: String,
    raw: Bytes,
}

impl ServerPaddingScheme {
    fn from_lines(lines: &[String]) -> Option<Self> {
        if lines.is_empty() {
            return None;
        }
        let joined = lines.join("\n");
        let digest = Md5::digest(joined.as_bytes());
        let mut md5_hex = String::with_capacity(32);
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for b in digest {
            md5_hex.push(HEX[(b >> 4) as usize] as char);
            md5_hex.push(HEX[(b & 0x0f) as usize] as char);
        }
        Some(Self {
            md5_hex,
            raw: Bytes::from(joined.into_bytes()),
        })
    }
}

pub async fn spawn(
    cfg: AnyTlsInboundConfig,
    listen: SocketAddr,
    router: Arc<dyn InboundRouter>,
) -> anyhow::Result<JoinHandle<()>> {
    let user_hashes: Arc<Vec<(String, [u8; 32])>> = Arc::new(
        cfg.effective_users()
            .into_iter()
            .map(|u| (u.name, Sha256::digest(u.credential.as_bytes()).into()))
            .collect(),
    );
    if user_hashes.is_empty() {
        anyhow::bail!("anytls inbound requires at least one password/user");
    }
    let padding_scheme = ServerPaddingScheme::from_lines(&cfg.padding_scheme);
    let tls_acceptor = crate::tls::ServerTlsAcceptor::from_tls_config(cfg.tls.as_ref(), "anytls")?;
    let proxy_protocol = crate::proxy_protocol::ProxyProtocol::new(&cfg.proxy_protocol_trusted)?;
    let listener = crate::bind_tcp_listener(listen).await?;
    let name = cfg.tag.clone();

    Ok(tokio::spawn(async move {
        loop {
            let (stream, peer) = match crate::accept_with_backoff(&listener).await {
                Ok(pair) => pair,
                Err(err) => {
                    debug!(inbound = %name, error = %err, "anytls accept error");
                    continue;
                }
            };
            let _ = stream.set_nodelay(true);
            let proxy_protocol = proxy_protocol.clone();
            let tls_acceptor = tls_acceptor.clone();
            let router = Arc::clone(&router);
            let user_hashes = Arc::clone(&user_hashes);
            let padding_scheme = padding_scheme.clone();
            let name = name.clone();
            tokio::spawn(async move {
                let Some((stream, peer)) = proxy_protocol.accept(stream, peer, &name).await else {
                    return;
                };
                let carrier: Box<dyn honk_adapter::AsyncReadWrite> = match tls_acceptor {
                    Some(acceptor) => match acceptor.accept(stream).await {
                        Ok(Some(crate::tls::AcceptedTlsStream::Standard(s))) => Box::new(s),
                        Ok(Some(crate::tls::AcceptedTlsStream::Reality(s))) => Box::new(s),
                        Ok(None) => return,
                        Err(err) => {
                            debug!(inbound = %name, %peer, error = %err, "anytls TLS accept failed");
                            return;
                        }
                    },
                    None => Box::new(stream),
                };
                if let Err(err) = serve_session(
                    carrier,
                    peer,
                    &user_hashes,
                    padding_scheme.as_ref(),
                    &name,
                    router,
                )
                .await
                {
                    debug!(inbound = %name, %peer, error = %err, "anytls session ended");
                }
            });
        }
    }))
}

async fn serve_session<S>(
    mut stream: S,
    peer: SocketAddr,
    user_hashes: &[(String, [u8; 32])],
    padding_scheme: Option<&ServerPaddingScheme>,
    inbound_name: &str,
    router: Arc<dyn InboundRouter>,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let mut auth_header = [0u8; 34];
    stream.read_exact(&mut auth_header).await?;
    let Some((user_name, _)) = user_hashes
        .iter()
        .find(|(_, expected)| constant_time_eq(&auth_header[..32], expected))
    else {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "anytls authentication failed",
        ));
    };
    let user_name = user_name.clone();
    let padding_len = u16::from_be_bytes([auth_header[32], auth_header[33]]) as usize;
    if padding_len > 0 {
        let mut discard = vec![0u8; padding_len];
        stream.read_exact(&mut discard).await?;
    }
    debug!(inbound = inbound_name, user = %user_name, %peer, "anytls session authenticated");

    let (mut read_half, mut write_half) = tokio::io::split(stream);
    let (writer_tx, mut writer_rx) = mpsc::channel::<OutboundFrame>(WRITER_QUEUE_CAP);

    let writer_task = tokio::spawn(async move {
        let mut batch = Vec::with_capacity(256 * 1024);
        while let Some(first) = writer_rx.recv().await {
            batch.clear();
            let push_frame = |buf: &mut Vec<u8>, frame: OutboundFrame| {
                let len = frame.payload.len().min(u16::MAX as usize);
                buf.push(frame.cmd);
                buf.extend_from_slice(&frame.sid.to_be_bytes());
                buf.extend_from_slice(&(len as u16).to_be_bytes());
                if len > 0 {
                    buf.extend_from_slice(&frame.payload[..len]);
                }
            };
            push_frame(&mut batch, first);
            while batch.len() < 256 * 1024 {
                match writer_rx.try_recv() {
                    Ok(next) => push_frame(&mut batch, next),
                    Err(_) => break,
                }
            }
            if write_half.write_all(&batch).await.is_err() {
                break;
            }
            if writer_rx.is_empty() && write_half.flush().await.is_err() {
                break;
            }
        }
        let _ = write_half.shutdown().await;
    });

    let mut streams: HashMap<u32, mpsc::Sender<Bytes>> = HashMap::new();
    const RX_SLAB_CAP: usize = 512 * 1024;
    let mut rx_slab = BytesMut::with_capacity(RX_SLAB_CAP);
    let inbound_name_owned = inbound_name.to_owned();

    let res = loop {
        while rx_slab.len() < 7 {
            if rx_slab.capacity() - rx_slab.len() < 64 * 1024 {
                rx_slab.reserve(RX_SLAB_CAP);
            }
            if read_half.read_buf(&mut rx_slab).await? == 0 {
                break;
            }
        }
        if rx_slab.is_empty() {
            break Ok(());
        }
        if rx_slab.len() < 7 {
            break Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        let hdr = rx_slab.split_to(7);
        let cmd = hdr[0];
        let sid = u32::from_be_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]);
        let len = u16::from_be_bytes([hdr[5], hdr[6]]) as usize;
        let payload = if len > 0 {
            let mut eof = false;
            while rx_slab.len() < len {
                let need = len - rx_slab.len();
                if rx_slab.capacity() - rx_slab.len() < need.max(64 * 1024) {
                    rx_slab.reserve(RX_SLAB_CAP.max(need));
                }
                if read_half.read_buf(&mut rx_slab).await? == 0 {
                    eof = true;
                    break;
                }
            }
            if eof {
                break Err(io::Error::from(io::ErrorKind::UnexpectedEof));
            }
            rx_slab.split_to(len).freeze()
        } else {
            Bytes::new()
        };

        match cmd {
            CMD_WASTE => {}
            CMD_SETTINGS => {
                let mut client_md5: Option<&str> = None;
                if let Ok(text) = std::str::from_utf8(&payload) {
                    for line in text.lines() {
                        if let Some(v) = line.strip_prefix("padding-md5=") {
                            client_md5 = Some(v.trim());
                        }
                    }
                }
                let _ = writer_tx
                    .send(OutboundFrame {
                        cmd: CMD_SERVER_SETTINGS,
                        sid: 0,
                        payload: Bytes::from_static(b"v=2\n"),
                    })
                    .await;
                if let Some(scheme) = padding_scheme
                    && client_md5 != Some(scheme.md5_hex.as_str())
                {
                    let _ = writer_tx
                        .send(OutboundFrame {
                            cmd: CMD_UPDATE_PADDING_SCHEME,
                            sid: 0,
                            payload: scheme.raw.clone(),
                        })
                        .await;
                }
            }
            CMD_HEART_REQUEST => {
                let _ = writer_tx
                    .send(OutboundFrame {
                        cmd: CMD_HEART_RESPONSE,
                        sid,
                        payload: Bytes::new(),
                    })
                    .await;
            }
            CMD_SYN => {
                let (tx, rx) = mpsc::channel::<Bytes>(STREAM_QUEUE_CAP);
                streams.insert(sid, tx);
                let logical = AnyTlsLogicalStream::new(sid, rx, writer_tx.clone());
                let writer_tx = writer_tx.clone();
                let router = Arc::clone(&router);
                let inbound_name = inbound_name_owned.clone();
                let user_name = user_name.clone();
                tokio::spawn(async move {
                    handle_logical_stream(
                        sid,
                        logical,
                        writer_tx,
                        peer,
                        &inbound_name,
                        &user_name,
                        router,
                    )
                    .await;
                });
            }
            CMD_PSH => {
                if let Some(tx) = streams.get(&sid)
                    && tx.send(payload).await.is_err()
                {
                    streams.remove(&sid);
                }
            }
            CMD_FIN => {
                streams.remove(&sid);
            }
            _ => {}
        }
    };

    streams.clear();
    drop(writer_tx);
    let _ = writer_task.await;
    res
}

async fn handle_logical_stream(
    sid: u32,
    logical: AnyTlsLogicalStream,
    writer_tx: mpsc::Sender<OutboundFrame>,
    peer: SocketAddr,
    inbound_name: &str,
    user_name: &str,
    router: Arc<dyn InboundRouter>,
) {
    let mut reader = crate::HeadBuf::new(logical);
    let target = match read_socks_addr(&mut reader).await {
        Ok(t) => t,
        Err(err) => {
            let _ = writer_tx
                .send(OutboundFrame {
                    cmd: CMD_SYNACK,
                    sid,
                    payload: Bytes::from(err.to_string().into_bytes()),
                })
                .await;
            let _ = writer_tx
                .send(OutboundFrame {
                    cmd: CMD_FIN,
                    sid,
                    payload: Bytes::new(),
                })
                .await;
            return;
        }
    };

    let meta = InboundMeta {
        inbound_name: inbound_name.to_owned(),
        inbound_type: "anytls",
        protocol: "anytls",
        auth_user: Some(user_name.to_owned()),
        src_addr: peer,
    };

    if let Some(version) = UotVersion::of(&target) {
        let _ = writer_tx
            .send(OutboundFrame {
                cmd: CMD_SYNACK,
                sid,
                payload: Bytes::new(),
            })
            .await;
        reader.finish_head();
        let _ = serve_uot(reader, version, &meta, router).await;
        let _ = writer_tx
            .send(OutboundFrame {
                cmd: CMD_FIN,
                sid,
                payload: Bytes::new(),
            })
            .await;
        return;
    }

    match router.open_tcp(&meta, &target).await {
        Ok(outbound) => {
            let _ = writer_tx
                .send(OutboundFrame {
                    cmd: CMD_SYNACK,
                    sid,
                    payload: Bytes::new(),
                })
                .await;
            relay_bidirectional(reader, outbound, inbound_name).await;
        }
        Err(err) => {
            let _ = writer_tx
                .send(OutboundFrame {
                    cmd: CMD_SYNACK,
                    sid,
                    payload: Bytes::from(err.to_string().into_bytes()),
                })
                .await;
        }
    }
    let _ = writer_tx
        .send(OutboundFrame {
            cmd: CMD_FIN,
            sid,
            payload: Bytes::new(),
        })
        .await;
}

struct AnyTlsLogicalStream {
    sid: u32,
    rx: mpsc::Receiver<Bytes>,
    pending: Bytes,
    writer: PollSender<OutboundFrame>,
    fin_sent: bool,
}

impl AnyTlsLogicalStream {
    fn new(sid: u32, rx: mpsc::Receiver<Bytes>, writer_tx: mpsc::Sender<OutboundFrame>) -> Self {
        Self {
            sid,
            rx,
            pending: Bytes::new(),
            writer: PollSender::new(writer_tx),
            fin_sent: false,
        }
    }
}

impl AsyncRead for AnyTlsLogicalStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        while self.pending.is_empty() {
            match self.rx.poll_recv(cx) {
                Poll::Ready(Some(chunk)) => {
                    self.pending = chunk;
                }
                Poll::Ready(None) => return Poll::Ready(Ok(())),
                Poll::Pending => return Poll::Pending,
            }
        }
        loop {
            let n = buf.remaining().min(self.pending.len());
            buf.put_slice(&self.pending[..n]);
            self.pending.advance(n);
            if buf.remaining() == 0 || !self.pending.is_empty() {
                break;
            }
            match self.rx.try_recv() {
                Ok(chunk) => self.pending = chunk,
                Err(_) => break,
            }
        }
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for AnyTlsLogicalStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.fin_sent {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "anytls stream write closed",
            )));
        }
        let sid = self.sid;
        match self.writer.poll_reserve(cx) {
            Poll::Ready(Ok(())) => {
                let n = buf.len().min(MAX_FRAME_PAYLOAD);
                let frame = OutboundFrame {
                    cmd: CMD_PSH,
                    sid,
                    payload: Bytes::copy_from_slice(&buf[..n]),
                };
                self.writer.send_item(frame).map_err(|_| {
                    io::Error::new(io::ErrorKind::BrokenPipe, "anytls writer closed")
                })?;
                Poll::Ready(Ok(n))
            }
            Poll::Ready(Err(_)) => Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "anytls writer closed",
            ))),
            Poll::Pending => Poll::Pending,
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.fin_sent {
            return Poll::Ready(Ok(()));
        }
        let sid = self.sid;
        match self.writer.poll_reserve(cx) {
            Poll::Ready(Ok(())) => {
                self.fin_sent = true;
                let _ = self.writer.send_item(OutboundFrame {
                    cmd: CMD_FIN,
                    sid,
                    payload: Bytes::new(),
                });
                Poll::Ready(Ok(()))
            }
            Poll::Ready(Err(_)) => {
                self.fin_sent = true;
                Poll::Ready(Ok(()))
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TargetAddr;
    use crate::uot::{UOT_V2_MAGIC_HOST, encode_uot_v1_socket_addr, read_uot_v1_addr};
    use async_trait::async_trait;

    struct EchoRouter;

    #[async_trait]
    impl InboundRouter for EchoRouter {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            let (client, mut server) = tokio::io::duplex(8192);
            tokio::spawn(async move {
                let mut buf = [0u8; 1024];
                while let Ok(n) = server.read(&mut buf).await {
                    if n == 0 {
                        break;
                    }
                    if server.write_all(&buf[..n]).await.is_err() {
                        break;
                    }
                }
            });
            Ok(Box::new(client))
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Arc<dyn honk_adapter::PacketTransport>> {
            Err(io::Error::new(io::ErrorKind::Unsupported, "unused"))
        }
    }

    async fn write_frame<W: AsyncWrite + Unpin>(
        w: &mut W,
        cmd: u8,
        sid: u32,
        payload: &[u8],
    ) -> io::Result<()> {
        let mut hdr = [0u8; 7];
        hdr[0] = cmd;
        hdr[1..5].copy_from_slice(&sid.to_be_bytes());
        hdr[5..7].copy_from_slice(&(payload.len() as u16).to_be_bytes());
        w.write_all(&hdr).await?;
        w.write_all(payload).await?;
        w.flush().await
    }

    async fn read_frame<R: AsyncRead + Unpin>(r: &mut R) -> io::Result<(u8, u32, Vec<u8>)> {
        let mut hdr = [0u8; 7];
        r.read_exact(&mut hdr).await?;
        let cmd = hdr[0];
        let sid = u32::from_be_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]);
        let len = u16::from_be_bytes([hdr[5], hdr[6]]) as usize;
        let mut payload = vec![0u8; len];
        if len > 0 {
            r.read_exact(&mut payload).await?;
        }
        Ok((cmd, sid, payload))
    }

    #[tokio::test]
    async fn anytls_v2_handshake_echo_heartbeat_and_padding_update() {
        let (mut client, server) = tokio::io::duplex(64 * 1024);
        let password = "secret-anytls-password";
        let user_hashes = vec![(
            "alice".to_owned(),
            Sha256::digest(password.as_bytes()).into(),
        )];
        let scheme =
            ServerPaddingScheme::from_lines(&["stop=2".to_owned(), "0=30-30".to_owned()]).unwrap();
        let scheme_clone = scheme.clone();
        let peer: SocketAddr = "127.0.0.1:45000".parse().unwrap();

        let server_task = tokio::spawn(async move {
            serve_session(
                server,
                peer,
                &user_hashes,
                Some(&scheme_clone),
                "anytls-in",
                Arc::new(EchoRouter),
            )
            .await
        });

        // 1. Send auth header (32B SHA-256 + 2B padding_len + padding)
        let hash: [u8; 32] = Sha256::digest(password.as_bytes()).into();
        client.write_all(&hash).await.unwrap();
        client.write_all(&4u16.to_be_bytes()).await.unwrap();
        client.write_all(&[0u8; 4]).await.unwrap();

        // 2. Send CMD_SETTINGS with mismatched padding-md5
        write_frame(&mut client, CMD_SETTINGS, 0, b"v=2\npadding-md5=deadbeef\n")
            .await
            .unwrap();
        let (cmd1, sid1, pay1) = read_frame(&mut client).await.unwrap();
        assert_eq!(
            (cmd1, sid1, pay1.as_slice()),
            (CMD_SERVER_SETTINGS, 0, b"v=2\n".as_slice())
        );
        let (cmd2, sid2, pay2) = read_frame(&mut client).await.unwrap();
        assert_eq!(cmd2, CMD_UPDATE_PADDING_SCHEME);
        assert_eq!(sid2, 0);
        assert_eq!(pay2, scheme.raw.as_ref());

        // 3. Send heartbeat
        write_frame(&mut client, CMD_HEART_REQUEST, 99, &[])
            .await
            .unwrap();
        let (cmd3, sid3, _) = read_frame(&mut client).await.unwrap();
        assert_eq!((cmd3, sid3), (CMD_HEART_RESPONSE, 99));

        // 4. Open stream sid=1 with SOCKS target + payload
        write_frame(&mut client, CMD_SYN, 1, &[]).await.unwrap();
        let mut syn_payload = Vec::new();
        encode_socket_addr("127.0.0.1:80".parse().unwrap(), &mut syn_payload);
        syn_payload.extend_from_slice(b"hello-anytls");
        write_frame(&mut client, CMD_PSH, 1, &syn_payload)
            .await
            .unwrap();
        write_frame(&mut client, CMD_FIN, 1, &[]).await.unwrap();

        let (cmd4, sid4, pay4) = read_frame(&mut client).await.unwrap();
        assert_eq!((cmd4, sid4), (CMD_SYNACK, 1));
        assert!(pay4.is_empty(), "expected empty SYNACK payload on success");

        let mut echoed = Vec::new();
        loop {
            let (cmd, sid, pay) = read_frame(&mut client).await.unwrap();
            assert_eq!(sid, 1);
            if cmd == CMD_PSH {
                echoed.extend_from_slice(&pay);
            } else if cmd == CMD_FIN {
                break;
            }
        }
        assert_eq!(echoed, b"hello-anytls");

        drop(client);
        server_task.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn anytls_rejects_wrong_password() {
        let (mut client, server) = tokio::io::duplex(4096);
        let user_hashes = vec![("alice".to_owned(), Sha256::digest(b"correct").into())];
        let peer: SocketAddr = "127.0.0.1:45001".parse().unwrap();

        let server_task = tokio::spawn(async move {
            serve_session(
                server,
                peer,
                &user_hashes,
                None,
                "anytls-in",
                Arc::new(EchoRouter),
            )
            .await
        });

        let wrong: [u8; 32] = Sha256::digest(b"wrong").into();
        client.write_all(&wrong).await.unwrap();
        client.write_all(&0u16.to_be_bytes()).await.unwrap();
        let err = server_task.await.unwrap().unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
    }

    type RecordedPackets = Arc<parking_lot::Mutex<Vec<(SocketAddr, Vec<u8>)>>>;

    #[derive(Debug)]
    struct MockUotTargetTransport {
        target: SocketAddr,
        log: RecordedPackets,
        tx: mpsc::Sender<Vec<u8>>,
        rx: tokio::sync::Mutex<mpsc::Receiver<Vec<u8>>>,
    }

    #[async_trait]
    impl honk_adapter::PacketTransport for MockUotTargetTransport {
        fn relay_addr(&self) -> SocketAddr {
            self.target
        }

        async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
            self.log.lock().push((self.target, data.to_vec()));
            let mut reply = b"echo:".to_vec();
            reply.extend_from_slice(data);
            self.tx
                .send(reply)
                .await
                .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "mock closed"))
        }

        async fn recv_packet(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
            let mut rx = self.rx.lock().await;
            let Some(pkt) = rx.recv().await else {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "mock closed"));
            };
            let n = pkt.len().min(buf.len());
            buf[..n].copy_from_slice(&pkt[..n]);
            Ok((n, self.target))
        }
    }

    struct MultiTargetUotRouter {
        log: RecordedPackets,
    }

    #[async_trait]
    impl InboundRouter for MultiTargetUotRouter {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            Err(io::Error::new(io::ErrorKind::Unsupported, "unused"))
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            target: &TargetAddr,
        ) -> io::Result<Arc<dyn honk_adapter::PacketTransport>> {
            let TargetAddr::Ip(addr) = *target else {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "ip only"));
            };
            let (tx, rx) = mpsc::channel(16);
            Ok(Arc::new(MockUotTargetTransport {
                target: addr,
                log: Arc::clone(&self.log),
                tx,
                rx: tokio::sync::Mutex::new(rx),
            }))
        }
    }

    #[tokio::test]
    async fn anytls_uot_v2_non_connect_multi_target_routing() {
        let (mut client, server) = tokio::io::duplex(64 * 1024);
        let password = "secret-anytls-uot";
        let user_hashes = vec![(
            "alice".to_owned(),
            Sha256::digest(password.as_bytes()).into(),
        )];
        let peer: SocketAddr = "127.0.0.1:45002".parse().unwrap();
        let log = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let router = Arc::new(MultiTargetUotRouter {
            log: Arc::clone(&log),
        });

        let server_task = tokio::spawn(async move {
            serve_session(server, peer, &user_hashes, None, "anytls-in", router).await
        });

        // 1. Auth header
        let hash: [u8; 32] = Sha256::digest(password.as_bytes()).into();
        client.write_all(&hash).await.unwrap();
        client.write_all(&0u16.to_be_bytes()).await.unwrap();

        // 2. Open UoT v2 non-connect stream on sid=1
        write_frame(&mut client, CMD_SYN, 1, &[]).await.unwrap();
        let target_a: SocketAddr = "198.51.100.10:5300".parse().unwrap();
        let target_b: SocketAddr = "203.0.113.20:8443".parse().unwrap();

        let mut uot_payload = Vec::new();
        // SOCKS5 domain target: sp.v2.udp-over-tcp.arpa:0
        uot_payload.push(0x03);
        uot_payload.push(UOT_V2_MAGIC_HOST.len() as u8);
        uot_payload.extend_from_slice(UOT_V2_MAGIC_HOST.as_bytes());
        uot_payload.extend_from_slice(&0u16.to_be_bytes());
        // UoT v2 header: isConnect = 0, destination = 0.0.0.0:0
        uot_payload.push(0);
        encode_socket_addr("0.0.0.0:0".parse().unwrap(), &mut uot_payload);
        // Packet 1 -> target_a
        encode_uot_v1_socket_addr(target_a, &mut uot_payload);
        uot_payload.extend_from_slice(&(5u16).to_be_bytes());
        uot_payload.extend_from_slice(b"uot-a");
        // Packet 2 -> target_b
        encode_uot_v1_socket_addr(target_b, &mut uot_payload);
        uot_payload.extend_from_slice(&(5u16).to_be_bytes());
        uot_payload.extend_from_slice(b"uot-b");

        write_frame(&mut client, CMD_PSH, 1, &uot_payload)
            .await
            .unwrap();

        let (cmd_ack, sid_ack, pay_ack) = read_frame(&mut client).await.unwrap();
        assert_eq!((cmd_ack, sid_ack), (CMD_SYNACK, 1));
        assert!(pay_ack.is_empty());

        // Read PSH frames until both UoT v1 replies are assembled.
        // Each IPv4 reply is 1(atyp) + 4(ip) + 2(port) + 2(len) + 10("echo:uot-x") = 19 bytes.
        let mut raw_replies = Vec::new();
        while raw_replies.len() < 38 {
            let (cmd, sid, pay) = read_frame(&mut client).await.unwrap();
            assert_eq!(sid, 1);
            assert_eq!(cmd, CMD_PSH);
            raw_replies.extend_from_slice(&pay);
        }

        let mut cursor = io::Cursor::new(raw_replies);
        let mut replies = HashMap::new();
        for _ in 0..2 {
            let src = read_uot_v1_addr(&mut cursor).await.unwrap();
            let len = cursor.read_u16().await.unwrap() as usize;
            let mut body = vec![0u8; len];
            cursor.read_exact(&mut body).await.unwrap();
            replies.insert(src, body);
        }

        assert_eq!(
            replies.get(&TargetAddr::Ip(target_a)).map(Vec::as_slice),
            Some(b"echo:uot-a".as_slice())
        );
        assert_eq!(
            replies.get(&TargetAddr::Ip(target_b)).map(Vec::as_slice),
            Some(b"echo:uot-b".as_slice())
        );

        let recorded = log.lock().clone();
        assert!(recorded.contains(&(target_a, b"uot-a".to_vec())));
        assert!(recorded.contains(&(target_b, b"uot-b".to_vec())));

        write_frame(&mut client, CMD_FIN, 1, &[]).await.unwrap();
        drop(client);
        server_task.await.unwrap().unwrap();
    }
}
