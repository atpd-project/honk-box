use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_tsubasa::{
    ClientConfig, DefaultUdpSocketFactory, Error, IncomingStream, ObfsMode, ServerConfig,
    StreamMux, TsubasaClient, TsubasaServer, is_blocked_metadata_ip,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

async fn spawn_echo_server(
    config: ServerConfig,
) -> (
    SocketAddr,
    CancellationToken,
    mpsc::UnboundedReceiver<(String, String)>,
) {
    let sock = Arc::new(
        UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
            .await
            .unwrap(),
    );
    let addr = sock.local_addr().unwrap();
    let shutdown = CancellationToken::new();
    let server_sd = shutdown.clone();
    let (obs_tx, obs_rx) = mpsc::unbounded_channel();

    tokio::spawn(async move {
        let server = TsubasaServer::new(config);
        let _ = server
            .serve(
                vec![sock],
                move |incoming| {
                    let obs = obs_tx.clone();
                    async move {
                        match incoming {
                            IncomingStream::Tcp {
                                target,
                                user,
                                mut stream,
                            } => {
                                let _ = obs.send((user, target));
                                let mut buf = vec![0u8; 16384];
                                loop {
                                    match stream.read(&mut buf).await {
                                        Ok(0) => break,
                                        Ok(n) => {
                                            if stream.write_all(&buf[..n]).await.is_err() {
                                                break;
                                            }
                                        }
                                        Err(_) => break,
                                    }
                                }
                                let _ = stream.shutdown().await;
                            }
                            IncomingStream::Udp {
                                target,
                                user,
                                datagram,
                            } => {
                                let _ = obs.send((user, format!("udp:{target}")));
                                while let Ok(pkt) = datagram.recv().await {
                                    if datagram.send(&pkt).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                },
                server_sd,
            )
            .await;
    });

    (addr, shutdown, obs_rx)
}

#[tokio::test]
async fn tcp_concurrent_echo_and_multi_mb_transfer_plain_and_tls_obfs() {
    for obfs in [ObfsMode::None, ObfsMode::Tls, ObfsMode::Random] {
        let server_cfg = ServerConfig::new(vec![("alice".into(), "shared-secret-pw".into())]);
        let (addr, shutdown, mut obs_rx) = spawn_echo_server(server_cfg).await;

        let mut client_cfg = ClientConfig::new(addr, "shared-secret-pw");
        client_cfg.obfs = obfs;
        // Exercise MAXDATA flow-control credit replenishment with a 256 KiB stream window.
        client_cfg.stream_window = 256 * 1024;
        client_cfg.conn_window = 512 * 1024;

        let client = Arc::new(TsubasaClient::new(
            client_cfg,
            Arc::new(DefaultUdpSocketFactory),
        ));

        // 1. Concurrent TCP echo across 12 streams sharing one session.
        let mut tasks = Vec::new();
        for i in 0..12usize {
            let c = Arc::clone(&client);
            tasks.push(tokio::spawn(async move {
                let mut stream = c
                    .open_tcp(&format!("echo-{i}.example:8080"))
                    .await
                    .expect("open tcp");
                let payload = format!("hello-stream-{i}-obfs-{obfs:?}").repeat(64);
                stream.write_all(payload.as_bytes()).await.unwrap();
                stream.shutdown().await.unwrap();

                let mut got = Vec::new();
                stream.read_to_end(&mut got).await.unwrap();
                assert_eq!(got, payload.as_bytes());
            }));
        }
        for t in tasks {
            t.await.unwrap();
        }

        // Verify user attribution was observed on server.
        let (user, _target) = obs_rx.recv().await.unwrap();
        assert_eq!(user, "alice");

        // 2. Multi-MB transfer (2 MiB) on plain and TLS obfs (exceeding stream & conn windows).
        if matches!(obfs, ObfsMode::None | ObfsMode::Tls) {
            let total_bytes = 2 * 1024 * 1024;
            let data: Vec<u8> = (0..total_bytes)
                .map(|i: usize| (i.wrapping_mul(31) ^ (i >> 8)) as u8)
                .collect();
            let stream = client.open_tcp("bulk.example:443").await.unwrap();
            let (mut reader, mut writer) = tokio::io::split(stream);

            let send_data = data.clone();
            let write_task = tokio::spawn(async move {
                writer.write_all(&send_data).await.unwrap();
                writer.shutdown().await.unwrap();
            });

            let mut received = Vec::with_capacity(total_bytes);
            reader.read_to_end(&mut received).await.unwrap();
            write_task.await.unwrap();
            assert_eq!(received.len(), data.len());
            assert_eq!(received, data);
        }

        client.close().await;
        shutdown.cancel();
    }
}

/// The client retries after 250 ms. A lost first response must not lock it out, and neither must
/// a first response that arrives after the retry.
#[tokio::test]
async fn handshake_survives_a_lost_or_late_first_response() {
    for obfs in [ObfsMode::None, ObfsMode::Tls, ObfsMode::Random] {
        for late in [false, true] {
            let server_cfg = ServerConfig::new(vec![("alice".into(), "shared-secret-pw".into())]);
            let (server, shutdown, _obs_rx) = spawn_echo_server(server_cfg).await;
            let front = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let back = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let addr = front.local_addr().unwrap();
            let relay = tokio::spawn(async move {
                let (mut up, mut down) = (vec![0u8; 65536], vec![0u8; 65536]);
                let (mut client, mut inits, mut held) = (None, 0, None);
                loop {
                    tokio::select! {
                        r = front.recv_from(&mut up) => {
                            let (n, from) = r.unwrap();
                            client = Some(from);
                            inits += 1;
                            back.send_to(&up[..n], server).await.unwrap();
                        }
                        r = back.recv_from(&mut down) => {
                            let (n, _) = r.unwrap();
                            let pkt = down[..n].to_vec();
                            if inits == 1 {
                                held = Some(pkt);
                                continue;
                            }
                            // Late: the first response wins the race against the second.
                            if late && let Some(first) = held.take() {
                                front.send_to(&first, client.unwrap()).await.unwrap();
                            }
                            front.send_to(&pkt, client.unwrap()).await.unwrap();
                        }
                    }
                }
            });

            let mut client_cfg = ClientConfig::new(addr, "shared-secret-pw");
            client_cfg.obfs = obfs;
            let client = TsubasaClient::new(client_cfg, Arc::new(DefaultUdpSocketFactory));
            let echo = async {
                let mut stream = client.open_tcp("echo.example:80").await.unwrap();
                stream.write_all(b"hello").await.unwrap();
                let mut got = [0u8; 5];
                stream.read_exact(&mut got).await.unwrap();
                assert_eq!(&got, b"hello");
            };
            tokio::time::timeout(Duration::from_secs(10), echo)
                .await
                .unwrap_or_else(|_| panic!("no echo: obfs={obfs:?} late={late}"));
            relay.abort();
            shutdown.cancel();
        }
    }
}

#[tokio::test]
async fn udp_datagram_echo_and_oversized_fragmentation() {
    let server_cfg = ServerConfig::new(vec![("bob".into(), "udp-test-secret".into())]);
    let (addr, shutdown, mut obs_rx) = spawn_echo_server(server_cfg).await;

    let mut client_cfg = ClientConfig::new(addr, "udp-test-secret");
    client_cfg.obfs = ObfsMode::Tls;
    let client = TsubasaClient::new(client_cfg, Arc::new(DefaultUdpSocketFactory));

    let dgram = client.open_udp("1.1.1.1:53").await.unwrap();

    // Small single-packet datagram.
    dgram.send(b"dns-query-payload").await.unwrap();
    let reply = tokio::time::timeout(Duration::from_secs(5), dgram.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&reply[..], b"dns-query-payload");

    // Oversized datagram (8 KiB) requiring DatagramFragment splitting & reassembly.
    let big: Vec<u8> = (0..8192).map(|i| (i * 17 + 3) as u8).collect();
    dgram.send(&big).await.unwrap();
    let big_reply = tokio::time::timeout(Duration::from_secs(5), dgram.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(big_reply.len(), big.len());
    assert_eq!(&big_reply[..], &big[..]);

    let (user, target) = obs_rx.recv().await.unwrap();
    assert_eq!(user, "bob");
    assert_eq!(target, "udp:1.1.1.1:53");

    dgram.close();
    client.close().await;
    shutdown.cancel();
}

#[tokio::test]
async fn tcp_then_udp_on_same_session() {
    let server_cfg = ServerConfig::new(vec![("alice".into(), "shared-tcp-udp".into())]);
    let (addr, shutdown, _obs_rx) = spawn_echo_server(server_cfg).await;
    let client_cfg = ClientConfig::new(addr, "shared-tcp-udp");
    let client = TsubasaClient::new(client_cfg, Arc::new(DefaultUdpSocketFactory));

    let mut s = client.open_tcp("198.51.100.10:443").await.unwrap();
    s.write_all(b"tcp-first").await.unwrap();
    let mut buf = [0u8; 9];
    s.read_exact(&mut buf).await.unwrap();
    assert_eq!(&buf, b"tcp-first");

    let dgram = client.open_udp("198.51.100.10:53").await.unwrap();
    dgram.send(b"udp-second").await.unwrap();
    let reply = tokio::time::timeout(Duration::from_secs(5), dgram.recv())
        .await
        .expect("udp recv timeout")
        .expect("udp recv ok");
    assert_eq!(&reply[..], b"udp-second");

    client.close().await;
    shutdown.cancel();
}

#[tokio::test]
async fn multi_user_auth_wrong_password_silent_drop_and_metadata_ssrf_guard() {
    assert!(is_blocked_metadata_ip("169.254.169.254".parse().unwrap()));
    assert!(!is_blocked_metadata_ip("8.8.8.8".parse().unwrap()));

    let server_cfg = ServerConfig::new(vec![
        ("alice".into(), "alice-pw-1".into()),
        ("bob".into(), "bob-pw-2".into()),
    ]);
    let (addr, shutdown, mut obs_rx) = spawn_echo_server(server_cfg).await;

    // 1. Wrong password must be silently dropped and time out.
    let mut bad_cfg = ClientConfig::new(addr, "completely-wrong-pw");
    bad_cfg.handshake_timeout = Duration::from_millis(600);
    let bad_client = TsubasaClient::new(bad_cfg, Arc::new(DefaultUdpSocketFactory));
    let err = bad_client.open_tcp("example.com:80").await.unwrap_err();
    assert!(matches!(err, Error::HandshakeTimeout));

    // 2. Both alice and bob authenticate and get their respective usernames.
    let alice = TsubasaClient::new(
        ClientConfig::new(addr, "alice-pw-1"),
        Arc::new(DefaultUdpSocketFactory),
    );
    let mut s_alice = alice.open_tcp("a.example:80").await.unwrap();
    s_alice.write_all(b"hi-alice").await.unwrap();
    s_alice.shutdown().await.unwrap();
    let mut buf = Vec::new();
    s_alice.read_to_end(&mut buf).await.unwrap();
    assert_eq!(buf, b"hi-alice");
    assert_eq!(
        obs_rx.recv().await.unwrap(),
        ("alice".to_string(), "a.example:80".to_string())
    );

    let bob = TsubasaClient::new(
        ClientConfig::new(addr, "bob-pw-2"),
        Arc::new(DefaultUdpSocketFactory),
    );
    let mut s_bob = bob.open_tcp("b.example:80").await.unwrap();
    s_bob.write_all(b"hi-bob").await.unwrap();
    s_bob.shutdown().await.unwrap();
    let mut buf2 = Vec::new();
    s_bob.read_to_end(&mut buf2).await.unwrap();
    assert_eq!(buf2, b"hi-bob");
    assert_eq!(
        obs_rx.recv().await.unwrap(),
        ("bob".to_string(), "b.example:80".to_string())
    );

    // 3. Cloud metadata IP (169.254.169.254:80) is rejected by server SSRF guard with RESET.
    let mut meta_stream = alice.open_tcp("169.254.169.254:80").await.unwrap();
    let _ = meta_stream.write_all(b"GET /latest/meta-data/").await;
    let mut resp = [0u8; 64];
    let read_res = tokio::time::timeout(Duration::from_secs(3), meta_stream.read(&mut resp))
        .await
        .expect("reset arrived in time");
    assert!(read_res.is_err());

    alice.close().await;
    bob.close().await;
    shutdown.cancel();
}

#[tokio::test]
async fn stripe_fec_recovers_simulated_packet_loss_without_retransmit() {
    // Direct MuxDriver <-> MuxDriver test: drop 2 packets out of every 8-packet stripe
    // (25% loss) and verify stripe FEC recovers them immediately without waiting for RTO.
    let token = 0x1234_5678;
    let (tx_mux, mut tx_driver) = StreamMux::new(
        Role::Initiator,
        token,
        1350,
        true,
        true,
        4 * 1024 * 1024,
        16 * 1024 * 1024,
        None,
    );
    let (accept_tx, mut accept_rx) = mpsc::unbounded_channel();
    let (_rx_mux, mut rx_driver) = StreamMux::new(
        Role::Responder,
        token,
        1350,
        true,
        true,
        4 * 1024 * 1024,
        16 * 1024 * 1024,
        Some(accept_tx),
    );

    let mut client_stream = tx_mux.open_tcp("fec.example:443").await_or_sync_open();
    // Write 256 KiB (> 190 packets -> 4+ full 48-packet stripes).
    let payload: Vec<u8> = (0..262_144).map(|i| (i * 13 + 7) as u8).collect();
    client_stream.write_all(&payload).await.unwrap();
    client_stream.shutdown().await.unwrap();

    // Flush all outbound packets (including proactive LREPAIR packets per stripe).
    let mut pkts = Vec::new();
    for _ in 0..16 {
        let batch = tx_driver.poll_outbound().unwrap();
        if batch.is_empty() {
            break;
        }
        pkts.extend(batch);
    }
    // Advance slightly past STRIPE_FLUSH_DELAY for any partial trailing stripe.
    tokio::time::sleep(Duration::from_millis(12)).await;
    pkts.extend(tx_driver.poll_outbound().unwrap());

    // Deliver packets to rx_driver, dropping 2 source packets (stripe indices 2 and 5)
    // in every full stripe while keeping repairs intact.
    let mut dropped = 0usize;
    for pkt in pkts {
        let should_drop = match &pkt.frame {
            honk_proto_tsubasa::wire::OuterFrame::Stream { packet, .. } => {
                if let Ok(sp) = honk_proto_tsubasa::stream_wire::StreamPacket::decode(packet) {
                    matches!(sp.membership, Some(m) if m.index == 2 || m.index == 5)
                } else {
                    false
                }
            }
            _ => false,
        };
        if should_drop {
            dropped += 1;
            continue;
        }
        rx_driver.on_outer_packet(pkt).unwrap();
    }
    assert!(dropped >= 6, "expected >=6 dropped packets, got {dropped}");
    assert_eq!(
        rx_driver.fec_recovered_packets(),
        dropped as u64,
        "expected FEC to recover all {dropped} dropped source packets"
    );
    assert!(!rx_driver.take_tally_sent());
    rx_driver.poll_outbound().unwrap();
    assert!(rx_driver.take_tally_sent());

    // Read all bytes from the accepted server stream and verify byte-for-byte equality.
    let flow = accept_rx.recv().await.unwrap();
    let mut server_stream = match flow {
        honk_tsubasa::mux::AcceptedFlow::Tcp { stream, .. } => stream,
        _ => panic!("expected TCP stream"),
    };
    let mut received = Vec::new();
    server_stream.read_to_end(&mut received).await.unwrap();
    assert_eq!(received, payload);
}

#[tokio::test]
async fn server_mux_without_a_token_does_not_wake_itself() {
    let (_mux, mut driver) = StreamMux::new(
        Role::Responder,
        0,
        1350,
        true,
        true,
        4 * 1024 * 1024,
        16 * 1024 * 1024,
        None,
    );
    assert!(driver.poll_outbound().unwrap().is_empty());
    let wake = driver.wake_notifier();
    assert!(
        tokio::time::timeout(Duration::from_millis(50), wake.notified())
            .await
            .is_err(),
        "queued control frames must not wake the loop before the token is known"
    );
}

#[tokio::test]
async fn a_slow_peer_is_not_sent_everything_twice() {
    const ONE_WAY: Duration = Duration::from_millis(200);
    let new_mux =
        |role, accept_tx| StreamMux::new(role, 7, 1350, false, true, 1 << 20, 1 << 22, accept_tx);
    let (accept_tx, _accept_rx) = mpsc::unbounded_channel();
    let (tx_mux, mut tx_driver) = new_mux(Role::Initiator, None);
    let (_rx_mux, mut rx_driver) = new_mux(Role::Responder, Some(accept_tx));

    let mut stream = tx_mux.open_tcp("echo.example:80").unwrap();
    let open = tx_driver.poll_outbound().unwrap();
    tokio::time::sleep(ONE_WAY).await;
    // The report comes back after the first RTO, so OPEN has been resent by now.
    assert!(!tx_driver.poll_outbound().unwrap().is_empty());
    for pkt in open {
        rx_driver.on_outer_packet(pkt).unwrap();
    }
    for pkt in rx_driver.poll_outbound().unwrap() {
        tx_driver.on_outer_packet(pkt).unwrap();
    }

    stream.write_all(b"request").await.unwrap();
    let sent = tx_driver.poll_outbound().unwrap();
    assert!(!sent.is_empty());
    for pkt in sent {
        rx_driver.on_outer_packet(pkt).unwrap();
    }
    tokio::time::sleep(ONE_WAY).await;
    assert!(
        tx_driver.poll_outbound().unwrap().is_empty(),
        "the round trip is known to be longer than this"
    );
}

#[tokio::test]
async fn stream_data_that_overtakes_its_open_is_delivered() {
    let new_mux =
        |role, accept_tx| StreamMux::new(role, 7, 1350, true, true, 1 << 20, 1 << 22, accept_tx);
    let (accept_tx, mut accept_rx) = mpsc::unbounded_channel();
    let (tx_mux, mut tx_driver) = new_mux(Role::Initiator, None);
    let (_rx_mux, mut rx_driver) = new_mux(Role::Responder, Some(accept_tx));

    let mut stream = tx_mux.open_tcp("echo.example:80").unwrap();
    let mut packets = tx_driver.poll_outbound().unwrap();
    assert_eq!(packets.len(), 1, "OPEN");
    stream.write_all(b"request").await.unwrap();
    let data = tx_driver.poll_outbound().unwrap();
    assert!(!data.is_empty());
    packets.splice(0..0, data);
    for pkt in packets {
        rx_driver.on_outer_packet(pkt).unwrap();
    }

    let honk_tsubasa::mux::AcceptedFlow::Tcp { mut stream, .. } = accept_rx.try_recv().unwrap()
    else {
        panic!("expected TCP flow");
    };
    let mut got = [0u8; 7];
    tokio::time::timeout(Duration::from_secs(1), stream.read_exact(&mut got))
        .await
        .expect("the request must not be lost")
        .unwrap();
    assert_eq!(&got, b"request");
}

#[tokio::test]
async fn datagram_inside_outer_fec_source_is_delivered() {
    use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};

    let new_mux = |role, accept_tx| {
        StreamMux::new(
            role,
            0x1234_5678,
            1350,
            true,
            true,
            4 * 1024 * 1024,
            16 * 1024 * 1024,
            accept_tx,
        )
    };
    let (accept_tx, mut accept_rx) = mpsc::unbounded_channel();
    let (tx_mux, mut tx_driver) = new_mux(Role::Initiator, None);
    let (_rx_mux, mut rx_driver) = new_mux(Role::Responder, Some(accept_tx));

    let datagram = tx_mux.open_udp("echo.example:7").unwrap();
    datagram.send(b"short").await.unwrap();
    datagram.send(b"long").await.unwrap();

    let mut wrapped = 0u8;
    for pkt in tx_driver.poll_outbound().unwrap() {
        let pkt = if matches!(pkt.frame, OuterFrame::Data { .. }) {
            let inner = pkt.encode(0).unwrap();
            wrapped += 1;
            OuterPacket::new(if wrapped == 1 {
                OuterFrame::ShortFecData {
                    generation_lo: 0,
                    index: 0,
                    inner,
                }
            } else {
                OuterFrame::FecData {
                    generation: 0,
                    index: 1,
                    inner,
                }
            })
        } else {
            pkt
        };
        rx_driver.on_outer_packet(pkt).unwrap();
    }
    assert_eq!(wrapped, 2);

    let honk_tsubasa::mux::AcceptedFlow::Udp { datagram, .. } = accept_rx.try_recv().unwrap()
    else {
        panic!("expected UDP flow");
    };
    for expected in [&b"short"[..], b"long"] {
        let got = tokio::time::timeout(Duration::from_secs(1), datagram.recv())
            .await
            .expect("datagram must be delivered")
            .unwrap();
        assert_eq!(&got[..], expected);
    }
}

trait OpenSyncExt {
    fn await_or_sync_open(self) -> honk_tsubasa::TsubasaStream;
}

impl OpenSyncExt for Result<honk_tsubasa::TsubasaStream, Error> {
    fn await_or_sync_open(self) -> honk_tsubasa::TsubasaStream {
        self.unwrap()
    }
}
