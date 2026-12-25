//! Traffic sniffing for honk-core.
//!
//! Extracts protocol-level information from the initial bytes of a TCP
//! connection to enable domain-based routing without relying on DNS.
//!
//! ## Supported sniffing
//!
//! - **TLS SNI** (Server Name Indication): Extracts the target hostname
//!   from the TLS ClientHello message. This enables domain-based routing
//!   for HTTPS traffic without needing to decrypt the connection.
//!
//! ## Protocol Format
//!
//! ```text
//! TLS Record Layer (5 bytes):
//!   [0]     Content Type (0x16 = Handshake)
//!   [1..2]  Version
//!   [3..4]  Length (big-endian)
//!
//! Handshake (variable):
//!   [0]     Msg Type (0x01 = ClientHello)
//!   [1..3]  Length
//!   [4..5]  Client Version
//!   [6..37] Random
//!   ...     Session ID, Cipher Suites, Compression, Extensions
//!
//! SNI Extension (inside Extensions):
//!   [0..1]  Type = 0x0000
//!   [2..3]  Length
//!   [4..5]  Server Name List Length
//!   [6]     Name Type = 0x00 (hostname)
//!   [7..8]  Name Length
//!   [9..]   Hostname (ASCII)
//! ```

use bytes::BufMut;
use honk_router::SniffPlan;
use tokio::io::{AsyncRead, AsyncReadExt};
use tracing::debug;

/// Maximum bytes buffered while sniffing TLS ClientHello or HTTP headers.
/// Sized to hold post-quantum ClientHellos (e.g. X25519MLKEM768) and split
/// records while keeping untrusted length fields strictly bounded (#64 P1-7).
const MAX_CLIENT_HELLO_SIZE: usize = 16 * 1024;

/// Free space for one read; holds a post-quantum ClientHello.
const SNIFF_READ_SIZE: usize = 2048;

/// How long a flow is held back for its first bytes when no rule says otherwise.
pub const DEFAULT_SNIFF_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(300);

/// Supported traffic types detected by sniffing; the domain lives in
/// [`SniffResult::domain`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficType {
    Tls,
    Http,
    Ssh,
    Rdp,
    BitTorrent,
    Unknown,
}

impl TrafficType {
    /// The name `protocol` and `sniffer` settings use.
    pub const fn protocol(self) -> Option<&'static str> {
        match self {
            Self::Tls => Some("tls"),
            Self::Http => Some("http"),
            Self::Ssh => Some("ssh"),
            Self::Rdp => Some("rdp"),
            Self::BitTorrent => Some("bittorrent"),
            Self::Unknown => None,
        }
    }
}

/// Server-first cleartext/TLS-upgraded mail ports where the server speaks
/// before the client; sniffing would otherwise wait out the full deadline.
pub fn is_server_first_port(port: u16) -> bool {
    matches!(port, 25 | 465 | 587 | 143 | 993 | 110 | 995)
}

/// Result of sniffing a connection.
#[derive(Debug, Clone)]
pub struct SniffResult {
    /// Detected traffic type
    pub traffic_type: TrafficType,
    /// Extracted domain (from SNI or HTTP Host)
    pub domain: Option<String>,
    /// Whether TLS ClientHello carried the ECH extension (`0xfe0d`).
    pub has_ech: bool,
    /// Buffered bytes read during sniffing (need to be forwarded)
    pub buffered: Vec<u8>,
}

impl SniffResult {
    /// Create an empty/unknown result.
    pub fn unknown() -> Self {
        Self {
            traffic_type: TrafficType::Unknown,
            domain: None,
            has_ech: false,
            buffered: Vec::new(),
        }
    }

    /// Create a result with a domain extracted from TLS SNI.
    pub fn tls_sni(domain: String, buffered: Vec<u8>) -> Self {
        Self {
            traffic_type: TrafficType::Tls,
            domain: Some(domain),
            has_ech: false,
            buffered,
        }
    }
}

