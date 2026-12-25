//! HTTPUpgrade and HTTP/1.1 / HTTP/2 stream transport wrappers.

use std::sync::Arc;

use honk_adapter::AsyncReadWrite;
use honk_config::node::Node;

use super::{bracket_ipv6_host, encode_uri_path};

/// Upgrade an already-connected stream via V2Ray/sing-box HTTPUpgrade (`101`),
/// then pass the raw TCP/TLS byte stream directly to the inner protocol.
pub async fn wrap_httpupgrade(
    node: &Node,
    mut stream: Box<dyn AsyncReadWrite>,
) -> anyhow::Result<Box<dyn AsyncReadWrite>> {
    use tokio::io::AsyncWriteExt;

    let transport = node.transport().unwrap();
    let ws_path = transport.ws_path.as_deref().unwrap_or("/");
    let slash = if ws_path.starts_with('/') { "" } else { "/" };
    let target = format!("{slash}{ws_path}");
    let encoded_target = encode_uri_path(&target);
    let host = bracket_ipv6_host(node.host(), false);
    let ws_host = transport
        .ws_host
        .as_deref()
        .filter(|name| !name.is_empty())
        .map_or(host, |name| bracket_ipv6_host(name, false));

    let mut req = format!(
        "GET {encoded_target} HTTP/1.1\r\nHost: {ws_host}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n"
    );
    for (name, value) in &transport.ws_headers {
        anyhow::ensure!(
            !name.contains(['\r', '\n']) && !value.contains(['\r', '\n']),
            "HTTPUpgrade header contains CR/LF"
        );
        req.push_str(name);
        req.push_str(": ");
        req.push_str(value);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).await?;
    stream.flush().await?;

    let head = crate::stream::read_http1_head(&mut stream, "HTTPUpgrade").await?;
    anyhow::ensure!(
        head.status_code == 101,
        "HTTPUpgrade unexpected status: {}",
        head.status_line
    );
    let mut has_conn_upgrade = false;
    let mut has_upgrade_ws = false;
    for line in &head.header_lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        let value = value.trim();
        if name.eq_ignore_ascii_case("connection") {
            has_conn_upgrade |= value
                .split(',')
                .any(|tok| tok.trim().eq_ignore_ascii_case("upgrade"));
        } else if name.eq_ignore_ascii_case("upgrade") {
            has_upgrade_ws |= value
                .split(',')
                .any(|tok| tok.trim().eq_ignore_ascii_case("websocket"));
        }
    }
    anyhow::ensure!(
        has_conn_upgrade && has_upgrade_ws,
        "HTTPUpgrade response missing Upgrade: websocket / Connection: Upgrade"
    );

    Ok(Box::new(crate::stream::PrependStream {
        head: head.trailing,
        inner: stream,
    }))
}

/// Pick an HTTP transport `Host` header value, rotating across multi-value
/// `transport.http_hosts` when configured (sing-box multi-host parity).
///
/// Rotation state is scoped per outbound: the counter is keyed by the node
/// identity plus its host list, so dials through one outbound never advance
/// another outbound's rotation. The registry is bounded; hitting the cap
/// clears it, which only restarts rotations at the first host.
fn select_http_host<'a>(
    node: &Node,
    transport: &'a honk_config::node::StreamTransportOptions,
) -> Option<&'a str> {
    if transport.http_hosts.len() > 1 {
        use std::collections::HashMap;
        use std::sync::OnceLock;

        const MAX_TRACKED_OUTBOUNDS: usize = 4096;
        type RotationRegistry = parking_lot::Mutex<HashMap<(uuid::Uuid, Box<str>), usize>>;
        static ROTATION: OnceLock<RotationRegistry> = OnceLock::new();
        let identity = if node.id.is_nil() {
            node.derive_id()
        } else {
            node.id
        };
        let key = (identity, transport.http_hosts.join("\0").into_boxed_str());
        let mut rotation = ROTATION.get_or_init(Default::default).lock();
        if rotation.len() >= MAX_TRACKED_OUTBOUNDS && !rotation.contains_key(&key) {
            rotation.clear();
        }
        let next = rotation.entry(key).or_insert(0);
        let idx = *next % transport.http_hosts.len();
        *next = next.wrapping_add(1);
        return transport.http_hosts.get(idx).map(String::as_str);
    }
    transport
        .ws_host
        .as_deref()
        .or_else(|| transport.http_hosts.first().map(String::as_str))
}

