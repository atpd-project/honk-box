//! Sniffing on real `mixed`, `socks` and `http` listeners.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use honk_config::Config;
use honk_inbound::{InboundRouter, InboundServer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};

use crate::flow_sniff::test_packets::{quic_hello, tls_hello};

const BLOCKED: &str = "www.blocked.example";
const OTHER: &str = "www.other.example";

/// Sends back what it receives, and counts its connections.
struct Origin {
    addr: SocketAddr,
    accepted: Arc<AtomicUsize>,
}

impl Origin {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let accepted = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&accepted);
        tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                count.fetch_add(1, Ordering::SeqCst);
                tokio::spawn(async move {
                    let (mut read, mut write) = stream.split();
                    let _ = tokio::io::copy(&mut read, &mut write).await;
                });
            }
        });
        Self { addr, accepted }
    }

    /// Sends `payload` on a proxied connection to this origin.
    async fn check(&self, mut client: TcpStream, payload: &[u8], blocked: bool, case: &str) {
        let before = self.accepted.load(Ordering::SeqCst);
        let _ = client.write_all(payload).await;
        let mut echoed = vec![0; payload.len()];
        let answer =
            tokio::time::timeout(Duration::from_secs(10), client.read_exact(&mut echoed)).await;
        let answer = answer.unwrap_or_else(|_| panic!("{case}: no answer"));
        assert_eq!(answer.is_err(), blocked, "{case}: {answer:?}");
        if blocked {
            assert_eq!(self.accepted.load(Ordering::SeqCst), before, "{case}: leak");
        } else {
            assert_eq!(echoed, payload, "{case}");
        }
    }
}

struct Proxies {
    _server: InboundServer,
    mixed: SocketAddr,
    socks: SocketAddr,
    http: SocketAddr,
}

async fn start(
    rules: serde_json::Value,
    new_router: impl Fn(Config) -> Arc<dyn InboundRouter>,
) -> Proxies {
    for _ in 0..20 {
        // Another process can take a port between the probe and the listener's own bind.
        let mut ports = Vec::new();
        for _ in 0..3 {
            let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
            ports.push((probe.local_addr().unwrap(), probe));
        }
        let [mixed, socks, http] = [0, 1, 2].map(|index: usize| ports[index].0);
        drop(ports);
        let inbound = |kind: &str, addr: SocketAddr| {
            serde_json::json!({
                "type": kind, "tag": kind, "listen": "127.0.0.1", "listen_port": addr.port()
            })
        };
        let config = Config::from_json_str(
            &serde_json::json!({
                "inbounds": [inbound("mixed", mixed), inbound("socks", socks), inbound("http", http)],
                "route": { "rules": rules, "final": "direct" }
            })
            .to_string(),
        )
        .unwrap();
        let inbounds = config.inbounds.clone();
        if let Ok(server) = InboundServer::start(&inbounds, new_router(config)).await {
            return Proxies {
                _server: server,
                mixed,
                socks,
                http,
            };
        }
    }
    panic!("no free ports for the listeners");
}

/// Sends a proxy request, and returns the connection with an answer of `N` bytes.
async fn request<const N: usize>(proxy: SocketAddr, request: &[u8]) -> (TcpStream, [u8; N]) {
    let mut client = TcpStream::connect(proxy).await.unwrap();
    client.write_all(request).await.unwrap();
    let mut answer = [0; N];
    tokio::time::timeout(Duration::from_secs(10), client.read_exact(&mut answer))
        .await
        .expect("no answer to the proxy request")
        .unwrap();
    (client, answer)
}

/// The SOCKS5 greeting and one request with an IPv4 address.
fn socks5(command: u8, target: SocketAddr) -> Vec<u8> {
    let SocketAddr::V4(target) = target else {
        panic!("{target} is not IPv4");
    };
    let mut out = vec![5, 1, 0, 5, command, 0, 1];
    out.extend(target.ip().octets());
    out.extend(target.port().to_be_bytes());
    out
}

/// `CONNECT`, up to the success reply.
async fn socks5_connect(proxy: SocketAddr, target: SocketAddr) -> TcpStream {
    let (client, answer) = request::<12>(proxy, &socks5(1, target)).await;
    assert_eq!(answer[..4], [5, 0, 5, 0]);
    client
}

