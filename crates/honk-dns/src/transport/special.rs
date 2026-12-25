//! Special DNS transports: `local` (hosts file and system nameservers), `resolved` (`systemd-resolved`),
//! `dhcp` (system/interface resolv.conf discovery), and `mdns` (RFC 6762 multicast).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use anyhow::Context as _;
use tokio::net::UdpSocket;

use crate::hosts::HostsTable;
use crate::query::{IngressProfile, QueryContext};
use crate::response::ResponseTemplate;

const QTYPE_A: u16 = 1;
const QTYPE_AAAA: u16 = 28;
const MDNS_PORT: u16 = 5353;
const QCLASS_IN: u16 = 1;
const MDNS_QU_BIT: u16 = 0x8000;
const DEFAULT_LOCAL_TTL: u32 = 60;
const MAX_UDP_DNS_LEN: usize = 4096;
const SYSTEM_TIMEOUT: Duration = Duration::from_secs(4);

/// Parsed first question from a raw RFC 1035 DNS query.
struct ParsedQuestion {
    txid: u16,
    qname: String,
    qtype: u16,
    question_end: usize,
    rd: bool,
}

fn parse_question(raw: &[u8]) -> anyhow::Result<ParsedQuestion> {
    if raw.len() < 12 {
        anyhow::bail!("DNS query shorter than 12-byte header");
    }
    let txid = u16::from_be_bytes([raw[0], raw[1]]);
    let flags = u16::from_be_bytes([raw[2], raw[3]]);
    let qdcount = u16::from_be_bytes([raw[4], raw[5]]);
    if qdcount == 0 {
        anyhow::bail!("DNS query has zero questions");
    }
    let rd = (flags & 0x0100) != 0;

    let mut pos = 12usize;
    let mut labels = Vec::new();
    loop {
        if pos >= raw.len() {
            anyhow::bail!("truncated DNS qname");
        }
        let len = raw[pos] as usize;
        pos += 1;
        if len == 0 {
            break;
        }
        if (len & 0xC0) != 0 {
            anyhow::bail!("unexpected compression pointer in DNS question");
        }
        if pos + len > raw.len() {
            anyhow::bail!("truncated DNS label");
        }
        let label =
            std::str::from_utf8(&raw[pos..pos + len]).context("non-UTF-8 label in DNS question")?;
        labels.push(label);
        pos += len;
    }
    if pos + 4 > raw.len() {
        anyhow::bail!("truncated DNS qtype/qclass");
    }
    let qtype = u16::from_be_bytes([raw[pos], raw[pos + 1]]);
    let question_end = pos + 4;
    Ok(ParsedQuestion {
        txid,
        qname: labels.join("."),
        qtype,
        question_end,
        rd,
    })
}

fn synthesize_response(
    raw_query: &[u8],
    q: &ParsedQuestion,
    ips: &[IpAddr],
    rcode: u8,
    ttl: u32,
) -> Vec<u8> {
    let mut answers: Vec<(u16, &[u8])> = Vec::new();
    let mut v4_octets = Vec::new();
    let mut v6_octets = Vec::new();
    for &ip in ips {
        match (q.qtype, ip) {
            (QTYPE_A, IpAddr::V4(v4)) => v4_octets.push(v4.octets()),
            (QTYPE_AAAA, IpAddr::V6(v6)) => v6_octets.push(v6.octets()),
            _ => {}
        }
    }
    for oct in &v4_octets {
        answers.push((QTYPE_A, oct.as_slice()));
    }
    for oct in &v6_octets {
        answers.push((QTYPE_AAAA, oct.as_slice()));
    }

    let question_slice = &raw_query[12..q.question_end];
    let mut out = Vec::with_capacity(12 + question_slice.len() + answers.len() * 28);
    out.extend_from_slice(&q.txid.to_be_bytes());
    let mut flags: u16 = 0x8080 | u16::from(rcode & 0x0f); // QR=1, RA=1
    if q.rd {
        flags |= 0x0100;
    }
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    out.extend_from_slice(&(answers.len() as u16).to_be_bytes()); // ANCOUNT
    out.extend_from_slice(&0u16.to_be_bytes()); // NSCOUNT
    out.extend_from_slice(&0u16.to_be_bytes()); // ARCOUNT
    out.extend_from_slice(question_slice);

    for (rtype, rdata) in answers {
        out.extend_from_slice(&0xC00Cu16.to_be_bytes()); // pointer to qname at offset 12
        out.extend_from_slice(&rtype.to_be_bytes());
        out.extend_from_slice(&QCLASS_IN.to_be_bytes());
        out.extend_from_slice(&ttl.to_be_bytes());
        out.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
        out.extend_from_slice(rdata);
    }
    out
}

