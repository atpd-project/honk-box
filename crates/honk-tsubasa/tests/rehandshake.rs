//! A client that died without a farewell must be able to come back.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use honk_tsubasa::{
    ClientConfig, IncomingStream, ObfsMode, ServerConfig, TsubasaClient, TsubasaServer,
    TsubasaStream, UdpSocketFactory,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio::runtime::{Builder, Runtime};
use tokio_util::sync::CancellationToken;

/// Binds every session to the same local port.
struct FixedPort(u16);

#[async_trait::async_trait]
impl UdpSocketFactory for FixedPort {
    async fn bind_udp(&self, _: SocketAddr, _: SocketAddr) -> io::Result<Arc<UdpSocket>> {
        Ok(Arc::new(
            UdpSocket::bind((Ipv4Addr::LOCALHOST, self.0)).await?,
        ))
    }
}

fn runtime() -> Runtime {
    Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap()
}

/// Echo server on two ports, with the default idle timeout of two minutes.
async fn echo_server() -> [SocketAddr; 2] {
    let first = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let second = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let addrs = [first.local_addr().unwrap(), second.local_addr().unwrap()];
    tokio::spawn(async move {
        let handler = |incoming| async move {
            if let IncomingStream::Tcp { stream, .. } = incoming {
                let (mut rx, mut tx) = tokio::io::split(stream);
                let _ = tokio::io::copy(&mut rx, &mut tx).await;
            }
        };
        let _ = TsubasaServer::new(ServerConfig::new(vec![("user".into(), "pw".into())]))
            .serve(
                vec![Arc::new(first), Arc::new(second)],
                handler,
                CancellationToken::new(),
            )
            .await;
    });
    addrs
}

/// Connect and check the session; also returns how long the handshake took.
async fn echo(
    server: SocketAddr,
    port: u16,
    obfs: ObfsMode,
) -> (TsubasaClient, TsubasaStream, Duration) {
    let mut cfg = ClientConfig::new(server, "pw");
    cfg.obfs = obfs;
    let client = TsubasaClient::new(cfg, Arc::new(FixedPort(port)));
    let start = Instant::now();
    let mut stream = client.open_tcp("echo.example:80").await.unwrap();
    let handshake = start.elapsed();
    stream.write_all(b"ping").await.unwrap();
    let mut got = [0; 4];
    tokio::time::timeout(Duration::from_secs(10), stream.read_exact(&mut got))
        .await
        .expect("echo")
        .unwrap();
    (client, stream, handshake)
}

/// Crash a client, then reconnect from its port to one of the server's two ports.
fn reconnect(obfs: ObfsMode, second_port: usize) -> Duration {
    let server_rt = runtime();
    let server = server_rt.block_on(echo_server());
    let port = std::net::UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    let crashed = runtime();
    let _session = crashed.block_on(echo(server[0], port, obfs));
    // Ends its tasks and socket without a farewell.
    crashed.shutdown_timeout(Duration::from_secs(5));

    runtime().block_on(echo(server[second_port], port, obfs)).2
}

#[test]
fn a_crashed_client_reconnects_from_the_same_port() {
    /// A retry would hide an answer sent from the wrong port.
    const FIRST_RETRY: Duration = Duration::from_millis(250);
    for obfs in [ObfsMode::None, ObfsMode::Random, ObfsMode::Tls] {
        for second_port in [0, 1] {
            // A busy machine may need the retry now and then, but not every time.
            assert!(
                (0..5).any(|_| reconnect(obfs, second_port) < FIRST_RETRY),
                "{obfs:?}: the first handshake is never answered"
            );
        }
    }
}

/// Handshakes from a live session's address, such as its own delayed retries, leave it alone.
#[tokio::test]
async fn handshakes_from_its_address_do_not_end_a_session() {
    for obfs in [ObfsMode::None, ObfsMode::Random, ObfsMode::Tls] {
        let [server, _] = echo_server().await;
        // Both clients reach the server from the relay's address; only the first hears back.
        let relay = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let relay_addr = relay.local_addr().unwrap();
        let strangers = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&strangers);
        tokio::spawn(async move {
            let mut first = None;
            let mut buf = vec![0; 65536];
            while let Ok((n, from)) = relay.recv_from(&mut buf).await {
                let to = if from == server {
                    first.unwrap()
                } else {
                    if *first.get_or_insert(from) != from {
                        seen.fetch_add(1, Ordering::Relaxed);
                    }
                    server
                };
                let _ = relay.send_to(&buf[..n], to).await;
            }
        });

        let (_client, mut stream, _) = echo(relay_addr, 0, obfs).await;
        let mut cfg = ClientConfig::new(relay_addr, "pw");
        cfg.obfs = obfs;
        cfg.handshake_timeout = Duration::from_secs(1);
        let other = TsubasaClient::new(cfg, Arc::new(FixedPort(0)));
        assert!(other.open_tcp("echo.example:80").await.is_err());
        assert!(strangers.load(Ordering::Relaxed) > 1);

        let data = vec![3; 256 * 1024];
        let mut got = vec![0; data.len()];
        let (mut rx, mut tx) = tokio::io::split(&mut stream);
        tokio::time::timeout(Duration::from_secs(10), async {
            let (sent, received) = tokio::join!(tx.write_all(&data), rx.read_exact(&mut got));
            sent.unwrap();
            received.unwrap();
        })
        .await
        .expect("the session still works");
        assert!(got == data);
    }
}
