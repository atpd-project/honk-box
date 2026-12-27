use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{InboundMeta, InboundRouter, TargetAddr};

use super::vision::relay_vision;
use super::vision_handoff::copy_one_way;
use super::{
    ATYP_IPV4, CMD_MUX, CMD_TCP, VISION_CMD_CONTINUE, VISION_CMD_DIRECT, VISION_CMD_END,
    VISION_FLOW, VLESS_VERSION, VlessUser, handle_client,
};

#[tokio::test]
async fn copy_one_way_moves_every_byte_across_partial_writes_then_shuts_down() {
    let (mut client, mut relay_in) = tokio::io::duplex(1024);
    let (mut relay_out, mut target) = tokio::io::duplex(1024);
    let data: Vec<u8> = (0..300_000u32).map(|i| i as u8).collect();

    let send = data.clone();
    let writer = tokio::spawn(async move {
        client.write_all(&send).await.unwrap();
        client.shutdown().await.unwrap();
        client
    });
    let relay = tokio::spawn(async move { copy_one_way(&mut relay_in, &mut relay_out).await });

    let mut got = Vec::new();
    target.read_to_end(&mut got).await.unwrap();
    assert_eq!(got, data);
    relay.await.unwrap().unwrap();
    drop(writer.await.unwrap());
}

async fn upload_before_server_reply(pipe: usize) {
    let (client, server_client) = tokio::io::duplex(pipe);
    let (server_upstream, mut upstream) = tokio::io::duplex(pipe);
    let uuid = [0x11u8; 16];

    let relay = tokio::spawn(async move {
        relay_vision(server_client, &[], server_upstream, uuid, "test")
            .await
            .unwrap();
    });

    let payload: Vec<u8> = (0..120_000u32).map(|i| (i % 251) as u8).collect();
    let mut frame = Vec::new();
    frame.extend_from_slice(&uuid);
    frame.push(VISION_CMD_END);
    frame.extend_from_slice(&4u16.to_be_bytes());
    frame.extend_from_slice(&3u16.to_be_bytes());
    frame.extend_from_slice(&payload[..4]);
    frame.extend_from_slice(&[0xaa; 3]);
    frame.extend_from_slice(&payload[4..]);
    let (mut client_r, mut client_w) = tokio::io::split(client);
    let upload = tokio::spawn(async move {
        client_w.write_all(&frame).await.unwrap();
        client_w.flush().await.unwrap();
        client_w
    });

    let mut uploaded = vec![0u8; payload.len()];
    upstream.read_exact(&mut uploaded).await.unwrap();
    assert_eq!(uploaded, payload);

    let reply = b"vision-response-bytes";
    upstream.write_all(reply).await.unwrap();
    upstream.shutdown().await.unwrap();
    upload.await.unwrap().shutdown().await.unwrap();

    let mut resp_hdr = [0u8; 2 + 16 + 5];
    client_r.read_exact(&mut resp_hdr).await.unwrap();
    assert_eq!(&resp_hdr[..2], &[VLESS_VERSION, 0x00]);
    assert_eq!(&resp_hdr[2..18], &uuid);
    assert_eq!(resp_hdr[18], VISION_CMD_END);
    let content_len = u16::from_be_bytes([resp_hdr[19], resp_hdr[20]]) as usize;
    let pad_len = u16::from_be_bytes([resp_hdr[21], resp_hdr[22]]) as usize;
    assert_eq!(content_len, reply.len());
    let mut got_reply = vec![0u8; content_len + pad_len];
    client_r.read_exact(&mut got_reply).await.unwrap();
    assert_eq!(&got_reply[..content_len], reply);

    relay.await.unwrap();
}

#[tokio::test]
async fn vision_relay_handles_streaming_upload_before_server_reply() {
    upload_before_server_reply(256 * 1024).await;
}

#[tokio::test]
async fn vision_relay_handles_streaming_upload_through_small_pipes() {
    upload_before_server_reply(1024).await;
}

