//! Packet sniffer pool for QUIC/UDP domain extraction.
//!
//! Manages per-flow sniffing sessions for QUIC Initial packets to extract
//! SNI (Server Name Indication) from UDP traffic. Initial packets are
//! decrypted per RFC 9001/RFC 9369 (see [`crate::control::quic`]) and their
//! CRYPTO frames reassembled per session into the TLS ClientHello stream.
//! Uses a negative cache for flows that failed to yield a domain, avoiding
//! repeated sniffing attempts for non-QUIC traffic.
//!
//! Mirrors the Go `packet_sniffer_pool.go` (1001L).

use crate::control::quic::{self, CryptoReassembly};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::debug;

/// How long a sniffer session stays alive waiting for QUIC handshake completion.
const SNIFFER_TTL: Duration = Duration::from_secs(5);
/// How long a positive (src_ip, dst_ip, dst_port) -> domain mapping is retained
/// for subsequent QUIC / 0-RTT short-header flows (sing-box 5m parity).
const POSITIVE_DOMAIN_TTL: Duration = Duration::from_secs(300);
/// How often the janitor cleans up expired sessions.
const JANITOR_INTERVAL: Duration = Duration::from_millis(250);
/// How many consecutive no-SNI attempts before marking DCID as failed.
const NO_SNI_THRESHOLD: u32 = 4;
/// How long sniffing is disabled after reaching the no-SNI threshold.
const NO_SNI_BYPASS_TTL: Duration = Duration::from_secs(1);
/// Upper bound on Initial packets sniffed per flow while a ClientHello
/// stays fragmented; beyond it the flow is treated as unresolvable.
pub(crate) const MAX_INITIAL_SNIFF_PACKETS: u32 = 16;
/// Keep unrelated Initial decryptions off one pool mutex.
const SNIFFER_SHARDS: usize = 32;
/// Hard per-shard cap on positive QUIC domain cache entries (32 * 512 = 16,384 max).
const MAX_POSITIVE_DOMAINS_PER_SHARD: usize = 512;
/// Hard per-shard cap on negative DCID entries (32 * 512 = 16,384 max).
const MAX_FAILED_DCIDS_PER_SHARD: usize = 512;
/// Hard per-shard cap on active sniffer sessions (32 * 512 = 16,384 max).
const MAX_SESSIONS_PER_SHARD: usize = 512;

/// Coarse UDP application protocol detected from a single datagram
/// (sing-box packet sniffer parity: DNS, STUN, DTLS, NTP, BitTorrent, QUIC).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UdpSniffProtocol {
    Quic,
    Dns,
    Stun,
    Dtls,
    Ntp,
    BitTorrent,
}

impl UdpSniffProtocol {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Quic => "quic",
            Self::Dns => "dns",
            Self::Stun => "stun",
            Self::Dtls => "dtls",
            Self::Ntp => "ntp",
            Self::BitTorrent => "bittorrent",
        }
    }
}

/// Detect common UDP protocols from a single datagram payload.
pub fn detect_udp_protocol(data: &[u8]) -> Option<UdpSniffProtocol> {
    if data.is_empty() {
        return None;
    }
    // STUN (RFC 5389): top 2 bits == 0, length % 4 == 0, magic cookie 0x2112A442 at bytes 4..8.
    if data.len() >= 20
        && (data[0] & 0xc0) == 0
        && data[4..8] == [0x21, 0x12, 0xa4, 0x42]
        && usize::from(u16::from_be_bytes([data[2], data[3]])) + 20 == data.len()
    {
        return Some(UdpSniffProtocol::Stun);
    }
    // DTLSPlaintext (RFC 6347 / RFC 9147 §4.1): content type 20..=23,
    // record version 0xFEFF (DTLS 1.0), 0xFEFD (DTLS 1.2 and DTLS 1.3
    // legacy_record_version on ClientHello/plaintext records), or 0xFEFC
    // (DTLS 1.3 draft/legacy version), with non-empty in-bounds fragment.
    // DTLS 1.3 unified DTLSCiphertext headers carry no magic bytes and are
    // intentionally not matched to avoid false positives on random UDP.
    if data.len() >= 13
        && (20..=23).contains(&data[0])
        && data[1] == 0xfe
        && matches!(data[2], 0xff | 0xfd | 0xfc)
    {
        let frag_len = usize::from(u16::from_be_bytes([data[11], data[12]]));
        if frag_len > 0 && 13 + frag_len <= data.len() {
            return Some(UdpSniffProtocol::Dtls);
        }
    }
    // BitTorrent UDP tracker connect request (BEP 15: magic 0x41727101980, action 0, 16 bytes)
    // or uTP ST_SYN (BEP 29: type=4, version=1, timestamp_diff=0, wnd>0, ack_nr=0,
    // valid extension chain ending at packet end).
    if data.len() == 16
        && data[0..8] == 0x0000_0417_2710_1980u64.to_be_bytes()
        && data[8..12] == [0, 0, 0, 0]
    {
        return Some(UdpSniffProtocol::BitTorrent);
    }
    if is_utp_syn(data) {
        return Some(UdpSniffProtocol::BitTorrent);
    }
    // NTP (RFC 5905): 48 bytes, version 3 or 4, mode 3 (client) or 4 (server).
    if data.len() == 48 {
        let version = (data[0] >> 3) & 0x07;
        let mode = data[0] & 0x07;
        if matches!(version, 3 | 4) && matches!(mode, 3 | 4) {
            return Some(UdpSniffProtocol::Ntp);
        }
    }
    // QUIC long header (RFC 9000/9369: fixed bit 0x40 + long form 0x80, known version).
    if data.len() >= 7 && (data[0] & 0xc0) == 0xc0 {
        let ver = u32::from_be_bytes([data[1], data[2], data[3], data[4]]);
        if matches!(ver, 0x0000_0001 | 0x6b33_43cf | 0xff00_001d) {
            return Some(UdpSniffProtocol::Quic);
        }
    }
    // DNS standard query (RFC 1035): validated header + QNAME/QTYPE/QCLASS wire structure.
    if is_dns_query(data) {
        return Some(UdpSniffProtocol::Dns);
    }
    None
}

