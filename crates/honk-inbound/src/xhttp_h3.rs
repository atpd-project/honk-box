//! Server-side XHTTP over HTTP/3 (QUIC) transport demuxer.
//!
//! Binds UDP on the same address/port as the TCP listener when an inbound uses
//! `transport: xhttp` with TLS ALPN containing `"h3"` (non-REALITY).
//!
//! QUIC streams overtake each other, so an upload may arrive before the download request
//! that opens its session, and `packet-up` uploads may arrive out of order. Both wait for
//! their turn here.

use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use bytes::{Buf, Bytes, BytesMut};
use honk_adapter::AsyncReadWrite;
use honk_config::inbound::InboundTlsConfig;
use http::{Method, Response, StatusCode};
use parking_lot::Mutex;
use quinn::{ServerConfig, TransportConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, ReadHalf, WriteHalf};
use tokio::sync::{Notify, RwLock, mpsc, oneshot, watch};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use tracing::debug;

use crate::h3_stop::{self, Stopped};
use crate::transport::{
    ServerTransport, XhttpRegisterError, XhttpSplitSession, check_path_match,
    try_register_xhttp_session,
};

const MAX_H3_HEADER_BYTES: u64 = 16 * 1024;
/// Split sessions of one listener.
const MAX_H3_SESSIONS: usize = 16 * 1024;
/// How long an upload waits for the download request of its session, and a session whose
/// download has ended for more uploads. `packet-up` has no other sign of its end.
const DOWNLOAD_WAIT: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 10 });
/// How long a session may stay without its first upload.
const FIRST_UPLOAD_WAIT: Duration = Duration::from_secs(30);
/// How long a handler may go on after its client left, and an upload after its handler ended.
/// A client that sees its upload refused may drop the rest of the response.
const GRACE: Duration = Duration::from_secs(30);
const BRIDGE_BYTES: usize = 256 * 1024;
const DOWNLOAD_CHUNK: usize = 16 * 1024;

/// Serves one logical stream of the client at the given address.
pub(crate) type H3StreamHandler = Arc<
    dyn Fn(Box<dyn AsyncReadWrite>, SocketAddr) -> Pin<Box<dyn Future<Output = ()> + Send>>
        + Send
        + Sync,
>;
type H3Stream = h3::server::RequestStream<h3_stop::RequestStream, Bytes>;

/// Returns the normalized XHTTP path when the inbound should also serve XHTTP over HTTP/3.
pub(crate) fn wants_xhttp_h3<'a>(
    transport: &'a ServerTransport,
    tls: Option<&InboundTlsConfig>,
) -> Option<&'a str> {
    let ServerTransport::Xhttp { path } = transport else {
        return None;
    };
    let tls = tls?;
    if !tls.is_active() || tls.is_reality() {
        return None;
    }
    tls.alpn
        .iter()
        .any(|alpn| alpn.eq_ignore_ascii_case("h3"))
        .then_some(path.as_str())
}