/// Answer from the hosts file, then from the system's nameservers. Asking them over
/// bypass sockets keeps a stub resolver on this host from sending the query back
/// through honk's own port-53 interception.
pub(crate) async fn query_local(raw_query: &[u8], timeout: Duration) -> anyhow::Result<Vec<u8>> {
    if let Some(answer) = answer_from_hosts_file(raw_query).await {
        return Ok(answer);
    }
    query_dhcp(raw_query, timeout).await
}

/// The system's answer to a client's query, cut to what the client can receive.
pub(crate) async fn answer_from_system(
    raw_query: &[u8],
    ingress: IngressProfile,
) -> anyhow::Result<Vec<u8>> {
    fit(query_local(raw_query, SYSTEM_TIMEOUT).await?, ingress)
}

fn fit(mut answer: Vec<u8>, ingress: IngressProfile) -> anyhow::Result<Vec<u8>> {
    if let IngressProfile::Udp { advertised_size } = ingress
        && answer.len() > usize::from(advertised_size)
    {
        answer.truncate(parse_question(&answer)?.question_end);
        answer[2] |= 0x02;
        answer[6..12].fill(0);
    }
    Ok(answer)
}

async fn answer_from_hosts_file(raw_query: &[u8]) -> Option<Vec<u8>> {
    let q = parse_question(raw_query).ok()?;
    if !matches!(q.qtype, QTYPE_A | QTYPE_AAAA) {
        return None;
    }
    let content = tokio::fs::read_to_string(honk_transport::system_dns::hosts_path())
        .await
        .ok()?;
    let mut table = HostsTable::default();
    table.load_hosts_content(&content);
    let ips = table.lookup(&q.qname).ok()??;
    Some(synthesize_response(
        raw_query,
        &q,
        ips,
        0,
        DEFAULT_LOCAL_TTL,
    ))
}

/// Resolve a raw DNS query via the host OS resolver (`tokio::net::lookup_host`).
async fn query_os_resolver(raw_query: &[u8], timeout: Duration) -> anyhow::Result<Vec<u8>> {
    let q = parse_question(raw_query)?;
    if !matches!(q.qtype, QTYPE_A | QTYPE_AAAA) {
        return Ok(synthesize_response(
            raw_query,
            &q,
            &[],
            0,
            DEFAULT_LOCAL_TTL,
        ));
    }
    if q.qname.is_empty() {
        return Ok(synthesize_response(
            raw_query,
            &q,
            &[],
            3,
            DEFAULT_LOCAL_TTL,
        ));
    }
    let host_port = format!("{}:0", q.qname);
    let lookup = tokio::time::timeout(timeout, tokio::net::lookup_host(host_port))
        .await
        .map_err(|_| anyhow::anyhow!("local DNS lookup timed out for '{}'", q.qname))?;
    match lookup {
        Ok(addrs) => {
            let ips: Vec<IpAddr> = addrs.map(|sa| sa.ip()).collect();
            Ok(synthesize_response(
                raw_query,
                &q,
                &ips,
                0,
                DEFAULT_LOCAL_TTL,
            ))
        }
        // WSATRY_AGAIN and WSANO_RECOVERY do not say that the name is unknown.
        Err(err) if cfg!(windows) && matches!(err.raw_os_error(), Some(11002 | 11003)) => {
            Err(err.into())
        }
        Err(_) => Ok(synthesize_response(
            raw_query,
            &q,
            &[],
            3,
            DEFAULT_LOCAL_TTL,
        )),
    }
}

