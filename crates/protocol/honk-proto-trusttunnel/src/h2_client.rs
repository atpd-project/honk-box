//! HTTP/2 client helpers for TrustTunnel (`CONNECT` TCP and `_udp2` streams).

use std::io;

use bytes::Bytes;
use h2::client::SendRequest;
use http::header::{HeaderName, HeaderValue, PROXY_AUTHORIZATION, USER_AGENT};
use http::{Method, Request, StatusCode, Uri};
use rand::RngExt as _;

use crate::UDP_PSEUDO_HOST;
use crate::h2_stream::H2TunnelStream;

/// Placeholder supported in custom `headers` (matching Surge `trust-tunnel`).
pub const RANDOM_STRING_PLACEHOLDER: &str = "<random-string>";

/// Expand `<random-string>` placeholders in a custom header value to random
/// URL-safe alphanumeric characters.
pub fn expand_header_value(raw: &str) -> String {
    if !raw.contains(RANDOM_STRING_PLACEHOLDER) {
        return raw.to_owned();
    }
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::rng();
    let mut out = String::with_capacity(raw.len() + 16);
    let mut rest = raw;
    while let Some(idx) = rest.find(RANDOM_STRING_PLACEHOLDER) {
        out.push_str(&rest[..idx]);
        for _ in 0..16 {
            let pick = rng.random_range(0..ALPHABET.len());
            out.push(ALPHABET[pick] as char);
        }
        rest = &rest[idx + RANDOM_STRING_PLACEHOLDER.len()..];
    }
    out.push_str(rest);
    out
}

/// Send an HTTP/2 `CONNECT` request for either a TCP target (`host:port`) or
/// the reserved `_udp2` pseudo-host.
pub async fn send_connect(
    sender: &mut SendRequest<Bytes>,
    authority: &str,
    auth_header: &str,
    extra_headers: &[(String, String)],
) -> io::Result<H2TunnelStream> {
    let uri: Uri = authority
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid CONNECT authority"))?;
    let mut builder = Request::builder().method(Method::CONNECT).uri(uri);
    let auth_val = HeaderValue::from_str(auth_header).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid Proxy-Authorization header value",
        )
    })?;
    builder = builder.header(PROXY_AUTHORIZATION, auth_val);
    if !extra_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"))
    {
        builder = builder.header(USER_AGENT, "TrustTunnel");
    }
    for (name, value) in extra_headers {
        let header_name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "invalid custom header name")
        })?;
        let expanded = expand_header_value(value);
        let header_val = HeaderValue::from_str(&expanded).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "invalid custom header value")
        })?;
        builder = builder.header(header_name, header_val);
    }
    let req = builder.body(()).map_err(io::Error::other)?;
    let (resp_fut, send_stream) = sender.send_request(req, false).map_err(io::Error::other)?;
    let resp = resp_fut.await.map_err(io::Error::other)?;
    match resp.status() {
        StatusCode::OK => Ok(H2TunnelStream::new(send_stream, resp.into_body())),
        StatusCode::PROXY_AUTHENTICATION_REQUIRED => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "TrustTunnel proxy authentication failed (407)",
        )),
        status => Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            format!("TrustTunnel CONNECT rejected with status {status}"),
        )),
    }
}

/// Open an HTTP/2 `CONNECT host:port` TCP tunnel stream.
pub async fn connect_tcp(
    sender: &mut SendRequest<Bytes>,
    authority: &str,
    auth_header: &str,
    extra_headers: &[(String, String)],
) -> io::Result<H2TunnelStream> {
    send_connect(sender, authority, auth_header, extra_headers).await
}

/// Open an HTTP/2 `CONNECT _udp2` multiplexed UDP tunnel stream.
pub async fn open_udp2(
    sender: &mut SendRequest<Bytes>,
    auth_header: &str,
    extra_headers: &[(String, String)],
) -> io::Result<H2TunnelStream> {
    send_connect(sender, UDP_PSEUDO_HOST, auth_header, extra_headers).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_random_string_replaces_all_occurrences() {
        let out = expand_header_value("a-<random-string>-b-<random-string>");
        assert!(!out.contains(RANDOM_STRING_PLACEHOLDER));
        assert!(out.starts_with("a-"));
        assert!(out.contains("-b-"));
        assert_eq!(out.len(), "a-".len() + 16 + "-b-".len() + 16);
    }

    #[test]
    fn expand_random_string_leaves_plain_values_unchanged() {
        assert_eq!(expand_header_value("plain-value"), "plain-value");
    }
}