/// Sniff a TCP stream to extract the target domain.
///
/// Reads the initial bytes of a connection and attempts to extract
/// the TLS SNI hostname. Returns both the sniffing result and
/// the buffered bytes that need to be forwarded to the proxy.
///
/// # Arguments
///
/// * `stream` - The TCP stream to sniff
/// * `plan` - Which protocols to look for, and for how long
///
/// # Returns
///
/// A `SniffResult` containing the extracted domain (if any) and
/// the buffered initial bytes that must be forwarded.
pub async fn sniff_tcp(stream: &mut (impl AsyncRead + Unpin), plan: &SniffPlan) -> SniffResult {
    let deadline = tokio::time::Instant::now() + plan.timeout.unwrap_or(DEFAULT_SNIFF_TIMEOUT);
    let mut buf = Vec::new();

    loop {
        let required = sniff_required_len(&buf, plan);
        if required <= buf.len() || buf.len() == MAX_CLIENT_HELLO_SIZE {
            break;
        }

        // Takes what has arrived, also beyond `required`: all of it is forwarded.
        buf.reserve(SNIFF_READ_SIZE);
        let room = MAX_CLIENT_HELLO_SIZE - buf.len();
        let mut space = (&mut buf).limit(room);
        match tokio::time::timeout_at(deadline, stream.read_buf(&mut space)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(_)) => {}
            Err(_) => {
                debug!(bytes = buf.len(), "TCP sniffing timed out");
                break;
            }
            Ok(Err(e)) => {
                debug!(bytes = buf.len(), error = %e, "TCP sniffing read failed");
                break;
            }
        }
    }

    // A caller may keep the bytes for as long as the connection lives.
    buf.shrink_to_fit();
    let data = buf;
    if plan.wants("tls")
        && let Some(tls) = parse_tls_client_hello(&data)
    {
        return SniffResult {
            traffic_type: TrafficType::Tls,
            // Do not treat ECH outer public_name SNI as the real destination domain.
            domain: if tls.has_ech { None } else { tls.domain },
            has_ech: tls.has_ech,
            buffered: data,
        };
    }
    if plan.wants("http")
        && let Some(host) = parse_http_request(&data)
    {
        return SniffResult {
            traffic_type: TrafficType::Http,
            domain: host,
            has_ech: false,
            buffered: data,
        };
    }
    if let Some(protocol) = detect_non_domain_stream_protocol(&data)
        && protocol.protocol().is_some_and(|name| plan.wants(name))
    {
        return SniffResult {
            traffic_type: protocol,
            domain: None,
            has_ech: false,
            buffered: data,
        };
    }
    SniffResult {
        traffic_type: TrafficType::Unknown,
        domain: None,
        has_ech: false,
        buffered: data,
    }
}

/// Detect non-domain stream protocols (SSH, RDP, BitTorrent) so sniffing
/// classifies them immediately without polluting negative caches (#64 P1-6).
fn detect_non_domain_stream_protocol(data: &[u8]) -> Option<TrafficType> {
    if data.starts_with(b"SSH-2.0-") || data.starts_with(b"SSH-1.99-") {
        return Some(TrafficType::Ssh);
    }
    // TPKT header (version 3, reserved 0, length >= 11) + COTP Connection Request (0xe0).
    if data.len() >= 6
        && data[0] == 0x03
        && data[1] == 0x00
        && u16::from_be_bytes([data[2], data[3]]) >= 11
        && data[5] == 0xe0
    {
        return Some(TrafficType::Rdp);
    }
    if data.starts_with(b"\x13BitTorrent protocol") {
        return Some(TrafficType::BitTorrent);
    }
    None
}

/// Return the prefix length needed to make a bounded sniffing decision.
/// TLS waits for its declared first record and ClientHello handshake; HTTP
/// waits for the complete header terminator.  Unknown protocols get only the
/// initial five-byte classification prefix, avoiding an unnecessary delay.
fn sniff_required_len(data: &[u8], plan: &SniffPlan) -> usize {
    if data.is_empty() {
        return 1;
    }
    if data[0] == 0x16 && plan.wants("tls") {
        if data.len() < 5 {
            return 5;
        }
        let record_end = 5 + u16::from_be_bytes([data[3], data[4]]) as usize;
        if record_end > MAX_CLIENT_HELLO_SIZE {
            return MAX_CLIENT_HELLO_SIZE;
        }
        if data.len() < 9 {
            return record_end;
        }
        if data[5] != 0x01 {
            return record_end;
        }
        let handshake_len = u24_from_be(&data[6..9]) as usize;
        let hello_end = 9 + handshake_len;
        if hello_end <= record_end {
            return record_end.min(MAX_CLIENT_HELLO_SIZE);
        }
        // ClientHello spans multiple TLS handshake records; walk available
        // record headers so we read enough bytes to reassemble it.
        let mut cursor = record_end;
        let mut collected = record_end.saturating_sub(5);
        let needed = 4 + handshake_len;
        while collected < needed {
            if cursor + 5 > data.len() {
                return (cursor + 5).min(MAX_CLIENT_HELLO_SIZE);
            }
            if data[cursor] != 0x16 {
                return cursor;
            }
            let next_len = u16::from_be_bytes([data[cursor + 3], data[cursor + 4]]) as usize;
            cursor += 5 + next_len;
            collected += next_len;
            if cursor >= MAX_CLIENT_HELLO_SIZE {
                return MAX_CLIENT_HELLO_SIZE;
            }
        }
        return cursor.min(MAX_CLIENT_HELLO_SIZE);
    }
    if plan.wants("http") && is_http_request_prefix(data) {
        return if data.windows(4).any(|window| window == b"\r\n\r\n") {
            data.len()
        } else {
            MAX_CLIENT_HELLO_SIZE
        };
    }
    if b"SSH-2.0-".starts_with(data) || b"SSH-1.99-".starts_with(data) {
        return 9;
    }
    if data[0] == 0x03 && (data.len() < 2 || data[1] == 0x00) {
        return 6;
    }
    if b"\x13BitTorrent protocol".starts_with(data) {
        return 20;
    }
    5
}