/// Runs until the returned sender is dropped.
pub(crate) fn spawn_xhttp_h3(
    tls: Option<&InboundTlsConfig>,
    listen: SocketAddr,
    protocol: &'static str,
    expected_path: String,
    inbound_name: String,
    on_stream: H3StreamHandler,
) -> anyhow::Result<watch::Sender<bool>> {
    let h3_tls = tls.cloned().map(|mut t| {
        t.alpn = vec!["h3".to_owned()];
        t
    });
    let (crypto, mut tls_reloader) =
        crate::tls::build_quic_server_config_with_reloader(h3_tls.as_ref(), protocol, &[b"h3"])?;
    let mut transport = TransportConfig::default();
    transport.max_idle_timeout(Some(Duration::from_secs(120).try_into()?));
    // honk's client gives up after 30 seconds of silence.
    transport.keep_alive_interval(Some(Duration::from_secs(10)));
    transport.initial_rtt(Duration::from_millis(20));
    // One connection carries many flows, and a few stalled ones must not fill its window.
    transport.stream_receive_window((2 * 1024 * 1024u32).into());
    transport.receive_window((32 * 1024 * 1024u32).into());
    transport.send_window(16 * 1024 * 1024);
    transport.max_concurrent_bidi_streams(128u32.into());
    transport.max_concurrent_uni_streams(32u32.into());

    let transport = Arc::new(transport);
    let mut server_cfg = ServerConfig::with_crypto(Arc::new(crypto));
    server_cfg.transport_config(Arc::clone(&transport));

    let endpoint =
        honk_transport::quic::server_endpoint(listen, server_cfg, false).with_context(|| {
            format!(
                "inbound '{inbound_name}': XHTTP over HTTP/3 needs UDP {listen}; free that port \
                 or remove \"h3\" from tls.alpn"
            )
        })?;
    let (shutdown_tx, mut shutdown) = crate::InboundShutdown::new_pair();
    let expected_path: Arc<str> = expected_path.into();
    // Shared by all connections: a client may send uploads on another one than the download.
    let sessions = Arc::new(Sessions::default());

    tokio::spawn(async move {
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
            let sessions = Arc::clone(&sessions);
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
                    serve_h3_connection(conn, expected_path, on_stream, sessions, conn_shutdown)
                        .await
                {
                    debug!(inbound = %inbound_name, error = %err, "xhttp H3 connection ended");
                }
            });
        }
    });

    Ok(shutdown_tx)
}

#[derive(Default)]
struct Sessions {
    open: Mutex<HashMap<String, XhttpSplitSession>>,
    registered: Notify,
}

/// Removes the session when its download ends.
struct Registered {
    sessions: Arc<Sessions>,
    id: String,
    upload: mpsc::WeakSender<io::Result<Bytes>>,
    uploading: Arc<RwLock<()>>,
}

impl Drop for Registered {
    fn drop(&mut self) {
        let mut open = self.sessions.open.lock();
        if let Some(upload) = self.upload.upgrade()
            && open
                .get(&self.id)
                .is_some_and(|session| session.ul_tx.same_channel(&upload))
        {
            open.remove(&self.id);
        }
    }
}

impl Sessions {
    fn register(
        self: &Arc<Self>,
        id: String,
    ) -> Result<(Registered, mpsc::Receiver<io::Result<Bytes>>), XhttpRegisterError> {
        // An empty chunk ends the upload.
        let (tx, rx) = mpsc::channel(128);
        let upload = tx.downgrade();
        let uploading = {
            let mut open = self.open.lock();
            // An idle session is still in use, so it never makes room for another.
            try_register_xhttp_session(
                &mut open,
                id.clone(),
                tx,
                Instant::now(),
                MAX_H3_SESSIONS,
                Duration::MAX,
            )?;
            Arc::clone(&open[&id].uploading)
        };
        self.registered.notify_waiters();
        let registered = Registered {
            sessions: Arc::clone(self),
            id,
            upload,
            uploading,
        };
        Ok((registered, rx))
    }

    fn find(&self, id: &str) -> Option<XhttpSplitSession> {
        self.open.lock().get_mut(id).map(|session| {
            session.last_active = Instant::now();
            session.clone()
        })
    }

    async fn wait_for(&self, id: &str) -> Option<XhttpSplitSession> {
        let found = async {
            loop {
                let registered = self.registered.notified();
                tokio::pin!(registered);
                registered.as_mut().enable();
                if let Some(session) = self.find(id) {
                    return session;
                }
                registered.await;
            }
        };
        tokio::time::timeout(DOWNLOAD_WAIT, found).await.ok()
    }
}

fn status(status: StatusCode) -> Response<()> {
    let mut response = Response::new(());
    *response.status_mut() = status;
    response
}

async fn send_h3_status(stream: &mut H3Stream, code: StatusCode) {
    let _ = stream.send_response(status(code)).await;
    let _ = stream.finish().await;
}

