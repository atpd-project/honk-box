//! Sessions under the QUIC look (`PROTOCOL.md` §8).

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use honk_tsubasa::{
    ClientConfig, DefaultUdpSocketFactory, Error, IncomingStream, ServerConfig, TsubasaClient,
    TsubasaServer, TsubasaStream,
};
use parking_lot::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

const LOCALHOST: &str = "127.0.0.1:0";
const PASSWORD: &str = "look-pw";

/// Datagrams in the order they passed: whether from the client, and what they are.
type Seen = Arc<Mutex<Vec<(bool, Vec<u8>)>>>;

/// Passes datagrams between one client and the server, and loses the `lost`-th.
async fn relay(server: SocketAddr, lost: Option<usize>) -> (SocketAddr, Seen) {
    moving_relay(server, lost, None).await
}

/// From the `moved`-th datagram on, the client has another address.
async fn moving_relay(
    server: SocketAddr,
    lost: Option<usize>,
    moved: Option<usize>,
) -> (SocketAddr, Seen) {
    let near = UdpSocket::bind(LOCALHOST).await.unwrap();
    let mut far = UdpSocket::bind(LOCALHOST).await.unwrap();
    far.connect(server).await.unwrap();
    let addr = near.local_addr().unwrap();
    let seen = Seen::default();
    let log = Arc::clone(&seen);
    tokio::spawn(async move {
        let mut client = None;
        let (mut up, mut down) = (vec![0; 65536], vec![0; 65536]);
        loop {
            let (from_client, data) = tokio::select! {
                Ok((n, from)) = near.recv_from(&mut up) => {
                    client = Some(from);
                    (true, &up[..n])
                }
                Ok(n) = far.recv(&mut down) => (false, &down[..n]),
            };
            let at = log.lock().len();
            log.lock().push((from_client, data.to_vec()));
            if Some(at) == moved {
                far = UdpSocket::bind(LOCALHOST).await.unwrap();
                far.connect(server).await.unwrap();
            }
            if Some(at) == lost {
                continue;
            }
            if from_client {
                let _ = far.send(data).await;
            } else {
                let _ = near.send_to(data, client.unwrap()).await;
            }
        }
    });
    (addr, seen)
}

async fn echo_server() -> SocketAddr {
    let sock = Arc::new(UdpSocket::bind(LOCALHOST).await.unwrap());
    honk_tsubasa::tune_udp_socket(&sock);
    let addr = sock.local_addr().unwrap();
    // The right password is not the first that is tried.
    let users = vec![
        ("bob".into(), "other".into()),
        ("eve".into(), PASSWORD.into()),
    ];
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
                        let _ = datagram.send(&data).await;
                    }
                }
            }
        };
        let _ = TsubasaServer::new(ServerConfig::new(users))
            .serve(vec![sock], echo, CancellationToken::new())
            .await;
    });
    addr
}

fn config(server: SocketAddr, password: &str) -> ClientConfig {
    let mut config = ClientConfig::new(server, password);
    config.look_site = Some("www.example.com".into());
    config
}

fn new_client(config: ClientConfig) -> TsubasaClient {
    TsubasaClient::new(config, Arc::new(DefaultUdpSocketFactory))
}

/// Connecting takes too much of a test's stack to do it there more than once.
async fn open(client: &TsubasaClient) -> Result<TsubasaStream, Error> {
    Box::pin(client.open_tcp("a.example:80")).await
}

/// Send `len` bytes and read them back.
async fn echo(client: &TsubasaClient, len: usize) {
    let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
    let stream = open(client).await.unwrap();
    let (mut read, mut write) = tokio::io::split(stream);
    let mut got = Vec::new();
    let both = async {
        tokio::join!(
            async {
                write.write_all(&data).await?;
                write.shutdown().await
            },
            read.read_to_end(&mut got),
        )
    };
    let (sent, received) = timeout(Duration::from_secs(30), both).await.expect("echo");
    sent.unwrap();
    received.unwrap();
    assert!(got == data);
}

fn is_long(datagram: &[u8]) -> bool {
    datagram[0] & 0x80 != 0
}