/// The target learns that a client whose frames are still padded finished its upload.
#[tokio::test]
async fn vision_relay_passes_the_end_of_a_padded_upload_on() {
    let (mut client, server_client) = tokio::io::duplex(4096);
    let (server_upstream, mut upstream) = tokio::io::duplex(4096);
    let uuid = [0x11u8; 16];
    let relay = tokio::spawn(async move {
        relay_vision(server_client, &[], server_upstream, uuid, "test").await
    });

    let mut frame = uuid.to_vec();
    frame.push(VISION_CMD_CONTINUE);
    frame.extend_from_slice(&[0, 4, 0, 0]);
    frame.extend_from_slice(b"ping");
    client.write_all(&frame).await.unwrap();
    client.shutdown().await.unwrap();

    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let mut upload = Vec::new();
        upstream.read_to_end(&mut upload).await.unwrap();
        assert_eq!(upload, b"ping");
        upstream.write_all(b"pong").await.unwrap();
        drop(upstream);
        let mut reply = Vec::new();
        client.read_to_end(&mut reply).await.unwrap();
        assert!(reply.windows(4).any(|part| part == b"pong"));
        relay.await.unwrap().unwrap();
    })
    .await
    .expect("the end of the upload reaches the target");
}

async fn download_while_client_stays_in_continue(pipe: usize) {
    let (mut client, server_client) = tokio::io::duplex(pipe);
    let (server_upstream, mut upstream) = tokio::io::duplex(pipe);
    let uuid = [0x22u8; 16];

    let relay = tokio::spawn(async move {
        relay_vision(server_client, &[], server_upstream, uuid, "test")
            .await
            .unwrap();
    });

    let req = b"GET /blob HTTP/1.1\r\n\r\n";
    let mut frame = Vec::new();
    frame.extend_from_slice(&uuid);
    frame.push(VISION_CMD_CONTINUE);
    frame.extend_from_slice(&(req.len() as u16).to_be_bytes());
    frame.extend_from_slice(&4u16.to_be_bytes());
    frame.extend_from_slice(req);
    frame.extend_from_slice(&[0xbb; 4]);
    client.write_all(&frame).await.unwrap();
    client.flush().await.unwrap();

    let mut got_req = vec![0u8; req.len()];
    upstream.read_exact(&mut got_req).await.unwrap();
    assert_eq!(&got_req, req);

    // Client keeps waiting in VISION_CMD_CONTINUE without closing or sending END
    // while upstream streams a large download and closes.
    let download: Vec<u8> = (0..120_000u32).map(|i| (i % 251) as u8).collect();
    let writer = tokio::spawn({
        let download = download.clone();
        async move {
            upstream.write_all(&download).await.unwrap();
            upstream.shutdown().await.unwrap();
        }
    });

    let mut resp_hdr = [0u8; 2 + 16 + 5];
    client.read_exact(&mut resp_hdr).await.unwrap();
    assert_eq!(&resp_hdr[..2], &[VLESS_VERSION, 0x00]);
    assert_eq!(&resp_hdr[2..18], &uuid);
    assert_eq!(resp_hdr[18], VISION_CMD_END);
    let first_len = u16::from_be_bytes([resp_hdr[19], resp_hdr[20]]) as usize;
    let pad_len = u16::from_be_bytes([resp_hdr[21], resp_hdr[22]]) as usize;

    let mut first_body = vec![0u8; first_len + pad_len];
    client.read_exact(&mut first_body).await.unwrap();
    let mut got = first_body[..first_len].to_vec();
    client.read_to_end(&mut got).await.unwrap();
    assert_eq!(got, download);

    writer.await.unwrap();
    client.shutdown().await.unwrap();
    relay.await.unwrap();
}

#[tokio::test]
async fn vision_relay_streams_download_while_client_stays_in_continue() {
    download_while_client_stays_in_continue(256 * 1024).await;
}

#[tokio::test]
async fn vision_relay_streams_download_through_small_pipes() {
    download_while_client_stays_in_continue(1024).await;
}