fn is_utp_syn(data: &[u8]) -> bool {
    if data.len() < 20
        || data[0] != 0x41
        || data[8..12] != [0, 0, 0, 0]
        || data[12..16] == [0, 0, 0, 0]
        || data[18..20] != [0, 0]
    {
        return false;
    }
    let mut ext = data[1];
    let mut pos = 20usize;
    while ext != 0 {
        if !matches!(ext, 1 | 2) || pos + 2 > data.len() {
            return false;
        }
        let next_ext = data[pos];
        let ext_len = usize::from(data[pos + 1]);
        pos += 2;
        if pos + ext_len > data.len() {
            return false;
        }
        pos += ext_len;
        ext = next_ext;
    }
    pos == data.len()
}

fn is_dns_query(data: &[u8]) -> bool {
    // 12-byte header + at least root label (1) + QTYPE (2) + QCLASS (2).
    if data.len() < 17 {
        return false;
    }
    // Standard query flags: QR=0, OPCODE=0, AA=0, TC=0 (only RD bit 0 may be set);
    // RA=0, Z=0, RCODE=0 (AD/CD bits 5..4 may be set).
    if (data[2] & 0xfe) != 0 || (data[3] & 0xcf) != 0 {
        return false;
    }
    let qdcount = u16::from_be_bytes([data[4], data[5]]);
    let ancount = u16::from_be_bytes([data[6], data[7]]);
    let nscount = u16::from_be_bytes([data[8], data[9]]);
    let arcount = u16::from_be_bytes([data[10], data[11]]);
    if !(1..=16).contains(&qdcount) || ancount != 0 || nscount != 0 || arcount > 4 {
        return false;
    }
    let mut pos = 12usize;
    for _ in 0..qdcount {
        let mut name_len = 0usize;
        loop {
            if pos >= data.len() {
                return false;
            }
            let len = usize::from(data[pos]);
            pos += 1;
            if len == 0 {
                break;
            }
            if len > 63 {
                return false;
            }
            name_len += 1 + len;
            if name_len > 255 || pos + len > data.len() {
                return false;
            }
            if !data[pos..pos + len]
                .iter()
                .all(|&b| (0x21..=0x7e).contains(&b))
            {
                return false;
            }
            pos += len;
        }
        if pos + 4 > data.len() {
            return false;
        }
        let qtype = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let qclass = u16::from_be_bytes([data[pos + 2], data[pos + 3]]);
        if qtype == 0 || !matches!(qclass, 1..=4 | 255) {
            return false;
        }
        pos += 4;
    }
    if arcount == 0 {
        pos == data.len()
    } else {
        // Additional section must have room for at least one RR/EDNS0 OPT header (11 bytes).
        pos + 11 <= data.len()
    }
}

/// Outcome of feeding one datagram to the QUIC Initial sniffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuicSniffOutcome {
    /// Not a parseable/decryptable QUIC Initial (garbage, unsupported
    /// version, AEAD failure), or sniffing was skipped on a negative-cache
    /// hit — the flow is not provably QUIC and must keep the full userspace
    /// relay.
    NotQuic,
    /// A genuine, successfully decrypted QUIC Initial whose ClientHello
    /// spans multiple CRYPTO fragments that have not all arrived yet.  The
    /// flow is provably QUIC, but the domain decision is NOT final: the
    /// remaining fragments may still carry an SNI that re-routes it.
    Incomplete,
    /// A genuine, fully reassembled ClientHello that carries no usable SNI
    /// (or an unparsable one).  The flow is provably QUIC and no domain
    /// will ever arrive — a terminal state.
    CompleteNoDomain,
    /// A genuine, fully reassembled ClientHello carrying the ECH extension
    /// (`0xfe0d`).  Outer SNI is suppressed so routing can match `domain_is_ech`.
    CompleteEch,
    /// SNI extracted from a decrypted Initial — a terminal state.
    Domain(String),
}

impl QuicSniffOutcome {
    /// Whether a confirmed-QUIC sniff reached a terminal state: an SNI was
    /// extracted, or the complete ClientHello proved that none is available.
    /// Incomplete input may still change the routing decision when its
    /// remaining CRYPTO fragments arrive.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::CompleteNoDomain | Self::CompleteEch | Self::Domain(_)
        )
    }

    /// The sniffed SNI, if extraction succeeded.
    pub fn into_domain(self) -> Option<String> {
        match self {
            Self::Domain(domain) => Some(domain),
            _ => None,
        }
    }
}