async fn http_connect(proxy: SocketAddr, target: SocketAddr, early: &[u8]) -> TcpStream {
    let mut head = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n").into_bytes();
    head.extend_from_slice(early);
    let (client, answer) = request::<39>(proxy, &head).await;
    assert_eq!(&answer, b"HTTP/1.1 200 Connection Established\r\n\r\n");
    client
}

fn sniff_then_block() -> serde_json::Value {
    serde_json::json!([
        { "action": "sniff" },
        { "domain": [BLOCKED], "outbound": "block" }
    ])
}

pub(crate) async fn ip_requests_are_routed_by_what_the_client_sends(
    new_router: impl Fn(Config) -> Arc<dyn InboundRouter>,
) {
    let origin = Origin::start().await;
    let proxies = start(sniff_then_block(), new_router).await;
    let target = origin.addr;
    for (name, blocked) in [(BLOCKED, true), (OTHER, false)] {
        let hello = tls_hello(name, &[]);
        for proxy in [proxies.mixed, proxies.socks] {
            let client = socks5_connect(proxy, target).await;
            origin.check(client, &hello, blocked, "SOCKS5").await;
        }

        let mut socks4 = vec![4, 1];
        socks4.extend(target.port().to_be_bytes());
        socks4.extend([127, 0, 0, 1, 0]);
        let (client, answer) = request::<8>(proxies.socks, &socks4).await;
        assert_eq!(answer[1], 0x5a);
        origin.check(client, &hello, blocked, "SOCKS4").await;

        let get = format!("GET / HTTP/1.1\r\nHost: {name}\r\n\r\n");
        for proxy in [proxies.mixed, proxies.http] {
            let client = http_connect(proxy, target, b"").await;
            let case = "CONNECT, HTTP";
            origin.check(client, get.as_bytes(), blocked, case).await;
        }
        let client = http_connect(proxies.http, target, b"").await;
        origin.check(client, &hello, blocked, "CONNECT, TLS").await;

        // A request without CONNECT, which honk forwards with a `Connection` header of its own.
        let mut client = TcpStream::connect(proxies.http).await.unwrap();
        let plain = format!("GET http://{target}/ HTTP/1.1\r\nHost: {name}\r\n\r\n");
        client.write_all(plain.as_bytes()).await.unwrap();
        client.shutdown().await.unwrap();
        let mut answer = Vec::new();
        let read = client.read_to_end(&mut answer);
        let _ = tokio::time::timeout(Duration::from_secs(10), read)
            .await
            .expect("the plain HTTP request hangs");
        let forwarded = format!("GET / HTTP/1.1\r\nHost: {name}\r\nConnection: close\r\n\r\n");
        let refused = "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let expected = if blocked { refused } else { forwarded.as_str() };
        assert_eq!(String::from_utf8(answer).unwrap(), expected);
    }

    // Bytes that arrive together with the CONNECT request are sniffed and kept in order.
    let hello = tls_hello(OTHER, &[]);
    let (head, tail) = hello.split_at(hello.len() / 2);
    let mut client = http_connect(proxies.http, target, head).await;
    client.write_all(tail).await.unwrap();
    let mut echoed = vec![0; hello.len()];
    tokio::time::timeout(Duration::from_secs(10), client.read_exact(&mut echoed))
        .await
        .expect("no answer")
        .unwrap();
    assert_eq!(echoed, hello);
}

pub(crate) async fn unrecognized_flows_do_not_stop_sniffing(
    new_router: impl Fn(Config) -> Arc<dyn InboundRouter>,
) {
    let origin = Origin::start().await;
    let proxies = start(sniff_then_block(), new_router).await;
    for _ in 0..4 {
        let client = socks5_connect(proxies.mixed, origin.addr).await;
        let garbage = b"\x00\x01neither TLS nor HTTP";
        origin.check(client, garbage, false, "garbage").await;
    }
    let mut silent = Vec::new();
    for _ in 0..4 {
        silent.push(socks5_connect(proxies.mixed, origin.addr).await);
    }
    let all_connected = async {
        while origin.accepted.load(Ordering::SeqCst) < 8 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), all_connected)
        .await
        .expect("a silent client is never connected");
    let client = socks5_connect(proxies.mixed, origin.addr).await;
    let hello = tls_hello(BLOCKED, &[]);
    origin.check(client, &hello, true, "after garbage").await;
}