async fn exchange_udp_once(
    target: SocketAddr,
    raw_query: &[u8],
    timeout: Duration,
) -> anyhow::Result<Vec<u8>> {
    let bind_addr = honk_transport::util::udp_bind_addr(target)?;
    let std_sock = honk_transport::util::marked_udp_socket(bind_addr)?;
    let sock = UdpSocket::from_std(std_sock)?;
    sock.connect(target).await?;
    // Only the UDP profile lets a truncated answer through.
    let query = QueryContext::parse_with_profile(
        raw_query,
        IngressProfile::Udp {
            advertised_size: u16::MAX,
        },
    )?;
    // `ResponseTemplate::check` leaves the ID to its caller, and the client chose
    // the one in `raw_query`.
    let id = rand::random::<u16>().to_be_bytes();
    let mut wire = raw_query.to_vec();
    wire[..2].copy_from_slice(&id);
    let mut buf = vec![0u8; MAX_UDP_DNS_LEN];
    // Resent on the same socket, so a late first answer still counts.
    for _ in 0..2 {
        sock.send(&wire).await?;
        let received = tokio::time::timeout(timeout / 2, async {
            loop {
                let n = sock.recv(&mut buf).await?;
                if buf[..n].starts_with(&id) && ResponseTemplate::check(&query, &buf[..n]).is_ok() {
                    return std::io::Result::Ok(n);
                }
            }
        })
        .await;
        if let Ok(n) = received {
            buf.truncate(n?);
            buf[..2].copy_from_slice(&raw_query[..2]);
            return Ok(buf);
        }
    }
    anyhow::bail!("UDP DNS exchange with {target} timed out")
}

/// One UDP exchange, repeated over TCP in the remaining time when the answer is
/// truncated.
async fn exchange_once(
    target: SocketAddr,
    raw_query: &[u8],
    timeout: Duration,
) -> anyhow::Result<Vec<u8>> {
    let deadline = tokio::time::Instant::now() + timeout;
    let response = exchange_udp_once(target, raw_query, timeout).await?;
    if response[2] & 0x02 == 0 {
        return Ok(response);
    }
    let mark = Some(honk_transport::util::bypass_mark());
    let full = async {
        let mut stream = honk_transport::util::connect_marked_addr(target, mark, timeout).await?;
        super::framing::exchange_length_prefixed(&mut stream, raw_query, timeout).await
    };
    Ok(match tokio::time::timeout_at(deadline, full).await {
        Ok(Ok(full)) => full,
        _ => response,
    })
}

/// Query Linux `systemd-resolved` stub listener (`127.0.0.53:53`), falling back
/// to the OS resolver when the stub listener is unavailable.
pub(crate) async fn query_resolved(raw_query: &[u8], timeout: Duration) -> anyhow::Result<Vec<u8>> {
    let stub = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 53)), 53);
    match exchange_once(stub, raw_query, timeout).await {
        Ok(resp) => Ok(resp),
        Err(_) => query_os_resolver(raw_query, timeout).await,
    }
}

fn discover_dhcp_nameservers() -> Vec<SocketAddr> {
    #[cfg(unix)]
    {
        for path in ["/run/systemd/resolve/resolv.conf", "/etc/resolv.conf"] {
            if let Ok(contents) = std::fs::read_to_string(path) {
                let mut all = honk_transport::system_dns::parse_nameservers(&contents);
                // Without its zone a link-local address is unreachable.
                all.retain(|ip| !matches!(ip, IpAddr::V6(v6) if v6.is_unicast_link_local()));
                let non_stub: Vec<SocketAddr> = all
                    .iter()
                    .copied()
                    .filter(|ip| *ip != IpAddr::V4(Ipv4Addr::new(127, 0, 0, 53)))
                    .map(|ip| SocketAddr::new(ip, 53))
                    .collect();
                if !non_stub.is_empty() {
                    return non_stub;
                }
                if !all.is_empty() {
                    return all.into_iter().map(|ip| SocketAddr::new(ip, 53)).collect();
                }
            }
        }
    }
    Vec::new()
}