fn test_tls_pair(
    max_version: boring::ssl::SslVersion,
) -> (boring::ssl::SslAcceptor, boring::ssl::SslConnector) {
    use boring::asn1::Asn1Time;
    use boring::ec::{EcGroup, EcKey};
    use boring::hash::MessageDigest;
    use boring::nid::Nid;
    use boring::pkey::PKey;
    use boring::ssl::{SslAcceptor, SslConnector, SslMethod, SslVerifyMode};
    use boring::x509::{X509Builder, X509NameBuilder};

    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let ec = EcKey::generate(&group).unwrap();
    let pkey = PKey::from_ec_key(ec).unwrap();

    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", "localhost").unwrap();
    let name = name.build();

    let mut builder = X509Builder::new().unwrap();
    builder.set_version(2).unwrap();
    builder.set_subject_name(&name).unwrap();
    builder.set_issuer_name(&name).unwrap();
    builder.set_pubkey(&pkey).unwrap();
    builder
        .set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    builder
        .set_not_after(&Asn1Time::days_from_now(30).unwrap())
        .unwrap();
    builder.sign(&pkey, MessageDigest::sha256()).unwrap();
    let cert = builder.build();

    let mut acc = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
    acc.set_certificate(&cert).unwrap();
    acc.set_private_key(&pkey).unwrap();
    acc.set_max_proto_version(Some(max_version)).unwrap();
    acc.set_keylog_callback(honk_transport::tls::capture_tls13_keylog);

    let mut conn = SslConnector::builder(SslMethod::tls()).unwrap();
    conn.set_verify(SslVerifyMode::NONE);
    (acc.build(), conn.build())
}

fn tls13_client_hello_record() -> Vec<u8> {
    let mut body = vec![0x03, 0x03];
    body.extend_from_slice(&[0x11; 32]);
    body.push(0); // session id len
    body.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]); // TLS_AES_128_GCM_SHA256
    body.extend_from_slice(&[0x01, 0x00]); // null compression
    body.extend_from_slice(&[0x00, 0x07, 0x00, 0x2b, 0x00, 0x03, 0x02, 0x03, 0x04]);
    let hs_len = (body.len() as u32).to_be_bytes();
    let mut hs = vec![0x01, hs_len[1], hs_len[2], hs_len[3]];
    hs.extend_from_slice(&body);
    let mut rec = vec![0x16, 0x03, 0x01];
    rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    rec.extend_from_slice(&hs);
    rec
}

fn tls13_server_flight() -> Vec<u8> {
    // Minimal ServerHello with cipher 0x1301 + supported_versions=0x0304,
    // followed by a CCS record and an ApplicationData record.
    let mut sh_body = vec![0x03, 0x03];
    sh_body.extend_from_slice(&[0x22; 32]);
    sh_body.push(0); // session id len
    sh_body.extend_from_slice(&[0x13, 0x01, 0x00]); // cipher + compression
    sh_body.extend_from_slice(&[0x00, 0x06, 0x00, 0x2b, 0x00, 0x02, 0x03, 0x04]);
    let sh_len = (sh_body.len() as u32).to_be_bytes();
    let mut sh = vec![0x02, sh_len[1], sh_len[2], sh_len[3]];
    sh.extend_from_slice(&sh_body);
    let mut out = vec![0x16, 0x03, 0x03];
    out.extend_from_slice(&(sh.len() as u16).to_be_bytes());
    out.extend_from_slice(&sh);
    out.extend_from_slice(&[0x14, 0x03, 0x03, 0x00, 0x01, 0x01]);
    let app = b"server-finished-record";
    out.extend_from_slice(&[0x17, 0x03, 0x03]);
    out.extend_from_slice(&(app.len() as u16).to_be_bytes());
    out.extend_from_slice(app);
    out
}

