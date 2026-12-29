//! Shared server-side stream transport demuxers (`ws`, `httpupgrade`, `grpc`, `http`, `xhttp`).

use std::collections::HashMap;
use std::future::{Future, poll_fn};
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use base64::Engine as _;
use bytes::{Buf, Bytes, BytesMut};
use futures_util::{Sink, Stream};
use honk_adapter::AsyncReadWrite;
use honk_config::inbound::InboundTlsConfig;
use honk_config::node::StreamTransportOptions;
#[cfg(feature = "grpc")]
use honk_transport::transport::grpc_service_path;
use honk_transport::transport::{
    H2_CONNECTION_WINDOW_FACTOR, H2_LARGE_STREAM_WINDOW, H2_MAX_CONCURRENT_STREAMS,
    H2_MAX_HEADER_LIST_SIZE, H2_MAX_WRITE, H2_PREFACE, H2_STREAM_WINDOW, H2WindowDemand, WS_MAGIC,
    normalize_transport_path, try_acquire_large_h2_window,
};
use sha1::{Digest as _, Sha1};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::{Role, WebSocketConfig};

use crate::reality::PrependStream;
use crate::xhttp_session::{
    ClientGone, DownloadBody, Sessions, UploadBody, run_session, session_and_seq, start_handler,
};

const MAX_HTTP_HEAD: usize = 16 * 1024;
const MAX_WS_MESSAGE_SIZE: usize = 16 * 1024 * 1024;
const MAX_WS_FRAME_SIZE: usize = 4 * 1024 * 1024;
/// Maximum gRPC message payload size (matches standard gRPC / `sing-box` 4 MiB default).
#[cfg(feature = "grpc")]
const MAX_GRPC_FRAME_LEN: usize = 4 * 1024 * 1024;
#[cfg(feature = "grpc")]
const MAX_GRPC_PENDING_BYTES: usize = 256 * 1024;

pub(crate) type StreamHandler =
    Arc<dyn Fn(Box<dyn AsyncReadWrite>) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// Server-side stream transport unwrapper configured from `InboundConfig.transport`.
#[derive(Clone)]
pub(crate) enum ServerTransport {
    Raw,
    Ws {
        path: String,
        early_data_header: Option<String>,
        max_early_data: u32,
    },
    HttpUpgrade {
        path: String,
    },
    Http {
        path: String,
    },
    #[cfg(feature = "grpc")]
    Grpc {
        path: String,
    },
    Xhttp {
        path: String,
        /// Shared by all connections of the listener.
        sessions: Arc<Sessions>,
    },
}

impl ServerTransport {
    pub(crate) fn from_config(opt: Option<&StreamTransportOptions>) -> anyhow::Result<Self> {
        let Some(cfg) = opt else {
            return Ok(Self::Raw);
        };
        match cfg.transport.trim().to_ascii_lowercase().as_str() {
            "" | "tcp" => Ok(Self::Raw),
            "quic" => anyhow::bail!("quic transport is not supported on TCP inbound carrier"),
            "ws" => Ok(Self::Ws {
                path: normalize_transport_path(cfg.ws_path.as_deref(), "/"),
                early_data_header: cfg.ws_early_data_header.clone(),
                max_early_data: cfg.ws_max_early_data,
            }),
            "httpupgrade" => Ok(Self::HttpUpgrade {
                path: normalize_transport_path(cfg.ws_path.as_deref(), "/"),
            }),
            "http" => Ok(Self::Http {
                path: normalize_transport_path(cfg.ws_path.as_deref(), "/"),
            }),
            #[cfg(feature = "grpc")]
            "grpc" => Ok(Self::Grpc {
                path: grpc_service_path(cfg.grpc_service.as_deref()),
            }),
            #[cfg(not(feature = "grpc"))]
            "grpc" => {
                anyhow::bail!("grpc is not included in this build, rebuild with --features grpc")
            }
            "xhttp" => {
                let p = cfg
                    .xhttp
                    .as_ref()
                    .map(|x| x.path.as_str())
                    .or(cfg.ws_path.as_deref());
                Ok(Self::Xhttp {
                    path: normalize_transport_path(p, "/"),
                    sessions: Arc::default(),
                })
            }
            other => anyhow::bail!("unsupported inbound transport '{other}'"),
        }
    }

    pub(crate) async fn serve_connection(
        &self,
        stream: Box<dyn AsyncReadWrite>,
        on_stream: StreamHandler,
    ) -> io::Result<()> {
        match self {
            Self::Raw => {
                on_stream(stream).await;
                Ok(())
            }
            Self::Ws {
                path,
                early_data_header,
                max_early_data,
            } => {
                let ws =
                    accept_ws(stream, path, early_data_header.as_deref(), *max_early_data).await?;
                on_stream(ws).await;
                Ok(())
            }
            Self::HttpUpgrade { path } => {
                let upgraded = accept_httpupgrade(stream, path).await?;
                on_stream(upgraded).await;
                Ok(())
            }
            Self::Http { path } => accept_http(stream, path, on_stream).await,
            #[cfg(feature = "grpc")]
            Self::Grpc { path } => accept_grpc(stream, path, on_stream).await,
            Self::Xhttp { path, sessions } => accept_xhttp(stream, path, sessions, on_stream).await,
        }
    }
}

struct ParsedHttpHead {
    method: String,
    target_path: String,
    headers: HashMap<String, String>,
    leftover: Vec<u8>,
}

async fn read_http1_head<S: AsyncRead + Unpin>(stream: &mut S) -> io::Result<ParsedHttpHead> {
    let mut buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 1024];
    let header_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if buf.len() >= MAX_HTTP_HEAD {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HTTP request header too large",
            ));
        }
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated HTTP request header",
            ));
        }
        buf.extend_from_slice(&tmp[..n]);
    };
    let head_bytes = &buf[..header_end];
    let leftover = buf[header_end + 4..].to_vec();
    let head_str = std::str::from_utf8(head_bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "non-UTF8 HTTP header"))?;
    let mut lines = head_str.split("\r\n");
    let req_line = lines
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing HTTP request line"))?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing HTTP method"))?
        .to_ascii_uppercase();
    let target = parts
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing HTTP path"))?;
    let target_path = target.split_once('?').map_or(target, |(p, _)| p).to_owned();
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
        }
    }
    Ok(ParsedHttpHead {
        method,
        target_path,
        headers,
        leftover,
    })
}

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

pub(crate) fn check_path_match(expected: &str, actual: &str) -> bool {
    expected == "/" || actual == expected || actual.starts_with(expected)
}

