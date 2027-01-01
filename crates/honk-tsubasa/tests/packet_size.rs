//! Sessions over paths that drop long packets (`PROTOCOL.md` §5.4).

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::wire::OuterPacket;
use honk_tsubasa::mux::AcceptedFlow;
use honk_tsubasa::{
    ClientConfig, DefaultUdpSocketFactory, IncomingStream, ObfsMode, ServerConfig, StreamMux,
    TsubasaClient, TsubasaServer,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

const LOCALHOST: &str = "127.0.0.1:0";

/// Passes packets between one client and the server, except those that are too long.
struct Relay {
    addr: SocketAddr,
    dropped: Arc<AtomicUsize>,
    longest_to_client: Arc<AtomicUsize>,
}

async fn spawn_relay(server: SocketAddr, to_server: usize, to_client: usize) -> Relay {
    let near = UdpSocket::bind(LOCALHOST).await.unwrap();
    let far = UdpSocket::bind(LOCALHOST).await.unwrap();
    far.connect(server).await.unwrap();
    let relay = Relay {
        addr: near.local_addr().unwrap(),
        dropped: Arc::default(),
        longest_to_client: Arc::default(),
    };
    let (dropped, longest) = (
        Arc::clone(&relay.dropped),
        Arc::clone(&relay.longest_to_client),
    );
    tokio::spawn(async move {
        let mut client = None;
        let (mut up, mut down) = (vec![0; 65536], vec![0; 65536]);
        loop {
            tokio::select! {
                Ok((n, from)) = near.recv_from(&mut up) => {
                    client = Some(from);
                    if n <= to_server {
                        let _ = far.send(&up[..n]).await;
                    } else {
                        dropped.fetch_add(1, Ordering::Relaxed);
                    }
                }
                Ok(n) = far.recv(&mut down) => {
                    longest.fetch_max(n, Ordering::Relaxed);
                    if n <= to_client && let Some(client) = client {
                        let _ = near.send_to(&down[..n], client).await;
                    } else {
                        dropped.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }
    });
    relay
}

async fn spawn_echo_server(shutdown: CancellationToken) -> SocketAddr {
    let sock = Arc::new(UdpSocket::bind(LOCALHOST).await.unwrap());
    honk_tsubasa::tune_udp_socket(&sock);
    let addr = sock.local_addr().unwrap();
    let config = ServerConfig::new(vec![("alice".into(), "packet-size-pw".into())]);
    tokio::spawn(async move {
        let echo = |incoming| async move {
            match incoming {
                IncomingStream::Tcp { stream, .. } => {
                    let (mut read, mut write) = tokio::io::split(stream);
                    let _ = tokio::io::copy(&mut read, &mut write).await;
                    let _ = write.shutdown().await;
                }
                IncomingStream::Udp { datagram, .. } => {
                    while let Ok(data) = datagram.recv().await {
                        if datagram.send(&data).await.is_err() {
                            break;
                        }
                    }
                }
            }
        };
        let _ = TsubasaServer::new(config)
            .serve(vec![sock], echo, shutdown)
            .await;
    });
    addr
}

fn new_client(server: SocketAddr, obfs: ObfsMode, fec: bool, mtu: u16) -> TsubasaClient {
    let mut config = ClientConfig::new(server, "packet-size-pw");
    config.obfs = obfs;
    config.fec = fec;
    config.mtu = mtu;
    TsubasaClient::new(config, Arc::new(DefaultUdpSocketFactory))
}

/// Send `len` bytes and read them back.
async fn echo(client: &TsubasaClient, len: usize) {
    let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
    let stream = client.open_tcp("a.example:80").await.unwrap();
    let (mut read, mut write) = tokio::io::split(stream);
    let mut got = Vec::new();
    let (sent, received) = tokio::join!(
        async {
            write.write_all(&data).await?;
            write.shutdown().await
        },
        read.read_to_end(&mut got),
    );
    sent.unwrap();
    received.unwrap();
    assert!(got == data, "{} of {len} bytes", got.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_gets_through_a_path_that_drops_long_packets() {
    for (obfs, fec, to_server, to_client) in [
        (ObfsMode::Tls, true, 1200, 1200),
        (ObfsMode::None, false, 1000, 65536),
        (ObfsMode::Random, false, 65536, 1300),
    ] {
        let case = format!("{obfs:?}, repairs {fec}, {to_server} up, {to_client} down");
        let shutdown = CancellationToken::new();
        let server = spawn_echo_server(shutdown.clone()).await;
        let relay = spawn_relay(server, to_server, to_client).await;
        let client = new_client(relay.addr, obfs, fec, 1440);
        timeout(Duration::from_secs(20), echo(&client, 300_000))
            .await
            .expect(&case);
        // From here on only probes are longer than the path takes.
        let before = relay.dropped.load(Ordering::Relaxed);
        timeout(Duration::from_secs(20), echo(&client, 300_000))
            .await
            .expect(&case);
        let dropped = relay.dropped.load(Ordering::Relaxed) - before;
        assert!(dropped <= 40, "{case}: {dropped} dropped");
        shutdown.cancel();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn udp_gets_through_a_path_that_drops_long_packets() {
    let shutdown = CancellationToken::new();
    let server = spawn_echo_server(shutdown.clone()).await;
    let relay = spawn_relay(server, 1200, 1200).await;
    let client = new_client(relay.addr, ObfsMode::Tls, true, 1440);
    let flow = client.open_udp("a.example:53").await.unwrap();
    let data = vec![5; 1300];
    let answer = async {
        loop {
            flow.send(&data).await.unwrap();
            if let Ok(answer) = timeout(Duration::from_millis(50), flow.recv()).await {
                return answer.unwrap();
            }
        }
    };
    let answer = timeout(Duration::from_secs(20), answer).await.unwrap();
    assert!(answer == data);
    shutdown.cancel();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_server_sends_no_more_than_the_client_declared() {
    let shutdown = CancellationToken::new();
    let server = spawn_echo_server(shutdown.clone()).await;
    let relay = spawn_relay(server, 65536, 65536).await;
    let client = new_client(relay.addr, ObfsMode::None, true, 900);
    timeout(Duration::from_secs(20), echo(&client, 300_000))
        .await
        .unwrap();
    let longest = relay.longest_to_client.load(Ordering::Relaxed);
    assert!((850..=900).contains(&longest), "{longest}");
    shutdown.cancel();
}

/// What was sent in packets that turn out to be too long is sent again in shorter ones, and no
/// report makes a packet too long.
#[tokio::test]
async fn data_sent_in_long_packets_is_cut_to_fit() {
    // With half of the long packets the peers ask for repairs; with none, reports are long.
    tokio::join!(cut_to_fit(true), cut_to_fit(false));
}

async fn cut_to_fit(half_arrive: bool) {
    const DATA: usize = 800_000;
    let (accept_tx, mut accepted) = mpsc::unbounded_channel();
    let new_mux =
        |role, accept_tx| StreamMux::new(role, 7, 1440, true, true, 1 << 21, 1 << 21, accept_tx);
    let (mux, mut client) = new_mux(Role::Initiator, None);
    let (_, mut server) = new_mux(Role::Responder, Some(accept_tx));
    let mut near = mux.open_tcp("a.example:80").unwrap();
    for packet in client.poll_outbound().unwrap() {
        server.on_outer_packet(packet).unwrap();
    }
    let Ok(AcceptedFlow::Tcp {
        stream: mut far, ..
    }) = accepted.try_recv()
    else {
        panic!("expected a TCP flow");
    };
    for stream in [&mut near, &mut far] {
        stream.write_all(&[7; DATA]).await.unwrap();
        stream.shutdown().await.unwrap();
    }
    let len = |packet: &OuterPacket| packet.encode(0).unwrap().len();
    if half_arrive {
        for mux in [&mut client, &mut server] {
            mux.set_rtt(Duration::from_millis(20));
            mux.set_loss_rate(0.2);
        }
    }
    // The last round leaves a stripe unfinished.
    for budget in [64, 64, 64, 10] {
        let (up, down) = (
            client.poll_outbound_budget(budget),
            server.poll_outbound_budget(budget),
        );
        for (packets, to) in [(up, &mut server), (down, &mut client)] {
            let packets = packets.unwrap();
            assert!(packets.iter().any(|packet| len(packet) > 1300));
            for packet in packets.into_iter().step_by(2).filter(|_| half_arrive) {
                to.on_outer_packet(packet).unwrap();
            }
        }
    }
    client.set_room(1000);
    server.set_room(1000);
    let pass = async {
        let mut at = 0;
        loop {
            let (up, down) = (client.poll_outbound(), server.poll_outbound());
            for (packets, to) in [(up, &mut server), (down, &mut client)] {
                for packet in packets.unwrap() {
                    assert!(len(&packet) <= 1000, "{}", len(&packet));
                    at += 1;
                    if at % 4 != 0 {
                        to.on_outer_packet(packet).unwrap();
                    }
                }
            }
            sleep(Duration::from_millis(1)).await;
        }
    };
    let read = async {
        let (mut up, mut down) = (Vec::new(), Vec::new());
        let (a, b) = tokio::join!(far.read_to_end(&mut up), near.read_to_end(&mut down));
        a.unwrap();
        b.unwrap();
        (up.len(), down.len())
    };
    let read = timeout(Duration::from_secs(30), read);
    tokio::select! {
        () = pass => unreachable!(),
        got = read => assert_eq!(got.unwrap(), (DATA, DATA)),
    }
}