#[tokio::test]
async fn vision_direct_splice_and_pipelined_raw_bytes_over_fast_tls() {
    let (acceptor, connector) = test_tls_pair(boring::ssl::SslVersion::TLS1_3);
    let client_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = client_listener.local_addr().unwrap();
    let upstream_addr = upstream_listener.local_addr().unwrap();
    let uuid = [0x33u8; 16];

    let server_task = tokio::spawn(async move {
        let (tcp, _) = client_listener.accept().await.unwrap();
        let mut fast = honk_transport::tls::accept_fast_tcp(&acceptor, tcp)
            .await
            .unwrap();
        assert!(fast.is_record13());
        fast.set_one_record_per_read(true);
        let upstream = tokio::net::TcpStream::connect(upstream_addr).await.unwrap();
        relay_vision(fast, &[], upstream, uuid, "test-vision-direct")
            .await
            .unwrap();
    });

    let raw_up: Vec<u8> = (0..(128 * 1024)).map(|i| (i % 251) as u8).collect();
    let raw_down: Vec<u8> = (0..(128 * 1024)).map(|i| ((i * 7) % 253) as u8).collect();
    let expected_hello = tls13_client_hello_record();
    let expected_app_up = b"inner-client-finished";
    let server_flight = tls13_server_flight();
    let expected_hello_up = expected_hello.clone();
    let server_flight_up = server_flight.clone();
    let expected_up_bulk = raw_up.clone();
    let send_down_bulk = raw_down.clone();

    let upstream_task = tokio::spawn(async move {
        let (mut sock, _) = upstream_listener.accept().await.unwrap();
        let mut got_hello = vec![0u8; expected_hello_up.len()];
        sock.read_exact(&mut got_hello).await.unwrap();
        assert_eq!(got_hello, expected_hello_up);

        sock.write_all(&server_flight_up).await.unwrap();
        sock.flush().await.unwrap();

        let mut got_app = vec![0u8; expected_app_up.len()];
        sock.read_exact(&mut got_app).await.unwrap();
        assert_eq!(&got_app, expected_app_up);

        let mut got_bulk = vec![0u8; expected_up_bulk.len()];
        sock.read_exact(&mut got_bulk).await.unwrap();
        assert_eq!(got_bulk, expected_up_bulk);

        sock.write_all(&send_down_bulk).await.unwrap();
        sock.shutdown().await.unwrap();
    });

    let client_tcp = tokio::net::TcpStream::connect(proxy_addr).await.unwrap();
    let cfg = connector.configure().unwrap();
    let mut tls_client = tokio_boring::connect(cfg, "localhost", client_tcp)
        .await
        .unwrap();

    let mut f1 = Vec::new();
    f1.extend_from_slice(&uuid);
    f1.push(VISION_CMD_CONTINUE);
    f1.extend_from_slice(&(expected_hello.len() as u16).to_be_bytes());
    f1.extend_from_slice(&2u16.to_be_bytes());
    f1.extend_from_slice(&expected_hello);
    f1.extend_from_slice(&[0xaa; 2]);
    tls_client.write_all(&f1).await.unwrap();
    tls_client.flush().await.unwrap();

    let mut resp_hdr = [0u8; 2 + 16 + 5];
    tls_client.read_exact(&mut resp_hdr).await.unwrap();
    assert_eq!(&resp_hdr[..2], &[VLESS_VERSION, 0x00]);
    assert_eq!(&resp_hdr[2..18], &uuid);
    assert_eq!(resp_hdr[18], VISION_CMD_DIRECT);
    let content_len = u16::from_be_bytes([resp_hdr[19], resp_hdr[20]]) as usize;
    let pad_len = u16::from_be_bytes([resp_hdr[21], resp_hdr[22]]) as usize;
    let mut first_body = vec![0u8; content_len + pad_len];
    tls_client.read_exact(&mut first_body).await.unwrap();
    assert_eq!(&first_body[..content_len], &server_flight);

    // Client now sends VISION_CMD_DIRECT + pipelines raw bulk bytes behind the TLS record.
    let mut f2 = Vec::new();
    f2.push(VISION_CMD_DIRECT);
    f2.extend_from_slice(&(expected_app_up.len() as u16).to_be_bytes());
    f2.extend_from_slice(&3u16.to_be_bytes());
    f2.extend_from_slice(expected_app_up);
    f2.extend_from_slice(&[0xbb; 3]);
    tls_client.write_all(&f2).await.unwrap();
    tls_client.flush().await.unwrap();

    tls_client.get_mut().write_all(&raw_up).await.unwrap();
    tls_client.get_mut().flush().await.unwrap();

    let mut got_down = Vec::new();
    tls_client
        .get_mut()
        .read_to_end(&mut got_down)
        .await
        .unwrap();
    assert_eq!(got_down, raw_down);

    tls_client.get_mut().shutdown().await.unwrap();
    upstream_task.await.unwrap();
    server_task.await.unwrap();
}