/// A key identifying a QUIC flow family: (src, dst).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PacketSnifferKey {
    pub src_ip: [u8; 16],
    pub src_port: u16,
    pub dst_ip: [u8; 16],
    pub dst_port: u16,
}

impl PacketSnifferKey {
    pub fn new(src: SocketAddr, dst: SocketAddr) -> Self {
        let mut src_ip = [0u8; 16];
        let mut dst_ip = [0u8; 16];
        match src.ip() {
            std::net::IpAddr::V4(ip) => {
                src_ip[10] = 0xff;
                src_ip[11] = 0xff;
                src_ip[12..16].copy_from_slice(&ip.octets());
            }
            std::net::IpAddr::V6(ip) => src_ip.copy_from_slice(&ip.octets()),
        }
        match dst.ip() {
            std::net::IpAddr::V4(ip) => {
                dst_ip[10] = 0xff;
                dst_ip[11] = 0xff;
                dst_ip[12..16].copy_from_slice(&ip.octets());
            }
            std::net::IpAddr::V6(ip) => dst_ip.copy_from_slice(&ip.octets()),
        }
        Self {
            src_ip,
            src_port: src.port(),
            dst_ip,
            dst_port: dst.port(),
        }
    }
}

/// State for a single sniffer session.
struct SnifferSession {
    /// The sniffed domain (if extraction succeeded).
    domain: Option<String>,
    /// Whether the ClientHello carried the ECH extension (`0xfe0d`).
    has_ech: bool,
    /// Number of packets processed for this session.
    packets_seen: u32,
    /// Number of decrypted packets whose ClientHello was unusable.
    no_sni_count: u32,
    /// Number of datagrams that failed QUIC Initial parsing/decryption.
    error_count: u32,
    /// CRYPTO stream reassembly for ClientHellos spanning multiple
    /// Initial packets.
    crypto: CryptoReassembly,
    /// Whether this session has been finalized.
    done: bool,
    /// When this session expires.
    expires_at: Instant,
}

impl SnifferSession {
    fn new() -> Self {
        Self {
            domain: None,
            has_ech: false,
            packets_seen: 0,
            no_sni_count: 0,
            error_count: 0,
            crypto: CryptoReassembly::default(),
            done: false,
            expires_at: Instant::now() + SNIFFER_TTL,
        }
    }

    fn should_bypass(&self) -> bool {
        self.no_sni_count >= NO_SNI_THRESHOLD
    }
}

/// Key for 5-minute positive QUIC domain reuse across source ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PositiveDomainKey {
    src_ip: [u8; 16],
    dst_ip: [u8; 16],
    dst_port: u16,
}

impl PositiveDomainKey {
    fn from_flow(key: &PacketSnifferKey) -> Self {
        Self {
            src_ip: key.src_ip,
            dst_ip: key.dst_ip,
            dst_port: key.dst_port,
        }
    }
}

type PositiveDomainShard = Mutex<HashMap<PositiveDomainKey, (String, Instant)>>;

/// Pool of packet sniffers with DCID negative caching and 5-minute positive
/// domain caching for QUIC flows.
pub struct PacketSnifferPool {
    sessions: Box<[Mutex<HashMap<PacketSnifferKey, SnifferSession>>]>,
    failed_dcids: Box<[Mutex<HashMap<PacketSnifferKey, Instant>>]>,
    positive_domains: Box<[PositiveDomainShard]>,
}

impl PacketSnifferPool {
    pub fn new() -> Self {
        let sessions = (0..SNIFFER_SHARDS)
            .map(|_| Mutex::new(HashMap::new()))
            .collect();
        let failed_dcids = (0..SNIFFER_SHARDS)
            .map(|_| Mutex::new(HashMap::new()))
            .collect();
        let positive_domains = (0..SNIFFER_SHARDS)
            .map(|_| Mutex::new(HashMap::new()))
            .collect();
        Self {
            sessions,
            failed_dcids,
            positive_domains,
        }
    }

    fn positive_shard_index(key: &PositiveDomainKey) -> usize {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in key.src_ip.iter().chain(key.dst_ip.iter()) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= u64::from(key.dst_port);
        hash = hash.wrapping_mul(0x100000001b3);
        (hash as usize) & (SNIFFER_SHARDS - 1)
    }

    /// Look up a recently sniffed QUIC domain for `(src_ip, dst_ip, dst_port)`
    /// within the 5-minute positive cache window.
    pub fn lookup_positive_domain(&self, src: SocketAddr, dst: SocketAddr) -> Option<String> {
        let flow = PacketSnifferKey::new(src, dst);
        let pkey = PositiveDomainKey::from_flow(&flow);
        let shard = Self::positive_shard_index(&pkey);
        let now = Instant::now();
        let cache = self.positive_domains[shard].lock();
        cache
            .get(&pkey)
            .filter(|(_, expires_at)| now < *expires_at)
            .map(|(domain, _)| domain.clone())
    }