async fn accept_ws(
    mut stream: Box<dyn AsyncReadWrite>,
    expected_path: &str,
    early_data_header: Option<&str>,
    max_early_data: u32,
) -> io::Result<Box<dyn AsyncReadWrite>> {
    let head = read_http1_head(&mut stream).await?;
    if head.method != "GET" || !check_path_match(expected_path, &head.target_path) {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\n\r\n").await;
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("unexpected WebSocket path '{}'", head.target_path),
        ));
    }
    let is_upgrade = head
        .headers
        .get("upgrade")
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    let Some(ws_key) = head.headers.get("sec-websocket-key") else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing Sec-WebSocket-Key",
        ));
    };
    if !is_upgrade {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing Upgrade: websocket header",
        ));
    }
    let mut sha1 = Sha1::new();
    sha1.update(ws_key.as_bytes());
    sha1.update(WS_MAGIC);
    let accept_val = base64::engine::general_purpose::STANDARD.encode(sha1.finalize());

    let mut early_data = Vec::new();
    let header_key = early_data_header
        .unwrap_or("sec-websocket-protocol")
        .to_ascii_lowercase();
    let mut echo_subprotocol = None;
    if let Some(raw_ed) = head.headers.get(&header_key)
        && let Ok(decoded) = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(raw_ed)
            .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(raw_ed))
        && (max_early_data == 0 || decoded.len() <= max_early_data as usize)
    {
        early_data = decoded;
        if header_key == "sec-websocket-protocol" {
            echo_subprotocol = Some(raw_ed.as_str());
        }
    }

    let mut resp = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept_val}\r\n"
    );
    if let Some(subproto) = echo_subprotocol {
        resp.push_str("Sec-WebSocket-Protocol: ");
        resp.push_str(subproto);
        resp.push_str("\r\n");
    }
    resp.push_str("\r\n");
    stream.write_all(resp.as_bytes()).await?;
    stream.flush().await?;

    let mut ws_config = WebSocketConfig::default();
    ws_config.max_message_size = Some(MAX_WS_MESSAGE_SIZE);
    ws_config.max_frame_size = Some(MAX_WS_FRAME_SIZE);
    let ws_stream = WebSocketStream::from_raw_socket(
        PrependStream::new(stream, head.leftover),
        Role::Server,
        Some(ws_config),
    )
    .await;
    Ok(Box::new(PrependStream::new(
        WsIo::new(ws_stream),
        early_data,
    )))
}

struct WsIo<S> {
    ws: WebSocketStream<S>,
    read_buf: BytesMut,
    pending_write: Option<Vec<u8>>,
    eof: bool,
}

impl<S> std::fmt::Debug for WsIo<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WsIo")
            .field("eof", &self.eof)
            .finish_non_exhaustive()
    }
}

impl<S> WsIo<S> {
    fn new(ws: WebSocketStream<S>) -> Self {
        Self {
            ws,
            read_buf: BytesMut::new(),
            pending_write: None,
            eof: false,
        }
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for WsIo<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        loop {
            if !self.read_buf.is_empty() {
                let n = self.read_buf.len().min(buf.remaining());
                buf.put_slice(&self.read_buf[..n]);
                self.read_buf.advance(n);
                return Poll::Ready(Ok(()));
            }
            if self.eof {
                return Poll::Ready(Ok(()));
            }
            match Pin::new(&mut self.ws).poll_next(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => {
                    self.eof = true;
                    return Poll::Ready(Ok(()));
                }
                Poll::Ready(Some(Err(err))) => return Poll::Ready(Err(io::Error::other(err))),
                Poll::Ready(Some(Ok(msg))) => match msg {
                    Message::Binary(data) => {
                        self.read_buf.extend_from_slice(&data);
                    }
                    Message::Text(txt) => {
                        self.read_buf.extend_from_slice(txt.as_bytes());
                    }
                    Message::Close(_) => {
                        self.eof = true;
                        return Poll::Ready(Ok(()));
                    }
                    Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => continue,
                },
            }
        }
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for WsIo<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if let Some(pending) = self.pending_write.take() {
            match Pin::new(&mut self.ws).poll_ready(cx) {
                Poll::Pending => {
                    self.pending_write = Some(pending);
                    return Poll::Pending;
                }
                Poll::Ready(Err(err)) => return Poll::Ready(Err(io::Error::other(err))),
                Poll::Ready(Ok(())) => {
                    if let Err(err) =
                        Pin::new(&mut self.ws).start_send(Message::Binary(pending.into()))
                    {
                        return Poll::Ready(Err(io::Error::other(err)));
                    }
                }
            }
        }
        match Pin::new(&mut self.ws).poll_ready(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Err(err)) => Poll::Ready(Err(io::Error::other(err))),
            Poll::Ready(Ok(())) => {
                let len = buf.len().min(64 * 1024);
                let msg = Message::Binary(buf[..len].to_vec().into());
                Pin::new(&mut self.ws)
                    .start_send(msg)
                    .map_err(io::Error::other)?;
                Poll::Ready(Ok(len))
            }
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.ws)
            .poll_flush(cx)
            .map_err(io::Error::other)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.ws)
            .poll_close(cx)
            .map_err(io::Error::other)
    }
}

async fn accept_httpupgrade(
    mut stream: Box<dyn AsyncReadWrite>,
    expected_path: &str,
) -> io::Result<Box<dyn AsyncReadWrite>> {
    let head = read_http1_head(&mut stream).await?;
    if head.method != "GET" || !check_path_match(expected_path, &head.target_path) {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\n\r\n").await;
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("unexpected HTTPUpgrade path '{}'", head.target_path),
        ));
    }
    let is_upgrade = head
        .headers
        .get("upgrade")
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    if !is_upgrade {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing Upgrade: websocket header",
        ));
    }
    stream
        .write_all(
            b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n",
        )
        .await?;
    stream.flush().await?;
    Ok(Box::new(PrependStream::new(stream, head.leftover)))
}

async fn accept_http(
    mut stream: Box<dyn AsyncReadWrite>,
    expected_path: &str,
    on_stream: StreamHandler,
) -> io::Result<()> {
    let mut peek = [0u8; 24];
    let n = stream.read(&mut peek).await?;
    if n == 0 {
        return Ok(());
    }
    let prepended = Box::new(PrependStream::new(stream, peek[..n].to_vec()));
    if n == H2_PREFACE.len() && &peek == H2_PREFACE {
        let mut h2_conn = h2::server::handshake(prepended)
            .await
            .map_err(io::Error::other)?;
        while let Some(res) = h2_conn.accept().await {
            let (req, mut respond) = match res {
                Ok(pair) => pair,
                Err(_) => break,
            };
            let path = req.uri().path().to_owned();
            if !check_path_match(expected_path, &path) {
                let resp = http::Response::builder()
                    .status(http::StatusCode::NOT_FOUND)
                    .body(())
                    .expect("valid response");
                let _ = respond.send_response(resp, true);
                continue;
            }
            let resp = http::Response::builder()
                .status(http::StatusCode::OK)
                .body(())
                .expect("valid response");
            let Ok(send) = respond.send_response(resp, false) else {
                continue;
            };
            let handler = Arc::clone(&on_stream);
            tokio::spawn(async move {
                let h2_stream = H2BodyStream::new(req.into_body(), send);
                handler(Box::new(h2_stream)).await;
            });
        }
        return Ok(());
    }

    let mut prepended = prepended;
    let head = read_http1_head(&mut prepended).await?;
    if !check_path_match(expected_path, &head.target_path) {
        let _ = prepended.write_all(b"HTTP/1.1 404 Not Found\r\n\r\n").await;
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("unexpected HTTP path '{}'", head.target_path),
        ));
    }
    prepended.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await?;
    prepended.flush().await?;
    on_stream(Box::new(PrependStream::new(prepended, head.leftover))).await;
    Ok(())
}