async fn serve_h3_connection(
    conn: quinn::Connection,
    expected_path: Arc<str>,
    on_stream: H3StreamHandler,
    sessions: Arc<Sessions>,
    mut shutdown: crate::InboundShutdown,
) -> io::Result<()> {
    let peer = conn.remote_address();
    let (streams, last_stopped) = h3_stop::Connection::new(conn.clone());
    let mut h3 = h3::server::builder()
        .max_field_section_size(MAX_H3_HEADER_BYTES)
        .build::<_, Bytes>(streams)
        .await
        .map_err(io::Error::other)?;

    let mut requests = JoinSet::new();
    let ended = loop {
        let resolver = tokio::select! {
            _ = shutdown.cancelled() => return Ok(()),
            Some(_) = requests.join_next(), if !requests.is_empty() => continue,
            res = h3.accept() => match res {
                Ok(Some(r)) => r,
                Ok(None) => break Ok(()),
                Err(err) => break Err(io::Error::other(err)),
            },
        };
        let stopped = last_stopped.lock().take().expect("set by each accept");
        let expected_path = Arc::clone(&expected_path);
        let on_stream = Arc::clone(&on_stream);
        let sessions = Arc::clone(&sessions);
        requests.spawn(async move {
            if let Ok((req, stream)) = resolver.resolve_request().await {
                let client = ClientEnd { peer, stopped };
                serve_request(req, stream, &expected_path, &on_stream, &sessions, client).await;
            }
        });
    };
    // Not aborted, so an upload that lost its connection still fails its session.
    let drain = async { while requests.join_next().await.is_some() {} };
    tokio::select! {
        () = drain => {}
        // A target that reads nothing would keep its request for good.
        () = async {
            conn.closed().await;
            tokio::time::sleep(GRACE).await;
        } => {}
    }
    if ended.is_ok() {
        // Dropping the connection would discard the end of the last response.
        let _ = tokio::time::timeout(Duration::from_secs(5), conn.closed()).await;
    }
    ended
}

struct ClientEnd {
    peer: SocketAddr,
    /// Resolves when the client no longer reads the response.
    stopped: Stopped,
}

async fn serve_request(
    req: http::Request<()>,
    mut stream: H3Stream,
    expected_path: &str,
    on_stream: &H3StreamHandler,
    sessions: &Arc<Sessions>,
    client: ClientEnd,
) {
    let path = req.uri().path();
    if !check_path_match(expected_path, path) {
        send_h3_status(&mut stream, StatusCode::NOT_FOUND).await;
        return;
    }
    // `<session>` or `<session>/<seq>`; empty for `stream-one`.
    let suffix = path
        .strip_prefix(expected_path)
        .unwrap_or("")
        .trim_matches('/');
    let mut segments = suffix.split('/');
    let session_id = segments.next().filter(|id| !id.is_empty());
    let seq = segments.next().map(str::parse::<u64>);

    if req.method() == Method::GET {
        let session_id = session_id.unwrap_or("default").to_owned();
        serve_download(stream, session_id, on_stream, sessions, client).await;
    } else if req.method() == Method::POST {
        match (session_id, seq) {
            (None, _) => serve_stream_one(stream, on_stream, client).await,
            (Some(id), None) => serve_upload(stream, id, None, sessions).await,
            (Some(id), Some(Ok(seq))) => serve_upload(stream, id, Some(seq), sessions).await,
            (Some(_), Some(Err(_))) => {
                send_h3_status(&mut stream, StatusCode::BAD_REQUEST).await;
            }
        }
    } else {
        send_h3_status(&mut stream, StatusCode::METHOD_NOT_ALLOWED).await;
    }
}

/// Our side of a logical stream. The handler runs on its own, so it still delivers what it
/// has when the client leaves, for [`GRACE`].
struct Bridge {
    from_handler: ReadHalf<DuplexStream>,
    to_handler: WriteHalf<DuplexStream>,
    /// Cancelled when the handler has ended.
    handler_end: CancellationToken,
    /// To be sent when the client got everything; dropping it means that the client left.
    served: oneshot::Sender<()>,
}