/// Whether `data` can still be the start of a supported HTTP request method.
fn is_http_request_prefix(data: &[u8]) -> bool {
    const METHODS: &[&[u8]] = &[
        b"GET ",
        b"POST ",
        b"CONNECT ",
        b"HEAD ",
        b"PUT ",
        b"DELETE ",
        b"OPTIONS ",
        b"PATCH ",
        b"TRACE ",
    ];

    METHODS
        .iter()
        .any(|method| method.starts_with(data) || data.starts_with(method))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TlsHelloSniff {
    pub(crate) domain: Option<String>,
    pub(crate) has_ech: bool,
}

/// Parse TLS ClientHello and return protocol detection, optional SNI, and ECH flag.
fn parse_tls_client_hello(data: &[u8]) -> Option<TlsHelloSniff> {
    let mut pos = 0;

    // TLS Record Layer
    if data.len() < 5 {
        return None;
    }

    let content_type = data[pos];
    pos += 1;

    if content_type != 0x16 {
        // Not a TLS Handshake
        return None;
    }

    let version = u16::from_be_bytes([data[pos], data[pos + 1]]);
    pos += 2;

    // Accept TLS 1.0 - 1.3 (0x0301..=0x0304)
    if !(0x0301..=0x0304).contains(&version) {
        return None;
    }

    let record_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
    pos += 2;

    let available = (pos + record_len).min(data.len());

    // Handshake
    if pos >= available {
        return None;
    }

    let handshake_type = data[pos];
    pos += 1;

    if handshake_type != 0x01 {
        // Not a ClientHello
        return None;
    }

    if pos + 3 > available {
        return None;
    }

    let handshake_len = u24_from_be(&data[pos..pos + 3]) as usize;
    pos += 3;

    let first_record_body = available - pos;
    if handshake_len <= first_record_body || available < 5 + record_len {
        let body_end = pos + handshake_len.min(first_record_body);
        return parse_client_hello_details(&data[pos..body_end]);
    }

    // Reassemble ClientHello body split across consecutive TLS Handshake (0x16) records (#64 P1-7).
    let target = handshake_len.min(MAX_CLIENT_HELLO_SIZE);
    let mut reassembled = Vec::with_capacity(target);
    reassembled.extend_from_slice(&data[pos..available]);
    let mut cursor = 5 + record_len;
    while reassembled.len() < target && cursor + 5 <= data.len() {
        if data[cursor] != 0x16 {
            break;
        }
        let rec_ver = u16::from_be_bytes([data[cursor + 1], data[cursor + 2]]);
        if !(0x0301..=0x0304).contains(&rec_ver) {
            break;
        }
        let rec_len = u16::from_be_bytes([data[cursor + 3], data[cursor + 4]]) as usize;
        let rec_start = cursor + 5;
        let rec_end = (rec_start + rec_len).min(data.len());
        let take = (target - reassembled.len()).min(rec_end - rec_start);
        reassembled.extend_from_slice(&data[rec_start..rec_start + take]);
        if rec_end < rec_start + rec_len {
            break;
        }
        cursor = rec_end;
    }
    parse_client_hello_details(&reassembled)
}

/// Parse TLS ClientHello and extract the SNI hostname (excluding ECH outer SNI).
#[cfg(test)]
fn parse_tls_sni(data: &[u8]) -> Option<String> {
    let hello = parse_tls_client_hello(data)?;
    if hello.has_ech { None } else { hello.domain }
}

/// Parse a TLS ClientHello handshake message body (the bytes after the
/// 4-byte handshake type + length header) and extract SNI and ECH presence.
///
/// Shared with the QUIC sniffer: QUIC carries TLS handshake messages
/// directly in CRYPTO frames without a TLS record header (RFC 9001 §4.1.3).
pub(crate) fn parse_client_hello_details(data: &[u8]) -> Option<TlsHelloSniff> {
    let mut pos = 0;
    let handshake_end = data.len();

    // Client Version (2 bytes)
    if pos + 2 > handshake_end {
        return None;
    }
    let _client_version = u16::from_be_bytes([data[pos], data[pos + 1]]);
    pos += 2;

    // Random (32 bytes)
    if pos + 32 > handshake_end {
        return None;
    }
    pos += 32;

    // Session ID
    if pos >= handshake_end {
        return None;
    }
    let session_id_len = data[pos] as usize;
    pos += 1;
    if pos + session_id_len > handshake_end {
        return None;
    }
    pos += session_id_len;

    // Cipher Suites
    if pos + 2 > handshake_end {
        return None;
    }
    let cipher_suites_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
    pos += 2;
    if pos + cipher_suites_len > handshake_end {
        return None;
    }
    pos += cipher_suites_len;

    // Compression Methods
    if pos >= handshake_end {
        return None;
    }
    let compression_len = data[pos] as usize;
    pos += 1;
    if pos + compression_len > handshake_end {
        return None;
    }
    pos += compression_len;

    // Extensions (optional in TLS 1.2 ClientHello)
    if pos + 2 > handshake_end {
        return Some(TlsHelloSniff {
            domain: None,
            has_ech: false,
        });
    }
    let extensions_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
    pos += 2;

    let extensions_end = (pos + extensions_len).min(handshake_end);
    let mut domain = None;
    let mut has_ech = false;

    // Scan extensions for SNI (0x0000) and ECH (0xfe0d).
    while pos + 4 <= extensions_end {
        let ext_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let ext_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        pos += 4;

        if pos + ext_len > extensions_end {
            break;
        }

        if ext_type == 0x0000 && domain.is_none() {
            domain = parse_sni_extension(&data[pos..pos + ext_len]);
        } else if ext_type == 0xfe0d {
            has_ech = true;
        }

        pos += ext_len;
    }

    Some(TlsHelloSniff { domain, has_ech })
}

/// Parse an SNI extension payload and extract the hostname.
fn parse_sni_extension(data: &[u8]) -> Option<String> {
    if data.len() < 5 {
        return None;
    }

    let mut pos = 0;

    // Server Name List Length
    let list_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
    pos += 2;

    if pos + list_len > data.len() {
        return None;
    }

    let list_end = pos + list_len;

    while pos + 3 <= list_end {
        let name_type = data[pos];
        pos += 1;

        let name_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
        pos += 2;

        if pos + name_len > list_end {
            break;
        }

        if name_type == 0x00 {
            // DNS hostname
            let hostname_bytes = &data[pos..pos + name_len];
            if let Ok(hostname) = std::str::from_utf8(hostname_bytes) {
                let hostname = hostname.trim_end_matches('.').to_lowercase();
                if !hostname.is_empty() && is_valid_hostname(&hostname) {
                    return Some(hostname);
                }
            }
        }

        pos += name_len;
    }

    None
}

/// Parse HTTP request and return `Some(host)` when an HTTP request line is
/// detected (`Some(None)` if no valid hostname `Host` header is present).
fn parse_http_request(data: &[u8]) -> Option<Option<String>> {
    let text = std::str::from_utf8(data).ok()?;

    if !text.starts_with("GET ")
        && !text.starts_with("POST ")
        && !text.starts_with("CONNECT ")
        && !text.starts_with("HEAD ")
        && !text.starts_with("PUT ")
        && !text.starts_with("DELETE ")
        && !text.starts_with("OPTIONS ")
        && !text.starts_with("PATCH ")
        && !text.starts_with("TRACE ")
    {
        return None;
    }

    // Only scan the header section (stop at the first blank line).
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if line
            .get(.."host:".len())
            .is_some_and(|name| name.eq_ignore_ascii_case("host:"))
        {
            let raw = line["host:".len()..].trim();
            return Some(extract_http_hostname(raw));
        }
    }

    // Fallback to absolute-form URI (`GET http://example.com:8080/path HTTP/1.1`)
    // or authority-form (`CONNECT example.com:443 HTTP/1.1`) on the request line.
    if let Some(request_line) = text.lines().next() {
        let mut parts = request_line.split_whitespace();
        if let (Some(method), Some(target)) = (parts.next(), parts.next()) {
            let authority = if method == "CONNECT" {
                Some(target)
            } else if let Some(rest) = target
                .strip_prefix("http://")
                .or_else(|| target.strip_prefix("https://"))
                .or_else(|| target.strip_prefix("HTTP://"))
                .or_else(|| target.strip_prefix("HTTPS://"))
            {
                Some(rest.split('/').next().unwrap_or(rest))
            } else {
                None
            };
            if let Some(authority) = authority {
                let host_port = authority
                    .rsplit_once('@')
                    .map_or(authority, |(_, right)| right);
                if let Some(host) = extract_http_hostname(host_port) {
                    return Some(Some(host));
                }
            }
        }
    }

    Some(None)
}