type H2Request = (
    http::Request<h2::RecvStream>,
    h2::server::SendResponse<Bytes>,
);

/// An HTTP/2 server connection whose receive windows grow with sustained uploads.
struct H2Server {
    conn: h2::server::Connection<Box<dyn AsyncReadWrite>, Bytes>,
    demand: Arc<tokio::sync::Notify>,
    large_window: Option<tokio::sync::SemaphorePermit<'static>>,
}

impl H2Server {
    async fn handshake(stream: Box<dyn AsyncReadWrite>) -> io::Result<Self> {
        let conn = h2::server::Builder::new()
            .initial_window_size(H2_STREAM_WINDOW)
            .initial_connection_window_size(H2_CONNECTION_WINDOW_FACTOR * H2_STREAM_WINDOW)
            .max_concurrent_streams(H2_MAX_CONCURRENT_STREAMS)
            .max_header_list_size(H2_MAX_HEADER_LIST_SIZE)
            .handshake(stream)
            .await
            .map_err(io::Error::other)?;
        Ok(Self {
            conn,
            demand: Arc::new(tokio::sync::Notify::new()),
            large_window: None,
        })
    }

    async fn accept(&mut self) -> Option<Result<H2Request, h2::Error>> {
        loop {
            tokio::select! {
                res = self.conn.accept() => return res,
                () = self.demand.notified(), if self.large_window.is_none() => {
                    // The peer may still owe an acknowledgement; the next signal tries again.
                    if let Some(permit) = try_acquire_large_h2_window()
                        && self.conn.set_initial_window_size(H2_LARGE_STREAM_WINDOW).is_ok()
                    {
                        self.conn.set_target_window_size(
                            H2_CONNECTION_WINDOW_FACTOR * H2_LARGE_STREAM_WINDOW,
                        );
                        self.large_window = Some(permit);
                    }
                }
            }
        }
    }
}

#[cfg(feature = "grpc")]
async fn accept_grpc(
    stream: Box<dyn AsyncReadWrite>,
    expected_path: &str,
    on_stream: StreamHandler,
) -> io::Result<()> {
    let mut h2_conn = H2Server::handshake(stream).await?;
    while let Some(res) = h2_conn.accept().await {
        let (req, mut respond) = match res {
            Ok(pair) => pair,
            Err(_) => break,
        };
        let valid_path = req.uri().path() == expected_path;
        let is_post = req.method() == http::Method::POST;
        if !is_post || !valid_path {
            let resp = http::Response::builder()
                .status(http::StatusCode::NOT_FOUND)
                .body(())
                .expect("valid response");
            let _ = respond.send_response(resp, true);
            continue;
        }
        let resp = http::Response::builder()
            .status(http::StatusCode::OK)
            .header("content-type", "application/grpc")
            .body(())
            .expect("valid response");
        let Ok(send) = respond.send_response(resp, false) else {
            continue;
        };
        let handler = Arc::clone(&on_stream);
        let signal = Arc::clone(&h2_conn.demand);
        tokio::spawn(async move {
            let grpc = ServerGrpcStream::new(req.into_body(), send).with_demand(signal);
            handler(Box::new(grpc)).await;
        });
    }
    Ok(())
}

fn h2_status(status: http::StatusCode) -> http::Response<()> {
    let mut response = http::Response::new(());
    *response.status_mut() = status;
    response
}

async fn accept_xhttp(
    stream: Box<dyn AsyncReadWrite>,
    expected_path: &str,
    sessions: &Arc<Sessions>,
    on_stream: StreamHandler,
) -> io::Result<()> {
    let mut h2_conn = H2Server::handshake(stream).await?;
    while let Some(res) = h2_conn.accept().await {
        let (req, mut respond) = match res {
            Ok(pair) => pair,
            Err(_) => break,
        };
        let path = req.uri().path().to_owned();
        if !check_path_match(expected_path, &path) {
            let _ = respond.send_response(h2_status(http::StatusCode::NOT_FOUND), true);
            continue;
        }
        let (session_id, seq) = session_and_seq(expected_path, &path);
        let method = req.method().clone();
        if method == http::Method::GET {
            let session_id = session_id.unwrap_or("default").to_owned();
            serve_h2_download(respond, session_id, sessions, &on_stream);
        } else if method != http::Method::POST {
            let _ = respond.send_response(h2_status(http::StatusCode::METHOD_NOT_ALLOWED), true);
        } else if let Some(session_id) = session_id {
            let seq = match seq.transpose() {
                Ok(seq) => seq,
                Err(_) => {
                    let _ = respond.send_response(h2_status(http::StatusCode::BAD_REQUEST), true);
                    continue;
                }
            };
            let body = H2Upload {
                recv: req.into_body(),
                demand: H2WindowDemand::new(Arc::clone(&h2_conn.demand)),
            };
            let session_id = session_id.to_owned();
            let sessions = Arc::clone(sessions);
            tokio::spawn(async move {
                serve_h2_upload(body, respond, &session_id, seq, &sessions).await;
            });
        } else {
            // `stream-one`: single bidirectional H2 POST request/response body.
            let resp = http::Response::builder()
                .status(http::StatusCode::OK)
                .header("content-type", "application/grpc")
                .body(())
                .expect("valid response");
            let Ok(send) = respond.send_response(resp, false) else {
                continue;
            };
            let handler = Arc::clone(&on_stream);
            let signal = Arc::clone(&h2_conn.demand);
            tokio::spawn(async move {
                handler(Box::new(
                    H2BodyStream::new(req.into_body(), send).with_demand(signal),
                ))
                .await;
            });
        }
    }
    Ok(())
}

fn serve_h2_download(
    mut respond: h2::server::SendResponse<Bytes>,
    session_id: String,
    sessions: &Arc<Sessions>,
    on_stream: &StreamHandler,
) {
    let (registered, uploads) = match sessions.register(session_id) {
        Ok(session) => session,
        Err(code) => {
            let _ = respond.send_response(h2_status(code), true);
            return;
        }
    };
    let Ok(send) = respond.send_response(h2_status(http::StatusCode::OK), false) else {
        return;
    };
    let bridge = start_handler(&**on_stream);
    let download = H2Download {
        send,
        finished: false,
    };
    tokio::spawn(run_session(registered, uploads, bridge, download));
}