fn start_handler(on_stream: &H3StreamHandler, peer: SocketAddr) -> Bridge {
    let (logical, bridge) = tokio::io::duplex(BRIDGE_BYTES);
    let handler_end = CancellationToken::new();
    let running = handler_end.clone().drop_guard();
    let (served, client_served) = oneshot::channel::<()>();
    let handler = on_stream(Box::new(logical), peer);
    tokio::spawn(async move {
        let _running = running;
        let abandoned = async {
            if client_served.await.is_ok() {
                std::future::pending::<()>().await;
            }
            tokio::time::sleep(GRACE).await;
        };
        tokio::select! {
            () = handler => {}
            () = abandoned => debug!(%peer, "xhttp H3 stream ended after its client left"),
        }
    });
    let (from_handler, to_handler) = tokio::io::split(bridge);
    Bridge {
        from_handler,
        to_handler,
        handler_end,
        served,
    }
}

/// The client is gone, or broke the protocol.
struct ClientGone;

/// Drops the stream once the client has the whole response.
async fn send_download<S>(
    mut from: ReadHalf<DuplexStream>,
    stream: &mut Option<h3::server::RequestStream<S, Bytes>>,
    stopped: Stopped,
) -> Result<(), ClientGone>
where
    S: h3::quic::SendStream<Bytes>,
{
    let Some(send) = stream else {
        return Err(ClientGone);
    };
    let copy = async {
        let mut buf = BytesMut::new();
        loop {
            buf.reserve(DOWNLOAD_CHUNK);
            if from.read_buf(&mut buf).await.map_err(|_| ClientGone)? == 0 {
                break;
            }
            send.send_data(buf.split().freeze())
                .await
                .map_err(|_| ClientGone)?;
        }
        send.finish().await.map_err(|_| ClientGone)
    };
    tokio::select! {
        result = copy => result?,
        () = stopped => return Err(ClientGone),
    }
    *stream = None;
    Ok(())
}

/// Dropping an unfinished response would end it as if it were complete.
fn cancel_download<S>(stream: Option<h3::server::RequestStream<S, Bytes>>)
where
    S: h3::quic::SendStream<Bytes>,
{
    if let Some(mut stream) = stream {
        stream.stop_stream(h3::error::Code::H3_REQUEST_CANCELLED);
    }
}

/// Runs `copy` until it ends, or [`GRACE`] after the handler has.
async fn upload_while_handled(
    copy: impl Future<Output = Result<(), ClientGone>>,
    handler_end: CancellationToken,
) -> Result<(), ClientGone> {
    tokio::select! {
        // Nobody misses the upload of an ended handler, so its loss must not cancel the response.
        result = copy => if handler_end.is_cancelled() { Ok(()) } else { result },
        () = async {
            handler_end.cancelled().await;
            tokio::time::sleep(GRACE).await;
        } => Ok(()),
    }
}

/// `stream-one`: single bidirectional H3 POST request/response body.
async fn serve_stream_one(mut stream: H3Stream, on_stream: &H3StreamHandler, client: ClientEnd) {
    let mut response = status(StatusCode::OK);
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("application/grpc"),
    );
    if stream.send_response(response).await.is_err() {
        return;
    }
    let (send, mut recv) = stream.split();
    let mut send = Some(send);
    let Bridge {
        from_handler,
        mut to_handler,
        handler_end,
        served,
    } = start_handler(on_stream, client.peer);
    let copy = async move {
        while let Some(mut chunk) = recv.recv_data().await.map_err(|_| ClientGone)? {
            let bytes = chunk.copy_to_bytes(chunk.remaining());
            // Discarded once the handler has ended.
            let _ = to_handler.write_all(&bytes).await;
        }
        let _ = to_handler.shutdown().await;
        Ok::<_, ClientGone>(())
    };
    // The upload may outlast the download, but not the handler.
    let upload = upload_while_handled(copy, handler_end);
    let download = send_download(from_handler, &mut send, client.stopped);
    if tokio::try_join!(upload, download).is_ok() {
        let _ = served.send(());
    } else {
        cancel_download(send);
    }
}