    fn record_positive_domain(&self, key: &PacketSnifferKey, domain: &str) {
        let pkey = PositiveDomainKey::from_flow(key);
        let shard = Self::positive_shard_index(&pkey);
        let now = Instant::now();
        let mut cache = self.positive_domains[shard].lock();
        if !cache.contains_key(&pkey) && cache.len() >= MAX_POSITIVE_DOMAINS_PER_SHARD {
            cache.retain(|_, (_, expires_at)| *expires_at > now);
            if cache.len() >= MAX_POSITIVE_DOMAINS_PER_SHARD
                && let Some(oldest_key) = cache
                    .iter()
                    .min_by_key(|(_, (_, expires_at))| *expires_at)
                    .map(|(k, _)| *k)
            {
                cache.remove(&oldest_key);
            }
        }
        cache.insert(pkey, (domain.to_owned(), now + POSITIVE_DOMAIN_TTL));
    }

    fn shard_index(key: &PacketSnifferKey) -> usize {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in key.src_ip.iter().chain(key.dst_ip.iter()) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        for value in [key.src_port, key.dst_port] {
            hash ^= u64::from(value);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        (hash as usize) & (SNIFFER_SHARDS - 1)
    }

    fn terminal_outcome(&self, shard: usize, key: &PacketSnifferKey) -> Option<QuicSniffOutcome> {
        let sessions = self.sessions[shard].lock();
        let session = sessions.get(key)?;
        if !session.done {
            return None;
        }
        Some(if session.has_ech {
            QuicSniffOutcome::CompleteEch
        } else {
            session
                .domain
                .clone()
                .map(QuicSniffOutcome::Domain)
                .unwrap_or(QuicSniffOutcome::CompleteNoDomain)
        })
    }

    fn is_dcid_failed_at(&self, shard: usize, key: &PacketSnifferKey) -> bool {
        self.failed_dcids[shard]
            .lock()
            .get(key)
            .is_some_and(|expires_at| Instant::now() < *expires_at)
    }

    /// Check if a DCID is in the failed cache (should skip sniffing).
    pub fn is_dcid_failed(&self, key: &PacketSnifferKey) -> bool {
        self.is_dcid_failed_at(Self::shard_index(key), key)
    }

    /// Record a failed DCID with a soft bypass duration.
    pub fn mark_dcid_failed_soft(&self, key: PacketSnifferKey) {
        self.mark_dcid_failed_for(key, NO_SNI_BYPASS_TTL);
    }

    /// Record a failed DCID due to decrypt failure (longer bypass).
    pub fn mark_dcid_failed_decrypt(&self, key: PacketSnifferKey) {
        self.mark_dcid_failed_for(key, Duration::from_secs(30));
    }

    fn mark_dcid_failed_for_shard(&self, shard: usize, key: PacketSnifferKey, ttl: Duration) {
        let mut cache = self.failed_dcids[shard].lock();
        let now = Instant::now();
        if !cache.contains_key(&key) && cache.len() >= MAX_FAILED_DCIDS_PER_SHARD {
            cache.retain(|_, expires_at| *expires_at > now);
            if cache.len() >= MAX_FAILED_DCIDS_PER_SHARD
                && let Some(oldest) = cache
                    .iter()
                    .min_by_key(|(_, expires_at)| *expires_at)
                    .map(|(k, _)| *k)
            {
                cache.remove(&oldest);
            }
        }
        cache.insert(key, now + ttl);
    }

    fn mark_dcid_failed_for(&self, key: PacketSnifferKey, ttl: Duration) {
        self.mark_dcid_failed_for_shard(Self::shard_index(&key), key, ttl);
    }

    /// Feed a UDP datagram (expected to carry QUIC Initial packet(s)) to the
    /// sniffer for a flow.  Returns whether the datagram was confirmed to be
    /// a genuine QUIC Initial, carrying the SNI hostname when extraction
    /// succeeded — see [`QuicSniffOutcome`].
    pub fn feed_quic_initial(&self, key: PacketSnifferKey, data: &[u8]) -> QuicSniffOutcome {
        let shard = Self::shard_index(&key);
        if self.is_dcid_failed_at(shard, &key) {
            return QuicSniffOutcome::NotQuic;
        }
        if let Some(outcome) = self.terminal_outcome(shard, &key) {
            return outcome;
        }

        // Decrypt the Initial packet(s) without holding a pool lock.
        let fragments = quic::decrypt_initial_datagram(data);

        let mut sessions = self.sessions[shard].lock();
        if !sessions.contains_key(&key) && sessions.len() >= MAX_SESSIONS_PER_SHARD {
            let now = Instant::now();
            sessions.retain(|_, session| now <= session.expires_at);
            if sessions.len() >= MAX_SESSIONS_PER_SHARD
                && let Some(oldest) = sessions
                    .iter()
                    .min_by_key(|(_, session)| session.expires_at)
                    .map(|(k, _)| *k)
            {
                sessions.remove(&oldest);
            }
        }
        let session = sessions.entry(key).or_insert_with(SnifferSession::new);

        // Another packet on this flow may have completed while decryption ran.
        if session.done {
            return if session.has_ech {
                QuicSniffOutcome::CompleteEch
            } else {
                session
                    .domain
                    .clone()
                    .map(QuicSniffOutcome::Domain)
                    .unwrap_or(QuicSniffOutcome::CompleteNoDomain)
            };
        }

        session.packets_seen += 1;
        if session.packets_seen > MAX_INITIAL_SNIFF_PACKETS {
            // A ClientHello that never completes within the packet budget is
            // unresolvable: stop dropping this flow's packets and let it
            // take the full userspace relay.  The session deliberately stays
            // open — marking it done would later read as CompleteNoDomain
            // and make an unresolved flow offloadable.
            drop(sessions);
            self.mark_dcid_failed_for_shard(shard, key, NO_SNI_BYPASS_TTL);
            debug!("QUIC ClientHello never completed; flow bypassed");
            return QuicSniffOutcome::NotQuic;
        }

        let fragments = match fragments {
            Ok(fragments) => fragments,
            Err(err) => {
                // Not QUIC, an unsupported version, or decryption failed:
                // this flow will most likely never yield a domain.
                session.error_count += 1;
                let failed = session.error_count >= NO_SNI_THRESHOLD;
                if failed {
                    session.done = true;
                }
                drop(sessions);
                if failed {
                    debug!("QUIC sniffing bypassed after repeated decrypt failures: {err:?}");
                    self.mark_dcid_failed_for_shard(shard, key, Duration::from_secs(30));
                }
                return QuicSniffOutcome::NotQuic;
            }
        };

        for (offset, data) in fragments {
            session.crypto.insert(offset, data);
        }

        let parse = if session.crypto.is_overflowed() {
            quic::ClientHelloParse::Invalid
        } else {
            quic::parse_client_hello(session.crypto.assembled())
        };

        match parse {
            quic::ClientHelloParse::Complete(Some(domain)) => {
                session.domain = Some(domain.clone());
                session.done = true;
                let packets_seen = session.packets_seen;
                drop(sessions);
                self.record_positive_domain(&key, &domain);
                debug!(
                    "QUIC SNI extracted: {} (packets_seen={})",
                    domain, packets_seen
                );
                QuicSniffOutcome::Domain(domain)
            }
            quic::ClientHelloParse::CompleteEch => {
                session.has_ech = true;
                session.done = true;
                drop(sessions);
                debug!("QUIC ClientHello carried ECH; outer SNI suppressed");
                QuicSniffOutcome::CompleteEch
            }
            quic::ClientHelloParse::Complete(None) => {
                // Complete ClientHello without SNI: this flow never yields
                // a domain.
                session.done = true;
                drop(sessions);
                self.mark_dcid_failed_for_shard(shard, key, NO_SNI_BYPASS_TTL);
                debug!("QUIC ClientHello carried no SNI; flow bypassed");
                QuicSniffOutcome::CompleteNoDomain
            }
            quic::ClientHelloParse::Incomplete => {
                // The ClientHello spans multiple Initial packets; the
                // decision is NOT final — the remaining CRYPTO fragments may
                // still carry an SNI that re-routes the flow.
                QuicSniffOutcome::Incomplete
            }
            quic::ClientHelloParse::Invalid => {
                session.no_sni_count += 1;
                let should_bypass = session.should_bypass();
                if should_bypass {
                    session.done = true;
                }
                drop(sessions);
                if should_bypass {
                    self.mark_dcid_failed_for_shard(shard, key, NO_SNI_BYPASS_TTL);
                    debug!("QUIC DCID marked failed after no-SNI threshold");
                }
                QuicSniffOutcome::CompleteNoDomain
            }
        }
    }

    /// Run a janitor cycle: remove expired sessions.
    pub fn janitor_cycle(&self) -> usize {
        let now = Instant::now();
        let mut removed = 0;
        for shard in &self.sessions {
            let mut sessions = shard.lock();
            let before = sessions.len();
            sessions.retain(|_, session| now <= session.expires_at);
            removed += before - sessions.len();
        }
        for shard in &self.failed_dcids {
            shard.lock().retain(|_, expires_at| *expires_at > now);
        }
        for shard in &self.positive_domains {
            shard.lock().retain(|_, (_, expires_at)| *expires_at > now);
        }
        if removed > 0 {
            debug!(
                "Packet sniffer janitor removed {} expired sessions",
                removed
            );
        }
        removed
    }

    /// Spawn a background janitor task.
    pub fn spawn_janitor(self: &Arc<Self>) -> tokio::task::JoinHandle<()> {
        let pool = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(JANITOR_INTERVAL).await;
                pool.janitor_cycle();
            }
        })
    }
}

