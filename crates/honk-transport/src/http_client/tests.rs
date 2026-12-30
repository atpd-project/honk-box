use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use boring::pkey::PKey;
use boring::ssl::{SslAcceptor, SslConnector, SslMethod};
use boring::x509::X509;
use boring::x509::store::X509StoreBuilder;
use bytes::Bytes;
use http_body_util::{BodyExt as _, StreamBody};
use hyper::body::Frame;
use parking_lot::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::{
    BoxError, Client, Deadline, DialPolicy, HttpTransport, RequestBody, RequestOptions, Response,
    ResponseBody, RoutedDialer, Stream, boxed_body, empty_body, full_body, read,
    redact_url_for_log, redirect_refusal, send,
};

fn build_test_tls_pair(sans: Vec<String>) -> (Client, Arc<SslAcceptor>) {
    let params = rcgen::CertificateParams::new(sans).unwrap();
    let key = rcgen::KeyPair::generate().unwrap();
    let cert = params.self_signed(&key).unwrap();
    let cert_pem = cert.pem();
    let key_pem = key.serialize_pem();

    let x509 = X509::from_pem(cert_pem.as_bytes()).unwrap();
    let pkey = PKey::private_key_from_pem(key_pem.as_bytes()).unwrap();

    let mut store = X509StoreBuilder::new().unwrap();
    store.add_cert(x509.clone()).unwrap();
    let mut connector = SslConnector::builder(SslMethod::tls()).unwrap();
    connector.set_cert_store(store.build());
    connector.set_alpn_protos(b"\x08http/1.1").unwrap();

    let mut acceptor = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
    acceptor.set_certificate(&x509).unwrap();
    acceptor.set_private_key(&pkey).unwrap();

    (
        Client::with_tls(connector.build()),
        Arc::new(acceptor.build()),
    )
}

struct LoopbackDialer {
    target: SocketAddr,
    recorded_hosts: Arc<Mutex<Vec<(String, u16)>>>,
}

#[async_trait::async_trait]
impl RoutedDialer for LoopbackDialer {
    async fn dial(&self, host: &str, port: u16, _timeout: Duration) -> anyhow::Result<Stream> {
        self.recorded_hosts.lock().push((host.to_owned(), port));
        let tcp = tokio::net::TcpStream::connect(self.target).await?;
        Ok(Box::new(tcp))
    }
}

struct RecordedRequest {
    method: http::Method,
    uri: String,
    headers: http::HeaderMap,
    dial_policy: String,
    body: Bytes,
}

struct MockTransport {
    seen: Arc<Mutex<Vec<RecordedRequest>>>,
    response_chunks: Vec<Bytes>,
}

#[async_trait::async_trait]
impl HttpTransport for MockTransport {
    async fn send(
        &self,
        request: http::Request<RequestBody>,
        options: RequestOptions,
    ) -> anyhow::Result<Response> {
        let (parts, body) = request.into_parts();
        let collected = body
            .collect()
            .await
            .map_err(anyhow::Error::from_boxed)?
            .to_bytes();
        self.seen.lock().push(RecordedRequest {
            method: parts.method,
            uri: parts.uri.to_string(),
            headers: parts.headers,
            dial_policy: format!("{:?}", options.dial_policy),
            body: collected,
        });
        let chunks: Vec<Result<Frame<Bytes>, BoxError>> = self
            .response_chunks
            .iter()
            .cloned()
            .map(|c| Ok(Frame::data(c)))
            .collect();
        let stream_body = StreamBody::new(futures_util::stream::iter(chunks));
        Ok(http::Response::builder()
            .status(http::StatusCode::OK)
            .header("x-mock", "true")
            .body(ResponseBody::from_body(stream_body))
            .unwrap())
    }
}