/// Such a flow is not answered before its connection, so the client learns that it failed.
pub(crate) async fn a_rule_above_the_sniff_rule_refuses_the_request(
    new_router: impl Fn(Config) -> Arc<dyn InboundRouter>,
) {
    let above = serde_json::json!([
        { "ip_cidr": ["127.0.0.0/8"], "outbound": "block" },
        { "action": "sniff" }
    ]);
    let no_sniff = serde_json::json!([
        { "domain": [BLOCKED], "outbound": "direct" },
        { "ip_cidr": ["127.0.0.0/8"], "outbound": "block" }
    ]);
    for rules in [above, no_sniff] {
        let proxies = start(rules.clone(), &new_router).await;
        let target = "127.0.0.1:443".parse().unwrap();
        let (_, answer) = request::<12>(proxies.mixed, &socks5(1, target)).await;
        assert_eq!(answer[..4], [5, 0, 5, 5], "{rules}");
    }
}

pub(crate) async fn socks5_udp_is_routed_by_a_quic_name(
    new_router: impl Fn(Config) -> Arc<dyn InboundRouter>,
) {
    let origin = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let target = origin.local_addr().unwrap();
    let proxies = start(sniff_then_block(), new_router).await;
    let any = "0.0.0.0:0".parse().unwrap();
    let mut header = vec![0, 0, 0, 1, 127, 0, 0, 1];
    header.extend(target.port().to_be_bytes());

    // Each ClientHello spans two packets, so the first one alone does not show the name.
    let mut associations = Vec::new();
    for name in [BLOCKED, OTHER] {
        let (control, answer) = request::<12>(proxies.mixed, &socks5(3, any)).await;
        assert_eq!(answer[..4], [5, 0, 5, 0]);
        let relay =
            SocketAddr::from(([127, 0, 0, 1], u16::from_be_bytes([answer[10], answer[11]])));
        let client = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        for packet in quic_hello(name, &[]) {
            let datagram = [header.as_slice(), &packet].concat();
            client.send_to(&datagram, relay).await.unwrap();
        }
        associations.push((control, client));
    }

    let mut buf = [0; 2048];
    for expected in quic_hello(OTHER, &[]) {
        let (len, from) = tokio::time::timeout(Duration::from_secs(10), origin.recv_from(&mut buf))
            .await
            .expect("the allowed flow does not arrive")
            .unwrap();
        assert_eq!(&buf[..len], expected);
        origin.send_to(b"answer", from).await.unwrap();
    }
    let leak = tokio::time::timeout(Duration::from_millis(500), origin.recv_from(&mut buf)).await;
    assert!(leak.is_err(), "the blocked flow reaches the origin");

    let (_, client) = &associations[1];
    let (len, _) = tokio::time::timeout(Duration::from_secs(10), client.recv_from(&mut buf))
        .await
        .expect("no answer to the client")
        .unwrap();
    assert_eq!(buf[..len], [header.as_slice(), b"answer"].concat());
}

/// Runs every case with the routers `$new` builds.
macro_rules! proxy_sniff_tests {
    ($new:expr) => {
        #[tokio::test]
        async fn proxied_ip_requests_are_routed_by_what_the_client_sends() {
            crate::proxy_sniff_tests::ip_requests_are_routed_by_what_the_client_sends($new).await;
        }

        #[tokio::test]
        async fn unrecognized_proxied_flows_do_not_stop_sniffing() {
            crate::proxy_sniff_tests::unrecognized_flows_do_not_stop_sniffing($new).await;
        }

        #[tokio::test]
        async fn a_rule_above_the_sniff_rule_refuses_a_proxied_request() {
            crate::proxy_sniff_tests::a_rule_above_the_sniff_rule_refuses_the_request($new).await;
        }

        #[tokio::test]
        async fn socks5_udp_is_routed_by_a_quic_name() {
            crate::proxy_sniff_tests::socks5_udp_is_routed_by_a_quic_name($new).await;
        }
    };
}
pub(crate) use proxy_sniff_tests;
