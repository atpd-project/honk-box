//! Tailscale DERP v2 relay + RFC 5389 STUN server (`services[type="derp"]`).

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use crypto_box::aead::Aead as _;
use crypto_box::{Nonce, PublicKey, SalsaBox, SecretKey};
use honk_adapter::{Service, StartStage, stop_task};
use parking_lot::{Mutex, RwLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::OwnedReadHalf;
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::mpsc;
use tokio::task::{JoinHandle, JoinSet};
use tracing::{debug, info};

const DERP_MAGIC: &[u8; 8] = b"DERP\xF0\x9F\x94\x91";
const FRAME_SERVER_KEY: u8 = 0x01;
const FRAME_CLIENT_INFO: u8 = 0x02;
const FRAME_SERVER_INFO: u8 = 0x03;
const FRAME_SEND_PACKET: u8 = 0x04;
const FRAME_RECV_PACKET: u8 = 0x05;
const FRAME_KEEP_ALIVE: u8 = 0x06;
const FRAME_PING: u8 = 0x12;
const FRAME_PONG: u8 = 0x13;
const MAX_DERP_FRAME: usize = 64 * 1024;
const PEER_QUEUE_CAP: usize = 256;
const NONCE_LEN: usize = 24;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(15);

const STUN_BINDING_REQUEST: u16 = 0x0001;
const STUN_BINDING_RESPONSE: u16 = 0x0101;
const STUN_MAGIC_COOKIE: u32 = 0x2112_A442;
const STUN_ATTR_XOR_MAPPED_ADDRESS: u16 = 0x0020;

type PubKey = [u8; 32];
type PeerMap = Arc<RwLock<HashMap<PubKey, mpsc::Sender<Vec<u8>>>>>;

/// Tailscale DERP relay & optional STUN responder implementing [`Service`].
pub struct DerpService {
    tag: String,
    listen: String,
    stun_port: Option<u16>,
    verify_client_url: Option<String>,
    peers: PeerMap,
    ready: Arc<AtomicBool>,
    bound_addr: Arc<Mutex<Option<SocketAddr>>>,
    stun_addr: Arc<Mutex<Option<SocketAddr>>>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
}

impl DerpService {
    pub fn new(tag: impl Into<String>, listen: impl Into<String>, stun_port: Option<u16>) -> Self {
        Self {
            tag: tag.into(),
            listen: listen.into(),
            stun_port,
            verify_client_url: None,
            peers: Arc::new(RwLock::new(HashMap::new())),
            ready: Arc::new(AtomicBool::new(false)),
            bound_addr: Arc::new(Mutex::new(None)),
            stun_addr: Arc::new(Mutex::new(None)),
            tasks: Mutex::new(Vec::new()),
        }
    }

    pub fn with_verify_client_url(mut self, url: Option<String>) -> Self {
        self.verify_client_url = url.filter(|u| !u.trim().is_empty());
        self
    }

    pub fn bound_addr(&self) -> Option<SocketAddr> {
        *self.bound_addr.lock()
    }

    pub fn stun_addr(&self) -> Option<SocketAddr> {
        *self.stun_addr.lock()
    }
}

fn encode_frame(frame_type: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + payload.len());
    out.push(frame_type);
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

async fn read_frame(stream: &mut TcpStream) -> std::io::Result<Option<(u8, Vec<u8>)>> {
    let mut hdr = [0u8; 5];
    match stream.read_exact(&mut hdr).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let ftype = hdr[0];
    let len = u32::from_be_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]) as usize;
    if len > MAX_DERP_FRAME {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "DERP frame exceeds 64 KiB limit",
        ));
    }
    let mut payload = vec![0u8; len];
    if len > 0 {
        stream.read_exact(&mut payload).await?;
    }
    Ok(Some((ftype, payload)))
}