#[tokio::test]
async fn mock_transport_contract_streams_request_and_response_with_policy() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let transport: Arc<dyn HttpTransport> = Arc::new(MockTransport {
        seen: Arc::clone(&seen),
        response_chunks: vec![
            Bytes::from_static(b"part-1-"),
            Bytes::from_static(b"part-2"),
        ],
    });

    let req_chunks: Vec<Result<Frame<Bytes>, std::io::Error>> = vec![
        Ok(Frame::data(Bytes::from_static(b"hello "))),
        Ok(Frame::data(Bytes::from_static(b"stream"))),
    ];
    let req_body = boxed_body(StreamBody::new(futures_util::stream::iter(req_chunks)));
    let req = http::Request::builder()
        .method(http::Method::POST)
        .uri("https://example.invalid/upload")
        .header("x-custom", "val-1")
        .body(req_body)
        .unwrap();

    let mut resp = transport
        .send(
            req,
            RequestOptions {
                timeout: Duration::from_secs(5),
                dial_policy: DialPolicy::MarkedDirect,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), http::StatusCode::OK);
    assert_eq!(resp.headers().get("x-mock").unwrap(), "true");

    let mut received = Vec::new();
    while let Some(chunk) = resp.body_mut().chunk().await.unwrap() {
        received.push(chunk);
    }
    assert_eq!(
        received,
        vec![
            Bytes::from_static(b"part-1-"),
            Bytes::from_static(b"part-2")
        ]
    );

    let recorded = seen.lock();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].method, http::Method::POST);
    assert_eq!(recorded[0].uri, "https://example.invalid/upload");
    assert_eq!(recorded[0].headers.get("x-custom").unwrap(), "val-1");
    assert_eq!(recorded[0].dial_policy, "DialPolicy::MarkedDirect");
    assert_eq!(recorded[0].body, Bytes::from_static(b"hello stream"));
}

async fn credential_request(headers: &http::HeaderMap) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        let mut byte = [0];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).await.unwrap();
            request.push(byte[0]);
        }
        stream
            .write_all(b"HTTP/1.1 204 No Content\r\n\r\n")
            .await
            .unwrap();
        String::from_utf8(request).unwrap()
    });
    let url = url::Url::parse(&format!("http://us%40er:p%3Ass@127.0.0.1:{port}/sub")).unwrap();
    let response = Client::new()
        .unwrap()
        .get(&url, headers, Duration::from_secs(5))
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
    let request = server.await.unwrap();
    assert!(request.starts_with("GET /sub HTTP/1.1\r\n"), "{request}");
    request
}

#[tokio::test]
async fn url_credentials_become_basic_authorization() {
    use base64::Engine;
    let request = credential_request(&http::HeaderMap::new()).await;
    let authorization = request
        .lines()
        .find_map(|line| line.strip_prefix("authorization: "))
        .expect("URL credentials must produce an Authorization header");
    assert_eq!(
        authorization,
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode("us@er:p:ss")
        )
    );
}

#[tokio::test]
async fn explicit_authorization_overrides_url_credentials() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        http::header::AUTHORIZATION,
        "Bearer explicit".parse().unwrap(),
    );
    let request = credential_request(&headers).await;
    let authorization: Vec<_> = request
        .lines()
        .filter_map(|line| line.strip_prefix("authorization: "))
        .collect();
    assert_eq!(authorization, ["Bearer explicit"]);
}

/// Answers one GET over an in-memory stream with `response`, read with a
/// four-byte cap.
async fn capped(response: &'static [u8]) -> Result<Arc<[u8]>, &'static str> {
    let (client, mut server) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let Ok(byte) = server.read_u8().await else {
                return;
            };
            head.push(byte);
        }
        let _ = server.write_all(response).await;
    });
    let url = url::Url::parse("http://capped.example/file").unwrap();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let prepared = Client::new()
        .unwrap()
        .prepare_over(Box::new(client), &url, &http::HeaderMap::new(), deadline)
        .await
        .map_err(|error| error.stage)?;
    let response = send(prepared).await.map_err(|error| error.stage)?;
    Ok(read(response, |_, _| true, deadline.into(), 4)
        .await
        .map_err(|error| error.stage)?
        .body)
}

/// Declared and chunked bodies alike may fill the cap but not pass it.
#[tokio::test]
async fn a_body_may_fill_the_cap_but_not_pass_it() {
    for (response, expected) in [
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n1234".as_slice(),
            Ok(b"1234".as_slice()),
        ),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\n12345".as_slice(),
            Err("asset_too_large"),
        ),
        (
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\n1234\r\n0\r\n\r\n"
                .as_slice(),
            Ok(b"1234".as_slice()),
        ),
        (
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\n1234\r\n1\r\n5\r\n0\r\n\r\n"
                .as_slice(),
            Err("asset_too_large"),
        ),
    ] {
        let body = capped(response).await;
        let body = body.as_deref().map_err(|stage| *stage);
        assert_eq!(body, expected, "{}", String::from_utf8_lossy(response));
    }
}