async fn serve_download(
    mut stream: H3Stream,
    session_id: String,
    on_stream: &H3StreamHandler,
    sessions: &Arc<Sessions>,
    client: ClientEnd,
) {
    let (registered, mut uploads) = match sessions.register(session_id) {
        Ok(session) => session,
        Err(err) => {
            let code = match err {
                XhttpRegisterError::Duplicate => StatusCode::CONFLICT,
                XhttpRegisterError::CapacityExceeded => StatusCode::TOO_MANY_REQUESTS,
            };
            send_h3_status(&mut stream, code).await;
            return;
        }
    };
    if stream.send_response(status(StatusCode::OK)).await.is_err() {
        return;
    }
    let Bridge {
        from_handler,
        mut to_handler,
        handler_end,
        served,
    } = start_handler(on_stream, client.peer);
    let mut stream = Some(stream);
    let download_over = CancellationToken::new();
    let over = download_over.clone();
    let uploading = Arc::clone(&registered.uploading);
    let copy = async move {
        let mut next = tokio::time::timeout(FIRST_UPLOAD_WAIT, uploads.recv())
            .await
            .map_err(|_| ClientGone)?;
        while let Some(chunk) = next {
            let chunk = chunk.map_err(|_| ClientGone)?;
            if chunk.is_empty() {
                break;
            }
            // Discarded once the handler has ended.
            let _ = to_handler.write_all(&chunk).await;
            next = loop {
                tokio::select! {
                    next = uploads.recv() => break next,
                    () = async {
                        over.cancelled().await;
                        tokio::time::sleep(DOWNLOAD_WAIT).await;
                    } => {
                        // A slow upload is not over. One that ended just now left its data here.
                        if uploading.try_write().is_ok() {
                            break uploads.try_recv().ok();
                        }
                    }
                }
            };
        }
        let _ = to_handler.shutdown().await;
        Ok::<_, ClientGone>(())
    };
    let upload = upload_while_handled(copy, handler_end);
    let download = async {
        send_download(from_handler, &mut stream, client.stopped).await?;
        download_over.cancel();
        Ok::<_, ClientGone>(())
    };
    if tokio::try_join!(upload, download).is_ok() {
        let _ = served.send(());
    } else {
        cancel_download(stream);
    }
}

async fn serve_upload(
    mut stream: H3Stream,
    session_id: &str,
    seq: Option<u64>,
    sessions: &Sessions,
) {
    let Some(session) = sessions.wait_for(session_id).await else {
        send_h3_status(&mut stream, StatusCode::NOT_FOUND).await;
        return;
    };
    let delivered = tokio::select! {
        result = deliver(&mut stream, seq, &session) => result,
        () = session.ul_tx.closed() => Err(StatusCode::GONE),
    };
    if delivered == Err(StatusCode::GONE) {
        // The session is over, which its download tells. A failed upload could make the client
        // drop the rest of that download.
        let discard = async { while let Ok(Some(_)) = stream.recv_data().await {} };
        let _ = tokio::time::timeout(GRACE, discard).await;
    }
    match delivered {
        // The response to a `stream-up` upload is already on its way.
        _ if seq.is_none() => {
            let _ = stream.finish().await;
        }
        Ok(()) | Err(StatusCode::GONE) => send_h3_status(&mut stream, StatusCode::OK).await,
        Err(code) => send_h3_status(&mut stream, code).await,
    }
}