async fn verify_client_via_url(base_url: &str, client_key: &PubKey) -> bool {
    let Ok(mut parsed) = url::Url::parse(base_url) else {
        return false;
    };
    let key_hex: String = client_key.iter().map(|b| format!("{b:02x}")).collect();
    parsed.query_pairs_mut().append_pair("node_key", &key_hex);
    let Some(host) = parsed.host_str().map(str::to_owned) else {
        return false;
    };
    let scheme = parsed.scheme();
    let port = match parsed.port_or_known_default() {
        Some(p) => p,
        None => return false,
    };
    let path_and_query = match parsed.query() {
        Some(q) => format!("{}?{q}", parsed.path()),
        None => parsed.path().to_owned(),
    };
    let req = format!(
        "GET {path_and_query} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n"
    );
    let fut = async {
        let mut stream = TcpStream::connect((host.as_str(), port)).await.ok()?;
        let mut resp = [0u8; 64];
        match scheme {
            "http" => {
                stream.write_all(req.as_bytes()).await.ok()?;
                let n = stream.read(&mut resp).await.ok()?;
                Some(n)
            }
            "https" => {
                let builder =
                    boring::ssl::SslConnector::builder(boring::ssl::SslMethod::tls()).ok()?;
                let connector = builder.build();
                let mut cfg = connector.configure().ok()?;
                if let Some(time) = honk_adapter::clock::verify_time() {
                    cfg.verify_param_mut().set_time(time);
                }
                let mut tls = tokio_boring::connect(cfg, &host, stream).await.ok()?;
                tls.write_all(req.as_bytes()).await.ok()?;
                let n = tls.read(&mut resp).await.ok()?;
                Some(n)
            }
            _ => None,
        }
        .map(|n| {
            let line = String::from_utf8_lossy(&resp[..n]);
            line.starts_with("HTTP/1.1 200") || line.starts_with("HTTP/1.0 200")
        })
    };
    matches!(
        tokio::time::timeout(Duration::from_secs(5), fut).await,
        Ok(Some(true))
    )
}

/// Opens the client's sealed `nonce || box`. Only the holder of the private key
/// for `client_key` can have sealed it to this connection's `server_secret`.
fn proves_key(server_secret: &SecretKey, client_key: &PubKey, sealed: &[u8]) -> bool {
    let Some((nonce, sealed)) = sealed.split_first_chunk::<NONCE_LEN>() else {
        return false;
    };
    SalsaBox::new(&PublicKey::from(*client_key), server_secret)
        .decrypt(&Nonce::from(*nonce), sealed)
        .is_ok()
}