#[tokio::test]
async fn streaming_request_and_large_chunked_response_over_loopback() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let large_payload = vec![b'A'; 256 * 1024];
    let server_payload = large_payload.clone();

    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(stream.read_u8().await.unwrap());
        }
        let head_str = String::from_utf8(head).unwrap();
        assert!(head_str.starts_with("POST /stream HTTP/1.1\r\n"));
        assert!(head_str.to_ascii_lowercase().contains("x-trace: stream-1"));

        // Read chunked request body until terminating 0\r\n\r\n.
        let mut raw_body = Vec::new();
        while !raw_body.ends_with(b"0\r\n\r\n") {
            raw_body.push(stream.read_u8().await.unwrap());
        }
        let raw_str = String::from_utf8(raw_body).unwrap();
        assert!(raw_str.contains("chunk-one"), "{raw_str}");
        assert!(raw_str.contains("chunk-two"), "{raw_str}");

        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        for piece in server_payload.chunks(32 * 1024) {
            stream
                .write_all(format!("{:x}\r\n", piece.len()).as_bytes())
                .await
                .unwrap();
            stream.write_all(piece).await.unwrap();
            stream.write_all(b"\r\n").await.unwrap();
        }
        stream.write_all(b"0\r\n\r\n").await.unwrap();
    });

    let client = Client::plain();
    let chunks: Vec<Result<Frame<Bytes>, std::io::Error>> = vec![
        Ok(Frame::data(Bytes::from_static(b"chunk-one"))),
        Ok(Frame::data(Bytes::from_static(b"chunk-two"))),
    ];
    let req = http::Request::builder()
        .method(http::Method::POST)
        .uri(format!("http://{addr}/stream"))
        .header("x-trace", "stream-1")
        .body(boxed_body(StreamBody::new(futures_util::stream::iter(
            chunks,
        ))))
        .unwrap();

    let mut resp = client
        .send(
            req,
            RequestOptions {
                timeout: Duration::from_secs(5),
                dial_policy: DialPolicy::MarkedDirect,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), http::StatusCode::OK);

    let mut collected = Vec::new();
    let mut chunk_count = 0usize;
    while let Some(chunk) = resp.body_mut().chunk().await.unwrap() {
        chunk_count += 1;
        collected.extend_from_slice(&chunk);
    }
    assert!(
        chunk_count >= 2,
        "expected streamed chunks, got {chunk_count}"
    );
    assert_eq!(collected, large_payload);
    server.await.unwrap();
}