/// Upgrade an already-connected TCP/TLS stream via V2Ray HTTP/1.1 or HTTP/2 stream transport.
pub async fn wrap_http(
    node: &Node,
    mut stream: Box<dyn AsyncReadWrite>,
    alpn: Option<&[u8]>,
) -> anyhow::Result<Box<dyn AsyncReadWrite>> {
    use tokio::io::AsyncWriteExt;

    let transport = node.transport().unwrap();
    let method = transport.http_method.as_deref().unwrap_or("PUT");
    let raw_path = transport.ws_path.as_deref().unwrap_or("/");
    let slash = if raw_path.starts_with('/') { "" } else { "/" };
    let target = format!("{slash}{raw_path}");
    let encoded_target = encode_uri_path(&target).to_string();
    let default_host = bracket_ipv6_host(node.host(), false);
    let selected_host = select_http_host(node, transport);
    let authority = selected_host
        .filter(|name| !name.is_empty())
        .map_or(default_host, |name| bracket_ipv6_host(name, false));

    let tls_enabled = node.tls().is_some_and(|t| t.enabled);
    let use_h2 = alpn == Some(b"h2")
        || (tls_enabled && alpn != Some(b"http/1.1"))
        || (alpn.is_none()
            && node
                .tls()
                .is_some_and(|t| t.enabled && t.alpn.iter().any(|a| a == "h2")));

    if use_h2 {
        let (tracked, flush_state) = crate::h2_connect::H2FlushTrackIo::new(stream);
        let (mut client, connection) = h2::client::handshake(tracked).await?;
        let flush_driver = Arc::clone(&flush_state);
        let driver = crate::tasks::spawn_owned(async move {
            let _guard = crate::h2_connect::H2FlushDriverGuard(flush_driver);
            let _ = connection.await;
        })
        .ok_or_else(|| anyhow::anyhow!("HTTP transport H2 driver task owner is closed"))?;
        let mut abort_guard = crate::tasks::AbortOnDrop(Some(driver));
        futures_util::future::poll_fn(|cx| client.poll_ready(cx)).await?;

        let scheme = if tls_enabled { "https" } else { "http" };
        let uri = format!("{scheme}://{authority}{encoded_target}");
        let mut builder = http::Request::builder()
            .method(method)
            .version(http::Version::HTTP_2)
            .uri(uri.as_str());
        for (name, value) in &transport.ws_headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        let req = builder.body(()).map_err(anyhow::Error::from)?;
        let (resp_fut, send) = client.send_request(req, false)?;
        let resp = resp_fut.await?;
        anyhow::ensure!(
            resp.status().is_success(),
            "HTTP/2 transport rejected with status {}",
            resp.status().as_u16()
        );
        return Ok(Box::new(crate::h2_connect::H2ConnectStream::new(
            send,
            resp.into_body(),
            Some(flush_state),
            abort_guard.0.take(),
        )));
    }

    let mut req = format!("{method} {encoded_target} HTTP/1.1\r\nHost: {authority}\r\n");
    for (name, value) in &transport.ws_headers {
        anyhow::ensure!(
            !name.contains(['\r', '\n']) && !value.contains(['\r', '\n']),
            "HTTP transport header contains CR/LF"
        );
        req.push_str(name);
        req.push_str(": ");
        req.push_str(value);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).await?;
    stream.flush().await?;

    // Defer reading the HTTP/1.1 response header until the first read so
    // servers/CDNs that wait for the request body before sending response
    // headers do not deadlock (sing-box `v2rayhttp` parity).
    Ok(Box::new(LazyHttp1Stream::new(stream)))
}

#[derive(Debug)]
struct LazyHttp1Stream {
    inner: Box<dyn AsyncReadWrite>,
    head_done: bool,
    head_buf: Vec<u8>,
    trailing: bytes::Bytes,
}

impl LazyHttp1Stream {
    fn new(inner: Box<dyn AsyncReadWrite>) -> Self {
        Self {
            inner,
            head_done: false,
            head_buf: Vec::with_capacity(512),
            trailing: bytes::Bytes::new(),
        }
    }

    fn parse_head(&mut self, header_end: usize) -> std::io::Result<()> {
        let head_str = std::str::from_utf8(&self.head_buf[..header_end]).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP transport response header is not valid UTF-8",
            )
        })?;
        let status_line = head_str.split("\r\n").next().unwrap_or("");
        let mut status_parts = status_line.split_whitespace();
        let version = status_parts.next().unwrap_or("");
        let code_str = status_parts.next().unwrap_or("");
        if !matches!(version, "HTTP/1.1" | "HTTP/1.0") {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP transport unexpected HTTP version",
            ));
        }
        let status_code: u16 = code_str.parse().map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP transport invalid HTTP status code",
            )
        })?;
        if !(200..300).contains(&status_code) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionRefused,
                format!("HTTP transport rejected with status {status_code}"),
            ));
        }
        self.trailing = bytes::Bytes::copy_from_slice(&self.head_buf[header_end..]);
        self.head_buf = Vec::new();
        self.head_done = true;
        Ok(())
    }
}

impl tokio::io::AsyncRead for LazyHttp1Stream {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        use bytes::Buf as _;
        const MAX_HTTP1_HEAD: usize = 16 * 1024;