async fn deliver(
    stream: &mut H3Stream,
    seq: Option<u64>,
    session: &XhttpSplitSession,
) -> Result<(), StatusCode> {
    let tx = &session.ul_tx;
    match seq {
        Some(seq) => {
            let mut next = session.next_upload.subscribe();
            let in_turn = next
                .wait_for(|next| *next >= seq)
                .await
                .is_ok_and(|next| *next == seq);
            if !in_turn {
                return Err(StatusCode::CONFLICT);
            }
        }
        None => stream
            .send_response(status(StatusCode::OK))
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?,
    }
    let _uploading = session.uploading.read().await;
    loop {
        match stream.recv_data().await {
            Ok(Some(mut chunk)) => {
                let bytes = chunk.copy_to_bytes(chunk.remaining());
                if !bytes.is_empty() && tx.send(Ok(bytes)).await.is_err() {
                    return Err(StatusCode::GONE);
                }
            }
            Ok(None) => break,
            Err(err) => {
                // Bytes are missing, so the session cannot go on.
                let _ = tx.send(Err(io::Error::other(err))).await;
                return Err(StatusCode::BAD_REQUEST);
            }
        }
    }
    match seq {
        Some(seq) => {
            session.next_upload.send_replace(seq.saturating_add(1));
        }
        None => {
            let _ = tx.send(Ok(Bytes::new())).await;
        }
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

    fn self_signed() -> (String, String) {
        use boring::asn1::Asn1Time;
        use boring::ec::{EcGroup, EcKey};
        use boring::x509::{X509Builder, X509NameBuilder};

        let group = EcGroup::from_curve_name(boring::nid::Nid::X9_62_PRIME256V1).unwrap();
        let key = boring::pkey::PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "localhost").unwrap();
        let name = name.build();
        let mut cert = X509Builder::new().unwrap();
        cert.set_version(2).unwrap();
        cert.set_subject_name(&name).unwrap();
        cert.set_issuer_name(&name).unwrap();
        cert.set_pubkey(&key).unwrap();
        cert.set_not_before(&Asn1Time::days_from_now(0).unwrap())
            .unwrap();
        cert.set_not_after(&Asn1Time::days_from_now(30).unwrap())
            .unwrap();
        cert.sign(&key, boring::hash::MessageDigest::sha256())
            .unwrap();
        (
            String::from_utf8(cert.build().to_pem().unwrap()).unwrap(),
            String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap(),
        )
    }

    struct Client {
        sender: h3::client::SendRequest<h3_quinn::OpenStreams, Bytes>,
        local: SocketAddr,
        _endpoint: quinn::Endpoint,
        _server: watch::Sender<bool>,
    }

    type ClientStream = h3::client::RequestStream<h3_quinn::BidiStream<Bytes>, Bytes>;

    impl Client {
        async fn start(on_stream: H3StreamHandler) -> Self {
            use honk_transport::quic::boring::{BoringQuicClientConfig, BoringQuicOptions};

            let (certificate, key) = self_signed();
            let tls = InboundTlsConfig {
                enabled: Some(true),
                alpn: vec!["h2".into(), "h3".into()],
                certificate: vec![certificate],
                key: vec![key],
                ..Default::default()
            };
            let listen = std::net::UdpSocket::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
                .unwrap();
            let path = "/xhttp".to_owned();
            let server =
                spawn_xhttp_h3(Some(&tls), listen, "vless", path, "in".into(), on_stream).unwrap();
            let crypto = BoringQuicClientConfig::new(BoringQuicOptions {
                alpn_wire: b"\x02h3".to_vec(),
                skip_cert_verify: true,
                ..Default::default()
            })
            .unwrap();
            let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
            endpoint.set_default_client_config(quinn::ClientConfig::new(Arc::new(crypto)));
            let conn = endpoint
                .connect(listen, "localhost")
                .unwrap()
                .await
                .unwrap();
            let (mut driver, sender) = h3::client::new(h3_quinn::Connection::new(conn))
                .await
                .unwrap();
            tokio::spawn(async move {
                std::future::poll_fn(|cx| driver.poll_close(cx)).await;
            });
            Self {
                sender,
                local: endpoint.local_addr().unwrap(),
                _endpoint: endpoint,
                _server: server,
            }
        }

        async fn request(&mut self, method: Method, path: &str) -> ClientStream {
            let request = http::Request::builder()
                .method(method)
                .uri(format!("https://localhost{path}"))
                .body(())
                .unwrap();
            self.sender.send_request(request).await.unwrap()
        }

        async fn post(&mut self, path: &str, body: &'static [u8]) -> ClientStream {
            let mut stream = self.request(Method::POST, path).await;
            stream.send_data(Bytes::from_static(body)).await.unwrap();
            stream.finish().await.unwrap();
            stream
        }
    }

    async fn read_body(stream: &mut ClientStream, len: usize) -> Vec<u8> {
        let mut body = Vec::new();
        while body.len() < len
            && let Some(mut chunk) = stream.recv_data().await.unwrap()
        {
            body.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
        }
        body
    }

    #[tokio::test]
    async fn uploads_that_overtake_the_download_and_each_other_arrive_in_order() {
        let (peers, mut peer) = mpsc::unbounded_channel();
        let on_stream: H3StreamHandler =
            Arc::new(move |mut stream: Box<dyn AsyncReadWrite>, peer| {
                let _ = peers.send(peer);
                Box::pin(async move {
                    let mut buf = [0u8; 64];
                    while let Ok(n) = stream.read(&mut buf).await {
                        if n == 0 || stream.write_all(&buf[..n]).await.is_err() {
                            break;
                        }
                    }
                })
            });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let mut second = client.post("/xhttp/id/1", b"world").await;
            let mut first = client.post("/xhttp/id/0", b"hello ").await;
            // Both uploads are at the server before it hears of the session.
            tokio::time::sleep(Duration::from_millis(200)).await;
            let mut download = client.request(Method::GET, "/xhttp/id").await;
            download.finish().await.unwrap();
            assert_eq!(download.recv_response().await.unwrap().status(), 200);
            assert_eq!(read_body(&mut download, 11).await, b"hello world");
            assert_eq!(first.recv_response().await.unwrap().status(), 200);
            assert_eq!(second.recv_response().await.unwrap().status(), 200);
            assert_eq!(peer.recv().await, Some(client.local));

            let mut repeated = client.post("/xhttp/id/0", b"again").await;
            assert_eq!(repeated.recv_response().await.unwrap().status(), 409);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn the_end_of_a_stream_up_upload_reaches_the_handler() {
        let on_stream: H3StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>, _| {
            Box::pin(async move {
                let mut upload = Vec::new();
                stream.read_to_end(&mut upload).await.unwrap();
                stream.write_all(&upload).await.unwrap();
            })
        });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let mut download = client.request(Method::GET, "/xhttp/id").await;
            download.finish().await.unwrap();
            let mut upload = client.post("/xhttp/id", b"whole upload").await;
            assert_eq!(upload.recv_response().await.unwrap().status(), 200);
            assert_eq!(download.recv_response().await.unwrap().status(), 200);
            assert_eq!(read_body(&mut download, usize::MAX).await, b"whole upload");
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn a_client_that_drops_an_idle_download_ends_the_session() {
        let (ends, mut end) = mpsc::unbounded_channel();
        let on_stream: H3StreamHandler = Arc::new(move |mut stream: Box<dyn AsyncReadWrite>, _| {
            let ends = ends.clone();
            Box::pin(async move {
                let mut upload = Vec::new();
                let _ = stream.read_to_end(&mut upload).await;
                let _ = ends.send(upload);
            })
        });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let mut download = client.request(Method::GET, "/xhttp/id").await;
            download.finish().await.unwrap();
            assert_eq!(download.recv_response().await.unwrap().status(), 200);
            let mut upload = client.post("/xhttp/id/0", b"hello").await;
            assert_eq!(upload.recv_response().await.unwrap().status(), 200);
            assert!(end.try_recv().is_err());
            drop(download);
            assert_eq!(end.recv().await.unwrap(), b"hello");
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn uploads_after_the_handler_ended_leave_the_response_whole() {
        let on_stream: H3StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>, _| {
            Box::pin(async move {
                let mut first = [0u8; 5];
                stream.read_exact(&mut first).await.unwrap();
                stream.write_all(&[7u8; 200_000]).await.unwrap();
            })
        });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let mut download = client.request(Method::GET, "/xhttp/id").await;
            download.finish().await.unwrap();
            for seq in 0..3 {
                let mut upload = client.post(&format!("/xhttp/id/{seq}"), b"hello").await;
                assert_eq!(upload.recv_response().await.unwrap().status(), 200);
            }
            assert_eq!(download.recv_response().await.unwrap().status(), 200);
            assert_eq!(read_body(&mut download, usize::MAX).await.len(), 200_000);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn a_paused_upload_outlasts_the_download() {
        let (uploads, mut upload) = mpsc::unbounded_channel();
        let on_stream: H3StreamHandler = Arc::new(move |mut stream: Box<dyn AsyncReadWrite>, _| {
            let uploads = uploads.clone();
            Box::pin(async move {
                stream.shutdown().await.unwrap();
                let mut upload = Vec::new();
                let _ = stream.read_to_end(&mut upload).await;
                let _ = uploads.send(upload);
            })
        });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(10), async {
            let mut download = client.request(Method::GET, "/xhttp/id").await;
            download.finish().await.unwrap();
            let mut stream = client.request(Method::POST, "/xhttp/id").await;
            stream.send_data(Bytes::from_static(b"be")).await.unwrap();
            assert_eq!(download.recv_response().await.unwrap().status(), 200);
            assert!(read_body(&mut download, usize::MAX).await.is_empty());
            tokio::time::sleep(DOWNLOAD_WAIT + Duration::from_secs(1)).await;
            stream.send_data(Bytes::from_static(b"fore")).await.unwrap();
            stream.finish().await.unwrap();
            assert_eq!(upload.recv().await.unwrap(), b"before");
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn a_lost_upload_fails_the_download() {
        let on_stream: H3StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>, _| {
            Box::pin(async move {
                let _ = stream.read_to_end(&mut Vec::new()).await;
            })
        });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let mut download = client.request(Method::GET, "/xhttp/id").await;
            download.finish().await.unwrap();
            assert_eq!(download.recv_response().await.unwrap().status(), 200);
            let mut upload = client.request(Method::POST, "/xhttp/id").await;
            assert_eq!(upload.recv_response().await.unwrap().status(), 200);
            upload.stop_stream(h3::error::Code::H3_REQUEST_CANCELLED);
            assert!(download.recv_data().await.is_err());
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn a_stream_one_upload_outlasts_the_download() {
        let (totals, mut total) = mpsc::unbounded_channel();
        let on_stream: H3StreamHandler = Arc::new(move |mut stream: Box<dyn AsyncReadWrite>, _| {
            let totals = totals.clone();
            Box::pin(async move {
                stream.write_all(b"bye").await.unwrap();
                stream.shutdown().await.unwrap();
                let mut upload = Vec::new();
                let _ = stream.read_to_end(&mut upload).await;
                let _ = totals.send(upload.len());
            })
        });
        let mut client = Client::start(on_stream).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let mut stream = client.request(Method::POST, "/xhttp").await;
            assert_eq!(stream.recv_response().await.unwrap().status(), 200);
            assert_eq!(read_body(&mut stream, usize::MAX).await, b"bye");
            tokio::time::sleep(Duration::from_millis(100)).await;
            stream
                .send_data(Bytes::from(vec![0u8; 100_000]))
                .await
                .unwrap();
            stream.finish().await.unwrap();
            assert_eq!(total.recv().await, Some(100_000));
        })
        .await
        .unwrap();
    }
}