fn extract_http_hostname(raw: &str) -> Option<String> {
    let raw = raw.trim();
    // Bracketed IPv6 literal is not a domain name.
    if raw.starts_with('[') {
        return None;
    }
    let host = raw.split(':').next().unwrap_or(raw).trim_end_matches('.');
    if !host.is_empty() && is_valid_hostname(host) {
        Some(host.to_lowercase())
    } else {
        None
    }
}

#[cfg(test)]
fn parse_http_host(data: &[u8]) -> Option<String> {
    parse_http_request(data).flatten()
}

/// Parse a 3-byte big-endian integer.
fn u24_from_be(bytes: &[u8]) -> u32 {
    ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | (bytes[2] as u32)
}

/// Validate that a string looks like a valid domain hostname (excluding IP literals).
fn is_valid_hostname(hostname: &str) -> bool {
    if hostname.is_empty() || hostname.len() > 253 {
        return false;
    }
    if hostname.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }

    for label in hostname.split('.') {
        if label.is_empty() || label.len() > 63 {
            return false;
        }

        // Labels must start/end with alphanumeric
        let first = label.chars().next().unwrap_or('\0');
        let last = label.chars().last().unwrap_or('\0');

        if !first.is_ascii_alphanumeric() || !last.is_ascii_alphanumeric() {
            return false;
        }

        // Labels can contain alphanumeric and hyphens
        for ch in label.chars() {
            if !ch.is_ascii_alphanumeric() && ch != '-' {
                return false;
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    /// Build a minimal TLS ClientHello with SNI.
    fn build_tls_client_hello(sni: &str) -> Vec<u8> {
        let mut buf = Vec::new();

        // SNI extension
        let sni_bytes = sni.as_bytes();
        let sni_list_data_len = 3 + sni_bytes.len(); // type(1) + name_len(2) + name
        let sni_ext_data_len = 2 + sni_list_data_len; // list_len_field(2) + list_data
        let sni_ext_len = sni_ext_data_len;

        // Extensions
        let mut extensions = Vec::new();
        // SNI extension
        extensions.extend_from_slice(&0x0000u16.to_be_bytes()); // type
        extensions.extend_from_slice(&(sni_ext_len as u16).to_be_bytes()); // length
        extensions.extend_from_slice(&(sni_list_data_len as u16).to_be_bytes());
        extensions.push(0x00); // name type: hostname
        extensions.extend_from_slice(&(sni_bytes.len() as u16).to_be_bytes()); // name length
        extensions.extend_from_slice(sni_bytes); // hostname

        // Handshake body
        let mut handshake = Vec::new();
        handshake.push(0x01); // ClientHello
        handshake.extend_from_slice(&0u32.to_be_bytes()[1..]); // 3-byte length placeholder
        handshake.extend_from_slice(&0x0303u16.to_be_bytes()); // TLS 1.2
        handshake.extend_from_slice(&[0u8; 32]); // random
        handshake.push(0x00); // session ID length = 0
        handshake.extend_from_slice(&0u16.to_be_bytes()); // cipher suites length = 0
        handshake.push(0x00); // compression length = 0
        handshake.extend_from_slice(&(extensions.len() as u16).to_be_bytes()); // extensions length
        handshake.extend_from_slice(&extensions);

        // Fix handshake length
        let handshake_body_len = handshake.len() - 4; // minus type + 3-byte length

        handshake[1] = ((handshake_body_len >> 16) & 0xff) as u8;
        handshake[2] = ((handshake_body_len >> 8) & 0xff) as u8;
        handshake[3] = (handshake_body_len & 0xff) as u8;

        // TLS Record
        buf.push(0x16); // Handshake
        buf.extend_from_slice(&0x0303u16.to_be_bytes()); // TLS 1.2
        buf.extend_from_slice(&(handshake.len() as u16).to_be_bytes()); // record length
        buf.extend_from_slice(&handshake);

        buf
    }
    #[tokio::test]
    async fn sniff_tcp_reassembles_fragmented_client_hello() {
        let hello = build_tls_client_hello("fragmented.example");
        let (mut writer, mut reader) = tokio::io::duplex(8192);
        let producer = tokio::spawn(async move {
            for chunk in hello.chunks(3) {
                writer.write_all(chunk).await.unwrap();
                tokio::task::yield_now().await;
            }
        });

        let sniffed = sniff_tcp(&mut reader, &SniffPlan::ALL).await;
        producer.await.unwrap();
        assert_eq!(sniffed.domain.as_deref(), Some("fragmented.example"));
        assert_eq!(
            sniffed.buffered,
            build_tls_client_hello("fragmented.example")
        );
    }

    #[tokio::test]
    async fn sniff_tcp_reassembles_fragmented_http_header() {
        let request = b"GET / HTTP/1.1\r\nHost: fragmented.example\r\n\r\n";
        let (mut writer, mut reader) = tokio::io::duplex(8192);
        let producer = tokio::spawn(async move {
            for chunk in request.chunks(2) {
                writer.write_all(chunk).await.unwrap();
                tokio::task::yield_now().await;
            }
        });

        let sniffed = sniff_tcp(&mut reader, &SniffPlan::ALL).await;
        producer.await.unwrap();
        assert_eq!(sniffed.domain.as_deref(), Some("fragmented.example"));
        assert_eq!(sniffed.buffered, request);
    }

    #[tokio::test]
    async fn a_request_that_has_arrived_takes_one_read() {
        struct Counted(std::io::Cursor<Vec<u8>>, usize);
        impl AsyncRead for Counted {
            fn poll_read(
                mut self: std::pin::Pin<&mut Self>,
                cx: &mut std::task::Context<'_>,
                buf: &mut tokio::io::ReadBuf<'_>,
            ) -> std::task::Poll<std::io::Result<()>> {
                self.1 += 1;
                std::pin::Pin::new(&mut self.0).poll_read(cx, buf)
            }
        }
        let http = b"GET / HTTP/1.1\r\nHost: a.example\r\n\r\n".to_vec();
        for request in [http, build_tls_client_hello("a.example")] {
            let mut stream = Counted(std::io::Cursor::new(request.clone()), 0);
            let sniffed = sniff_tcp(&mut stream, &SniffPlan::ALL).await;
            assert_eq!(sniffed.domain.as_deref(), Some("a.example"));
            assert_eq!((sniffed.buffered, stream.1), (request, 1));
        }
    }

    #[test]
    fn every_server_first_mail_port_skips_sniffing() {
        for port in [25, 465, 587, 143, 993, 110, 995] {
            assert!(is_server_first_port(port), "{port}");
        }
        for port in [22, 80, 443, 3389] {
            assert!(!is_server_first_port(port), "{port}");
        }
    }

    fn plan(sniffer: &[&str], timeout: &str) -> SniffPlan {
        let config: honk_config::routing::RoutingConfig =
            serde_json::from_value(serde_json::json!({
                "rules": [{ "action": "sniff", "sniffer": sniffer, "timeout": timeout }],
                "final": "direct"
            }))
            .unwrap();
        honk_router::Router::from_config(&config)
            .unwrap()
            .sniff_plan(&Default::default(), None)
            .unwrap()
    }

    #[tokio::test(start_paused = true)]
    async fn a_client_banner_ends_sniffing_at_once() {
        for (banner, expected) in [
            (&b"SSH-2.0-OpenSSH_9.6\r\n"[..], TrafficType::Ssh),
            (&b"EHLO mail.example\r\n"[..], TrafficType::Unknown),
        ] {
            let (mut writer, mut reader) = tokio::io::duplex(8192);
            writer.write_all(banner).await.unwrap();
            let started = tokio::time::Instant::now();
            let sniffed = sniff_tcp(&mut reader, &SniffPlan::ALL).await;
            assert_eq!(sniffed.traffic_type, expected);
            assert!(banner.starts_with(&sniffed.buffered));
            assert_eq!(started.elapsed(), std::time::Duration::ZERO);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn sniffing_waits_only_for_the_protocols_and_time_in_the_plan() {
        // An unfinished ClientHello: worth waiting for only when TLS is wanted.
        let partial = &build_tls_client_hello("a.example")[..20];
        for (plan, waited) in [
            (plan(&["tls"], "70ms"), 70),
            (plan(&["http"], "70ms"), 0),
            (SniffPlan::ALL, 300),
        ] {
            let (mut writer, mut reader) = tokio::io::duplex(8192);
            writer.write_all(partial).await.unwrap();
            let started = tokio::time::Instant::now();
            let sniffed = sniff_tcp(&mut reader, &plan).await;
            assert_eq!(started.elapsed().as_millis(), waited, "{plan:?}");
            assert!(partial.starts_with(&sniffed.buffered));
        }

        for (sniffer, expected) in [("tls", TrafficType::Tls), ("http", TrafficType::Unknown)] {
            let hello = build_tls_client_hello("a.example");
            let (mut writer, mut reader) = tokio::io::duplex(8192);
            writer.write_all(&hello).await.unwrap();
            let sniffed = sniff_tcp(&mut reader, &plan(&[sniffer], "70ms")).await;
            assert_eq!(sniffed.traffic_type, expected);
            assert_eq!(sniffed.domain.is_some(), expected == TrafficType::Tls);
        }
    }

    #[tokio::test]
    async fn sniff_tcp_timeout_replays_every_consumed_byte() {
        let (mut writer, mut reader) = tokio::io::duplex(8192);
        writer.write_all(&[0x16, 0x03, 0x03, 0x00]).await.unwrap();
        let sniffed = sniff_tcp(&mut reader, &SniffPlan::ALL).await;
        assert_eq!(sniffed.traffic_type, TrafficType::Unknown);
        assert_eq!(sniffed.buffered, [0x16, 0x03, 0x03, 0x00]);
    }

    #[test]
    fn test_parse_tls_sni_basic() {
        let data = build_tls_client_hello("www.google.com");
        let result = parse_tls_sni(&data);
        assert_eq!(result, Some("www.google.com".to_string()));
    }

    #[test]
    fn test_parse_tls_sni_with_subdomain() {
        let data = build_tls_client_hello("api.github.com");
        let result = parse_tls_sni(&data);
        assert_eq!(result, Some("api.github.com".to_string()));
    }

    #[test]
    fn test_parse_tls_sni_non_tls() {
        let data = b"GET / HTTP/1.1\r\nHost: example.com\r\n\r\n".to_vec();
        let result = parse_tls_sni(&data);
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_http_host() {
        let data = b"GET /index.html HTTP/1.1\r\nHost: www.example.com\r\nUser-Agent: curl\r\n\r\n";
        let result = parse_http_host(data);
        assert_eq!(result, Some("www.example.com".to_string()));
    }

    #[test]
    fn test_parse_http_host_with_port() {
        let data = b"GET / HTTP/1.1\r\nHost: example.com:8080\r\n\r\n";
        let result = parse_http_host(data);
        assert_eq!(result, Some("example.com".to_string()));
    }
    #[tokio::test]
    async fn test_sniff_tcp_detects_fragmented_http_host() {
        use tokio::io::AsyncWriteExt;

        let (mut client, mut server) = tokio::io::duplex(1024);
        let request = b"GET / HTTP/1.1\r\nHost: fragmented.example.com\r\n\r\n";
        let writer = tokio::spawn(async move {
            client.write_all(&request[..20]).await.unwrap();
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            client.write_all(&request[20..]).await.unwrap();
        });

        let result = sniff_tcp(&mut server, &SniffPlan::ALL).await;
        writer.await.unwrap();

        assert_eq!(result.domain.as_deref(), Some("fragmented.example.com"));
        assert_eq!(result.traffic_type, TrafficType::Http);
        assert_eq!(result.buffered, request);
    }

    #[test]
    fn test_is_valid_hostname() {
        assert!(is_valid_hostname("google.com"));
        assert!(is_valid_hostname("www.example.com"));
        assert!(is_valid_hostname("a.co"));
        assert!(!is_valid_hostname(""));
        assert!(!is_valid_hostname("-bad.com"));
        assert!(!is_valid_hostname("bad-.com"));
        assert!(!is_valid_hostname("invalid_domain.com"));
    }

    #[test]
    fn test_u24_from_be() {
        assert_eq!(u24_from_be(&[0x00, 0x00, 0x01]), 1);
        assert_eq!(u24_from_be(&[0x00, 0x01, 0x00]), 256);
        assert_eq!(u24_from_be(&[0x01, 0x00, 0x00]), 65536);
        assert_eq!(u24_from_be(&[0xFF, 0xFF, 0xFF]), 16777215);
    }

    #[test]
    fn test_ech_suppresses_outer_sni_and_preserves_tls_type() {
        let mut extensions = Vec::new();
        // SNI extension for outer public_name
        let sni = b"cloudflare-ech.com";
        let list_len = (3 + sni.len()) as u16;
        let ext_len = 2 + list_len;
        extensions.extend_from_slice(&0x0000u16.to_be_bytes());
        extensions.extend_from_slice(&ext_len.to_be_bytes());
        extensions.extend_from_slice(&list_len.to_be_bytes());
        extensions.push(0x00);
        extensions.extend_from_slice(&(sni.len() as u16).to_be_bytes());
        extensions.extend_from_slice(sni);
        // ECH extension (0xfe0d)
        extensions.extend_from_slice(&0xfe0du16.to_be_bytes());
        extensions.extend_from_slice(&4u16.to_be_bytes());
        extensions.extend_from_slice(&[0, 1, 2, 3]);

        let mut handshake = Vec::new();
        handshake.push(0x01);
        handshake.extend_from_slice(&[0, 0, 0]);
        handshake.extend_from_slice(&0x0303u16.to_be_bytes());
        handshake.extend_from_slice(&[0u8; 32]);
        handshake.push(0);
        handshake.extend_from_slice(&0u16.to_be_bytes());
        handshake.push(0);
        handshake.extend_from_slice(&(extensions.len() as u16).to_be_bytes());
        handshake.extend_from_slice(&extensions);
        let body_len = handshake.len() - 4;
        handshake[1] = ((body_len >> 16) & 0xff) as u8;
        handshake[2] = ((body_len >> 8) & 0xff) as u8;
        handshake[3] = (body_len & 0xff) as u8;

        let mut record = vec![0x16, 0x03, 0x03];
        record.extend_from_slice(&(handshake.len() as u16).to_be_bytes());
        record.extend_from_slice(&handshake);

        let parsed = parse_tls_client_hello(&record).expect("valid TLS ClientHello");
        assert!(parsed.has_ech);
        assert_eq!(
            parse_tls_sni(&record),
            None,
            "ECH outer SNI must not be exposed as domain"
        );
    }

    #[test]
    fn test_http_host_ignores_body_and_ip_literals_and_strips_trailing_dot() {
        assert_eq!(
            parse_http_host(b"PATCH /x HTTP/1.1\r\nHost: Example.COM.\r\n\r\n"),
            Some("example.com".to_string())
        );
        assert_eq!(
            parse_http_host(b"GET / HTTP/1.1\r\n\r\nHost: evil.example\r\n"),
            None,
            "body lines after CRLFCRLF must not be parsed as Host"
        );
        assert_eq!(
            parse_http_host(b"GET / HTTP/1.1\r\nHost: 1.2.3.4:80\r\n\r\n"),
            None,
            "IPv4 literal must not be treated as a domain"
        );
        assert_eq!(
            parse_http_request(b"GET / HTTP/1.1\r\nHost: 1.2.3.4\r\n\r\n"),
            Some(None),
            "HTTP without domain still detects HTTP protocol"
        );
    }

    #[test]
    fn test_http_request_line_absolute_and_connect_fallback() {
        assert_eq!(
            parse_http_host(b"GET http://Example.COM.:8080/path HTTP/1.1\r\n\r\n"),
            Some("example.com".to_string())
        );
        assert_eq!(
            parse_http_host(b"CONNECT proxy.example.org:443 HTTP/1.1\r\n\r\n"),
            Some("proxy.example.org".to_string())
        );
        assert_eq!(
            parse_http_request(b"GET http://1.2.3.4:8080/path HTTP/1.1\r\n\r\n"),
            Some(None)
        );
    }

    #[test]
    fn parse_tls_client_hello_reassembles_split_records() {
        let single = build_tls_client_hello("split.example.org");
        // Extract handshake message (after the 5-byte TLS record header) and split
        // it across two TLS 0x16 records so the SNI extension lands in record #2.
        let handshake = &single[5..];
        let split_at = 40;
        let mut two_records = Vec::new();
        for chunk in [&handshake[..split_at], &handshake[split_at..]] {
            two_records.push(0x16);
            two_records.extend_from_slice(&[0x03, 0x01]);
            two_records.extend_from_slice(&(chunk.len() as u16).to_be_bytes());
            two_records.extend_from_slice(chunk);
        }
        assert_eq!(
            parse_tls_sni(&two_records),
            Some("split.example.org".to_string())
        );
        assert_eq!(
            sniff_required_len(&two_records, &SniffPlan::ALL),
            two_records.len()
        );
    }

    #[test]
    fn detect_ssh_rdp_and_bittorrent_stream_protocols() {
        assert_eq!(
            detect_non_domain_stream_protocol(b"SSH-2.0-OpenSSH_9.6\r\n"),
            Some(TrafficType::Ssh)
        );
        assert_eq!(
            detect_non_domain_stream_protocol(&[0x03, 0x00, 0x00, 0x13, 0x0e, 0xe0, 0x00]),
            Some(TrafficType::Rdp)
        );
        assert_eq!(
            detect_non_domain_stream_protocol(b"\x13BitTorrent protocol\x00\x00"),
            Some(TrafficType::BitTorrent)
        );
        assert_eq!(detect_non_domain_stream_protocol(b"HELLO"), None);
    }
}
