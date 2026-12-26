//! PROXY protocol v1 and v2 for inbounds behind a TCP load balancer.

use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_config::inbound::TrustedProxies;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tracing::debug;

const V2_SIGNATURE: &[u8; 12] = b"\r\n\r\n\0\r\nQUIT\n";
const MAX_V1_LEN: usize = 107;
const MAX_V2_PAYLOAD: usize = 4096;
const HEADER_TIMEOUT: Duration = Duration::from_secs(5);

/// The proxies an inbound takes connections from; `None` when it expects no header.
#[derive(Clone)]
pub(crate) struct ProxyProtocol(Option<Arc<TrustedProxies>>);

impl ProxyProtocol {
    pub(crate) fn new(trusted: &[String]) -> anyhow::Result<Self> {
        let trusted = TrustedProxies::parse(trusted).map_err(anyhow::Error::msg)?;
        Ok(Self((!trusted.is_empty()).then(|| Arc::new(trusted))))
    }

    /// Reads the header and returns the address of the client, or `None` to drop the connection.
    pub(crate) async fn accept(
        &self,
        mut stream: TcpStream,
        peer: SocketAddr,
        inbound: &str,
    ) -> Option<(TcpStream, SocketAddr)> {
        let Some(trusted) = &self.0 else {
            return Some((stream, peer));
        };
        if !trusted.contains(peer.ip()) {
            debug!(inbound, %peer, "PROXY protocol sender is not trusted");
            return None;
        }
        match tokio::time::timeout(HEADER_TIMEOUT, read_header(&mut stream)).await {
            Ok(Ok(client)) => {
                // Without an address it is a health check of the proxy itself.
                let mut client = client.unwrap_or(peer);
                // IPv4 rules do not match `::ffff:a.b.c.d`, which a dual-stack proxy sends.
                client.set_ip(client.ip().to_canonical());
                Some((stream, client))
            }
            Ok(Err(err)) => {
                debug!(inbound, %peer, error = %err, "invalid PROXY protocol header");
                None
            }
            Err(_) => {
                debug!(inbound, %peer, "PROXY protocol header timed out");
                None
            }
        }
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Reads exactly the header: what follows must stay in the socket for TLS and splice.
async fn read_header(stream: &mut TcpStream) -> io::Result<Option<SocketAddr>> {
    // Both versions are longer than this.
    let mut head = [0u8; 12];
    stream.read_exact(&mut head).await?;
    if &head == V2_SIGNATURE {
        read_v2(stream).await
    } else if head.starts_with(b"PROXY ") {
        read_v1(stream, &head).await
    } else {
        Err(invalid("missing PROXY protocol header"))
    }
}

async fn read_v1(stream: &mut TcpStream, head: &[u8; 12]) -> io::Result<Option<SocketAddr>> {
    let mut line = [0u8; MAX_V1_LEN];
    line[..head.len()].copy_from_slice(head);
    let mut used = head.len();
    while used < line.len() {
        let ready = stream.peek(&mut line[used..]).await?;
        if ready == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let newline = line[used..used + ready].iter().position(|&b| b == b'\n');
        let end = used + newline.map_or(ready, |at| at + 1);
        stream.read_exact(&mut line[used..end]).await?;
        if newline.is_some() {
            return std::str::from_utf8(&line[..end])
                .ok()
                .and_then(|line| line.strip_suffix("\r\n"))
                .and_then(parse_v1)
                .ok_or_else(|| invalid("invalid PROXY v1 line"));
        }
        used = end;
    }
    Err(invalid("PROXY v1 line is too long"))
}

/// `None` for a malformed line, `Some(None)` for one without an address.
fn parse_v1(line: &str) -> Option<Option<SocketAddr>> {
    let mut fields = line.split(' ').skip(1);
    let family = fields.next()?;
    if family == "UNKNOWN" {
        return Some(None);
    }
    let [source, destination, source_port, destination_port] =
        <[&str; 4]>::try_from(fields.collect::<Vec<_>>()).ok()?;
    destination_port.parse::<u16>().ok()?;
    let port = source_port.parse().ok()?;
    match family {
        "TCP4" => {
            destination.parse::<Ipv4Addr>().ok()?;
            Some(Some((source.parse::<Ipv4Addr>().ok()?, port).into()))
        }
        "TCP6" => {
            destination.parse::<Ipv6Addr>().ok()?;
            Some(Some((source.parse::<Ipv6Addr>().ok()?, port).into()))
        }
        _ => None,
    }
}

async fn read_v2(stream: &mut TcpStream) -> io::Result<Option<SocketAddr>> {
    let mut head = [0u8; 4];
    stream.read_exact(&mut head).await?;
    let [command, family, len @ ..] = head;
    let len = usize::from(u16::from_be_bytes(len));
    if len > MAX_V2_PAYLOAD {
        return Err(invalid("PROXY v2 header is too long"));
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body).await?;
    match (command, family) {
        (0x20, _) | (0x21, 0) => Ok(None),
        (0x21, 0x11) if len >= 12 => {
            let ip: [u8; 4] = body[..4].try_into().expect("length checked");
            Ok(Some((ip, u16::from_be_bytes([body[8], body[9]])).into()))
        }
        (0x21, 0x21) if len >= 36 => {
            let ip: [u8; 16] = body[..16].try_into().expect("length checked");
            Ok(Some((ip, u16::from_be_bytes([body[32], body[33]])).into()))
        }
        _ => Err(invalid("unsupported PROXY v2 header")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;
    use tokio::net::TcpListener;

    /// The client address the inbound sees and what it can still read after the header.
    async fn accept(trusted: &str, wire: &[u8]) -> Option<(SocketAddr, SocketAddr, Vec<u8>)> {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        client.write_all(wire).await.unwrap();
        client.shutdown().await.unwrap();
        let (stream, peer) = listener.accept().await.unwrap();
        let proxy = ProxyProtocol::new(&[trusted.to_owned()]).unwrap();
        let (mut stream, source) = proxy.accept(stream, peer, "in").await?;
        let mut rest = Vec::new();
        stream.read_to_end(&mut rest).await.unwrap();
        Some((peer, source, rest))
    }

    fn v2(command: u8, family: u8, body: &[u8]) -> Vec<u8> {
        let len = u16::try_from(body.len()).unwrap().to_be_bytes();
        [&V2_SIGNATURE[..], &[command, family], &len, body, b"HELLO"].concat()
    }

    #[tokio::test]
    async fn a_header_gives_the_client_address_and_leaves_the_payload() {
        let v4 = [198, 51, 100, 10, 203, 0, 113, 20, 0xd4, 0x31, 1, 187];
        let mut v6 = [0u8; 40]; // the last four bytes are an extension
        v6[..4].copy_from_slice(&[0x20, 1, 0x0d, 0xb8]);
        v6[15] = 1;
        v6[32..34].copy_from_slice(&54321u16.to_be_bytes());
        let v1 = |line: &str| [line.as_bytes(), b"\r\nHELLO"].concat();
        for (wire, source) in [
            (
                v1("PROXY TCP4 198.51.100.10 203.0.113.20 54321 443"),
                "198.51.100.10:54321",
            ),
            (
                v1("PROXY TCP6 2001:db8::1 2001:db8::2 54321 443"),
                "[2001:db8::1]:54321",
            ),
            (
                v1("PROXY TCP6 ::ffff:198.51.100.10 ::ffff:203.0.113.20 54321 443"),
                "198.51.100.10:54321",
            ),
            (v2(0x21, 0x11, &v4), "198.51.100.10:54321"),
            (v2(0x21, 0x21, &v6), "[2001:db8::1]:54321"),
        ] {
            let (_, seen, rest) = accept("127.0.0.0/8", &wire).await.unwrap();
            assert_eq!(seen, source.parse().unwrap());
            assert_eq!(rest, b"HELLO");
        }
        for wire in [v1("PROXY UNKNOWN"), v2(0x20, 0, &[]), v2(0x20, 0x11, &v4)] {
            let (peer, seen, rest) = accept("127.0.0.1", &wire).await.unwrap();
            assert_eq!(seen, peer, "a health check has no client");
            assert_eq!(rest, b"HELLO");
        }
    }

    #[tokio::test]
    async fn untrusted_senders_and_malformed_headers_are_dropped() {
        let good = b"PROXY TCP4 198.51.100.10 203.0.113.20 54321 443\r\n";
        assert!(accept("127.0.0.1", good).await.is_some());
        assert!(accept("10.0.0.1", good).await.is_none());
        let long = [b"PROXY TCP4 ".as_slice(), &[b'1'; 200], b"\r\n"].concat();
        for wire in [
            b"\x16\x03\x01\x02\x00\x01\x00\x01\xfc\x03\x03\x00\x00\x00".as_slice(),
            b"PROXY TCP4 198.51.100.10 203.0.113.20 54321 443\n",
            b"PROXY TCP4 198.51.100.10 203.0.113.20 54321\r\n",
            b"PROXY TCP4 198.51.100.10 203.0.113.20 54321 443 1\r\n",
            b"PROXY TCP4 2001:db8::1 2001:db8::2 54321 443\r\n",
            b"PROXY TCP4 198.51.100.10 203.0.113.20 54321 4",
            &long,
            &v2(0x21, 0x11, &[0; 11]),
            &v2(0x31, 0x11, &[0; 12]),
            &v2(0x21, 0x31, &[0; 216]),
        ] {
            assert!(accept("127.0.0.1", wire).await.is_none(), "{wire:?}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_proxy_that_sends_no_header_is_dropped() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let _client = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        let (stream, peer) = listener.accept().await.unwrap();
        let proxy = ProxyProtocol::new(&["127.0.0.1".to_owned()]).unwrap();
        assert!(proxy.accept(stream, peer, "in").await.is_none());
    }
}