#[tokio::test]
async fn vision_non_tls_uses_end_and_rejects_unexpected_direct_on_tls12_fallback() {
    // 1) Non-TLS upstream stays on VISION_CMD_END + outer TLS 1.3.
    let (acceptor, connector) = test_tls_pair(boring::ssl::SslVersion::TLS1_3);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let uuid = [0x44u8; 16];

    let (server_upstream, mut upstream) = tokio::io::duplex(64 * 1024);
    let server_task = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut fast = honk_transport::tls::accept_fast_tcp(&acceptor, tcp)
            .await
            .unwrap();
        fast.set_one_record_per_read(true);
        relay_vision(fast, &[], server_upstream, uuid, "test-end")
            .await
            .unwrap();
    });

    let client_tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
    let mut tls_client =
        tokio_boring::connect(connector.configure().unwrap(), "localhost", client_tcp)
            .await
            .unwrap();
    let mut req_frame = Vec::new();
    req_frame.extend_from_slice(&uuid);
    req_frame.push(VISION_CMD_END);
    req_frame.extend_from_slice(&14u16.to_be_bytes());
    req_frame.extend_from_slice(&0u16.to_be_bytes());
    req_frame.extend_from_slice(b"GET / HTTP/1.1");
    tls_client.write_all(&req_frame).await.unwrap();
    tls_client.flush().await.unwrap();

    let mut got_req = [0u8; 14];
    upstream.read_exact(&mut got_req).await.unwrap();
    assert_eq!(&got_req, b"GET / HTTP/1.1");

    upstream
        .write_all(b"HTTP/1.1 200 OK\r\n\r\n")
        .await
        .unwrap();
    upstream.shutdown().await.unwrap();

    let mut resp_hdr = [0u8; 2 + 16 + 5];
    tls_client.read_exact(&mut resp_hdr).await.unwrap();
    assert_eq!(resp_hdr[18], VISION_CMD_END);
    let len = u16::from_be_bytes([resp_hdr[19], resp_hdr[20]]) as usize;
    let pad = u16::from_be_bytes([resp_hdr[21], resp_hdr[22]]) as usize;
    let mut body = vec![0u8; len + pad];
    tls_client.read_exact(&mut body).await.unwrap();
    assert_eq!(&body[..len], b"HTTP/1.1 200 OK\r\n\r\n");

    tls_client.shutdown().await.unwrap();
    server_task.await.unwrap();

    // 2) Unexpected VISION_CMD_DIRECT on TLS 1.2 fallback must fail closed.
    let (acc12, conn12) = test_tls_pair(boring::ssl::SslVersion::TLS1_2);
    let l12 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let a12 = l12.local_addr().unwrap();
    let (srv_u12, _u12) = tokio::io::duplex(4096);
    let srv12 = tokio::spawn(async move {
        let (tcp, _) = l12.accept().await.unwrap();
        let fast = honk_transport::tls::accept_fast_tcp(&acc12, tcp)
            .await
            .unwrap();
        assert!(!fast.is_record13());
        relay_vision(fast, &[], srv_u12, uuid, "test-tls12").await
    });

    let c12 = tokio::net::TcpStream::connect(a12).await.unwrap();
    let mut tc12 = tokio_boring::connect(conn12.configure().unwrap(), "localhost", c12)
        .await
        .unwrap();
    let mut bad = Vec::new();
    bad.extend_from_slice(&uuid);
    bad.push(VISION_CMD_DIRECT);
    bad.extend_from_slice(&0u16.to_be_bytes());
    bad.extend_from_slice(&0u16.to_be_bytes());
    tc12.write_all(&bad).await.unwrap();
    tc12.flush().await.unwrap();

    let err = srv12.await.unwrap().unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
}