impl Default for PacketSnifferPool {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::quic::{QUIC_VERSION_1, test_utils};

    fn test_key() -> PacketSnifferKey {
        PacketSnifferKey::new(
            "10.0.0.1:12345".parse().unwrap(),
            "8.8.8.8:443".parse().unwrap(),
        )
    }

    /// A datagram that looks like a QUIC Initial header but carries a
    /// garbage payload, so AEAD decryption always fails.
    fn garbage_initial() -> Vec<u8> {
        let mut data = vec![0xC0];
        data.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        data.push(8);
        data.extend_from_slice(b"dcid0001");
        data.push(0); // SCID
        data.push(0); // Token
        data.push(0x40 + 20);
        data.push(20);
        data.extend_from_slice(&[0u8; 20]);
        data
    }

    /// RFC 9001 A.2 vector end-to-end: the protected client Initial
    /// decrypts to a ClientHello for "example.com".
    #[test]
    fn test_pool_extracts_sni_rfc9001_vector() {
        let pool = PacketSnifferPool::new();
        let key = test_key();
        let packet = test_utils::rfc9001_client_initial();

        let result = pool.feed_quic_initial(key, &packet);
        assert_eq!(result, QuicSniffOutcome::Domain("example.com".into()));
        assert!(result.is_terminal());

        // The extracted domain is cached on the completed session.
        let result = pool.feed_quic_initial(key, &packet);
        assert_eq!(result, QuicSniffOutcome::Domain("example.com".into()));
        assert!(!pool.is_dcid_failed(&key));
    }