async fn serve_h2_upload(
    mut body: H2Upload,
    mut respond: h2::server::SendResponse<Bytes>,
    session_id: &str,
    seq: Option<u64>,
    sessions: &Sessions,
) {
    let Some(session) = sessions.wait_for(session_id).await else {
        let _ = respond.send_response(h2_status(http::StatusCode::NOT_FOUND), true);
        return;
    };
    if seq.is_none() {
        // A `stream-up` client may wait for the headers, and stop when the response ends.
        let Ok(mut send) = respond.send_response(h2_status(http::StatusCode::OK), false) else {
            return;
        };
        let _ = session.upload(&mut body, seq).await;
        let _ = send.send_data(Bytes::new(), true);
    } else {
        let delivered = session.upload(&mut body, seq).await;
        let code = delivered.err().unwrap_or(http::StatusCode::OK);
        let _ = respond.send_response(h2_status(code), true);
    }
}

struct H2Upload {
    recv: h2::RecvStream,
    demand: H2WindowDemand,
}

impl UploadBody for H2Upload {
    async fn next(&mut self) -> io::Result<Option<Bytes>> {
        let Some(chunk) = self.recv.data().await else {
            return Ok(None);
        };
        let chunk = chunk.map_err(io::Error::other)?;
        let _ = self.recv.flow_control().release_capacity(chunk.len());
        self.demand.consume(chunk.len());
        Ok(Some(chunk))
    }
}

struct H2Download {
    send: h2::SendStream<Bytes>,
    finished: bool,
}

impl DownloadBody for H2Download {
    async fn send(&mut self, data: Bytes) -> Result<(), ClientGone> {
        send_h2_bytes(&mut self.send, data, false)
            .await
            .map_err(|_| ClientGone)
    }

    async fn finish(&mut self) -> Result<(), ClientGone> {
        self.finished = true;
        self.send
            .send_data(Bytes::new(), true)
            .map_err(|_| ClientGone)
    }

    async fn stopped(&mut self) {
        let _ = poll_fn(|cx| self.send.poll_reset(cx)).await;
    }
}

impl Drop for H2Download {
    fn drop(&mut self) {
        if !self.finished {
            self.send.send_reset(h2::Reason::CANCEL);
        }
    }
}

async fn send_h2_bytes(
    send: &mut h2::SendStream<Bytes>,
    mut data: Bytes,
    end_stream: bool,
) -> io::Result<()> {
    while !data.is_empty() {
        let len = data.len().min(H2_MAX_WRITE);
        send.reserve_capacity(len);
        let cap = loop {
            match poll_fn(|cx| send.poll_capacity(cx)).await {
                Some(Ok(c)) if c > 0 => break c.min(len),
                Some(Ok(_)) => continue,
                Some(Err(e)) => return Err(io::Error::other(e)),
                None => return Err(io::Error::from(io::ErrorKind::BrokenPipe)),
            }
        };
        let chunk = data.split_to(cap);
        send.send_data(chunk, end_stream && data.is_empty())
            .map_err(io::Error::other)?;
    }
    Ok(())
}

pub(crate) struct H2BodyStream {
    recv: h2::RecvStream,
    send: h2::SendStream<Bytes>,
    read_buf: BytesMut,
    demand: Option<H2WindowDemand>,
    eof: bool,
    closed: bool,
}

impl std::fmt::Debug for H2BodyStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("H2BodyStream")
            .field("eof", &self.eof)
            .finish_non_exhaustive()
    }
}

impl H2BodyStream {
    pub(crate) fn new(recv: h2::RecvStream, send: h2::SendStream<Bytes>) -> Self {
        Self {
            recv,
            send,
            read_buf: BytesMut::new(),
            demand: None,
            eof: false,
            closed: false,
        }
    }

    pub(crate) fn with_demand(mut self, signal: Arc<tokio::sync::Notify>) -> Self {
        self.demand = Some(H2WindowDemand::new(signal));
        self
    }
}

impl AsyncRead for H2BodyStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        loop {
            if !self.read_buf.is_empty() {
                let n = self.read_buf.len().min(buf.remaining());
                buf.put_slice(&self.read_buf[..n]);
                self.read_buf.advance(n);
                return Poll::Ready(Ok(()));
            }
            if self.eof {
                return Poll::Ready(Ok(()));
            }
            match self.recv.poll_data(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => {
                    self.eof = true;
                    return Poll::Ready(Ok(()));
                }
                Poll::Ready(Some(Err(err))) => return Poll::Ready(Err(io::Error::other(err))),
                Poll::Ready(Some(Ok(data))) => {
                    if !data.is_empty() {
                        let _ = self.recv.flow_control().release_capacity(data.len());
                        if let Some(demand) = &mut self.demand {
                            demand.consume(data.len());
                        }
                        self.read_buf.extend_from_slice(&data);
                    }
                }
            }
        }
    }
}

impl AsyncWrite for H2BodyStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.closed {
            return Poll::Ready(Err(io::Error::from(io::ErrorKind::BrokenPipe)));
        }
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let target = buf.len().min(H2_MAX_WRITE);
        self.send.reserve_capacity(target);
        match self.send.poll_capacity(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(None) => Poll::Ready(Err(io::Error::from(io::ErrorKind::BrokenPipe))),
            Poll::Ready(Some(Err(err))) => Poll::Ready(Err(io::Error::other(err))),
            Poll::Ready(Some(Ok(cap))) => {
                let n = target.min(cap).max(1).min(buf.len());
                self.send
                    .send_data(Bytes::copy_from_slice(&buf[..n]), false)
                    .map_err(io::Error::other)?;
                Poll::Ready(Ok(n))
            }
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if !self.closed {
            self.closed = true;
            let _ = self.send.send_data(Bytes::new(), true);
        }
        Poll::Ready(Ok(()))
    }
}

#[cfg(feature = "grpc")]
struct ServerGrpcStream {
    recv: h2::RecvStream,
    send: h2::SendStream<Bytes>,
    frames: BytesMut,
    demand: Option<H2WindowDemand>,
    payload_remaining: usize,
    trailing_skip: usize,
    eof: bool,
    closed: bool,
}

#[cfg(feature = "grpc")]
impl std::fmt::Debug for ServerGrpcStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServerGrpcStream")
            .field("eof", &self.eof)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "grpc")]
fn validate_grpc_frame_len(raw_len: u32) -> io::Result<usize> {
    let _ = raw_len
        .checked_add(5)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "gRPC frame length overflow"))?;
    let body_len = usize::try_from(raw_len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "gRPC frame length overflow"))?;
    let _ = 5usize
        .checked_add(body_len)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "gRPC frame length overflow"))?;
    if body_len > MAX_GRPC_FRAME_LEN {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("gRPC frame body length {body_len} exceeds max {MAX_GRPC_FRAME_LEN}"),
        ));
    }
    Ok(body_len)
}