fn seal_server_info(server_secret: &SecretKey, client_key: &PubKey) -> Option<Vec<u8>> {
    let mut nonce = [0u8; NONCE_LEN];
    rand::fill(&mut nonce);
    let sealed = SalsaBox::new(&PublicKey::from(*client_key), server_secret)
        .encrypt(&Nonce::from(nonce), br#"{"version":2}"#.as_slice())
        .ok()?;
    Some([nonce.as_slice(), &sealed].concat())
}

/// Upgrades the connection and returns the key its client proved to hold.
async fn accept_derp_client(
    stream: &mut TcpStream,
    verify_client_url: Option<&str>,
) -> Option<PubKey> {
    let mut req_buf = Vec::with_capacity(512);
    let mut tmp = [0u8; 512];
    loop {
        let n = stream.read(&mut tmp).await.ok()?;
        if n == 0 {
            return None;
        }
        req_buf.extend_from_slice(&tmp[..n]);
        if req_buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        if req_buf.len() > 8192 {
            return None;
        }
    }
    if !req_buf.starts_with(b"GET /derp") {
        let _ = stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nDERP")
            .await;
        return None;
    }

    let upgrade_resp =
        b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: DERP\r\nConnection: Upgrade\r\n\r\n";
    stream.write_all(upgrade_resp).await.ok()?;

    // A key per connection: this listener has no TLS, so a client info recorded
    // on the wire must not open a second connection.
    let mut secret = [0u8; 32];
    rand::fill(&mut secret);
    let server_secret = SecretKey::from(secret);
    let mut key_payload = Vec::with_capacity(40);
    key_payload.extend_from_slice(DERP_MAGIC);
    key_payload.extend_from_slice(server_secret.public_key().as_bytes());
    stream
        .write_all(&encode_frame(FRAME_SERVER_KEY, &key_payload))
        .await
        .ok()?;

    let Ok(Some((FRAME_CLIENT_INFO, info))) = read_frame(stream).await else {
        return None;
    };
    let (client_key, sealed) = info.split_first_chunk::<32>()?;
    if !proves_key(&server_secret, client_key, sealed) {
        debug!("DERP client did not prove its node key");
        return None;
    }
    if let Some(verify_url) = verify_client_url
        && !verify_client_via_url(verify_url, client_key).await
    {
        debug!("DERP client rejected by verify_client_url");
        return None;
    }

    let server_info = seal_server_info(&server_secret, client_key)?;
    stream
        .write_all(&encode_frame(FRAME_SERVER_INFO, &server_info))
        .await
        .ok()?;
    Some(*client_key)
}

async fn handle_derp_client(
    mut stream: TcpStream,
    peers: PeerMap,
    verify_client_url: Option<Arc<String>>,
) {
    let accepted = accept_derp_client(&mut stream, verify_client_url.as_ref().map(|u| u.as_str()));
    let Ok(Some(client_key)) = tokio::time::timeout(HANDSHAKE_TIMEOUT, accepted).await else {
        return;
    };

    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(PEER_QUEUE_CAP);
    peers.write().insert(client_key, tx.clone());

    let (rd, mut wr) = stream.into_split();
    let write = async {
        while let Some(frame) = rx.recv().await {
            if wr.write_all(&frame).await.is_err() {
                break;
            }
        }
    };
    tokio::select! {
        () = write => {}
        () = relay_client_frames(rd, &client_key, &tx, &peers) => {}
    }

    // A newer connection of the same client may have taken the entry over.
    let mut peers = peers.write();
    if peers
        .get(&client_key)
        .is_some_and(|current| current.same_channel(&tx))
    {
        peers.remove(&client_key);
    }
}

async fn relay_client_frames(
    mut rd: OwnedReadHalf,
    client_key: &PubKey,
    own_tx: &mpsc::Sender<Vec<u8>>,
    peers: &PeerMap,
) {
    let mut hdr = [0u8; 5];
    loop {
        if rd.read_exact(&mut hdr).await.is_err() {
            break;
        }
        let ftype = hdr[0];
        let len = u32::from_be_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]) as usize;
        if len > MAX_DERP_FRAME {
            break;
        }
        let mut payload = vec![0u8; len];
        if len > 0 && rd.read_exact(&mut payload).await.is_err() {
            break;
        }
        match ftype {
            FRAME_SEND_PACKET if payload.len() >= 32 => {
                let mut dst = [0u8; 32];
                dst.copy_from_slice(&payload[..32]);
                let target = peers.read().get(&dst).cloned();
                if let Some(peer_tx) = target {
                    let mut out = Vec::with_capacity(32 + payload.len() - 32);
                    out.extend_from_slice(client_key);
                    out.extend_from_slice(&payload[32..]);
                    let _ = peer_tx.try_send(encode_frame(FRAME_RECV_PACKET, &out));
                }
            }
            FRAME_PING if payload.len() == 8 => {
                let _ = own_tx.try_send(encode_frame(FRAME_PONG, &payload));
            }
            FRAME_KEEP_ALIVE => {}
            _ => {}
        }
    }
}