struct RejectingRouter;

#[async_trait::async_trait]
impl InboundRouter for RejectingRouter {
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
        _target: &TargetAddr,
    ) -> io::Result<Arc<dyn honk_adapter::PacketTransport>> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "unused"))
    }
}

fn vision_request(uuid: [u8; 16], cmd: u8) -> Vec<u8> {
    let mut req = vec![VLESS_VERSION];
    req.extend_from_slice(&uuid);
    req.push((2 + VISION_FLOW.len()) as u8);
    req.push(0x0a);
    req.push(VISION_FLOW.len() as u8);
    req.extend_from_slice(VISION_FLOW.as_bytes());
    req.push(cmd);
    req
}

struct EchoRouter;

#[async_trait::async_trait]
impl InboundRouter for EchoRouter {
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
        let TargetAddr::Ip(target) = target else {
            return Err(io::Error::new(io::ErrorKind::Unsupported, "unused"));
        };
        let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
        socket.connect(target).await?;
        Ok(Arc::new(honk_adapter::UdpSocketTransport::new(
            Arc::new(socket),
            *target,
        )))
    }
}

/// #293: a Vision client pads the XUDP frames too, in both directions.
#[tokio::test]
async fn xudp_with_the_vision_flow_is_unpadded_and_padded() {
    let echo = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let echo_addr = echo.local_addr().unwrap();
    let echo_task = tokio::spawn(async move {
        let mut buf = [0u8; 2048];
        loop {
            let (n, from) = echo.recv_from(&mut buf).await.unwrap();
            echo.send_to(&buf[..n], from).await.unwrap();
        }
    });

    let (mut client, server) = tokio::io::duplex(64 * 1024);
    let uuid = [0x66u8; 16];
    let users = vec![VlessUser {
        name: "vision".to_string(),
        uuid,
        vision: true,
    }];
    let peer: SocketAddr = "127.0.0.1:40000".parse().unwrap();
    let server = tokio::spawn(async move {
        handle_client(
            server,
            peer,
            &users,
            "test-vless",
            false,
            Arc::new(EchoRouter),
        )
        .await
    });

    let mut address = vec![0x02];
    address.extend_from_slice(&echo_addr.port().to_be_bytes());
    address.push(ATYP_IPV4);
    address.extend_from_slice(&[127, 0, 0, 1]);
    let xudp = |status: u8| {
        let mut frame = Vec::new();
        frame.extend_from_slice(&(4 + address.len() as u16).to_be_bytes());
        frame.extend_from_slice(&[0, 0, status, 0x01]);
        frame.extend_from_slice(&address);
        frame.extend_from_slice(&4u16.to_be_bytes());
        frame.extend_from_slice(b"ping");
        frame
    };

    let mut req = vision_request(uuid, CMD_MUX);
    req.extend_from_slice(&uuid);
    let new = xudp(0x01);
    req.push(VISION_CMD_CONTINUE);
    req.extend_from_slice(&(new.len() as u16).to_be_bytes());
    req.extend_from_slice(&7u16.to_be_bytes());
    req.extend_from_slice(&new);
    req.extend_from_slice(&[0xcc; 7]);
    client.write_all(&req).await.unwrap();

    let reply = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let mut head = [0u8; 2 + 16 + 5];
        client.read_exact(&mut head).await.unwrap();
        assert_eq!(&head[..2], &[VLESS_VERSION, 0x00]);
        assert_eq!(&head[2..18], &uuid);
        let content = u16::from_be_bytes([head[19], head[20]]) as usize;
        let padding = u16::from_be_bytes([head[21], head[22]]) as usize;
        let mut body = vec![0u8; content + padding];
        client.read_exact(&mut body).await.unwrap();
        body.truncate(content);
        body
    })
    .await
    .expect("a padded reply");
    assert_eq!(reply, xudp(0x02));

    drop(client);
    tokio::time::timeout(std::time::Duration::from_secs(10), server)
        .await
        .expect("the session ends with its client")
        .unwrap()
        .ok();
    echo_task.abort();
}