    /// A ClientHello split across two Initial packets (arriving out of
    /// order) is reassembled before the SNI is extracted.
    #[test]
    fn test_pool_fragmented_client_hello_out_of_order() {
        let pool = PacketSnifferPool::new();
        let key = test_key();
        let hello = test_utils::build_client_hello(Some("quic.example.org"));
        let split = 40;
        let pkt0 = test_utils::protect_initial_packet(
            b"dcid1234",
            b"",
            QUIC_VERSION_1,
            0,
            1,
            &test_utils::wrap_crypto_frame(0, &hello[..split]),
        );
        let pkt1 = test_utils::protect_initial_packet(
            b"dcid1234",
            b"",
            QUIC_VERSION_1,
            1,
            1,
            &test_utils::wrap_crypto_frame(split as u64, &hello[split..]),
        );

        // Second fragment first: buffered, nothing to parse yet — the
        // Initial decrypted, but the decision is not terminal until the
        // remaining CRYPTO fragment arrives.
        let pending = pool.feed_quic_initial(key, &pkt1);
        assert_eq!(pending, QuicSniffOutcome::Incomplete);
        assert!(!pending.is_terminal());
        assert!(!pool.is_dcid_failed(&key));
        // First fragment completes the ClientHello.
        let result = pool.feed_quic_initial(key, &pkt0);
        assert_eq!(result, QuicSniffOutcome::Domain("quic.example.org".into()));
    }

    /// A complete ClientHello without an SNI extension bypasses the flow
    /// immediately (it can never yield a domain).
    #[test]
    fn test_pool_client_hello_without_sni_bypasses() {
        let pool = PacketSnifferPool::new();
        let key = test_key();
        let hello = test_utils::build_client_hello(None);
        let packet = test_utils::protect_initial_packet(
            b"dcid1234",
            b"",
            QUIC_VERSION_1,
            0,
            1,
            &test_utils::wrap_crypto_frame(0, &hello),
        );

        // Decryption succeeded, so the flow is confirmed QUIC and the
        // complete ClientHello proves it can never yield a domain.
        let outcome = pool.feed_quic_initial(key, &packet);
        assert_eq!(outcome, QuicSniffOutcome::CompleteNoDomain);
        assert!(outcome.is_terminal());
        assert!(pool.is_dcid_failed(&key));
    }

    #[test]
    fn test_sniffer_pool_basic() {
        let pool = PacketSnifferPool::new();
        let key = test_key();
        assert!(!pool.is_dcid_failed(&key));

        let data = garbage_initial();

        let result = pool.feed_quic_initial(key, &data);
        // Decryption fails on the garbage payload: not provably QUIC.
        assert_eq!(result, QuicSniffOutcome::NotQuic);
        assert!(!result.is_terminal());
        assert!(!pool.is_dcid_failed(&key));

        for _ in 0..4 {
            pool.feed_quic_initial(key, &data);
        }
        assert!(pool.is_dcid_failed(&key));
    }

    /// A ClientHello that stays fragmented past the packet budget is
    /// unresolvable: the flow must fall back to the userspace relay and
    /// never become offloadable.
    #[test]
    fn test_pool_never_completing_client_hello_gives_up() {
        let pool = PacketSnifferPool::new();
        let key = test_key();
        let hello = test_utils::build_client_hello(Some("quic.example.org"));
        let split = 40;
        // Only the second fragment ever arrives.
        let pkt1 = test_utils::protect_initial_packet(
            b"dcid1234",
            b"",
            QUIC_VERSION_1,
            1,
            1,
            &test_utils::wrap_crypto_frame(split as u64, &hello[split..]),
        );

        for i in 0..MAX_INITIAL_SNIFF_PACKETS {
            assert_eq!(
                pool.feed_quic_initial(key, &pkt1),
                QuicSniffOutcome::Incomplete,
                "fragment {i} still incomplete"
            );
        }
        let outcome = pool.feed_quic_initial(key, &pkt1);
        assert_eq!(outcome, QuicSniffOutcome::NotQuic);
        assert!(pool.is_dcid_failed(&key));
    }

    #[test]
    fn test_positive_domain_cache_reuses_sniffed_domain_across_source_ports() {
        let pool = PacketSnifferPool::new();
        let src1: SocketAddr = "10.0.0.1:12345".parse().unwrap();
        let src2: SocketAddr = "10.0.0.1:54321".parse().unwrap();
        let dst: SocketAddr = "8.8.8.8:443".parse().unwrap();
        let packet = test_utils::rfc9001_client_initial();
        assert_eq!(
            pool.feed_quic_initial(PacketSnifferKey::new(src1, dst), &packet),
            QuicSniffOutcome::Domain("example.com".into())
        );
        assert_eq!(
            pool.lookup_positive_domain(src2, dst).as_deref(),
            Some("example.com")
        );
    }