#[cfg(feature = "grpc")]
impl ServerGrpcStream {
    fn new(recv: h2::RecvStream, send: h2::SendStream<Bytes>) -> Self {
        Self {
            recv,
            send,
            frames: BytesMut::new(),
            demand: None,
            payload_remaining: 0,
            trailing_skip: 0,
            eof: false,
            closed: false,
        }
    }

    fn with_demand(mut self, signal: Arc<tokio::sync::Notify>) -> Self {
        self.demand = Some(H2WindowDemand::new(signal));
        self
    }

    fn consume_frames(&mut self, n: usize) {
        self.frames.advance(n);
        if n > 0 {
            let _ = self.recv.flow_control().release_capacity(n);
            if let Some(demand) = &mut self.demand {
                demand.consume(n);
            }
        }
    }

    fn parse_next_frame_header(&mut self) -> io::Result<bool> {
        if self.frames.len() < 5 {
            return Ok(false);
        }
        let raw_len = u32::from_be_bytes([
            self.frames[1],
            self.frames[2],
            self.frames[3],
            self.frames[4],
        ]);
        let body_len = validate_grpc_frame_len(raw_len)?;
        if body_len == 0 {
            self.consume_frames(5);
            return Ok(true);
        }
        if self.frames.len() < 6 {
            return Ok(false);
        }
        if self.frames[5] != 0x0a {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected gRPC protobuf field tag",
            ));
        }
        let frame_end = 5usize.checked_add(body_len).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "gRPC frame length overflow")
        })?;
        let available_end = self.frames.len().min(frame_end);
        let (data_len, hdr_len) = match parse_varint(&self.frames[6..available_end]) {
            VarintParse::Complete(val, len) => (val, len),
            VarintParse::Incomplete => {
                if self.frames.len() >= frame_end {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid gRPC protobuf varint",
                    ));
                }
                return Ok(false);
            }
            VarintParse::Invalid => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid gRPC protobuf varint",
                ));
            }
        };
        let payload_offset = 1usize.checked_add(hdr_len).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "gRPC payload length overflow")
        })?;
        let payload_end = payload_offset.checked_add(data_len).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "gRPC payload length overflow")
        })?;
        if payload_end > body_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "truncated gRPC payload",
            ));
        }
        self.consume_frames(5 + payload_offset);
        self.payload_remaining = data_len;
        self.trailing_skip = body_len - payload_end;
        Ok(true)
    }
}

#[cfg(feature = "grpc")]
impl AsyncRead for ServerGrpcStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        loop {
            if self.payload_remaining > 0 {
                if !self.frames.is_empty() {
                    let n = self
                        .frames
                        .len()
                        .min(self.payload_remaining)
                        .min(buf.remaining());
                    buf.put_slice(&self.frames[..n]);
                    self.payload_remaining -= n;
                    self.consume_frames(n);
                    return Poll::Ready(Ok(()));
                }
            } else if self.trailing_skip > 0 {
                if !self.frames.is_empty() {
                    let n = self.frames.len().min(self.trailing_skip);
                    self.trailing_skip -= n;
                    self.consume_frames(n);
                    continue;
                }
            } else if self.parse_next_frame_header()? {
                continue;
            }

            if self.eof {
                if self.payload_remaining > 0 || self.trailing_skip > 0 || !self.frames.is_empty() {
                    return Poll::Ready(Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "truncated gRPC frame",
                    )));
                }
                return Poll::Ready(Ok(()));
            }

            match self.recv.poll_data(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => {
                    self.eof = true;
                }
                Poll::Ready(Some(Err(err))) => return Poll::Ready(Err(io::Error::other(err))),
                Poll::Ready(Some(Ok(data))) => {
                    if !data.is_empty() {
                        if self.frames.len().saturating_add(data.len()) > MAX_GRPC_PENDING_BYTES {
                            return Poll::Ready(Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "gRPC receive buffer limit exceeded",
                            )));
                        }
                        self.frames.extend_from_slice(&data);
                    }
                }
            }
        }
    }
}

#[cfg(feature = "grpc")]
impl AsyncWrite for ServerGrpcStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.closed {
            return Poll::Ready(Err(io::Error::from(io::ErrorKind::BrokenPipe)));
        }
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let len = buf.len().min(H2_MAX_WRITE - 16);
        let body_len = 1 + varint_len(len) + len;
        let mut msg = Vec::with_capacity(5 + body_len);
        msg.push(0);
        msg.extend_from_slice(&(body_len as u32).to_be_bytes());
        msg.push(0x0a);
        push_varint(&mut msg, len);
        msg.extend_from_slice(&buf[..len]);

        self.send.reserve_capacity(msg.len());
        match self.send.poll_capacity(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(None) => Poll::Ready(Err(io::Error::from(io::ErrorKind::BrokenPipe))),
            Poll::Ready(Some(Err(err))) => Poll::Ready(Err(io::Error::other(err))),
            Poll::Ready(Some(Ok(_))) => {
                self.send
                    .send_data(Bytes::from(msg), false)
                    .map_err(io::Error::other)?;
                Poll::Ready(Ok(len))
            }
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if !self.closed {
            self.closed = true;
            let mut trailers = http::HeaderMap::new();
            trailers.insert("grpc-status", "0".parse().expect("valid status"));
            let _ = self.send.send_trailers(trailers);
        }
        Poll::Ready(Ok(()))
    }
}

#[cfg(feature = "grpc")]
enum VarintParse {
    Complete(usize, usize),
    Incomplete,
    Invalid,
}

#[cfg(feature = "grpc")]
fn parse_varint(bytes: &[u8]) -> VarintParse {
    let mut value = 0usize;
    for (index, &byte) in bytes.iter().enumerate() {
        if index >= 10 {
            return VarintParse::Invalid;
        }
        let part = usize::from(byte & 0x7f);
        let shift = (index * 7) as u32;
        let Some(max_part) = usize::MAX.checked_shr(shift) else {
            return VarintParse::Invalid;
        };
        if part > max_part {
            return VarintParse::Invalid;
        }
        value |= part << shift;
        if byte & 0x80 == 0 {
            return VarintParse::Complete(value, index + 1);
        }
    }
    if bytes.len() >= 10 {
        VarintParse::Invalid
    } else {
        VarintParse::Incomplete
    }
}

#[cfg(feature = "grpc")]
fn push_varint(out: &mut Vec<u8>, mut value: usize) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