#[tokio::test]
async fn client_vision_flow_rejected_when_user_vision_disabled() {
    let mut tcp = vision_request([0x55u8; 16], CMD_TCP);
    tcp.extend_from_slice(&80u16.to_be_bytes());
    tcp.push(ATYP_IPV4);
    tcp.extend_from_slice(&[127, 0, 0, 1]);
    vision_flow_is_rejected(tcp).await;
    vision_flow_is_rejected(vision_request([0x55u8; 16], CMD_MUX)).await;
}

async fn vision_flow_is_rejected(req: Vec<u8>) {
    let (mut client, server) = tokio::io::duplex(1024);
    let uuid = [0x55u8; 16];
    let users = vec![VlessUser {
        name: "no-vision".to_string(),
        uuid,
        vision: false,
    }];
    let peer: SocketAddr = "127.0.0.1:40000".parse().unwrap();

    let client_task = tokio::spawn(async move {
        client.write_all(&req).await.unwrap();
        client.flush().await.unwrap();
    });

    let err = handle_client(
        server,
        peer,
        &users,
        "test-vless",
        false,
        Arc::new(RejectingRouter),
    )
    .await
    .unwrap_err();
    client_task.await.unwrap();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    assert!(
        err.to_string()
            .contains("vless vision flow is not enabled for this user"),
        "unexpected error: {err}"
    );
}

#[tokio::test]
async fn routing_sees_the_client_address_from_the_proxy_protocol() {
    struct SourceRouter(tokio::sync::mpsc::UnboundedSender<SocketAddr>);

    #[async_trait::async_trait]
    impl InboundRouter for SourceRouter {
        async fn open_tcp(
            &self,
            meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            self.0.send(meta.src_addr).unwrap();
            Err(io::ErrorKind::Unsupported.into())
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Arc<dyn honk_adapter::PacketTransport>> {
            Err(io::ErrorKind::Unsupported.into())
        }
    }

    let probe = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let listen = probe.local_addr().unwrap();
    drop(probe);
    let cfg = honk_config::inbound::VlessInboundConfig {
        tag: "in".into(),
        uuid: Some("11111111-1111-1111-1111-111111111111".into()),
        proxy_protocol_trusted: vec!["127.0.0.1".into()],
        ..Default::default()
    };
    let (sources, mut seen) = tokio::sync::mpsc::unbounded_channel();
    let (_stop, shutdown) = crate::InboundShutdown::new_pair();
    let (inbound, h3_endpoint) = super::spawn(
        cfg,
        listen,
        Arc::new(SourceRouter(sources)),
        tokio_util::task::TaskTracker::new(),
        shutdown,
    )
    .await
    .unwrap();

    let mut wire = b"PROXY TCP4 198.51.100.10 203.0.113.20 54321 443\r\n".to_vec();
    wire.push(VLESS_VERSION);
    wire.extend_from_slice(&[0x11; 16]);
    wire.extend_from_slice(&[0, CMD_TCP, 0, 80, ATYP_IPV4, 192, 0, 2, 1]);
    let mut client = tokio::net::TcpStream::connect(listen).await.unwrap();
    client.write_all(&wire).await.unwrap();
    let source = tokio::time::timeout(std::time::Duration::from_secs(5), seen.recv()).await;
    assert_eq!(
        source.unwrap().unwrap(),
        "198.51.100.10:54321".parse().unwrap()
    );
    if let Some(ep) = h3_endpoint {
        ep.close(quinn::VarInt::from_u32(0), b"test");
    }
    for task in inbound {
        task.abort();
    }
}