/// Query DHCP-discovered system nameservers (falling back to OS resolver when
/// none are discoverable on the current platform).
pub(crate) async fn query_dhcp(raw_query: &[u8], timeout: Duration) -> anyhow::Result<Vec<u8>> {
    if let Some(servers) = honk_transport::system_dns::nameservers_beside_tun() {
        return query_nameservers(&servers, raw_query, timeout).await;
    }
    let servers = discover_dhcp_nameservers();
    if servers.is_empty() {
        return query_os_resolver(raw_query, timeout).await;
    }
    query_nameservers(&servers, raw_query, timeout).await
}

/// Ask `servers` in order within `timeout`. A failure code is the answer only when
/// no server has a better one.
async fn query_nameservers(
    servers: &[SocketAddr],
    raw_query: &[u8],
    timeout: Duration,
) -> anyhow::Result<Vec<u8>> {
    let share = timeout / servers.len().max(1) as u32;
    let mut failure = Err(anyhow::anyhow!("no system DNS server responded"));
    for &target in servers {
        match exchange_once(target, raw_query, share).await {
            Ok(response) if matches!(response[3] & 0x0f, 2 | 4 | 5) => failure = Ok(response),
            Ok(response) => return Ok(response),
            Err(err) if failure.is_err() => failure = Err(err),
            Err(_) => {}
        }
    }
    failure
}

/// Build an RFC 6762 mDNS wire query with TXID=0 and the unicast-response (`QU`)
/// bit set on QCLASS so answers return directly to our ephemeral UDP socket.
fn prepare_mdns_query(raw_query: &[u8]) -> anyhow::Result<(u16, Vec<u8>)> {
    let q = parse_question(raw_query)?;
    let mut wire = raw_query.to_vec();
    wire[0] = 0;
    wire[1] = 0;
    let qclass_off = q.question_end - 2;
    let qclass = u16::from_be_bytes([wire[qclass_off], wire[qclass_off + 1]]) | MDNS_QU_BIT;
    wire[qclass_off..qclass_off + 2].copy_from_slice(&qclass.to_be_bytes());
    Ok((q.txid, wire))
}

/// Whether `packet`, received from `source_port`, answers our question. RFC 6762
/// has responders send from port 5353 and repeat the question to a sender on
/// another port.
fn mdns_response_matches(packet: &[u8], source_port: u16, expected: &ParsedQuestion) -> bool {
    source_port == MDNS_PORT
        && packet.get(2).is_some_and(|flags| flags & 0x80 != 0)
        && parse_question(packet).is_ok_and(|question| {
            question.qtype == expected.qtype && question.qname.eq_ignore_ascii_case(&expected.qname)
        })
}

