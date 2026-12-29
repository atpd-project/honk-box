//! Server-side TrustTunnel helpers shared between HTTP/2 and HTTP/3 inbounds.

use std::io;
use std::net::{IpAddr, SocketAddr};

use bytes::Bytes;
use h2::server::SendResponse;
use honk_adapter::constant_time_eq;
use http::header::PROXY_AUTHORIZATION;
use http::{HeaderMap, Response, StatusCode};

use crate::h2_stream::H2TunnelStream;
use crate::{ICMP_PSEUDO_HOST, UDP_PSEUDO_HOST};

/// Parsed authority of a TrustTunnel `CONNECT` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectTarget {
    /// Standard TCP stream tunnel (`host:port` or `[ipv6]:port`).
    TcpHost(String, u16),
    /// Standard TCP stream tunnel to an IP literal.
    TcpIp(SocketAddr),
    /// Multiplexed UDP pseudo-host (`_udp2`).
    Udp2,
    /// Multiplexed ICMP pseudo-host (`_icmp`).
    Icmp,
}

/// Parse the authority of a TrustTunnel `CONNECT` request.
pub fn parse_connect_authority(authority: &str) -> io::Result<ConnectTarget> {
    let trimmed = authority.trim();
    if trimmed == UDP_PSEUDO_HOST {
        return Ok(ConnectTarget::Udp2);
    }
    if trimmed == ICMP_PSEUDO_HOST {
        return Ok(ConnectTarget::Icmp);
    }
    if let Ok(sock) = trimmed.parse::<SocketAddr>() {
        return Ok(ConnectTarget::TcpIp(sock));
    }
    let (host, port_str) = trimmed.rsplit_once(':').ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "missing port in CONNECT authority",
        )
    })?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty host in CONNECT authority",
        ));
    }
    let port: u16 = port_str
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid CONNECT port"))?;
    if let Ok(ip) = host.parse::<IpAddr>() {
        Ok(ConnectTarget::TcpIp(SocketAddr::new(ip, port)))
    } else {
        Ok(ConnectTarget::TcpHost(host.to_owned(), port))
    }
}

/// Constant-time check of `Proxy-Authorization: Basic ...` against precomputed
/// `(username, "Basic <b64>")` tuples.
pub fn verify_request_auth(headers: &HeaderMap, expected: &[(String, String)]) -> Option<String> {
    let value = headers.get(PROXY_AUTHORIZATION)?.to_str().ok()?;
    let candidate = value.as_bytes();
    let mut matched: Option<String> = None;
    for (name, auth_header) in expected {
        if constant_time_eq(candidate, auth_header.as_bytes()) && matched.is_none() {
            matched = Some(name.clone());
        }
    }
    matched
}

/// Send an HTTP/2 `200 OK` response for an accepted `CONNECT` stream and
/// return the bidirectional [`H2TunnelStream`].
pub fn send_connect_ok(
    respond: &mut SendResponse<Bytes>,
    recv: h2::RecvStream,
) -> io::Result<H2TunnelStream> {
    let resp = Response::builder()
        .status(StatusCode::OK)
        .body(())
        .map_err(io::Error::other)?;
    let send = respond
        .send_response(resp, false)
        .map_err(io::Error::other)?;
    Ok(H2TunnelStream::new(send, recv))
}

/// Send a header-only error status response on an HTTP/2 stream.
pub fn send_status(respond: &mut SendResponse<Bytes>, status: StatusCode) {
    if let Ok(resp) = Response::builder().status(status).body(()) {
        let _ = respond.send_response(resp, true);
    }
}

/// Parsed TLS `ClientHello` fields needed for `client_random_auth_key` checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientHelloInfo {
    pub random: [u8; 32],
    pub sni: Option<String>,
}

/// Returned when a peeked buffer does not start with a valid TLS `ClientHello`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidClientHello;