#[tokio::test]
async fn a_session_looks_like_a_browsers_connection() {
    let server = echo_server().await;
    let mut tries = 0;
    let (client, seen) = loop {
        let (addr, seen) = relay(server, None).await;
        let client = new_client(config(addr, PASSWORD));
        echo(&client, 2_000_000).await;
        // A machine too busy to answer in 300 ms makes the client send its hello again.
        let hellos = (seen.lock().iter())
            .filter(|(from_client, d)| *from_client && is_long(d))
            .count();
        tries += 1;
        if hellos == 5 || tries == 3 {
            break (client, seen);
        }
    };
    let udp = Box::pin(client.open_udp("a.example:53")).await.unwrap();
    udp.send(b"question").await.unwrap();
    let answer = timeout(Duration::from_secs(5), udp.recv()).await.unwrap();
    assert_eq!(&answer.unwrap()[..], b"question");

    let seen = seen.lock().clone();
    let opening: Vec<(bool, usize)> = (seen.iter())
        .filter(|(_, d)| is_long(d))
        .map(|(from_client, d)| (*from_client, d.len()))
        .collect();
    let expected = [
        (true, 1250),
        (true, 1250),
        (false, 1250),
        (false, 1250),
        (true, 1250),
        (true, 39),
        (true, 73),
    ];
    assert_eq!(opening, expected, "one round trip, with a browser's sizes");

    let data = seen.iter().filter(|(_, d)| !is_long(d));
    let (up, down): (Vec<_>, Vec<_>) = data.partition(|(from_client, _)| *from_client);
    assert!(
        seen.iter()
            .filter(|(_, d)| !is_long(d))
            .all(|(_, d)| d[0] & 0xe0 == 0x40)
    );
    let cids: BTreeSet<&[u8]> = up.iter().map(|(_, d)| &d[1..9]).collect();
    assert_eq!(cids.len(), 1, "one connection");
    let longest = up.iter().map(|(_, d)| d.len()).max().unwrap();
    assert!((1200..=1250).contains(&longest), "{longest}");
    let long: Vec<usize> = (down.iter())
        .map(|(_, d)| d.len())
        .filter(|&len| len >= 1000)
        .collect();
    assert!(long[..90].iter().all(|&len| len <= 1250));
    assert!(
        long.iter().any(|&len| len > 1400),
        "then as long as they may be"
    );
}

#[tokio::test]
async fn a_lost_datagram_of_the_handshake_comes_again() {
    let server = echo_server().await;
    let tries = (0..7).map(|lost| async move {
        let (addr, seen) = relay(server, Some(lost)).await;
        echo(&new_client(config(addr, PASSWORD)), 20_000).await;
        let hellos = (seen.lock().iter())
            .filter(|(from_client, d)| *from_client && is_long(d) && d.len() == 1250)
            .count();
        // The hello's two, the two again and what acknowledges the answer. The fifth datagram
        // and later ones are not needed.
        assert!(lost >= 4 || hellos >= 5, "{lost}: {hellos}");
    });
    futures_join(tries).await;
}

#[tokio::test]
async fn a_session_goes_on_from_another_address() {
    let server = echo_server().await;
    let (addr, seen) = moving_relay(server, None, Some(100)).await;
    echo(&new_client(config(addr, PASSWORD)), 1_000_000).await;
    let seen = seen.lock();
    assert!(
        seen[20..].iter().all(|(_, d)| !is_long(d)),
        "the same session"
    );
}

/// Run all at once.
async fn futures_join(tasks: impl Iterator<Item = impl Future<Output = ()>>) {
    let mut tasks: Vec<_> = tasks.map(Box::pin).collect();
    std::future::poll_fn(|cx| {
        tasks.retain_mut(|task| task.as_mut().poll(cx).is_pending());
        if tasks.is_empty() {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
}

#[tokio::test]
async fn strangers_and_replayed_hellos_are_not_answered() {
    let server = echo_server().await;
    // This client comes first: the server has its keys to derive at the start.
    let (addr, seen) = relay(server, None).await;
    let client = new_client(config(addr, PASSWORD));
    echo(&client, 1000).await;
    let hello: Vec<Vec<u8>> = (seen.lock()[..2].iter()).map(|(_, d)| d.clone()).collect();
    let other = UdpSocket::bind(LOCALHOST).await.unwrap();
    for datagram in &hello {
        other.send_to(datagram, server).await.unwrap();
    }
    let answer = timeout(Duration::from_millis(500), other.recv_from(&mut [0; 2048])).await;
    assert!(answer.is_err(), "the same hello from another address");
    echo(&client, 1000).await;

    let (addr, seen) = relay(server, None).await;
    let mut wrong = config(addr, "wrong");
    wrong.handshake_timeout = Duration::from_secs(2);
    assert!(open(&new_client(wrong)).await.is_err());
    let seen = seen.lock();
    assert!(seen.len() >= 4 && seen.iter().all(|(from_client, _)| *from_client));
}

#[tokio::test]
async fn further_paths_are_refused() {
    let server = echo_server().await;
    let mut paths = config(server, PASSWORD);
    paths.paths = 2;
    let mut ports = config(server, PASSWORD);
    ports.server_ports = vec![443];
    let mut also = config(server, PASSWORD);
    also.also = vec![server];
    for config in [paths, ports, also] {
        let error = open(&new_client(config)).await.unwrap_err();
        assert!(matches!(error, Error::Config(_)));
    }
}