        let this = self.get_mut();
        while !this.head_done {
            let mut chunk = [0u8; 1024];
            let mut rb = tokio::io::ReadBuf::new(&mut chunk);
            match std::pin::Pin::new(&mut *this.inner).poll_read(cx, &mut rb) {
                std::task::Poll::Pending => return std::task::Poll::Pending,
                std::task::Poll::Ready(Err(err)) => return std::task::Poll::Ready(Err(err)),
                std::task::Poll::Ready(Ok(())) => {
                    let n = rb.filled().len();
                    if n == 0 {
                        return std::task::Poll::Ready(Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            "HTTP transport peer closed before response headers",
                        )));
                    }
                    this.head_buf.extend_from_slice(&chunk[..n]);
                    if let Some(pos) = this.head_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let header_end = pos + 4;
                        if header_end > MAX_HTTP1_HEAD {
                            return std::task::Poll::Ready(Err(std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                "HTTP transport response header exceeds 16 KiB limit",
                            )));
                        }
                        if let Err(err) = this.parse_head(header_end) {
                            return std::task::Poll::Ready(Err(err));
                        }
                    } else if this.head_buf.len() >= MAX_HTTP1_HEAD {
                        return std::task::Poll::Ready(Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "HTTP transport response header exceeds 16 KiB limit",
                        )));
                    }
                }
            }
        }
        if !this.trailing.is_empty() {
            let take = this.trailing.len().min(buf.remaining());
            buf.put_slice(&this.trailing[..take]);
            this.trailing.advance(take);
            return std::task::Poll::Ready(Ok(()));
        }
        std::pin::Pin::new(&mut *this.inner).poll_read(cx, buf)
    }
}

impl tokio::io::AsyncWrite for LazyHttp1Stream {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        std::pin::Pin::new(&mut *self.inner).poll_write(cx, buf)
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut *self.inner).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut *self.inner).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn http1_transport_defers_response_headers_until_first_read() {
        let mut node = Node {
            name: "http-test".into(),
            outbound: honk_config::node::OutboundConfig::Trojan(Default::default()),
            host: "example.com".into(),
            port: 80,
            ..Default::default()
        };
        node.tls_mut().unwrap().enabled = false;
        let transport = node.transport_mut().unwrap();
        transport.transport = "http".into();
        transport.ws_path = Some("/tunnel".into());
        transport.http_method = Some("PUT".into());

        let (client_io, mut server_io) = tokio::io::duplex(4096);
        let server = tokio::spawn(async move {
            // Wait until both HTTP/1.1 request headers AND client's first body
            // payload arrive before sending response headers.
            let mut req = Vec::new();
            let mut buf = [0u8; 256];
            while !req.windows(5).any(|w| w == b"hello") {
                let n = server_io.read(&mut buf).await.unwrap();
                assert!(n > 0);
                req.extend_from_slice(&buf[..n]);
            }
            let req_str = String::from_utf8_lossy(&req);
            assert!(req_str.starts_with("PUT /tunnel HTTP/1.1\r\n"));
            server_io
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nworld")
                .await
                .unwrap();
            server_io.flush().await.unwrap();
        });

        // Must return immediately without blocking for response headers.
        let mut stream = wrap_http(&node, Box::new(client_io), None).await.unwrap();
        stream.write_all(b"hello").await.unwrap();
        stream.flush().await.unwrap();

        let mut reply = [0u8; 5];
        stream.read_exact(&mut reply).await.unwrap();
        assert_eq!(&reply, b"world");
        server.await.unwrap();
    }

    #[test]
    fn select_http_host_rotates_per_outbound() {
        let node_a = Node {
            id: uuid::Uuid::from_u128(0x1830_0001),
            ..Default::default()
        };
        let node_b = Node {
            id: uuid::Uuid::from_u128(0x1830_0002),
            ..Default::default()
        };
        let mut transport_a = honk_config::node::StreamTransportOptions {
            transport: "http".into(),
            ws_host: Some("a.example".into()),
            http_hosts: vec!["a.example".into(), "b.example".into(), "c.example".into()],
            ..Default::default()
        };
        let transport_b = honk_config::node::StreamTransportOptions {
            transport: "http".into(),
            ws_host: Some("x.example".into()),
            http_hosts: vec!["x.example".into(), "y.example".into()],
            ..Default::default()
        };
        // Interleaved dials: each outbound starts at its first host and
        // advances only on its own dials.
        assert_eq!(select_http_host(&node_a, &transport_a), Some("a.example"));
        assert_eq!(select_http_host(&node_b, &transport_b), Some("x.example"));
        assert_eq!(select_http_host(&node_a, &transport_a), Some("b.example"));
        assert_eq!(select_http_host(&node_b, &transport_b), Some("y.example"));
        assert_eq!(select_http_host(&node_a, &transport_a), Some("c.example"));
        assert_eq!(select_http_host(&node_b, &transport_b), Some("x.example"));
        assert_eq!(select_http_host(&node_a, &transport_a), Some("a.example"));

        transport_a.http_hosts.clear();
        assert_eq!(select_http_host(&node_a, &transport_a), Some("a.example"));
    }
}