    #[test]
    fn test_detect_udp_protocol_covers_stun_dtls_ntp_bt_quic_and_dns() {
        // STUN binding request
        let mut stun = vec![0u8; 20];
        stun[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
        assert_eq!(detect_udp_protocol(&stun), Some(UdpSniffProtocol::Stun));

        // DTLS 1.2 handshake record
        let mut dtls = vec![0u8; 20];
        dtls[0] = 22;
        dtls[1] = 0xfe;
        dtls[2] = 0xfd;
        dtls[11..13].copy_from_slice(&7u16.to_be_bytes());
        assert_eq!(detect_udp_protocol(&dtls), Some(UdpSniffProtocol::Dtls));

        // NTP v4 client request
        let mut ntp = vec![0u8; 48];
        ntp[0] = 0x23;
        assert_eq!(detect_udp_protocol(&ntp), Some(UdpSniffProtocol::Ntp));

        // BitTorrent UDP tracker connect
        let mut bt = vec![0u8; 16];
        bt[0..8].copy_from_slice(&0x0000_0417_2710_1980u64.to_be_bytes());
        assert_eq!(detect_udp_protocol(&bt), Some(UdpSniffProtocol::BitTorrent));

        // QUIC v1 long header
        let quic_pkt = test_utils::rfc9001_client_initial();
        assert_eq!(detect_udp_protocol(&quic_pkt), Some(UdpSniffProtocol::Quic));

        // DNS standard query for example.com (QTYPE=A, QCLASS=IN)
        let mut dns = vec![
            0x12, 0x34, // ID
            0x01, 0x00, // RD=1
            0x00, 0x01, // QDCOUNT=1
            0x00, 0x00, // ANCOUNT=0
            0x00, 0x00, // NSCOUNT=0
            0x00, 0x00, // ARCOUNT=0
        ];
        dns.extend_from_slice(&[
            7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0,
        ]);
        dns.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]); // QTYPE=A, QCLASS=IN
        assert_eq!(detect_udp_protocol(&dns), Some(UdpSniffProtocol::Dns));
    }

    #[test]
    fn test_detect_udp_protocol_rejects_short_random_and_malformed_dns() {
        assert_eq!(detect_udp_protocol(&[]), None);
        assert_eq!(detect_udp_protocol(&[0x00]), None);

        // 12-byte and 16-byte all-zero payloads with QDCOUNT=1 must NOT match DNS.
        let mut short12 = vec![0u8; 12];
        short12[5] = 1;
        assert_eq!(detect_udp_protocol(&short12), None);

        let mut short16 = vec![0u8; 16];
        short16[5] = 1;
        assert_eq!(detect_udp_protocol(&short16), None);

        // Malformed DNS: valid header + root label, but invalid QCLASS=0.
        let mut bad_qclass = vec![0u8; 17];
        bad_qclass[5] = 1;
        bad_qclass[14] = 1; // QTYPE=A, QCLASS=0
        assert_eq!(detect_udp_protocol(&bad_qclass), None);

        // Malformed DNS: valid question + trailing garbage when ARCOUNT=0.
        let mut trailing = vec![
            0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 1, b'a', 0,
            0x00, 0x01, 0x00, 0x01, 0xde, 0xad,
        ];
        assert_eq!(detect_udp_protocol(&trailing), None);
        trailing.truncate(trailing.len() - 2);
        assert_eq!(detect_udp_protocol(&trailing), Some(UdpSniffProtocol::Dns));

        // Deterministic pseudo-random payloads must not false-positive as DNS.
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for len in [12usize, 16, 20, 32, 64, 128] {
            let mut buf = vec![0u8; len];
            for b in &mut buf {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                *b = (state >> 56) as u8;
            }
            assert_ne!(
                detect_udp_protocol(&buf),
                Some(UdpSniffProtocol::Dns),
                "pseudo-random {len}-byte payload must not match DNS"
            );
        }
    }

    #[test]
    fn test_detect_udp_protocol_dtls_1_3_plaintext_and_ciphertext() {
        // DTLS 1.3 ClientHello uses DTLSPlaintext with legacy_record_version 0xFEFD (RFC 9147 §4.1).
        let mut dtls13_rfc = vec![0u8; 24];
        dtls13_rfc[0] = 22;
        dtls13_rfc[1] = 0xfe;
        dtls13_rfc[2] = 0xfd;
        dtls13_rfc[11..13].copy_from_slice(&11u16.to_be_bytes());
        assert_eq!(
            detect_udp_protocol(&dtls13_rfc),
            Some(UdpSniffProtocol::Dtls)
        );

        // DTLS 1.3 draft/legacy record version 0xFEFC.
        let mut dtls13_draft = dtls13_rfc.clone();
        dtls13_draft[2] = 0xfc;
        assert_eq!(
            detect_udp_protocol(&dtls13_draft),
            Some(UdpSniffProtocol::Dtls)
        );

        // Empty fragment length (0) must be rejected.
        let mut dtls_empty = dtls13_rfc.clone();
        dtls_empty[11..13].copy_from_slice(&0u16.to_be_bytes());
        assert_eq!(detect_udp_protocol(&dtls_empty), None);

        // DTLS 1.3 unified DTLSCiphertext header (0b001C_S_L_E_E) has no magic bytes
        // and is intentionally not matched.
        let mut dtls13_cipher = vec![0u8; 32];
        dtls13_cipher[0] = 0x2c;
        assert_eq!(detect_udp_protocol(&dtls13_cipher), None);
    }

    #[test]
    fn test_detect_udp_protocol_utp_syn_strict_checks() {
        // Valid BEP 29 ST_SYN without extensions (20 bytes).
        let mut syn = vec![0u8; 20];
        syn[0] = 0x41; // ST_SYN (4), version 1
        syn[1] = 0; // no extensions
        syn[12..16].copy_from_slice(&65536u32.to_be_bytes()); // non-zero window
        assert_eq!(
            detect_udp_protocol(&syn),
            Some(UdpSniffProtocol::BitTorrent)
        );

        // Valid BEP 29 ST_SYN with extension bits (ext=2, next=0, len=8).
        let mut syn_ext = syn.clone();
        syn_ext[1] = 2;
        syn_ext.extend_from_slice(&[0, 8, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            detect_udp_protocol(&syn_ext),
            Some(UdpSniffProtocol::BitTorrent)
        );

        // Non-zero timestamp_difference_microseconds is invalid for ST_SYN.
        let mut bad_ts_diff = syn.clone();
        bad_ts_diff[8..12].copy_from_slice(&42u32.to_be_bytes());
        assert_eq!(detect_udp_protocol(&bad_ts_diff), None);

        // Non-zero ack_nr is invalid for ST_SYN.
        let mut bad_ack = syn.clone();
        bad_ack[18..20].copy_from_slice(&1u16.to_be_bytes());
        assert_eq!(detect_udp_protocol(&bad_ack), None);

        // Trailing bytes when ext=0 must be rejected.
        let mut trailing = syn.clone();
        trailing.extend_from_slice(&[1, 2, 3, 4]);
        assert_eq!(detect_udp_protocol(&trailing), None);
    }

    #[test]
    fn test_positive_domain_cache_is_bounded_when_all_entries_are_fresh() {
        let pool = PacketSnifferPool::new();
        let src: SocketAddr = "10.0.0.1:12345".parse().unwrap();
        // Force > MAX_POSITIVE_DOMAINS_PER_SHARD fresh entries into shard 0.
        let mut inserted_in_shard0 = 0usize;
        let mut last_dst = None;
        for port in 1u16..=u16::MAX {
            let dst = SocketAddr::new("8.8.8.8".parse().unwrap(), port);
            let key = PacketSnifferKey::new(src, dst);
            let pkey = PositiveDomainKey::from_flow(&key);
            if PacketSnifferPool::positive_shard_index(&pkey) == 0 {
                pool.record_positive_domain(&key, &format!("d{port}.example.com"));
                inserted_in_shard0 += 1;
                last_dst = Some((dst, format!("d{port}.example.com")));
                if inserted_in_shard0 >= MAX_POSITIVE_DOMAINS_PER_SHARD + 100 {
                    break;
                }
            }
        }
        assert!(inserted_in_shard0 > MAX_POSITIVE_DOMAINS_PER_SHARD);
        assert_eq!(
            pool.positive_domains[0].lock().len(),
            MAX_POSITIVE_DOMAINS_PER_SHARD
        );
        let (last_dst, last_domain) = last_dst.unwrap();
        assert_eq!(
            pool.lookup_positive_domain("10.0.0.1:54321".parse().unwrap(), last_dst)
                .as_deref(),
            Some(last_domain.as_str())
        );
    }

    #[test]
    fn test_failed_dcids_and_sessions_are_bounded_when_all_entries_are_fresh() {
        let pool = PacketSnifferPool::new();
        let src: SocketAddr = "10.0.0.1:12345".parse().unwrap();
        let mut inserted_in_shard0 = 0usize;
        for port in 1u16..=u16::MAX {
            let dst = SocketAddr::new("8.8.8.8".parse().unwrap(), port);
            let key = PacketSnifferKey::new(src, dst);
            if PacketSnifferPool::shard_index(&key) == 0 {
                pool.mark_dcid_failed_decrypt(key);
                inserted_in_shard0 += 1;
                if inserted_in_shard0 >= MAX_FAILED_DCIDS_PER_SHARD + 100 {
                    break;
                }
            }
        }
        assert!(inserted_in_shard0 > MAX_FAILED_DCIDS_PER_SHARD);
        assert_eq!(
            pool.failed_dcids[0].lock().len(),
            MAX_FAILED_DCIDS_PER_SHARD
        );

        let mut sessions_in_shard0 = 0usize;
        for port in 1u16..=u16::MAX {
            let dst = SocketAddr::new("9.9.9.9".parse().unwrap(), port);
            let key = PacketSnifferKey::new(src, dst);
            if PacketSnifferPool::shard_index(&key) == 0 {
                let _ = pool.feed_quic_initial(key, b"not-a-quic-initial");
                sessions_in_shard0 += 1;
                if sessions_in_shard0 >= MAX_SESSIONS_PER_SHARD + 100 {
                    break;
                }
            }
        }
        assert!(sessions_in_shard0 > MAX_SESSIONS_PER_SHARD);
        assert_eq!(pool.sessions[0].lock().len(), MAX_SESSIONS_PER_SHARD);
    }
}