/// Send an RFC 6762 mDNS query to both IPv4 (`224.0.0.251:5353`) and IPv6
/// (`[ff02::fb]:5353`) multicast groups (best-effort dual-stack) requesting a
/// unicast reply, returning the first matching DNS response.
pub(crate) async fn query_mdns(raw_query: &[u8], timeout: Duration) -> anyhow::Result<Vec<u8>> {
    let question = parse_question(raw_query)?;
    let (orig_txid, wire) = prepare_mdns_query(raw_query)?;
    let target_v4 = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(224, 0, 0, 251)), MDNS_PORT);
    let target_v6 = SocketAddr::new(
        IpAddr::V6(std::net::Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 0x00fb)),
        MDNS_PORT,
    );

    let sock_v4 = match UdpSocket::bind("0.0.0.0:0").await {
        Ok(sock) if sock.send_to(&wire, target_v4).await.is_ok() => Some(sock),
        _ => None,
    };
    let sock_v6 = match UdpSocket::bind("[::]:0").await {
        Ok(sock) if sock.send_to(&wire, target_v6).await.is_ok() => Some(sock),
        _ => None,
    };
    if sock_v4.is_none() && sock_v6.is_none() {
        anyhow::bail!("mDNS query failed to send on both IPv4 and IPv6 multicast");
    }

    let deadline = tokio::time::Instant::now() + timeout.min(Duration::from_secs(2));
    let mut buf4 = vec![0u8; MAX_UDP_DNS_LEN];
    let mut buf6 = vec![0u8; MAX_UDP_DNS_LEN];
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            anyhow::bail!("mDNS query timed out");
        }
        let (n, from, is_v6) = match (&sock_v4, &sock_v6) {
            (Some(s4), Some(s6)) => tokio::time::timeout(remaining, async {
                tokio::select! {
                    r = s4.recv_from(&mut buf4) => r.map(|(n, from)| (n, from, false)),
                    r = s6.recv_from(&mut buf6) => r.map(|(n, from)| (n, from, true)),
                }
            })
            .await
            .map_err(|_| anyhow::anyhow!("mDNS query timed out"))??,
            (Some(s4), None) => {
                let (n, from) = tokio::time::timeout(remaining, s4.recv_from(&mut buf4))
                    .await
                    .map_err(|_| anyhow::anyhow!("mDNS query timed out"))??;
                (n, from, false)
            }
            (None, Some(s6)) => {
                let (n, from) = tokio::time::timeout(remaining, s6.recv_from(&mut buf6))
                    .await
                    .map_err(|_| anyhow::anyhow!("mDNS query timed out"))??;
                (n, from, true)
            }
            (None, None) => unreachable!(),
        };
        let received = if is_v6 { &buf6[..n] } else { &buf4[..n] };
        if !mdns_response_matches(received, from.port(), &question) {
            continue;
        }
        let mut resp = received.to_vec();
        resp[0..2].copy_from_slice(&orig_txid.to_be_bytes());
        return Ok(resp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_query(txid: u16, name: &str, qtype: u16) -> Vec<u8> {
        let mut msg = Vec::new();
        msg.extend_from_slice(&txid.to_be_bytes());
        msg.extend_from_slice(&0x0100u16.to_be_bytes()); // RD=1
        msg.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT=1
        msg.extend_from_slice(&[0u8; 6]);
        for label in name.split('.') {
            msg.push(label.len() as u8);
            msg.extend_from_slice(label.as_bytes());
        }
        msg.push(0);
        msg.extend_from_slice(&qtype.to_be_bytes());
        msg.extend_from_slice(&QCLASS_IN.to_be_bytes());
        msg
    }

    #[test]
    fn synthesize_a_and_aaaa_responses_and_mdns_qu_bit() {
        let q_bytes = build_query(0x1234, "printer.local", QTYPE_A);
        let q = parse_question(&q_bytes).unwrap();
        assert_eq!(q.txid, 0x1234);
        assert_eq!(q.qname, "printer.local");
        assert_eq!(q.qtype, QTYPE_A);

        let resp = synthesize_response(
            &q_bytes,
            &q,
            &[
                IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)),
                IpAddr::V6("::1".parse().unwrap()),
            ],
            0,
            60,
        );
        assert_eq!(&resp[0..2], &[0x12, 0x34]);
        assert_eq!(u16::from_be_bytes([resp[6], resp[7]]), 1); // 1 A answer
        assert_eq!(&resp[resp.len() - 4..], &[192, 168, 1, 50]);

        let (orig_txid, mdns_wire) = prepare_mdns_query(&q_bytes).unwrap();
        assert_eq!(orig_txid, 0x1234);
        assert_eq!(&mdns_wire[0..2], &[0x00, 0x00]);
        let qclass =
            u16::from_be_bytes([mdns_wire[q.question_end - 2], mdns_wire[q.question_end - 1]]);
        assert_eq!(qclass, QCLASS_IN | MDNS_QU_BIT);

        // Unrelated or non-response mDNS packets must be ignored.
        assert!(!mdns_response_matches(&q_bytes, MDNS_PORT, &q));
        assert!(mdns_response_matches(&resp, MDNS_PORT, &q));
        assert!(!mdns_response_matches(&resp, 40000, &q));
        let other = |name, qtype| parse_question(&build_query(1, name, qtype)).unwrap();
        assert!(mdns_response_matches(
            &resp,
            MDNS_PORT,
            &other("PRINTER.local", QTYPE_A)
        ));
        assert!(!mdns_response_matches(
            &resp,
            MDNS_PORT,
            &other("other.local", QTYPE_A)
        ));
        assert!(!mdns_response_matches(
            &resp,
            MDNS_PORT,
            &other("printer.local", QTYPE_AAAA)
        ));
        let mut unasked = resp;
        unasked[5] = 0;
        assert!(!mdns_response_matches(&unasked, MDNS_PORT, &q));
    }

    #[test]
    fn parse_resolv_conf_extracts_unique_nameservers() {
        let sample = "# generated\nnameserver 1.1.1.1\nnameserver 8.8.8.8 # inline\nnameserver 1.1.1.1\nnameserver fe80::1%eth0\n";
        let ips = honk_transport::system_dns::parse_nameservers(sample);
        assert_eq!(
            ips,
            vec![
                "1.1.1.1".parse::<IpAddr>().unwrap(),
                "8.8.8.8".parse::<IpAddr>().unwrap(),
                "fe80::1".parse::<IpAddr>().unwrap(),
            ]
        );
    }

    #[test]
    fn an_answer_too_long_for_the_client_is_cut_to_its_question() {
        let query = build_query(0x4242, "example.com", QTYPE_A);
        let question = parse_question(&query).unwrap();
        let ips = vec![IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)); 40];
        let answer = synthesize_response(&query, &question, &ips, 0, 60);
        let udp = |advertised_size| IngressProfile::Udp { advertised_size };
        let cut = fit(answer.clone(), udp(512)).unwrap();
        assert_eq!(cut.len(), question.question_end);
        assert_eq!(
            (cut[2] & 0x02, &cut[4..12]),
            (0x02, &[0, 1, 0, 0, 0, 0, 0, 0][..])
        );
        for ingress in [udp(1232), IngressProfile::Tcp] {
            assert_eq!(fit(answer.clone(), ingress).unwrap(), answer);
        }
    }

    #[tokio::test]
    async fn nameservers_are_asked_in_turn_and_truncation_moves_to_tcp() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        const TXT: u16 = 16;
        let query = build_query(0x4242, "example.com", TXT);
        let question = parse_question(&query).unwrap();
        let reply = |rcode| synthesize_response(&query, &question, &[], rcode, 0);

        let refusing = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let refusing_addr = refusing.local_addr().unwrap();
        let mut refused = reply(5);
        tokio::spawn(async move {
            let mut buf = [0; 512];
            while let Ok((_, peer)) = refusing.recv_from(&mut buf).await {
                refused[..2].copy_from_slice(&buf[..2]);
                refusing.send_to(&refused, peer).await.unwrap();
            }
        });

        let tcp = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let full_addr = tcp.local_addr().unwrap();
        let udp = UdpSocket::bind(full_addr).await.unwrap();
        let mut truncated = reply(0);
        truncated[2] |= 0x02;
        let mut spoofed = reply(0);
        tokio::spawn(async move {
            let mut buf = [0; 512];
            while let Ok((_, peer)) = udp.recv_from(&mut buf).await {
                truncated[..2].copy_from_slice(&buf[..2]);
                spoofed[..2].copy_from_slice(&[buf[0] ^ 0xff, buf[1]]);
                udp.send_to(&spoofed, peer).await.unwrap();
                udp.send_to(&truncated, peer).await.unwrap();
            }
        });
        // NXDOMAIN marks the answer that came over TCP.
        let full = reply(3);
        let expected = full.clone();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = tcp.accept().await {
                let len = stream.read_u16().await.unwrap();
                stream.read_exact(&mut vec![0; len.into()]).await.unwrap();
                stream.write_u16(full.len() as u16).await.unwrap();
                stream.write_all(&full).await.unwrap();
            }
        });

        let timeout = Duration::from_secs(5);
        let answer = query_nameservers(&[refusing_addr, full_addr], &query, timeout)
            .await
            .unwrap();
        assert_eq!(answer, expected);
        let only_failure = query_nameservers(&[refusing_addr], &query, timeout)
            .await
            .unwrap();
        assert_eq!(only_failure, reply(5));
    }

    #[tokio::test]
    async fn query_local_resolves_localhost() {
        let q = build_query(0x4242, "localhost", QTYPE_A);
        let resp = query_local(&q, Duration::from_secs(3)).await.unwrap();
        assert_eq!(&resp[0..2], &[0x42, 0x42]);
        assert_eq!(resp[3] & 0x0f, 0); // NOERROR
    }
}