/// Build an RFC 5389 STUN Binding Response with `XOR-MAPPED-ADDRESS` for `peer`.
pub fn build_stun_binding_response(req: &[u8], peer: SocketAddr) -> Option<Vec<u8>> {
    if req.len() < 20 {
        return None;
    }
    let msg_type = u16::from_be_bytes([req[0], req[1]]);
    let cookie = u32::from_be_bytes([req[4], req[5], req[6], req[7]]);
    if msg_type != STUN_BINDING_REQUEST || cookie != STUN_MAGIC_COOKIE {
        return None;
    }
    let txid = &req[8..20];
    let mut attr = Vec::with_capacity(24);
    let xport = peer.port() ^ ((STUN_MAGIC_COOKIE >> 16) as u16);
    match peer {
        SocketAddr::V4(v4) => {
            attr.extend_from_slice(&STUN_ATTR_XOR_MAPPED_ADDRESS.to_be_bytes());
            attr.extend_from_slice(&8u16.to_be_bytes());
            attr.push(0);
            attr.push(0x01); // IPv4
            attr.extend_from_slice(&xport.to_be_bytes());
            let xip = u32::from_be_bytes(v4.ip().octets()) ^ STUN_MAGIC_COOKIE;
            attr.extend_from_slice(&xip.to_be_bytes());
        }
        SocketAddr::V6(v6) => {
            attr.extend_from_slice(&STUN_ATTR_XOR_MAPPED_ADDRESS.to_be_bytes());
            attr.extend_from_slice(&20u16.to_be_bytes());
            attr.push(0);
            attr.push(0x02); // IPv6
            attr.extend_from_slice(&xport.to_be_bytes());
            let mut mask = [0u8; 16];
            mask[..4].copy_from_slice(&STUN_MAGIC_COOKIE.to_be_bytes());
            mask[4..16].copy_from_slice(txid);
            for (o, m) in v6.ip().octets().iter().zip(mask.iter()) {
                attr.push(o ^ m);
            }
        }
    }

    let mut resp = Vec::with_capacity(20 + attr.len());
    resp.extend_from_slice(&STUN_BINDING_RESPONSE.to_be_bytes());
    resp.extend_from_slice(&(attr.len() as u16).to_be_bytes());
    resp.extend_from_slice(&STUN_MAGIC_COOKIE.to_be_bytes());
    resp.extend_from_slice(txid);
    resp.extend_from_slice(&attr);
    Some(resp)
}

#[async_trait]
impl Service for DerpService {
    fn tag(&self) -> &str {
        &self.tag
    }