#[tokio::test]
async fn via_outbound_https_verifies_san_and_fails_closed_on_mismatch_or_untrusted() {
    let (client, acceptor) = build_test_tls_pair(vec!["api.honk.test".to_owned()]);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server_acceptor = Arc::clone(&acceptor);
    let server = tokio::spawn(async move {
        // 1) Valid matching SAN request
        let (tcp, _) = listener.accept().await.unwrap();
        let mut tls = tokio_boring::accept(&server_acceptor, tcp).await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(tls.read_u8().await.unwrap());
        }
        let head_str = String::from_utf8(head).unwrap();
        assert!(head_str.starts_with("GET /ok HTTP/1.1\r\n"), "{head_str}");
        tls.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
            .await
            .unwrap();
        let _ = tls.shutdown().await;

        // 2) Wrong SAN -> client must abort TLS handshake before sending any request
        let (tcp, _) = listener.accept().await.unwrap();
        if let Ok(mut tls) = tokio_boring::accept(&server_acceptor, tcp).await {
            let mut b = [0u8; 1];
            assert!(matches!(tls.read(&mut b).await, Ok(0) | Err(_)));
        }

        // 3) Untrusted cert (default Client::new()) -> client must abort TLS handshake
        let (tcp, _) = listener.accept().await.unwrap();
        if let Ok(mut tls) = tokio_boring::accept(&server_acceptor, tcp).await {
            let mut b = [0u8; 1];
            assert!(matches!(tls.read(&mut b).await, Ok(0) | Err(_)));
        }
    });

    let recorded = Arc::new(Mutex::new(Vec::new()));
    let dialer = Arc::new(LoopbackDialer {
        target: addr,
        recorded_hosts: Arc::clone(&recorded),
    });

    // 1) Trusted root + matching SAN succeeds via DialPolicy::ViaOutbound
    let ok_req = http::Request::builder()
        .method(http::Method::GET)
        .uri("https://api.honk.test/ok")
        .body(empty_body())
        .unwrap();
    let resp = client
        .send(
            ok_req,
            RequestOptions {
                timeout: Duration::from_secs(5),
                dial_policy: DialPolicy::ViaOutbound(Arc::clone(&dialer) as Arc<dyn RoutedDialer>),
            },
        )
        .await
        .unwrap();
    let reply = read(
        resp,
        |_, _| true,
        Deadline::from(tokio::time::Instant::now() + Duration::from_secs(5)),
        1024,
    )
    .await
    .unwrap();
    assert_eq!(&*reply.body, b"ok");
    assert_eq!(recorded.lock()[0], ("api.honk.test".to_owned(), 443));

    // 2) Trusted root + mismatched SAN fails closed
    let bad_san_req = http::Request::builder()
        .method(http::Method::GET)
        .uri("https://wrong.honk.test/ok?secret=topsecret")
        .body(empty_body())
        .unwrap();
    let err = client
        .send(
            bad_san_req,
            RequestOptions {
                timeout: Duration::from_secs(5),
                dial_policy: DialPolicy::ViaOutbound(Arc::clone(&dialer) as Arc<dyn RoutedDialer>),
            },
        )
        .await
        .err()
        .expect("wrong SAN must fail closed");
    let err_text = format!("{err:#}");
    assert!(err_text.contains("TLS handshake failed"), "{err_text}");
    assert!(!err_text.contains("topsecret"), "{err_text}");

    // 3) Default system root client rejects self-signed cert (fail closed)
    let default_client = Client::new().unwrap();
    let untrusted_req = http::Request::builder()
        .method(http::Method::GET)
        .uri("https://api.honk.test/ok?token=dontleak")
        .body(empty_body())
        .unwrap();
    let err = default_client
        .send(
            untrusted_req,
            RequestOptions {
                timeout: Duration::from_secs(5),
                dial_policy: DialPolicy::ViaOutbound(dialer),
            },
        )
        .await
        .err()
        .expect("self-signed cert must be rejected by default client");
    let err_text = format!("{err:#}");
    assert!(err_text.contains("TLS handshake failed"), "{err_text}");
    assert!(!err_text.contains("dontleak"), "{err_text}");

    server.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn transport_enforces_timeout_without_leaking_url_secrets() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let _accept = tokio::spawn(async move {
        let (_stream, _) = listener.accept().await.unwrap();
        // Hold open silently without responding.
        futures_util::future::pending::<()>().await;
    });

    let client = Client::plain();
    let req = http::Request::builder()
        .method(http::Method::POST)
        .uri(format!("http://{addr}/slow?token=verysecret"))
        .body(full_body("payload"))
        .unwrap();
    let err = client
        .send(
            req,
            RequestOptions {
                timeout: Duration::from_secs(2),
                dial_policy: DialPolicy::MarkedDirect,
            },
        )
        .await
        .err()
        .expect("silent server must time out");
    let err_text = format!("{err:#}");
    assert!(err_text.contains("download_timeout"), "{err_text}");
    assert!(!err_text.contains("verysecret"), "{err_text}");
}

#[test]
fn client_new_builds_tls_config() {
    assert!(Client::new().is_ok());
}

#[test]
fn redirect_refusal_blocks_localhost_and_cgnat_literals() {
    let origin = url::Url::parse("https://lists.example/a.srs").unwrap();
    for blocked in [
        "https://localhost/a.srs",
        "https://LOCALHOST./a.srs",
        "https://sub.localhost/a.srs",
        "https://100.64.0.1/a.srs",
        "https://100.127.255.254/a.srs",
        "https://[::ffff:100.64.0.1]/a.srs",
    ] {
        let next = url::Url::parse(blocked).unwrap();
        assert!(
            redirect_refusal(&origin, &next).is_some(),
            "expected redirect to {blocked} to be refused"
        );
    }
    let public = url::Url::parse("https://100.128.0.1/a.srs").unwrap();
    assert!(redirect_refusal(&origin, &public).is_none());
}

#[test]
fn redact_url_for_log_strips_credentials_path_query_and_fragment() {
    let url =
        url::Url::parse("https://user:pass@sub.example.com:8443/v1/sub?token=abc#frag").unwrap();
    let redacted = redact_url_for_log(&url);
    assert_eq!(redacted, "https://sub.example.com:8443");
    assert!(!redacted.contains("user"));
    assert!(!redacted.contains("pass"));
    assert!(!redacted.contains("token"));
    assert!(!redacted.contains("abc"));
}