/// Inspect a raw TLS record buffer (e.g. from `TcpStream::peek`) and extract
/// `(client_random, sni)` from a TLS `ClientHello`.
///
/// Returns `Ok(None)` when more bytes are needed, or `Err(InvalidClientHello)`
/// when the buffer does not begin with a valid TLS handshake `ClientHello`.
pub fn parse_client_hello_random_sni(
    buf: &[u8],
) -> Result<Option<ClientHelloInfo>, InvalidClientHello> {
    if buf.len() < 5 {
        return Ok(None);
    }
    if buf[0] != 0x16 {
        return Err(InvalidClientHello);
    }
    let record_len = u16::from_be_bytes([buf[3], buf[4]]) as usize;
    if record_len == 0 || record_len > 16 * 1024 + 256 {
        return Err(InvalidClientHello);
    }
    if buf.len() < 5 + record_len {
        return Ok(None);
    }
    let body = &buf[5..5 + record_len];
    if body.len() < 38 || body[0] != 0x01 {
        return Err(InvalidClientHello);
    }
    let hs_len = ((body[1] as usize) << 16) | ((body[2] as usize) << 8) | (body[3] as usize);
    if body.len() < 4 + hs_len || hs_len < 34 {
        return Err(InvalidClientHello);
    }
    let mut random = [0u8; 32];
    random.copy_from_slice(&body[6..38]);

    // Walk past session_id, cipher_suites, and compression_methods to locate SNI.
    let mut pos = 38;
    let end = 4 + hs_len;
    if pos >= end {
        return Ok(Some(ClientHelloInfo { random, sni: None }));
    }
    let sid_len = body[pos] as usize;
    pos = pos.checked_add(1 + sid_len).ok_or(InvalidClientHello)?;
    if pos + 2 > end {
        return Ok(Some(ClientHelloInfo { random, sni: None }));
    }
    let cs_len = u16::from_be_bytes([body[pos], body[pos + 1]]) as usize;
    pos = pos.checked_add(2 + cs_len).ok_or(InvalidClientHello)?;
    if pos >= end {
        return Ok(Some(ClientHelloInfo { random, sni: None }));
    }
    let comp_len = body[pos] as usize;
    pos = pos.checked_add(1 + comp_len).ok_or(InvalidClientHello)?;
    if pos + 2 > end {
        return Ok(Some(ClientHelloInfo { random, sni: None }));
    }
    let ext_total = u16::from_be_bytes([body[pos], body[pos + 1]]) as usize;
    pos += 2;
    let ext_end = pos
        .checked_add(ext_total)
        .ok_or(InvalidClientHello)?
        .min(end);
    while pos + 4 <= ext_end {
        let ext_type = u16::from_be_bytes([body[pos], body[pos + 1]]);
        let ext_len = u16::from_be_bytes([body[pos + 2], body[pos + 3]]) as usize;
        pos += 4;
        if pos + ext_len > ext_end {
            break;
        }
        if ext_type == 0x0000 && ext_len >= 5 {
            let list_len = u16::from_be_bytes([body[pos], body[pos + 1]]) as usize;
            let mut ep = pos + 2;
            let list_end = ep
                .checked_add(list_len)
                .ok_or(InvalidClientHello)?
                .min(pos + ext_len);
            while ep + 3 <= list_end {
                let name_type = body[ep];
                let name_len = u16::from_be_bytes([body[ep + 1], body[ep + 2]]) as usize;
                ep += 3;
                if ep + name_len > list_end {
                    break;
                }
                if name_type == 0x00 {
                    let sni = std::str::from_utf8(&body[ep..ep + name_len])
                        .ok()
                        .map(str::to_owned);
                    return Ok(Some(ClientHelloInfo { random, sni }));
                }
                ep += name_len;
            }
        }
        pos += ext_len;
    }
    Ok(Some(ClientHelloInfo { random, sni: None }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_authority_variants() {
        assert_eq!(
            parse_connect_authority("_udp2").unwrap(),
            ConnectTarget::Udp2
        );
        assert_eq!(
            parse_connect_authority("_icmp").unwrap(),
            ConnectTarget::Icmp
        );
        assert_eq!(
            parse_connect_authority("example.com:443").unwrap(),
            ConnectTarget::TcpHost("example.com".to_owned(), 443)
        );
        assert_eq!(
            parse_connect_authority("[::1]:8443").unwrap(),
            ConnectTarget::TcpIp("[::1]:8443".parse().unwrap())
        );
        assert!(parse_connect_authority("missing-port").is_err());
    }

    #[test]
    fn verify_request_auth_constant_time() {
        let expected = vec![("alice".to_owned(), "Basic YWxpY2U6c2VjcmV0".to_owned())];
        let mut headers = HeaderMap::new();
        headers.insert(
            PROXY_AUTHORIZATION,
            "Basic YWxpY2U6c2VjcmV0".parse().unwrap(),
        );
        assert_eq!(
            verify_request_auth(&headers, &expected).as_deref(),
            Some("alice")
        );
        headers.insert(PROXY_AUTHORIZATION, "Basic d3Jvbmc=".parse().unwrap());
        assert!(verify_request_auth(&headers, &expected).is_none());
    }
}