    fn kind(&self) -> &'static str {
        "derp"
    }

    fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        match stage {
            StartStage::Initialize => {
                let _: SocketAddr = self.listen.parse().map_err(|_| {
                    anyhow::anyhow!("derp '{}': invalid listen '{}'", self.tag, self.listen)
                })?;
                Ok(())
            }
            StartStage::Start => {
                let listener = TcpListener::bind(&self.listen).await?;
                let local = listener.local_addr()?;
                *self.bound_addr.lock() = Some(local);
                info!(service = %self.tag, %local, "DERP relay server listening");

                // Bound before anything is served, so a failure leaves no task behind.
                let stun = match self.stun_port {
                    Some(port) => Some(UdpSocket::bind(SocketAddr::new(local.ip(), port)).await?),
                    None => None,
                };

                let peers = Arc::clone(&self.peers);
                let verify_url = self.verify_client_url.clone().map(Arc::new);
                let tag = self.tag.clone();
                let tcp_task = tokio::spawn(async move {
                    // Dropped with this task, which ends the open connections.
                    let mut clients = JoinSet::new();
                    loop {
                        tokio::select! {
                            accepted = listener.accept() => match accepted {
                                Ok((stream, _)) => {
                                    let _ = stream.set_nodelay(true);
                                    clients.spawn(handle_derp_client(
                                        stream,
                                        Arc::clone(&peers),
                                        verify_url.clone(),
                                    ));
                                }
                                Err(err) => {
                                    debug!(service = %tag, error = %err, "DERP accept error");
                                    tokio::time::sleep(crate::ACCEPT_RETRY).await;
                                }
                            },
                            Some(_) = clients.join_next(), if !clients.is_empty() => {}
                        }
                    }
                });
                self.tasks.lock().push(tcp_task);

                if let Some(sock) = stun {
                    let stun_local = sock.local_addr()?;
                    *self.stun_addr.lock() = Some(stun_local);
                    info!(service = %self.tag, stun = %stun_local, "DERP STUN server listening");
                    let stun_task = tokio::spawn(async move {
                        let mut buf = [0u8; 1500];
                        while let Ok((n, peer)) = sock.recv_from(&mut buf).await {
                            if let Some(resp) = build_stun_binding_response(&buf[..n], peer) {
                                let _ = sock.send_to(&resp, peer).await;
                            }
                        }
                    });
                    self.tasks.lock().push(stun_task);
                }

                self.ready.store(true, Ordering::Release);
                Ok(())
            }
            StartStage::PostStart | StartStage::Started => Ok(()),
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.ready.store(false, Ordering::Release);
        let tasks = std::mem::take(&mut *self.tasks.lock());
        for task in tasks {
            stop_task(Some(task)).await;
        }
        self.peers.write().clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Connects up to the server key, which it returns.
    async fn upgrade(addr: SocketAddr) -> (TcpStream, PubKey) {
        let mut s = TcpStream::connect(addr).await.unwrap();
        s.write_all(
            b"GET /derp HTTP/1.1\r\nHost: localhost\r\nUpgrade: DERP\r\nConnection: Upgrade\r\n\r\n",
        )
        .await
        .unwrap();
        let mut resp = Vec::with_capacity(96);
        let mut byte = [0u8; 1];
        while !resp.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut byte).await.unwrap();
            resp.push(byte[0]);
            assert!(resp.len() <= 512, "HTTP upgrade header too large");
        }
        assert!(resp.starts_with(b"HTTP/1.1 101"));
        let (ftype, key_frame) = read_frame(&mut s).await.unwrap().unwrap();
        assert_eq!(ftype, FRAME_SERVER_KEY);
        assert_eq!(&key_frame[..8], DERP_MAGIC);
        (s, key_frame[8..].try_into().unwrap())
    }

    /// What a client holding `secret` sends while claiming `claimed`.
    fn client_info(secret: &SecretKey, claimed: &PubKey, server_key: PubKey) -> Vec<u8> {
        let nonce = [3u8; NONCE_LEN];
        let sealed = SalsaBox::new(&PublicKey::from(server_key), secret)
            .encrypt(&Nonce::from(nonce), b"{}".as_slice())
            .unwrap();
        [claimed.as_slice(), &nonce, &sealed].concat()
    }

    async fn connect_derp_peer(addr: SocketAddr, secret: [u8; 32]) -> (TcpStream, PubKey) {
        let secret = SecretKey::from(secret);
        let key = *secret.public_key().as_bytes();
        let (mut s, server_key) = upgrade(addr).await;
        s.write_all(&encode_frame(
            FRAME_CLIENT_INFO,
            &client_info(&secret, &key, server_key),
        ))
        .await
        .unwrap();
        let (ftype, info) = read_frame(&mut s).await.unwrap().unwrap();
        assert_eq!(ftype, FRAME_SERVER_INFO);
        let (nonce, sealed) = info.split_first_chunk::<NONCE_LEN>().unwrap();
        SalsaBox::new(&PublicKey::from(server_key), &secret)
            .decrypt(&Nonce::from(*nonce), sealed)
            .unwrap();
        (s, key)
    }

    async fn started() -> (DerpService, SocketAddr) {
        let svc = DerpService::new("derp-test", "127.0.0.1:0", None);
        for stage in StartStage::ALL {
            svc.start(stage).await.unwrap();
        }
        let addr = svc.bound_addr().unwrap();
        (svc, addr)
    }

    #[tokio::test]
    async fn a_client_without_the_private_key_is_refused() {
        let (svc, addr) = started().await;
        let own = SecretKey::from([1u8; 32]);
        let victim = SecretKey::from([2u8; 32]);
        let victim_key = *victim.public_key().as_bytes();

        // The key alone, a box sealed with another key, and one replayed from an earlier connection.
        let (_, earlier_server_key) = upgrade(addr).await;
        for replayed in [None, Some(&own), Some(&victim)] {
            let (mut s, server_key) = upgrade(addr).await;
            assert_ne!(server_key, earlier_server_key);
            let info = match replayed {
                None => victim_key.to_vec(),
                Some(secret) if std::ptr::eq(secret, &own) => {
                    client_info(secret, &victim_key, server_key)
                }
                Some(secret) => client_info(secret, &victim_key, earlier_server_key),
            };
            s.write_all(&encode_frame(FRAME_CLIENT_INFO, &info))
                .await
                .unwrap();
            assert!(!matches!(read_frame(&mut s).await, Ok(Some(_))));
        }
        assert!(svc.peers.read().is_empty());
        svc.close().await.unwrap();
    }

    #[tokio::test]
    async fn an_older_connection_ending_keeps_the_newer_one_reachable() {
        let (svc, addr) = started().await;
        let (older, key) = connect_derp_peer(addr, [1; 32]).await;
        let registered = |svc: &DerpService| svc.peers.read().get(&key).cloned();
        let first = wait_for(|| registered(&svc)).await;
        let (_newer, _) = connect_derp_peer(addr, [1; 32]).await;
        wait_for(|| registered(&svc).filter(|tx| !tx.same_channel(&first))).await;
        drop(older);
        // The older handler has ended once its receiver is gone.
        tokio::time::timeout(Duration::from_secs(5), first.closed())
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(registered(&svc).is_some());

        svc.close().await.unwrap();
        assert!(svc.peers.read().is_empty());
    }

    async fn wait_for<T>(mut ready: impl FnMut() -> Option<T>) -> T {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Some(value) = ready() {
                    return value;
                }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("condition within 5 seconds")
    }

    #[tokio::test]
    async fn derp_relays_packet_between_two_peers_and_answers_stun() {
        let svc = DerpService::new("derp-test", "127.0.0.1:0", Some(0));
        for stage in StartStage::ALL {
            svc.start(stage).await.unwrap();
        }
        let addr = svc.bound_addr().unwrap();
        let stun_addr = svc.stun_addr().unwrap();

        let (mut peer_a, key_a) = connect_derp_peer(addr, [0x11; 32]).await;
        let (mut peer_b, key_b) = connect_derp_peer(addr, [0x22; 32]).await;
        wait_for(|| svc.peers.read().contains_key(&key_b).then_some(())).await;

        peer_a
            .write_all(&encode_frame(FRAME_PING, b"12345678"))
            .await
            .unwrap();
        assert_eq!(
            read_frame(&mut peer_a).await.unwrap().unwrap(),
            (FRAME_PONG, b"12345678".to_vec())
        );

        let mut send_payload = Vec::new();
        send_payload.extend_from_slice(&key_b);
        send_payload.extend_from_slice(b"hello-derp");
        peer_a
            .write_all(&encode_frame(FRAME_SEND_PACKET, &send_payload))
            .await
            .unwrap();

        let (ftype, recv_payload) = read_frame(&mut peer_b).await.unwrap().unwrap();
        assert_eq!(ftype, FRAME_RECV_PACKET);
        assert_eq!(&recv_payload[..32], &key_a);
        assert_eq!(&recv_payload[32..], b"hello-derp");

        // STUN Binding Request
        let cli = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let mut req = [0u8; 20];
        req[0..2].copy_from_slice(&STUN_BINDING_REQUEST.to_be_bytes());
        req[4..8].copy_from_slice(&STUN_MAGIC_COOKIE.to_be_bytes());
        req[8..20].copy_from_slice(&[7u8; 12]);
        cli.send_to(&req, stun_addr).await.unwrap();
        let mut buf = [0u8; 64];
        let (n, _) = cli.recv_from(&mut buf).await.unwrap();
        assert_eq!(u16::from_be_bytes([buf[0], buf[1]]), STUN_BINDING_RESPONSE);
        assert!(n >= 32);

        svc.close().await.unwrap();
    }
}
