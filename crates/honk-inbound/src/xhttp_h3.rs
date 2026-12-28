//! Server-side XHTTP over HTTP/3 (QUIC) transport demuxer.
//!
//! Binds UDP on the same address/port as the TCP listener when an inbound uses
//! `transport: xhttp` with TLS ALPN containing `"h3"` (non-REALITY).

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context as _;
use bytes::{Buf, Bytes};
use honk_adapter::AsyncReadWrite;
use honk_config::inbound::InboundTlsConfig;
use http::{Method, Response, StatusCode};
use quinn::{ServerConfig, TransportConfig};
use tokio::io::AsyncWriteExt;
use tokio::task::{JoinHandle, JoinSet};
use tokio_util::task::TaskTracker;
use tracing::debug;

use crate::h3_stop::{self, Stopped};
use crate::transport::{ServerTransport, check_path_match};
use crate::xhttp_session::{
    Bridge, ClientGone, DownloadBody, GRACE, Sessions, UploadBody, run_session, send_download,
    session_and_seq, start_handler, upload_while_handled,
};

const MAX_H3_HEADER_BYTES: u64 = 16 * 1024;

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
    let ServerTransport::Xhttp { path, .. } = transport else {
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

/// Spawns XHTTP over HTTP/3 on UDP `listen`, returning the tracked accept loop
/// handle and its [`quinn::Endpoint`] so reload close drains deterministically.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_xhttp_h3(
    tls: Option<&InboundTlsConfig>,
    listen: SocketAddr,
    protocol: &'static str,
    expected_path: String,
    inbound_name: String,
    on_stream: H3StreamHandler,
    tracker: TaskTracker,
    mut shutdown: crate::InboundShutdown,
) -> anyhow::Result<(JoinHandle<()>, quinn::Endpoint)> {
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
    let endpoint_handle = endpoint.clone();
    let expected_path: Arc<str> = expected_path.into();
    // Shared by all connections: a client may send uploads on another one than the download.
    let sessions = Arc::new(Sessions::default());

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
            let expected_path = Arc::clone(&expected_path);
            let on_stream = Arc::clone(&on_stream);
            let sessions = Arc::clone(&sessions);
            let inbound_name = inbound_name.clone();
            let mut conn_shutdown = shutdown.clone();
            accept_tracker.spawn(async move {
                let conn = tokio::select! {
                    _ = conn_shutdown.cancelled() => return,
                    res = incoming => match res {
                        Ok(c) => c,
                        Err(err) => {
                            debug!(inbound = %inbound_name, error = %err, "xhttp H3 accept failed");
                            return;
                        }
                    },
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

    Ok((task, endpoint_handle))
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
    let (session_id, seq) = session_and_seq(expected_path, path);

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
    let Bridge {
        from_handler,
        mut to_handler,
        handler_end,
        served,
    } = start_handler(|logical| on_stream(logical, client.peer));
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
    let download = send_download(from_handler, H3Download::new(send, client.stopped));
    if tokio::try_join!(upload, download).is_ok() {
        let _ = served.send(());
    }
}

async fn serve_download(
    mut stream: H3Stream,
    session_id: String,
    on_stream: &H3StreamHandler,
    sessions: &Arc<Sessions>,
    client: ClientEnd,
) {
    let (registered, uploads) = match sessions.register(session_id) {
        Ok(session) => session,
        Err(code) => {
            send_h3_status(&mut stream, code).await;
            return;
        }
    };
    if stream.send_response(status(StatusCode::OK)).await.is_err() {
        return;
    }
    let bridge = start_handler(|logical| on_stream(logical, client.peer));
    let download = H3Download::new(stream, client.stopped);
    run_session(registered, uploads, bridge, download).await;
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
    if seq.is_none() && stream.send_response(status(StatusCode::OK)).await.is_err() {
        return;
    }
    let delivered = session.upload(&mut stream, seq).await;
    if seq.is_none() {
        let _ = stream.finish().await;
    } else {
        let code = delivered.err().unwrap_or(StatusCode::OK);
        send_h3_status(&mut stream, code).await;
    }
}

impl UploadBody for H3Stream {
    async fn next(&mut self) -> io::Result<Option<Bytes>> {
        let chunk = self.recv_data().await.map_err(io::Error::other)?;
        Ok(chunk.map(|mut chunk| chunk.copy_to_bytes(chunk.remaining())))
    }
}

/// Cancels the response when dropped before its end, which would look like a complete one.
struct H3Download<S: h3::quic::SendStream<Bytes>> {
    stream: h3::server::RequestStream<S, Bytes>,
    stopped: Stopped,
    finished: bool,
}

impl<S: h3::quic::SendStream<Bytes>> H3Download<S> {
    fn new(stream: h3::server::RequestStream<S, Bytes>, stopped: Stopped) -> Self {
        Self {
            stream,
            stopped,
            finished: false,
        }
    }
}

impl<S: h3::quic::SendStream<Bytes>> DownloadBody for H3Download<S> {
    async fn send(&mut self, data: Bytes) -> Result<(), ClientGone> {
        tokio::select! {
            sent = self.stream.send_data(data) => sent.map_err(|_| ClientGone),
            () = &mut self.stopped => Err(ClientGone),
        }
    }

    async fn finish(&mut self) -> Result<(), ClientGone> {
        tokio::select! {
            finished = self.stream.finish() => finished.map_err(|_| ClientGone)?,
            () = &mut self.stopped => return Err(ClientGone),
        }
        self.finished = true;
        Ok(())
    }

    async fn stopped(&mut self) {
        (&mut self.stopped).await;
    }
}

impl<S: h3::quic::SendStream<Bytes>> Drop for H3Download<S> {
    fn drop(&mut self) {
        if !self.finished {
            self.stream
                .stop_stream(h3::error::Code::H3_REQUEST_CANCELLED);
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncReadExt;
    use tokio::sync::mpsc;

    use super::*;
    use crate::xhttp_session::DOWNLOAD_WAIT;

    #[test]
    fn wants_xhttp_h3_requires_xhttp_tls_non_reality_and_h3_alpn() {
        let xhttp = ServerTransport::Xhttp {
            path: "/xhttp".into(),
            sessions: Arc::default(),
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

    struct ServerGuard {
        _tx: tokio::sync::watch::Sender<bool>,
        endpoint: quinn::Endpoint,
        task: JoinHandle<()>,
    }

    impl Drop for ServerGuard {
        fn drop(&mut self) {
            self.endpoint.close(quinn::VarInt::from_u32(0), b"test");
            self.task.abort();
        }
    }

    struct Client {
        sender: h3::client::SendRequest<h3_quinn::OpenStreams, Bytes>,
        local: SocketAddr,
        _endpoint: quinn::Endpoint,
        _server: ServerGuard,
    }

    type ClientStream = h3::client::RequestStream<h3_quinn::BidiStream<Bytes>, Bytes>;

    impl Client {
        async fn start(on_stream: H3StreamHandler) -> Self {
            use honk_transport::quic::boring::{BoringQuicClientConfig, BoringQuicOptions};

            let (certificate, key) = crate::test_certificate();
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
            let (shutdown_tx, shutdown) = crate::InboundShutdown::new_pair();
            let (task, server_endpoint) = spawn_xhttp_h3(
                Some(&tls),
                listen,
                "vless",
                path,
                "in".into(),
                on_stream,
                TaskTracker::new(),
                shutdown,
            )
            .unwrap();
            let server = ServerGuard {
                _tx: shutdown_tx,
                endpoint: server_endpoint,
                task,
            };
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