#[cfg(feature = "grpc")]
fn varint_len(mut value: usize) -> usize {
    let mut len = 1;
    while value >= 0x80 {
        value >>= 7;
        len += 1;
    }
    len
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use tokio::io::duplex;
    use tokio::sync::mpsc;

    async fn echo_roundtrip(
        transport: ServerTransport,
        client_fn: impl AsyncFnOnce(Box<dyn AsyncReadWrite>),
    ) {
        let (srv_io, cli_io) = duplex(128 * 1024);
        let handler: StreamHandler = Arc::new(|mut stream| {
            Box::pin(async move {
                let mut buf = [0u8; 64];
                let n = stream.read(&mut buf).await.unwrap();
                stream.write_all(&buf[..n]).await.unwrap();
                stream.flush().await.unwrap();
                let _ = stream.shutdown().await;
            })
        });
        let srv = tokio::spawn(async move {
            transport
                .serve_connection(Box::new(srv_io), handler)
                .await
                .unwrap();
        });
        client_fn(Box::new(cli_io)).await;
        srv.await.unwrap();
    }

    #[tokio::test]
    async fn ws_with_early_data_and_httpupgrade_roundtrip() {
        let ws = ServerTransport::Ws {
            path: "/ws".into(),
            early_data_header: Some("Sec-WebSocket-Protocol".into()),
            max_early_data: 2048,
        };
        echo_roundtrip(ws, async |cli| {
            let ed = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b"early-");
            let req = http::Request::builder()
                .uri("ws://localhost/ws")
                .header("Host", "localhost")
                .header("Connection", "Upgrade")
                .header("Upgrade", "websocket")
                .header("Sec-WebSocket-Version", "13")
                .header("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ==")
                .header("Sec-WebSocket-Protocol", ed)
                .body(())
                .unwrap();
            let (mut stream, _) = tokio_tungstenite::client_async(req, cli).await.unwrap();
            let msg = futures_util::StreamExt::next(&mut stream)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(msg.into_data(), b"early-".as_slice());
        })
        .await;

        let hu = ServerTransport::HttpUpgrade {
            path: "/upgrade".into(),
        };
        echo_roundtrip(hu, async |mut cli| {
            cli.write_all(
                b"GET /upgrade HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\nhello",
            )
            .await
            .unwrap();
            let mut buf = [0u8; 256];
            let n = cli.read(&mut buf).await.unwrap();
            let s = String::from_utf8_lossy(&buf[..n]);
            assert!(s.starts_with("HTTP/1.1 101 Switching Protocols"));
            let pos = buf[..n].windows(4).position(|w| w == b"\r\n\r\n").unwrap();
            let mut echoed = buf[pos + 4..n].to_vec();
            while echoed.len() < 5 {
                let m = cli.read(&mut buf).await.unwrap();
                echoed.extend_from_slice(&buf[..m]);
            }
            assert_eq!(&echoed, b"hello");
        })
        .await;
    }

    #[tokio::test]
    async fn grpc_and_h2_xhttp_roundtrip() {
        #[cfg(feature = "grpc")]
        {
            let grpc = ServerTransport::Grpc {
                path: "/GunService/Tun".into(),
            };
            echo_roundtrip(grpc, async |cli| {
                let (mut sender, conn) = h2::client::handshake(cli).await.unwrap();
                tokio::spawn(async move {
                    let _ = conn.await;
                });
                poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
                let req = http::Request::builder()
                    .method(http::Method::POST)
                    .uri("https://localhost/GunService/Tun")
                    .header("content-type", "application/grpc")
                    .body(())
                    .unwrap();
                let (resp_fut, mut send) = sender.send_request(req, false).unwrap();
                let mut frame = vec![0u8, 0, 0, 0, 7, 0x0a, 5];
                frame.extend_from_slice(b"hello");
                send.send_data(frame.into(), true).unwrap();
                let mut resp = resp_fut.await.unwrap();
                assert_eq!(resp.status(), 200);
                let chunk = resp.body_mut().data().await.unwrap().unwrap();
                assert_eq!(&chunk[7..], b"hello");
            })
            .await;
        }
        #[cfg(not(feature = "grpc"))]
        {
            let options = StreamTransportOptions {
                transport: "grpc".into(),
                ..Default::default()
            };
            let err = ServerTransport::from_config(Some(&options))
                .err()
                .expect("grpc transport must fail without grpc feature");
            assert!(
                err.to_string()
                    .contains("grpc is not included in this build"),
                "{err}"
            );
        }

        let xhttp = ServerTransport::Xhttp {
            path: "/xhttp".into(),
            sessions: Arc::default(),
        };
        echo_roundtrip(xhttp, async |cli| {
            let (mut sender, conn) = h2::client::handshake(cli).await.unwrap();
            tokio::spawn(async move {
                let _ = conn.await;
            });
            poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
            let req = http::Request::builder()
                .method(http::Method::POST)
                .uri("https://localhost/xhttp")
                .body(())
                .unwrap();
            let (resp_fut, mut send) = sender.send_request(req, false).unwrap();
            send.send_data(Bytes::from_static(b"xhttp-ok"), true)
                .unwrap();
            let mut resp = resp_fut.await.unwrap();
            assert_eq!(resp.status(), 200);
            let chunk = resp.body_mut().data().await.unwrap().unwrap();
            assert_eq!(&chunk[..], b"xhttp-ok");
        })
        .await;
    }

    /// #298: the target sees the end of the upload while the download stays open.
    #[tokio::test]
    async fn stream_up_passes_the_end_of_the_upload_on() {
        let handler: StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>| {
            Box::pin(async move {
                let mut upload = Vec::new();
                stream.read_to_end(&mut upload).await.unwrap();
                upload.extend_from_slice(b", done");
                stream.write_all(&upload).await.unwrap();
                stream.shutdown().await.unwrap();
            })
        });
        let (client, server) = duplex(128 * 1024);
        tokio::spawn(async move {
            let _ = accept_xhttp(Box::new(server), "/xhttp", &Arc::default(), handler).await;
        });
        let (mut sender, conn) = h2::client::handshake(client).await.unwrap();
        tokio::spawn(conn);

        poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
        let get = http::Request::get("https://localhost/xhttp/id")
            .body(())
            .unwrap();
        let (download, _) = sender.send_request(get, true).unwrap();
        let mut download = download.await.unwrap().into_body();

        poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
        let post = http::Request::post("https://localhost/xhttp/id")
            .body(())
            .unwrap();
        let (_response, mut upload) = sender.send_request(post, false).unwrap();
        upload
            .send_data(Bytes::from_static(b"hello"), true)
            .unwrap();

        let mut reply = Vec::new();
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Some(chunk) = download.data().await {
                reply.extend_from_slice(&chunk.unwrap());
            }
        })
        .await
        .expect("a reply after the end of the upload");
        assert_eq!(reply, b"hello, done");
    }

    /// Every `packet-up` upload ends its request, which says nothing about the ones to come.
    #[tokio::test]
    async fn packet_up_goes_on_after_each_upload() {
        let handler: StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>| {
            Box::pin(async move {
                let mut upload = [0; 2];
                stream.read_exact(&mut upload).await.unwrap();
                stream.write_all(&upload).await.unwrap();
                stream.shutdown().await.unwrap();
            })
        });
        let (client, server) = duplex(128 * 1024);
        tokio::spawn(async move {
            let _ = accept_xhttp(Box::new(server), "/xhttp", &Arc::default(), handler).await;
        });
        let (mut sender, conn) = h2::client::handshake(client).await.unwrap();
        tokio::spawn(conn);

        poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
        let get = http::Request::get("https://localhost/xhttp/id")
            .body(())
            .unwrap();
        let (download, _) = sender.send_request(get, true).unwrap();
        let mut download = download.await.unwrap().into_body();
        for (path, data) in [("id/0", "a"), ("id/1", "b")] {
            poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
            let post = http::Request::post(format!("https://localhost/xhttp/{path}"))
                .body(())
                .unwrap();
            let (response, mut upload) = sender.send_request(post, false).unwrap();
            upload.send_data(Bytes::from(data), true).unwrap();
            assert!(response.await.unwrap().status().is_success());
        }
        let reply = tokio::time::timeout(std::time::Duration::from_secs(10), download.data())
            .await
            .expect("both uploads reach the target")
            .unwrap()
            .unwrap();
        assert_eq!(&reply[..], b"ab");
    }

    /// One client connection to the listener that `transport` serves.
    async fn xhttp_client(
        transport: &ServerTransport,
        handler: &StreamHandler,
    ) -> h2::client::SendRequest<Bytes> {
        let (client, server) = duplex(128 * 1024);
        let (transport, handler) = (transport.clone(), Arc::clone(handler));
        tokio::spawn(async move {
            let _ = transport.serve_connection(Box::new(server), handler).await;
        });
        let (sender, conn) = h2::client::handshake(client).await.unwrap();
        tokio::spawn(conn);
        sender
    }

    async fn xhttp_request(
        sender: &mut h2::client::SendRequest<Bytes>,
        method: http::Method,
        path: &str,
    ) -> (h2::client::ResponseFuture, h2::SendStream<Bytes>) {
        poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
        let end = method == http::Method::GET;
        let request = http::Request::builder()
            .method(method)
            .uri(format!("https://localhost{path}"))
            .body(())
            .unwrap();
        sender.send_request(request, end).unwrap()
    }

    fn xhttp_listener() -> ServerTransport {
        let options = StreamTransportOptions {
            transport: "xhttp".into(),
            ws_path: Some("/xhttp".into()),
            ..Default::default()
        };
        ServerTransport::from_config(Some(&options)).unwrap()
    }

    /// Echoes the whole upload once it has ended.
    fn echo_at_end() -> StreamHandler {
        Arc::new(|mut stream: Box<dyn AsyncReadWrite>| {
            Box::pin(async move {
                let mut upload = Vec::new();
                stream.read_to_end(&mut upload).await.unwrap();
                stream.write_all(&upload).await.unwrap();
                stream.shutdown().await.unwrap();
            })
        })
    }

    async fn read_download(response: h2::client::ResponseFuture) -> Vec<u8> {
        let mut body = response.await.unwrap().into_body();
        let mut data = Vec::new();
        while let Some(chunk) = body.data().await {
            data.extend_from_slice(&chunk.unwrap());
        }
        data
    }

    /// #303: the client opens a connection for each request, and the upload arrives first.
    #[tokio::test]
    async fn stream_up_joins_requests_of_two_connections() {
        let (listener, handler) = (xhttp_listener(), echo_at_end());
        let mut uploads = xhttp_client(&listener, &handler).await;
        let mut downloads = xhttp_client(&listener, &handler).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let (response, mut upload) =
                xhttp_request(&mut uploads, http::Method::POST, "/xhttp/id").await;
            upload
                .send_data(Bytes::from_static(b"hello"), true)
                .unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
            let (download, _) = xhttp_request(&mut downloads, http::Method::GET, "/xhttp/id").await;
            assert_eq!(read_download(download).await, b"hello");
            assert_eq!(response.await.unwrap().status(), 200);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn packet_up_orders_uploads_of_several_connections() {
        let handler: StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>| {
            Box::pin(async move {
                let mut upload = [0; 3];
                stream.read_exact(&mut upload).await.unwrap();
                stream.write_all(&upload).await.unwrap();
                stream.shutdown().await.unwrap();
            })
        });
        let listener = xhttp_listener();
        let mut downloads = xhttp_client(&listener, &handler).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let (download, _) = xhttp_request(&mut downloads, http::Method::GET, "/xhttp/id").await;
            let mut responses = Vec::new();
            for (path, data) in [("id/2", "c"), ("id/1", "b"), ("id/0", "a")] {
                let mut sender = xhttp_client(&listener, &handler).await;
                let path = format!("/xhttp/{path}");
                let (response, mut upload) =
                    xhttp_request(&mut sender, http::Method::POST, &path).await;
                upload.send_data(Bytes::from(data), true).unwrap();
                tokio::time::sleep(Duration::from_millis(50)).await;
                responses.push((response, sender));
            }
            assert_eq!(read_download(download).await, b"abc");
            for (response, _sender) in responses {
                assert_eq!(response.await.unwrap().status(), 200);
            }
        })
        .await
        .unwrap();
    }

    /// A client may repeat an upload on a new connection before the server has the first whole.
    #[tokio::test]
    async fn packet_up_delivers_a_repeated_upload_once() {
        let handler: StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>| {
            Box::pin(async move {
                let mut upload = [0; 3];
                stream.read_exact(&mut upload).await.unwrap();
                stream.write_all(&upload).await.unwrap();
                stream.shutdown().await.unwrap();
            })
        });
        let listener = xhttp_listener();
        let mut first = xhttp_client(&listener, &handler).await;
        let mut second = xhttp_client(&listener, &handler).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let (download, _) = xhttp_request(&mut first, http::Method::GET, "/xhttp/id").await;
            let (response, mut upload) =
                xhttp_request(&mut first, http::Method::POST, "/xhttp/id/0").await;
            upload.send_data(Bytes::from_static(b"a"), false).unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
            let (repeated, mut again) =
                xhttp_request(&mut second, http::Method::POST, "/xhttp/id/0").await;
            again.send_data(Bytes::from_static(b"ab"), true).unwrap();
            assert_eq!(repeated.await.unwrap().status(), 409);
            upload.send_data(Bytes::from_static(b"bc"), true).unwrap();
            assert_eq!(response.await.unwrap().status(), 200);
            assert_eq!(read_download(download).await, b"abc");
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn uploads_without_a_session_are_refused() {
        let (listener, handler) = (xhttp_listener(), echo_at_end());
        let mut sender = xhttp_client(&listener, &handler).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            for (path, status) in [("id", 404), ("id/0", 404), ("id/x", 400)] {
                let path = format!("/xhttp/{path}");
                let (response, mut upload) =
                    xhttp_request(&mut sender, http::Method::POST, &path).await;
                upload.send_data(Bytes::from_static(b"lost"), true).unwrap();
                assert_eq!(response.await.unwrap().status(), status, "{path}");
            }
        })
        .await
        .unwrap();
    }

    /// The target gets what the client sent before it left, and then the end.
    #[tokio::test]
    async fn a_client_that_resets_the_download_ends_the_session() {
        let (uploads, mut upload) = mpsc::unbounded_channel();
        let handler: StreamHandler = Arc::new(move |mut stream: Box<dyn AsyncReadWrite>| {
            let uploads = uploads.clone();
            Box::pin(async move {
                let mut upload = Vec::new();
                stream.read_to_end(&mut upload).await.unwrap();
                let _ = uploads.send(upload);
            })
        });
        let listener = xhttp_listener();
        let mut sender = xhttp_client(&listener, &handler).await;
        tokio::time::timeout(Duration::from_secs(8), async {
            let (download, _) = xhttp_request(&mut sender, http::Method::GET, "/xhttp/id").await;
            let download = download.await.unwrap();
            let (response, mut send) =
                xhttp_request(&mut sender, http::Method::POST, "/xhttp/id/0").await;
            send.send_data(Bytes::from_static(b"hello"), true).unwrap();
            assert_eq!(response.await.unwrap().status(), 200);
            assert!(upload.try_recv().is_err());
            drop(download);
            assert_eq!(upload.recv().await.unwrap(), b"hello");
        })
        .await
        .unwrap();
    }

    /// The handler reads everything of a stream that starts with `r`, and nothing more of one
    /// that starts with `s`, like a destination that stopped reading.
    #[tokio::test]
    async fn stalled_uploads_leave_a_grown_window_to_the_others() {
        const STALLED: usize = 4;
        let handler: StreamHandler = Arc::new(|mut stream: Box<dyn AsyncReadWrite>| {
            Box::pin(async move {
                let Ok(first) = stream.read_u8().await else {
                    return;
                };
                if first == b's' {
                    std::future::pending::<()>().await;
                }
                let mut total = 1;
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    match stream.read(&mut buf).await.unwrap() {
                        0 => break,
                        n => total += n as u64,
                    }
                }
                stream.write_u64(total).await.unwrap();
                stream.shutdown().await.unwrap();
            })
        });
        let (client, server) = tokio::io::duplex(1024 * 1024);
        tokio::spawn(async move {
            let _ = accept_xhttp(Box::new(server), "/xhttp", &Arc::default(), handler).await;
        });
        let large = H2_LARGE_STREAM_WINDOW as usize;
        let (mut sender, conn) = h2::client::Builder::new()
            .max_send_buffer_size(2 * large)
            .handshake::<_, Bytes>(client)
            .await
            .unwrap();
        tokio::spawn(conn);
        let mut open = async || {
            poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
            let request = http::Request::post("https://localhost/xhttp")
                .body(())
                .unwrap();
            sender.send_request(request, false).unwrap()
        };
        let upload = async |send: &mut h2::SendStream<Bytes>, first: u8, len: usize, end: bool| {
            let mut data = vec![b'x'; len];
            data[0] = first;
            send_h2_bytes(send, data.into(), end).await.unwrap();
        };
        let received = async |response: h2::client::ResponseFuture| {
            let mut body = response.await.unwrap().into_body();
            let data = body.data().await.unwrap().unwrap();
            u64::from_be_bytes(data[..].try_into().unwrap()) as usize
        };

        tokio::time::timeout(Duration::from_secs(20), async {
            // Uploads until a new stream is offered the large window.
            loop {
                let (response, mut send) = open().await;
                upload(&mut send, b'r', 2 * large, true).await;
                assert_eq!(received(response).await, 2 * large);
                let (_response, mut probe) = open().await;
                probe.reserve_capacity(large);
                poll_fn(|cx| probe.poll_capacity(cx))
                    .await
                    .unwrap()
                    .unwrap();
                if probe.capacity() == large {
                    break;
                }
            }
            let mut stalled = Vec::new();
            for _ in 0..STALLED {
                let (response, mut send) = open().await;
                upload(&mut send, b's', large, false).await;
                stalled.push((response, send));
            }
            let (response, mut send) = open().await;
            upload(&mut send, b'r', large, true).await;
            assert_eq!(received(response).await, large);
        })
        .await
        .expect("stalled uploads blocked another stream");
    }

    #[cfg(feature = "grpc")]
    #[test]
    fn grpc_validate_frame_len_rejects_oversized_and_overflow() {
        assert_eq!(validate_grpc_frame_len(0).unwrap(), 0);
        assert_eq!(
            validate_grpc_frame_len(MAX_GRPC_FRAME_LEN as u32).unwrap(),
            MAX_GRPC_FRAME_LEN
        );
        let oversized = validate_grpc_frame_len((MAX_GRPC_FRAME_LEN + 1) as u32).unwrap_err();
        assert_eq!(oversized.kind(), io::ErrorKind::InvalidData);
        let overflow_max = validate_grpc_frame_len(u32::MAX).unwrap_err();
        assert_eq!(overflow_max.kind(), io::ErrorKind::InvalidData);
        let overflow_boundary = validate_grpc_frame_len(u32::MAX - 4).unwrap_err();
        assert_eq!(overflow_boundary.kind(), io::ErrorKind::InvalidData);
    }

    #[cfg(feature = "grpc")]
    #[tokio::test]
    async fn grpc_stream_rejects_oversized_body_len() {
        let grpc = ServerTransport::Grpc {
            path: "/GunService/Tun".into(),
        };
        let (srv_io, cli_io) = duplex(64 * 1024);
        let (err_tx, mut err_rx) = mpsc::channel::<io::ErrorKind>(1);
        let handler: StreamHandler = Arc::new(move |mut stream| {
            let err_tx = err_tx.clone();
            Box::pin(async move {
                let mut buf = [0u8; 64];
                if let Err(err) = stream.read(&mut buf).await {
                    let _ = err_tx.send(err.kind()).await;
                }
            })
        });
        let srv = tokio::spawn(async move {
            let _ = grpc.serve_connection(Box::new(srv_io), handler).await;
        });

        let (mut sender, conn) = h2::client::handshake(cli_io).await.unwrap();
        let conn_task = tokio::spawn(async move {
            let _ = conn.await;
        });
        poll_fn(|cx| sender.poll_ready(cx)).await.unwrap();
        let req = http::Request::builder()
            .method(http::Method::POST)
            .uri("https://localhost/GunService/Tun")
            .header("content-type", "application/grpc")
            .body(())
            .unwrap();
        let (resp_fut, mut send) = sender.send_request(req, false).unwrap();
        let mut bad_header = [0u8; 5];
        bad_header[1..5].copy_from_slice(&((MAX_GRPC_FRAME_LEN + 1) as u32).to_be_bytes());
        send.send_data(Bytes::copy_from_slice(&bad_header), true)
            .unwrap();

        let kind = err_rx.recv().await.expect("expected InvalidData error");
        assert_eq!(kind, io::ErrorKind::InvalidData);
        drop(resp_fut);
        drop(send);
        drop(sender);
        conn_task.abort();
        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), srv).await;
    }
}
