//! Single-path UDP session state machine for Tsubasa v2 (Client & Server).
//!
//! Handles:
//! - Handshake init/response with exponential backoff retries (250 ms .. 5 s)
//! - Two-step ML-KEM-768 post-quantum upgrade (`KEM` frames, §6)
//! - Long & short data packet headers with §7 / §7.1 obfuscation
//! - Multi-password server dispatch, ±120 s timestamp check, 240 s `ephC` replay
//!   cache, bounded sessions with heaviest-user oldest-idle eviction (`v314.03`)
//! - Keepalive, farewell (`KeepaliveBody::Farewell`), and declaration/seen sync

use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use honk_proto_tsubasa::caps::{
    CAP_ALONG, CAP_DATAGRAM, CAP_DATAGRAM_PACKET, CAP_PQ, CAP_PROBED, CAP_SHORT, CAP_SHORT_REPORT,
    CAP_STREAM, CAP_TWO_KEYS, CAP_WIDE_TALLY, WIRE_VERSION, negotiate_caps, negotiate_version,
};
use honk_proto_tsubasa::crypto::{
    EphemeralKeyPair, LONG_HEADER_LEN, MAX_PATHS, MLKEM768_CT_LEN, MLKEM768_EK_LEN,
    MlKem768KeyPair, NONCE_LEN, PSK_LEN, PacketCipher, Role, SHORT_HEADER_LEN, TAG_LEN,
    derive_pq_keys, derive_session_keys, mlkem768_encapsulate, open_handshake_init,
    open_handshake_response, seal_handshake_init, seal_handshake_response,
};
use honk_proto_tsubasa::fec::{CoeffMode, FecBlock, encode_repair, repair_seed, split_kem_pieces};
use honk_proto_tsubasa::look::{CLIENT_OVERHEAD, LookKey, SERVER_OVERHEAD};
use honk_proto_tsubasa::obfs::{
    LONG_OBFS_OVERHEAD, ObfsKey, ObfsPrefix, TLS_PREFIX_LEN, has_tls_prefix,
};
use honk_proto_tsubasa::quic::DATAGRAM_LEN;
use honk_proto_tsubasa::wire::{
    FIELD_CARRY, FIELD_FLOWS_CARRY, FIELD_IN_PLACE_OF, FIELD_PORTS, FIELD_REPAIRS,
    FIELD_REPORTS_WANTED, FIELD_SIZES, HelloPayload, KeepaliveBody, OuterField, OuterFrame,
    OuterPacket, ReportField, ShortReportField, SizesField,
};
use rand::RngExt as _;
use tokio::net::UdpSocket;

use crate::Error;
use crate::config::{ClientConfig, ObfsMode, ServerConfig};
use crate::look::{Tries, client_look_handshake};
use crate::packet_size::{FLOOR, SizeRules};
use crate::psk_cache::derive_obfs_key_cached;

/// Maximum clock skew tolerated in handshake timestamps (§3.1: ±120 s).
pub const MAX_HANDSHAKE_SKEW_SECS: u64 = 120;
/// `ephC` replay cache TTL (240 s).
pub const EPHC_REPLAY_TTL: Duration = Duration::from_secs(240);

const HANDSHAKE_INITIAL_RETRY: Duration = Duration::from_millis(250);
const HANDSHAKE_MAX_RETRY: Duration = Duration::from_secs(5);
const KEM_EK_PIECES: usize = 14;
const KEM_CT_PIECES: usize = 13;
const KEM_PROACTIVE_REPAIRS: u32 = 6;
const KEM_RETRY_INTERVAL: Duration = Duration::from_millis(200);

/// Local capability set announced by `honk-tsubasa` endpoints.
pub const fn local_caps(pq: bool) -> u64 {
    let base = CAP_STREAM
        | CAP_DATAGRAM
        | CAP_WIDE_TALLY
        | CAP_SHORT
        | CAP_DATAGRAM_PACKET
        | CAP_PROBED
        | CAP_SHORT_REPORT
        | CAP_ALONG
        | CAP_TWO_KEYS;
    if pq { base | CAP_PQ } else { base }
}

/// Incoming path report extracted from a peer's outer data packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncomingReport {
    /// Full path report (`0x01`).
    Full(ReportField),
    /// Compact path report (`0x05`, `CAP_SHORT_REPORT`).
    Short(ShortReportField),
}

/// Per-path arrival statistics tracked for outgoing path reports (§5.3).
#[derive(Debug, Clone, Copy)]
struct PathRxStats {
    highest_counter: u64,
    highest_at: Instant,
    packets: u64,
    bytes: u64,
    bytes_since_report: u64,
    report_due_now: bool,
    last_report_sent: Instant,
    /// Which of the last 128 packets arrived; the lowest bit is that of `highest_counter`.
    arrived: u128,
    /// A SOURCE, REPAIR or PROBE came since the last report, so the next one tells what arrived.
    came_due: bool,
}

impl PathRxStats {
    fn came(&mut self) -> Option<[u64; 2]> {
        std::mem::take(&mut self.came_due)
            .then_some([self.arrived as u64, (self.arrived >> 64) as u64])
    }
}

/// Shift `bits` left; those that leave are gone, however far the shift.
fn shift_left(bits: u128, by: u64) -> u128 {
    (u32::try_from(by).ok())
        .and_then(|by| bits.checked_shl(by))
        .unwrap_or(0)
}

fn should_send_report_for(ready: bool, peer_reports_wanted_us: u32, stats: &PathRxStats) -> bool {
    if !ready {
        return false;
    }
    if stats.report_due_now {
        return true;
    }
    if peer_reports_wanted_us == 0 || stats.bytes_since_report == 0 {
        return false;
    }
    let elapsed = stats.last_report_sent.elapsed();
    (stats.bytes_since_report >= 3200
        && elapsed >= Duration::from_micros(u64::from(peer_reports_wanted_us)))
        || elapsed >= Duration::from_millis(250)
}

/// Current Unix timestamp in seconds.
#[inline]
pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Tracks outgoing declarations and incoming peer declarations to acknowledge via `Seen`.
#[derive(Debug, Default, Clone)]
struct DeclarationSync {
    local_sizes: Option<(u16, u16)>, // (version, mtu)
    local_sizes_acked: bool,
    local_carry: Option<(u16, u8)>, // (version, paths)
    local_carry_acked: bool,
    local_ports: Option<(u16, Vec<u16>)>, // (version, ports)
    local_ports_acked: bool,
    peer_seen_to_echo: Vec<(u8, u16)>,
}

impl DeclarationSync {
    fn new(mtu: u16, carry_paths: u8, advertised_ports: Vec<u16>) -> Self {
        Self {
            local_sizes: Some((1, mtu)),
            local_sizes_acked: false,
            local_carry: (carry_paths > 1).then_some((1, carry_paths)),
            local_carry_acked: false,
            local_ports: (advertised_ports.len() > 1).then_some((1, advertised_ports)),
            local_ports_acked: false,
            peer_seen_to_echo: Vec::new(),
        }
    }

    fn is_due(&self) -> bool {
        !self.peer_seen_to_echo.is_empty()
            || (!self.local_sizes_acked && self.local_sizes.is_some())
            || (!self.local_carry_acked && self.local_carry.is_some())
            || (!self.local_ports_acked && self.local_ports.is_some())
    }

    fn attach_outgoing(&mut self, fields: &mut Vec<OuterField>) {
        if !self.peer_seen_to_echo.is_empty() {
            let entries = std::mem::take(&mut self.peer_seen_to_echo);
            fields.push(OuterField::Seen(entries));
        }
        if !self.local_sizes_acked
            && let Some((version, mtu)) = self.local_sizes
        {
            fields.push(OuterField::Sizes {
                version,
                low: 0,
                high: 0,
                largest: mtu,
            });
        }
        if !self.local_carry_acked
            && let Some((version, paths)) = self.local_carry
        {
            fields.push(OuterField::Carry { version, paths });
        }
        if !self.local_ports_acked
            && let Some((version, ports)) = &self.local_ports
        {
            fields.push(OuterField::Ports {
                version: *version,
                ports: ports.clone(),
            });
        }
    }

    fn on_incoming_fields(&mut self, fields: &[OuterField]) {
        for field in fields {
            match field {
                OuterField::Seen(entries) => {
                    if let Some((ver, _)) = self.local_sizes
                        && entries.iter().any(|&(t, v)| t == FIELD_SIZES && v >= ver)
                    {
                        self.local_sizes_acked = true;
                    }
                    if let Some((ver, _)) = self.local_carry
                        && entries.iter().any(|&(t, v)| t == FIELD_CARRY && v >= ver)
                    {
                        self.local_carry_acked = true;
                    }
                    if let Some((ver, _)) = &self.local_ports
                        && entries.iter().any(|&(t, v)| t == FIELD_PORTS && v >= *ver)
                    {
                        self.local_ports_acked = true;
                    }
                }
                OuterField::Repairs { version, .. } => {
                    self.record_peer_decl(FIELD_REPAIRS, *version);
                }
                OuterField::Sizes { version, .. } => {
                    self.record_peer_decl(FIELD_SIZES, *version);
                }
                OuterField::Carry { version, .. } => {
                    self.record_peer_decl(FIELD_CARRY, *version);
                }
                OuterField::Ports { version, .. } => {
                    self.record_peer_decl(FIELD_PORTS, *version);
                }
                OuterField::InPlaceOf { version, .. } => {
                    self.record_peer_decl(FIELD_IN_PLACE_OF, *version);
                }
                OuterField::ReportsWanted { version, .. } => {
                    self.record_peer_decl(FIELD_REPORTS_WANTED, *version);
                }
                OuterField::FlowsCarry { version, .. } => {
                    self.record_peer_decl(FIELD_FLOWS_CARRY, *version);
                }
                _ => {}
            }
        }
    }

    fn record_peer_decl(&mut self, tag: u8, version: u16) {
        if let Some(existing) = self.peer_seen_to_echo.iter_mut().find(|(t, _)| *t == tag) {
            if version > existing.1 {
                existing.1 = version;
            }
        } else if self.peer_seen_to_echo.len() < 16 {
            self.peer_seen_to_echo.push((tag, version));
        }
    }
}

/// Two-step ML-KEM-768 upgrade state (§6).
enum KemState {
    Disabled,
    Client {
        chain: [u8; 32],
        keypair: Box<MlKem768KeyPair>,
        ek_pieces: Vec<Vec<u8>>,
        ek_repair_seq: u32,
        ct_block: FecBlock,
        last_request: Instant,
    },
    ServerWaitingEk {
        chain: [u8; 32],
        ek_block: FecBlock,
    },
    ServerSentCt {
        ct_pieces: Vec<Vec<u8>>,
        ct_repair_seq: u32,
    },
    Done,
}

/// What a session under the QUIC look has in place of obfuscation (§8.4).
struct Look {
    key: LookKey,
    /// How many long packets a server still keeps to a browser's length.
    short_start: u32,
}

/// Packets from this length on count as long ones at a server's start.
const LOOK_LONG_PACKET: usize = 1000;

/// Authenticated Tsubasa v2 UDP session (single-path or multipath).
pub struct LinkSession {
    pub session_id: u32,
    pub role: Role,
    pub user: Option<String>,
    pub peer_addr: SocketAddr,
    pub obfs: ObfsMode,
    pub obfs_key: ObfsKey,
    pub negotiated_caps: u64,
    pub short_header: bool,
    pub last_activity: Instant,
    pub last_tx: Instant,
    pub farewell_received: bool,
    epoch: Instant,
    rx_paths: [Option<PathRxStats>; MAX_PATHS],
    tx_since_report_req: [u8; MAX_PATHS],
    last_rx_path: u8,
    incoming_reports: Vec<IncomingReport>,
    peer_ports_ver: u16,
    peer_ports: Vec<u16>,
    peer_ports_dirty: bool,
    peer_reports_wanted_ver: u16,
    peer_reports_wanted_us: u32,
    phase0: PacketCipher,
    phase1: Option<PacketCipher>,
    tx_phase1: bool,
    kem: KemState,
    decl: DeclarationSync,
    /// The longest UDP payload this end wants to send.
    mtu: usize,
    /// The longest one that every path takes, once known to be shorter.
    path_limit: Option<usize>,
    /// What the peer asked not to be sent.
    peer_sizes: Option<SizesField>,
    look: Option<Look>,
}

impl LinkSession {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        session_id: u32,
        role: Role,
        user: Option<String>,
        peer_addr: SocketAddr,
        obfs: ObfsMode,
        obfs_key: ObfsKey,
        negotiated_caps: u64,
        key_c2s: &[u8; 32],
        key_s2c: &[u8; 32],
        chain: Option<[u8; 32]>,
        mtu: u16,
        carry_paths: u8,
        advertised_ports: Vec<u16>,
    ) -> Result<Self, Error> {
        let short_header = (negotiated_caps & CAP_SHORT) != 0;
        let phase0 = PacketCipher::new(session_id, key_c2s, key_s2c, role, false, short_header);

        let kem = match (role, chain) {
            (Role::Initiator, Some(chain)) => {
                let keypair = Box::new(MlKem768KeyPair::generate()?);
                let ek_pieces = split_kem_pieces(keypair.encapsulation_key());
                KemState::Client {
                    chain,
                    keypair,
                    ek_pieces,
                    ek_repair_seq: 0,
                    ct_block: FecBlock::new(KEM_CT_PIECES, CoeffMode::Xorshift),
                    last_request: Instant::now(),
                }
            }
            (Role::Responder, Some(chain)) => KemState::ServerWaitingEk {
                chain,
                ek_block: FecBlock::new(KEM_EK_PIECES, CoeffMode::Xorshift),
            },
            _ => KemState::Disabled,
        };

        let now = Instant::now();
        Ok(Self {
            session_id,
            role,
            user,
            peer_addr,
            obfs,
            obfs_key,
            negotiated_caps,
            short_header,
            last_activity: now,
            last_tx: now,
            farewell_received: false,
            epoch: now,
            rx_paths: [None; MAX_PATHS],
            tx_since_report_req: [0; MAX_PATHS],
            last_rx_path: 0,
            incoming_reports: Vec::new(),
            peer_ports_ver: 0,
            peer_ports: Vec::new(),
            peer_ports_dirty: false,
            peer_reports_wanted_ver: 0,
            peer_reports_wanted_us: if (negotiated_caps & CAP_STREAM) != 0 {
                10_000
            } else {
                0
            },
            phase0,
            phase1: None,
            tx_phase1: false,
            kem,
            decl: DeclarationSync::new(mtu, carry_paths, advertised_ports),
            mtu: usize::from(mtu),
            path_limit: None,
            peer_sizes: None,
            look: None,
        })
    }

    /// Go on under the QUIC look and the keys of its handshake, which are the second ones (§8.1).
    pub(crate) fn put_on_look(&mut self, key: LookKey, key_c2s: &[u8; 32], key_s2c: &[u8; 32]) {
        self.look = Some(Look {
            key,
            short_start: rand::rng().random_range(90..180),
        });
        self.phase1 = Some(PacketCipher::new(
            self.session_id,
            key_c2s,
            key_s2c,
            self.role,
            true,
            self.short_header,
        ));
        self.tx_phase1 = true;
    }

    /// The longest datagram that the look allows now. A browser sends none longer than its first;
    /// a site begins with such ones.
    fn look_limit(&self) -> usize {
        match &self.look {
            Some(look) if self.role == Role::Initiator || look.short_start > 0 => DATAGRAM_LEN,
            _ => usize::MAX,
        }
    }

    /// The first link takes only `size` bytes: send no more, and ask the peer for no more.
    /// Call this before the first data packet.
    pub(crate) fn limit_to_first_link(&mut self, size: usize) {
        if size < self.mtu {
            self.mtu = size;
            self.decl.local_sizes = Some((1, size as u16));
        }
    }

    pub(crate) fn set_path_limit(&mut self, limit: Option<usize>) {
        self.path_limit = limit;
    }

    pub(crate) fn size_rules(&self) -> SizeRules {
        let largest = self
            .peer_sizes
            .map_or(0, |sizes| usize::from(sizes.largest));
        SizeRules {
            max: if largest == 0 {
                self.mtu
            } else {
                largest.min(self.mtu)
            }
            .min(self.look_limit()),
            uncounted: self.obfs_overhead(),
            probed: (self.negotiated_caps & CAP_PROBED) != 0,
        }
    }

    /// The longest UDP payload to send now.
    pub(crate) fn packet_limit(&self) -> usize {
        let limit = self.path_limit.map_or(self.mtu, |n| n.min(self.mtu));
        let limit = limit.min(self.look_limit());
        self.peer_sizes.map_or(limit, |sizes| {
            let (low, high) = (usize::from(sizes.low), usize::from(sizes.high));
            let limit = match usize::from(sizes.largest) {
                0 => limit,
                largest => limit.min(largest),
            };
            if low > 0 && (low..=high).contains(&limit) {
                low - 1
            } else {
                limit
            }
        })
    }

    /// Room for the plaintext in the longest packet.
    pub(crate) fn packet_room(&self) -> usize {
        self.packet_limit() - self.overhead()
    }

    /// The peer named a range of lengths that it does not want. Only some packets can be padded.
    pub(crate) fn avoids_a_range(&self) -> bool {
        self.peer_sizes.is_some_and(|sizes| sizes.low > 0)
    }

    fn take_peer_sizes(&mut self, field: &OuterField) {
        let Ok(Some(sizes)) = SizesField::from_outer_field(field) else {
            return;
        };
        let newer = self
            .peer_sizes
            .is_none_or(|old| sizes.version > old.version);
        let (low, high) = (usize::from(sizes.low), usize::from(sizes.high));
        let largest = match usize::from(sizes.largest) {
            0 => self.mtu,
            largest => largest.min(self.mtu),
        };
        // Nobody needs less than that, and it would leave no room for data.
        let too_little = largest < FLOOR || (low > 0 && low <= FLOOR && high >= FLOOR);
        if newer && !too_little {
            self.peer_sizes = Some(sizes);
        }
    }

    /// Bytes around a sealed packet.
    fn obfs_overhead(&self) -> usize {
        if self.look.is_some() {
            return match self.role {
                Role::Initiator => CLIENT_OVERHEAD,
                Role::Responder => SERVER_OVERHEAD,
            };
        }
        match (self.obfs, self.short_header) {
            (ObfsMode::None, _) | (ObfsMode::Random, true) => 0,
            (ObfsMode::Tls, true) => TLS_PREFIX_LEN,
            (_, false) => LONG_OBFS_OVERHEAD,
        }
    }

    /// Bytes of a UDP payload that are not plaintext.
    fn overhead(&self) -> usize {
        let header = if self.short_header {
            SHORT_HEADER_LEN
        } else {
            LONG_HEADER_LEN
        };
        self.obfs_overhead() + header + TAG_LEN
    }

    /// Path ID carried by the most recently decoded packet from [`Self::open_outer`].
    #[inline]
    pub fn last_rx_path(&self) -> u8 {
        self.last_rx_path
    }

    /// Drain incoming `Report` / `ShortReport` fields collected by [`Self::open_outer`].
    #[inline]
    pub fn take_incoming_reports(&mut self) -> Vec<IncomingReport> {
        std::mem::take(&mut self.incoming_reports)
    }

    /// Return peer-advertised ports from `OuterField::Ports` if updated since the last call.
    pub fn take_new_peer_ports(&mut self) -> Option<Vec<u16>> {
        if self.peer_ports_dirty {
            self.peer_ports_dirty = false;
            Some(self.peer_ports.clone())
        } else {
            None
        }
    }

    /// Most recently learned peer-advertised UDP ports (`OuterField::Ports`).
    #[inline]
    pub fn peer_ports(&self) -> &[u16] {
        &self.peer_ports
    }

    /// Microseconds elapsed since this session's local monotonic epoch.
    #[inline]
    pub fn elapsed_us(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.epoch).as_micros() as u64
    }

    /// True once phase-1 post-quantum traffic keys are active for TX.
    #[inline]
    pub fn is_pq_active(&self) -> bool {
        self.tx_phase1 && self.phase1.is_some()
    }

    /// True when the session is ready to send non-KEM traffic frames (§6).
    #[inline]
    pub fn is_ready(&self) -> bool {
        matches!(self.kem, KemState::Done | KemState::Disabled)
    }

    /// True if peer negotiated `CAP_DATAGRAM_PACKET` (§5.13).
    #[inline]
    pub fn supports_datagram_packet(&self) -> bool {
        (self.negotiated_caps & CAP_DATAGRAM_PACKET) != 0
    }

    /// True if peer negotiated `CAP_ALONG` (bit 17, sliding-window FEC, §5.12).
    #[inline]
    pub fn supports_along(&self) -> bool {
        (self.negotiated_caps & CAP_ALONG) != 0
    }

    /// Emit initial client ML-KEM-768 encapsulation key pieces + proactive repairs (§6).
    pub fn start_client_kem(&mut self) -> Result<Vec<Vec<u8>>, Error> {
        let frames = match &mut self.kem {
            KemState::Client {
                ek_pieces,
                ek_repair_seq,
                last_request,
                ..
            } => {
                *last_request = Instant::now();
                let mut out = Vec::with_capacity(ek_pieces.len() + KEM_PROACTIVE_REPAIRS as usize);
                let n = ek_pieces.len() as u8;
                for (i, piece) in ek_pieces.iter().enumerate() {
                    out.push(OuterFrame::Kem {
                        kind: 1,
                        n,
                        index: i as u8,
                        seed: 0,
                        data: piece.clone(),
                    });
                }
                let refs: Vec<&[u8]> = ek_pieces.iter().map(Vec::as_slice).collect();
                for _ in 0..KEM_PROACTIVE_REPAIRS {
                    let seed = repair_seed(0, *ek_repair_seq);
                    *ek_repair_seq = ek_repair_seq.wrapping_add(1);
                    let coded = encode_repair(&refs, seed, CoeffMode::Xorshift);
                    out.push(OuterFrame::Kem {
                        kind: 2,
                        n,
                        index: 0,
                        seed,
                        data: coded,
                    });
                }
                out
            }
            _ => return Ok(Vec::new()),
        };

        let mut packets = Vec::with_capacity(frames.len());
        for frame in frames {
            packets.push(self.seal_outer(OuterPacket::new(frame))?);
        }
        Ok(packets)
    }

    /// Handle an incoming `OuterFrame::Kem` frame and return any response wire packets.
    pub fn handle_kem_frame(
        &mut self,
        kind: u8,
        _n: u8,
        index: u8,
        seed: u32,
        data: Vec<u8>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        let mut reply_frames = Vec::new();
        let mut new_phase1: Option<(PacketCipher, bool)> = None;
        let mut transition: Option<KemState> = None;

        match &mut self.kem {
            KemState::Client {
                chain,
                keypair,
                ek_pieces,
                ek_repair_seq,
                ct_block,
                ..
            } => match kind {
                3 | 4 => {
                    if kind == 3 {
                        let _ = ct_block.add_source(usize::from(index), data);
                    } else {
                        let _ = ct_block.add_repair(seed, data);
                    }
                    if ct_block.try_decode().unwrap_or(false) {
                        let rebuilt: Vec<u8> = ct_block
                            .sources()
                            .iter()
                            .filter_map(|s| s.as_deref())
                            .flatten()
                            .copied()
                            .collect();
                        if rebuilt.len() >= MLKEM768_CT_LEN {
                            let ct = &rebuilt[..MLKEM768_CT_LEN];
                            let ss = keypair.decapsulate(ct)?;
                            let (k_c2s, k_s2c) =
                                derive_pq_keys(chain, &ss, keypair.encapsulation_key(), ct, false);
                            let cipher = PacketCipher::new(
                                self.session_id,
                                &k_c2s,
                                &k_s2c,
                                Role::Initiator,
                                true,
                                self.short_header,
                            );
                            new_phase1 = Some((cipher, true));
                            transition = Some(KemState::Done);
                            tracing::info!(
                                sid = self.session_id,
                                peer = %self.peer_addr,
                                "tsubasa client ML-KEM-768 completed; switching TX to phase 1"
                            );
                            // Emit a phase-1 keepalive so responder immediately promotes TX too.
                            reply_frames.push(OuterFrame::Keepalive(KeepaliveBody::Empty));
                        }
                    }
                }
                5 => {
                    // Server requested additional EK repairs.
                    let refs: Vec<&[u8]> = ek_pieces.iter().map(Vec::as_slice).collect();
                    let n = ek_pieces.len() as u8;
                    for _ in 0..KEM_PROACTIVE_REPAIRS {
                        let rseed = repair_seed(0, *ek_repair_seq);
                        *ek_repair_seq = ek_repair_seq.wrapping_add(1);
                        let coded = encode_repair(&refs, rseed, CoeffMode::Xorshift);
                        reply_frames.push(OuterFrame::Kem {
                            kind: 2,
                            n,
                            index: 0,
                            seed: rseed,
                            data: coded,
                        });
                    }
                }
                _ => {}
            },
            KemState::ServerWaitingEk { chain, ek_block } => match kind {
                1 | 2 => {
                    if kind == 1 {
                        let _ = ek_block.add_source(usize::from(index), data);
                    } else {
                        let _ = ek_block.add_repair(seed, data);
                    }
                    if ek_block.try_decode().unwrap_or(false) {
                        let rebuilt: Vec<u8> = ek_block
                            .sources()
                            .iter()
                            .filter_map(|s| s.as_deref())
                            .flatten()
                            .copied()
                            .collect();
                        if rebuilt.len() >= MLKEM768_EK_LEN {
                            let ek = &rebuilt[..MLKEM768_EK_LEN];
                            let (ct, ss) = mlkem768_encapsulate(ek)?;
                            let (k_c2s, k_s2c) = derive_pq_keys(chain, &ss, ek, &ct, false);
                            let cipher = PacketCipher::new(
                                self.session_id,
                                &k_c2s,
                                &k_s2c,
                                Role::Responder,
                                true,
                                self.short_header,
                            );
                            // Install phase-1 for RX immediately; keep TX on phase-0 until
                            // client sends its first phase-1 packet.
                            new_phase1 = Some((cipher, false));
                            tracing::info!(
                                sid = self.session_id,
                                peer = %self.peer_addr,
                                "tsubasa server ML-KEM-768 encapsulated; sending CT pieces"
                            );

                            let ct_pieces = split_kem_pieces(&ct);
                            let n = ct_pieces.len() as u8;
                            for (i, piece) in ct_pieces.iter().enumerate() {
                                reply_frames.push(OuterFrame::Kem {
                                    kind: 3,
                                    n,
                                    index: i as u8,
                                    seed: 0,
                                    data: piece.clone(),
                                });
                            }
                            let refs: Vec<&[u8]> = ct_pieces.iter().map(Vec::as_slice).collect();
                            let mut ct_repair_seq = 0u32;
                            for _ in 0..KEM_PROACTIVE_REPAIRS {
                                let rseed = repair_seed(0, ct_repair_seq);
                                ct_repair_seq = ct_repair_seq.wrapping_add(1);
                                let coded = encode_repair(&refs, rseed, CoeffMode::Xorshift);
                                reply_frames.push(OuterFrame::Kem {
                                    kind: 4,
                                    n,
                                    index: 0,
                                    seed: rseed,
                                    data: coded,
                                });
                            }
                            transition = Some(KemState::ServerSentCt {
                                ct_pieces,
                                ct_repair_seq,
                            });
                        }
                    }
                }
                5 => {
                    reply_frames.push(OuterFrame::Kem {
                        kind: 5,
                        n: KEM_EK_PIECES as u8,
                        index: ek_block.have_sources() as u8,
                        seed: 0,
                        data: Vec::new(),
                    });
                }
                _ => {}
            },
            KemState::ServerSentCt {
                ct_pieces,
                ct_repair_seq,
            } => {
                if kind == 5 {
                    let refs: Vec<&[u8]> = ct_pieces.iter().map(Vec::as_slice).collect();
                    let n = ct_pieces.len() as u8;
                    for _ in 0..KEM_PROACTIVE_REPAIRS {
                        let rseed = repair_seed(0, *ct_repair_seq);
                        *ct_repair_seq = ct_repair_seq.wrapping_add(1);
                        let coded = encode_repair(&refs, rseed, CoeffMode::Xorshift);
                        reply_frames.push(OuterFrame::Kem {
                            kind: 4,
                            n,
                            index: 0,
                            seed: rseed,
                            data: coded,
                        });
                    }
                }
            }
            KemState::Disabled | KemState::Done => {}
        }

        if let Some((cipher, switch_tx)) = new_phase1 {
            self.phase1 = Some(cipher);
            if switch_tx {
                self.tx_phase1 = true;
            }
        }
        if let Some(next_state) = transition {
            self.kem = next_state;
        }

        let mut packets = Vec::with_capacity(reply_frames.len());
        for frame in reply_frames {
            packets.push(self.seal_outer(OuterPacket::new(frame))?);
        }
        Ok(packets)
    }

    /// Periodic client KEM retry: resends EK repairs if no CT pieces arrived yet,
    /// and sends a kind-5 request while CT hasn't completed.
    pub fn poll_kem_retry(&mut self) -> Result<Vec<Vec<u8>>, Error> {
        let mut frames = Vec::new();
        if let KemState::Client {
            ek_pieces,
            ek_repair_seq,
            ct_block,
            last_request,
            ..
        } = &mut self.kem
            && last_request.elapsed() >= KEM_RETRY_INTERVAL
        {
            *last_request = Instant::now();
            if ct_block.have_sources() == 0 {
                let refs: Vec<&[u8]> = ek_pieces.iter().map(Vec::as_slice).collect();
                let n = ek_pieces.len() as u8;
                for _ in 0..3 {
                    let rseed = repair_seed(0, *ek_repair_seq);
                    *ek_repair_seq = ek_repair_seq.wrapping_add(1);
                    let coded = encode_repair(&refs, rseed, CoeffMode::Xorshift);
                    frames.push(OuterFrame::Kem {
                        kind: 2,
                        n,
                        index: 0,
                        seed: rseed,
                        data: coded,
                    });
                }
            }
            frames.push(OuterFrame::Kem {
                kind: 5,
                n: KEM_CT_PIECES as u8,
                index: ct_block.have_sources() as u8,
                seed: 0,
                data: Vec::new(),
            });
            tracing::debug!(
                sid = self.session_id,
                peer = %self.peer_addr,
                ct_have = ct_block.have_sources(),
                "tsubasa client sending ML-KEM-768 retry"
            );
        }
        let mut out = Vec::with_capacity(frames.len());
        for frame in frames {
            out.push(self.seal_outer(OuterPacket::new(frame))?);
        }
        Ok(out)
    }

    /// True if an outer path `Report` / `ShortReport` (`0x01`/`0x05`, §5.3) should be sent now.
    pub fn should_send_report(&self) -> bool {
        let ready = self.is_ready();
        let wanted = self.peer_reports_wanted_us;
        self.rx_paths
            .iter()
            .flatten()
            .any(|stats| should_send_report_for(ready, wanted, stats))
    }

    /// Owe the peer a path `Report` now on every path where packets arrived since the last report.
    ///
    /// Called when a stream `TALLY` goes out: a v314 sender's congestion window
    /// opens on path reports only, so the 250 ms interval alone keeps it shut.
    pub fn owe_report(&mut self) {
        if self.peer_reports_wanted_us == 0 {
            return;
        }
        for stats in self.rx_paths.iter_mut().flatten() {
            stats.report_due_now |= stats.bytes_since_report > 0;
        }
    }

    /// Emit a standalone `OuterFrame::None` packet carrying due path reports on `path_id`.
    pub fn poll_standalone_report_on_path(
        &mut self,
        path_id: u8,
    ) -> Result<Option<(Vec<u8>, u64)>, Error> {
        if self.should_send_report() {
            Ok(Some(self.seal_outer_on_path(
                path_id,
                OuterPacket::new(OuterFrame::None),
            )?))
        } else {
            Ok(None)
        }
    }

    /// Emit a standalone `OuterFrame::None` packet carrying due path reports on path 0.
    pub fn poll_standalone_report(&mut self) -> Result<Option<Vec<u8>>, Error> {
        self.poll_standalone_report_on_path(0)
            .map(|opt| opt.map(|(wire, _)| wire))
    }

    fn attach_due_reports(&mut self, fields: &mut Vec<OuterField>) {
        let now = Instant::now();
        let ready = self.is_ready();
        let wanted = self.peer_reports_wanted_us;
        let use_short = (self.negotiated_caps & CAP_SHORT_REPORT) != 0;
        for (path_idx, slot) in self.rx_paths.iter_mut().enumerate() {
            let Some(stats) = slot.as_mut() else {
                continue;
            };
            if !should_send_report_for(ready, wanted, stats) {
                continue;
            }
            let received_at_us = stats
                .highest_at
                .saturating_duration_since(self.epoch)
                .as_micros() as u64;
            let held_us = now
                .saturating_duration_since(stats.highest_at)
                .as_micros()
                .min(u128::from(u32::MAX)) as u32;
            let report = ReportField {
                path: path_idx as u8,
                counter: stats.highest_counter,
                packets: stats.packets,
                bytes: stats.bytes,
                received_at_us,
                held_us,
                came: stats.came(),
            };
            if use_short {
                fields.push(OuterField::ShortReport(ShortReportField::from_report(
                    &report,
                )));
            } else {
                fields.push(OuterField::Report(report));
            }
            tracing::debug!(
                sid = self.session_id,
                path = path_idx,
                short = use_short,
                packets = stats.packets,
                held_us,
                "tsubasa link tx Report"
            );
            stats.report_due_now = false;
            stats.bytes_since_report = 0;
            stats.last_report_sent = now;
        }
    }

    /// Seal an [`OuterPacket`] on `path_id` into an obfuscation-wrapped wire
    /// datagram, returning `(wire_bytes, full_counter)`.
    pub fn seal_outer_on_path(
        &mut self,
        path_id: u8,
        mut pkt: OuterPacket,
    ) -> Result<(Vec<u8>, u64), Error> {
        let plain = if matches!(pkt.frame, OuterFrame::Kem { .. }) {
            // §6: never attach declarations to KEM packets, and pad KEM datagrams
            // into the 128..=280 byte range.
            pkt.encode(128)?
        } else {
            let pidx = usize::from(path_id);
            if pidx < MAX_PATHS && !matches!(pkt.frame, OuterFrame::None | OuterFrame::Keepalive(_))
            {
                let cnt = self.tx_since_report_req[pidx].wrapping_add(1);
                if cnt >= 6 {
                    self.tx_since_report_req[pidx] = 0;
                    pkt.report_requested = true;
                } else {
                    self.tx_since_report_req[pidx] = cnt;
                }
            }
            self.encode_with_fields(pkt)?
        };
        let cipher = if self.tx_phase1 {
            self.phase1.as_mut().unwrap_or(&mut self.phase0)
        } else {
            &mut self.phase0
        };
        let (raw, counter) = cipher.seal_packet(path_id, &plain)?;
        self.last_tx = Instant::now();
        let wire = self.wrap_data_packet(&raw)?;
        if let Some(look) = &mut self.look
            && wire.len() >= LOOK_LONG_PACKET
        {
            look.short_start = look.short_start.saturating_sub(1);
        }
        Ok((wire, counter))
    }

    /// Encode a packet with the declarations and reports that are due, unless they make it too
    /// long. Then a later packet carries them.
    fn encode_with_fields(&mut self, mut pkt: OuterPacket) -> Result<Vec<u8>, Error> {
        let overhead = self.overhead();
        let probe = match pkt.frame {
            OuterFrame::Probe { size, .. } => Some(usize::from(size).min(2048)),
            _ => None,
        };
        let limit = probe.unwrap_or_else(|| self.packet_limit());
        let pad_to = probe.map_or(0, |size| size.saturating_sub(overhead));

        let due = self.decl.is_due() || self.should_send_report();
        let before = due.then(|| (self.decl.clone(), self.rx_paths));
        self.decl.attach_outgoing(&mut pkt.fields);
        self.attach_due_reports(&mut pkt.fields);
        let mut plain = pkt.encode(pad_to)?;
        if let Some((decl, rx_paths)) = before
            && plain.len() + overhead > limit
            && !matches!(pkt.frame, OuterFrame::None)
        {
            (self.decl, self.rx_paths) = (decl, rx_paths);
            pkt.fields.clear();
            plain = pkt.encode(pad_to)?;
        }
        let size = plain.len() + overhead;
        if size > limit && matches!(pkt.frame, OuterFrame::Repair { .. }) {
            // It covers packets from before the limit was known.
            return Err(Error::DatagramTooLarge(size));
        }
        if probe.is_none()
            && let Some(sizes) = self.peer_sizes
            && (sizes.low..=sizes.high).contains(&(size as u16))
            && usize::from(sizes.high) < limit
        {
            plain = pkt.encode(usize::from(sizes.high) + 1 - overhead)?;
        }
        Ok(plain)
    }

    /// Seal an [`OuterPacket`] on path 0 into an obfuscation-wrapped wire datagram.
    pub fn seal_outer(&mut self, pkt: OuterPacket) -> Result<Vec<u8>, Error> {
        self.seal_outer_on_path(0, pkt).map(|(wire, _)| wire)
    }

    /// Build padded `OuterFrame::Probe` replies for an incoming `OuterFrame::ProbeReq` (§5.4).
    pub fn build_probe_replies(
        &mut self,
        path_id: u8,
        round: u32,
        entries: &[(u16, u8)],
    ) -> Result<Vec<(Vec<u8>, u64)>, Error> {
        const MAX_PROBE_REPLIES: usize = 16;
        let mut out = Vec::new();
        for &(size, count) in entries {
            // A browser sends nothing longer. A server does, later, and the peer asks what passes.
            if self.look.is_some()
                && self.role == Role::Initiator
                && usize::from(size) > DATAGRAM_LEN
            {
                continue;
            }
            for _ in 0..count {
                if out.len() >= MAX_PROBE_REPLIES {
                    return Ok(out);
                }
                let pkt = OuterPacket::new(OuterFrame::Probe { round, size });
                out.push(self.seal_outer_on_path(path_id, pkt)?);
            }
        }
        Ok(out)
    }

    /// Unwrap, authenticate, replay-check, and decode an incoming data datagram.
    pub fn open_outer(&mut self, wire: &[u8]) -> Result<OuterPacket, Error> {
        let raw = self.unwrap_data_packet(wire)?;
        if raw.len() < SHORT_HEADER_LEN {
            return Err(honk_proto_tsubasa::Error::Malformed("short data packet").into());
        }
        let pkt_phase = (raw[4] & 0x80) != 0;
        if self.look.is_some() && !pkt_phase {
            return Err(honk_proto_tsubasa::Error::SessionMismatch.into());
        }
        let opened = if pkt_phase {
            let p1 = self
                .phase1
                .as_mut()
                .ok_or(honk_proto_tsubasa::Error::SessionMismatch)?;
            let res = p1.open_packet(&raw)?;
            if self.role == Role::Responder && !self.tx_phase1 {
                self.tx_phase1 = true;
                self.kem = KemState::Done;
                tracing::info!(
                    sid = self.session_id,
                    peer = %self.peer_addr,
                    "tsubasa server received first phase-1 packet; switching TX to phase 1"
                );
            }
            res
        } else {
            self.phase0.open_packet(&raw)?
        };

        let pkt = OuterPacket::decode(&opened.plaintext)?;
        let now = Instant::now();
        self.last_activity = now;
        self.last_rx_path = opened.path;
        let path_idx = usize::from(opened.path);
        if self.is_ready() && pkt_phase == self.tx_phase1 && path_idx < MAX_PATHS {
            let payload_bytes = if matches!(pkt.frame, OuterFrame::None) {
                0
            } else {
                raw.len() as u64
            };
            let wants_came = match pkt.frame {
                OuterFrame::Source { .. } | OuterFrame::Repair { .. } => true,
                OuterFrame::Probe { .. } => (self.negotiated_caps & CAP_PROBED) != 0,
                _ => false,
            };
            match self.rx_paths[path_idx].as_mut() {
                Some(stats) => {
                    stats.packets = stats.packets.saturating_add(1);
                    stats.bytes = stats.bytes.saturating_add(raw.len() as u64);
                    let newer_by = opened.counter.saturating_sub(stats.highest_counter);
                    let older_by = stats.highest_counter.saturating_sub(opened.counter);
                    stats.arrived = shift_left(stats.arrived, newer_by) | shift_left(1, older_by);
                    stats.came_due |= wants_came;
                    if newer_by > 0 {
                        stats.highest_counter = opened.counter;
                        stats.highest_at = now;
                    }
                    stats.bytes_since_report =
                        stats.bytes_since_report.saturating_add(payload_bytes);
                    if pkt.report_requested {
                        stats.report_due_now = true;
                    }
                }
                None => {
                    self.rx_paths[path_idx] = Some(PathRxStats {
                        highest_counter: opened.counter,
                        highest_at: now,
                        packets: 1,
                        bytes: raw.len() as u64,
                        bytes_since_report: payload_bytes,
                        report_due_now: pkt.report_requested,
                        last_report_sent: now,
                        arrived: 1,
                        came_due: wants_came,
                    });
                }
            }
        }
        for field in &pkt.fields {
            match field {
                OuterField::ReportsWanted {
                    version,
                    interval_us,
                } if *version >= self.peer_reports_wanted_ver => {
                    self.peer_reports_wanted_ver = *version;
                    self.peer_reports_wanted_us = *interval_us;
                    tracing::debug!(
                        sid = self.session_id,
                        interval_us = *interval_us,
                        "tsubasa link rx ReportsWanted"
                    );
                }
                OuterField::Report(report) => {
                    self.incoming_reports.push(IncomingReport::Full(*report));
                }
                OuterField::ShortReport(short) => {
                    self.incoming_reports.push(IncomingReport::Short(*short));
                }
                OuterField::Ports { version, ports }
                    if *version >= self.peer_ports_ver
                        && (*version > self.peer_ports_ver || self.peer_ports != *ports) =>
                {
                    self.peer_ports_ver = *version;
                    self.peer_ports = ports.clone();
                    self.peer_ports_dirty = true;
                }
                _ => {}
            }
        }
        for field in &pkt.fields {
            self.take_peer_sizes(field);
        }
        self.decl.on_incoming_fields(&pkt.fields);
        if matches!(
            pkt.frame,
            OuterFrame::Keepalive(KeepaliveBody::Farewell { .. })
        ) {
            self.farewell_received = true;
        }
        Ok(pkt)
    }

    /// Seal a keepalive packet on `path_id`, optionally requesting an immediate report.
    pub fn build_keepalive_on_path(
        &mut self,
        path_id: u8,
        report_requested: bool,
    ) -> Result<(Vec<u8>, u64), Error> {
        let mut pkt = OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Empty));
        pkt.report_requested = report_requested;
        self.seal_outer_on_path(path_id, pkt)
    }

    /// Seal a keepalive packet on path 0.
    pub fn build_keepalive(&mut self) -> Result<Vec<u8>, Error> {
        self.seal_outer(OuterPacket::new(OuterFrame::Keepalive(
            KeepaliveBody::Empty,
        )))
    }

    /// Seal a graceful farewell packet (`KeepaliveBody::Farewell`).
    pub fn build_farewell(&mut self) -> Result<Vec<u8>, Error> {
        self.seal_outer(OuterPacket::new(OuterFrame::Keepalive(
            KeepaliveBody::Farewell { anew: 0 },
        )))
    }

    fn wrap_data_packet(&self, raw: &[u8]) -> Result<Vec<u8>, Error> {
        if let Some(look) = &self.look {
            let from_client = self.role == Role::Initiator;
            return Ok(look.key.wrap(raw, self.short_header, from_client)?);
        }
        match self.obfs {
            ObfsMode::None => Ok(raw.to_vec()),
            ObfsMode::Random => {
                if self.short_header {
                    Ok(self.obfs_key.wrap_short(raw, false)?)
                } else {
                    Ok(self.obfs_key.wrap_long_random(raw, ObfsPrefix::Random))
                }
            }
            ObfsMode::Tls => {
                if self.short_header {
                    Ok(self.obfs_key.wrap_short(raw, true)?)
                } else {
                    Ok(self.obfs_key.wrap_long_random(raw, ObfsPrefix::Tls))
                }
            }
        }
    }

    fn unwrap_data_packet(&self, wire: &[u8]) -> Result<Vec<u8>, Error> {
        if let Some(look) = &self.look {
            let from_client = self.role == Role::Responder;
            return Ok(look.key.unwrap(wire, self.short_header, from_client)?);
        }
        match self.obfs {
            ObfsMode::None => Ok(wire.to_vec()),
            ObfsMode::Random | ObfsMode::Tls => {
                if self.short_header {
                    Ok(self.obfs_key.unwrap_short(wire)?)
                } else {
                    Ok(self.obfs_key.unwrap_long(wire)?)
                }
            }
        }
    }
}

/// Perform the client-side Tsubasa v2 UDP handshake with exponential backoff
/// retries (250 ms doubling up to 5 s) and fresh `ephC` per retry.
pub async fn client_handshake(
    socket: &UdpSocket,
    config: &ClientConfig,
) -> Result<LinkSession, Error> {
    if let Some(site) = &config.look_site {
        return client_look_handshake(socket, config, site)
            .await
            .map(|s| *s);
    }
    let (psk, obfs_key) = derive_obfs_key_cached(config.password.as_bytes());
    let caps = local_caps(config.pq);
    let deadline = tokio::time::Instant::now() + config.handshake_timeout;
    let mut retry_delay = HANDSHAKE_INITIAL_RETRY;
    let mut pending_ephs: Vec<EphemeralKeyPair> = Vec::new();
    let mut recv_buf = vec![0u8; 4096];

    loop {
        let eph = EphemeralKeyPair::generate();
        let mut nonce = [0u8; NONCE_LEN];
        rand::rng().fill(&mut nonce);

        let hello = HelloPayload {
            timestamp: unix_now_secs(),
            session_id: None,
            versions: vec![WIRE_VERSION, WIRE_VERSION],
            capabilities: caps,
            path: None,
            here: None,
            piece: None,
            spare_ports: Vec::new(),
        };
        let plain = hello.encode(64)?;
        let raw_init = seal_handshake_init(&psk, eph.public_bytes(), &nonce, &plain)?;
        let wire_init = match config.obfs.prefix() {
            Some(prefix) => obfs_key.wrap_long_random(&raw_init, prefix),
            None => raw_init,
        };

        socket.send_to(&wire_init, config.server_addr).await?;
        pending_ephs.push(eph);
        if pending_ephs.len() > 8 {
            pending_ephs.remove(0);
        }

        let next_retry = (tokio::time::Instant::now() + retry_delay).min(deadline);
        loop {
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return Err(Error::HandshakeTimeout);
            }
            let wait = next_retry.saturating_duration_since(now);
            if wait.is_zero() {
                break;
            }
            match tokio::time::timeout(wait, socket.recv_from(&mut recv_buf)).await {
                Ok(Ok((n, from))) => {
                    if from != config.server_addr {
                        continue;
                    }
                    let wire = &recv_buf[..n];
                    let unwrapped = match config.obfs {
                        ObfsMode::None => wire.to_vec(),
                        ObfsMode::Random | ObfsMode::Tls => match obfs_key.unwrap_long(wire) {
                            Ok(u) => u,
                            Err(_) => continue,
                        },
                    };

                    // Match against any recent retry's ephemeral keypair.
                    let mut matched = None;
                    for (idx, cand) in pending_ephs.iter().enumerate() {
                        if let Ok((eph_s, resp_plain)) =
                            open_handshake_response(&psk, cand.public_bytes(), &unwrapped)
                        {
                            matched = Some((idx, eph_s, resp_plain));
                            break;
                        }
                    }
                    let Some((idx, eph_s, resp_plain)) = matched else {
                        continue;
                    };

                    let resp = match HelloPayload::decode(&resp_plain, true, None) {
                        Ok(r) => r,
                        Err(_) => continue,
                    };
                    let sid = resp.session_id.unwrap_or(0);
                    if sid == 0 {
                        return Err(Error::HandshakeRefused("server refused handshake"));
                    }
                    if !resp.versions.contains(&WIRE_VERSION) {
                        return Err(Error::HandshakeRefused(
                            "server selected unsupported version",
                        ));
                    }

                    let chosen_eph = pending_ephs.swap_remove(idx);
                    let dh = chosen_eph.diffie_hellman(&eph_s);
                    let negotiated = negotiate_caps(caps, resp.capabilities);
                    let keys = derive_session_keys(
                        &psk,
                        &dh,
                        chosen_eph.public_bytes(),
                        &eph_s,
                        WIRE_VERSION,
                        negotiated,
                    );
                    let mut session = LinkSession::new(
                        sid,
                        Role::Initiator,
                        None,
                        config.server_addr,
                        config.obfs,
                        obfs_key,
                        negotiated,
                        &keys.key_c2s,
                        &keys.key_s2c,
                        keys.chain,
                        config.mtu,
                        config.effective_paths(),
                        Vec::new(),
                    )?;
                    tracing::debug!(
                        sid,
                        peer = %config.server_addr,
                        obfs = ?config.obfs,
                        negotiated_caps = format_args!("{negotiated:#x}"),
                        short_header = session.short_header,
                        pq = keys.chain.is_some(),
                        "tsubasa client handshake completed"
                    );
                    // Kick off two-step ML-KEM-768 upgrade immediately if negotiated.
                    if let Ok(kem_pkts) = session.start_client_kem() {
                        for kp in kem_pkts {
                            let _ = socket.send_to(&kp, config.server_addr).await;
                        }
                    }
                    return Ok(session);
                }
                Ok(Err(e)) => return Err(Error::Io(e)),
                Err(_) => break, // retry timer elapsed
            }
        }

        if tokio::time::Instant::now() >= deadline {
            return Err(Error::HandshakeTimeout);
        }
        retry_delay = (retry_delay * 2).min(HANDSHAKE_MAX_RETRY);
    }
}

/// Precomputed server-side authentication entry for one user.
pub struct UserAuth {
    pub username: String,
    pub psk: [u8; PSK_LEN],
    pub obfs_key: ObfsKey,
}

/// Server-side multi-password handshake authenticator with ±120 s timestamp
/// check and 240 s `ephC` replay cache.
pub struct ServerAuthTable {
    pub(crate) users: Vec<UserAuth>,
    preferred_obfs_prefix: Option<ObfsPrefix>,
    pub(crate) mtu: u16,
    pub(crate) pq: bool,
    pub(crate) advertised_ports: Vec<u16>,
    pub(crate) look_tries: Tries,
    max_pending_handshakes: usize,
    eph_c_replay: HashMap<[u8; 32], Instant>,
}

impl ServerAuthTable {
    /// Build a [`ServerAuthTable`] from [`ServerConfig`], using the cached PSK table.
    pub fn from_config(config: &ServerConfig) -> Self {
        let users = config
            .users
            .iter()
            .map(|(name, pw)| {
                let (psk, obfs_key) = derive_obfs_key_cached(pw.as_bytes());
                UserAuth {
                    username: name.clone(),
                    psk,
                    obfs_key,
                }
            })
            .collect();
        Self {
            users,
            preferred_obfs_prefix: config.obfs_prefix,
            mtu: config.mtu,
            pq: config.pq,
            advertised_ports: config.advertised_ports.clone(),
            max_pending_handshakes: config.max_pending_handshakes.max(1),
            eph_c_replay: HashMap::new(),
            look_tries: Tries::default(),
        }
    }

    /// Extract a candidate active session ID from an obfuscated data packet
    /// arriving from a previously unseen client socket (e.g., secondary multipath leg).
    pub fn find_obfuscated_session_id<F>(&self, wire: &[u8], is_active: F) -> Option<u32>
    where
        F: Fn(u32) -> bool,
    {
        for user in &self.users {
            if let Ok(unwrapped) = user.obfs_key.unwrap_short(wire)
                && unwrapped.len() >= 4
            {
                let cand =
                    u32::from_be_bytes([unwrapped[0], unwrapped[1], unwrapped[2], unwrapped[3]]);
                if cand != 0 && is_active(cand) {
                    return Some(cand);
                }
            }
            if let Ok(unwrapped) = user.obfs_key.unwrap_long(wire)
                && unwrapped.len() >= 4
            {
                let cand =
                    u32::from_be_bytes([unwrapped[0], unwrapped[1], unwrapped[2], unwrapped[3]]);
                if cand != 0 && is_active(cand) {
                    return Some(cand);
                }
            }
        }
        None
    }

    /// Prune expired `ephC` replay cache entries older than 240 s.
    pub fn prune_replay_cache(&mut self) {
        let now = Instant::now();
        self.eph_c_replay
            .retain(|_, seen_at| now.saturating_duration_since(*seen_at) < EPHC_REPLAY_TTL);
    }

    fn has_replay_room(&mut self) -> bool {
        if self.eph_c_replay.len() >= self.max_pending_handshakes * 4 {
            self.prune_replay_cache();
        }
        self.eph_c_replay.len() < self.max_pending_handshakes * 8
    }

    /// Check what an authenticated init says and accept its `ephC`, once. Returns the version to
    /// use and the time.
    pub(crate) fn admit(&mut self, eph_c: [u8; 32], init: &HelloPayload) -> Option<(u8, u64)> {
        // ±120 s timestamp check (§3.1).
        let now_secs = unix_now_secs();
        if now_secs.abs_diff(init.timestamp) > MAX_HANDSHAKE_SKEW_SECS || !self.has_replay_room() {
            return None;
        }

        // 240 s ephC replay check.
        let now = Instant::now();
        if let Some(&prev) = self.eph_c_replay.get(&eph_c)
            && now.saturating_duration_since(prev) < EPHC_REPLAY_TTL
        {
            return None;
        }
        self.eph_c_replay.insert(eph_c, now);

        // Version negotiation.
        let min_v = *init.versions.first()?;
        let max_v = *init.versions.get(1).unwrap_or(&min_v);
        Some((negotiate_version(min_v, max_v)?, now_secs))
    }

    /// Attempt to authenticate an incoming datagram as a Tsubasa handshake init.
    ///
    /// Automatically detects plain vs obfuscated/TLS framing per §7.
    /// Returns `None` (silent drop) on any authentication, timestamp, replay,
    /// version, or pending-handshake limit failure.
    pub fn try_accept_handshake<F>(
        &mut self,
        wire: &[u8],
        peer: SocketAddr,
        mut allocate_sid: F,
    ) -> Option<(LinkSession, Vec<u8>)>
    where
        F: FnMut() -> u32,
    {
        if !self.has_replay_room() {
            return None;
        }

        let mut matched: Option<(usize, [u8; 32], Vec<u8>, ObfsMode)> = None;
        for (idx, user) in self.users.iter().enumerate() {
            // 1. Try plain (unobfuscated) handshake init.
            if let Ok((eph_c, plain)) = open_handshake_init(&user.psk, wire) {
                matched = Some((idx, eph_c, plain, ObfsMode::None));
                break;
            }
            // 2. Try §7 long-obfuscated handshake init (TLS or random prefix).
            if let Ok(unwrapped) = user.obfs_key.unwrap_long(wire)
                && let Ok((eph_c, plain)) = open_handshake_init(&user.psk, &unwrapped)
            {
                let detected = if has_tls_prefix(wire) {
                    ObfsMode::Tls
                } else {
                    match self.preferred_obfs_prefix {
                        Some(ObfsPrefix::Tls) => ObfsMode::Tls,
                        _ => ObfsMode::Random,
                    }
                };
                matched = Some((idx, eph_c, plain, detected));
                break;
            }
        }

        let (user_idx, eph_c, plain, obfs_mode) = matched?;
        let hello = HelloPayload::decode(&plain, false, None).ok()?;
        let (chosen_v, now_secs) = self.admit(eph_c, &hello)?;

        let user = &self.users[user_idx];
        let server_caps = local_caps(self.pq);
        let negotiated = negotiate_caps(server_caps, hello.capabilities);

        let sid = allocate_sid();
        let eph_s = EphemeralKeyPair::generate();
        let dh = eph_s.diffie_hellman(&eph_c);
        let keys = derive_session_keys(
            &user.psk,
            &dh,
            &eph_c,
            eph_s.public_bytes(),
            chosen_v,
            negotiated,
        );

        let resp_hello = HelloPayload {
            timestamp: now_secs,
            session_id: Some(sid),
            versions: vec![chosen_v],
            capabilities: server_caps,
            path: None,
            here: None,
            piece: None,
            spare_ports: Vec::new(),
        };
        let resp_plain = resp_hello.encode(68).ok()?;
        let mut nonce = [0u8; NONCE_LEN];
        rand::rng().fill(&mut nonce);
        let raw_resp =
            seal_handshake_response(&user.psk, &eph_c, eph_s.public_bytes(), &nonce, &resp_plain)
                .ok()?;
        let wire_resp = match obfs_mode.prefix() {
            Some(prefix) => user.obfs_key.wrap_long_random(&raw_resp, prefix),
            None => raw_resp,
        };

        let session = LinkSession::new(
            sid,
            Role::Responder,
            Some(user.username.clone()),
            peer,
            obfs_mode,
            user.obfs_key.clone(),
            negotiated,
            &keys.key_c2s,
            &keys.key_s2c,
            keys.chain,
            self.mtu,
            1,
            self.advertised_ports.clone(),
        )
        .ok()?;

        tracing::debug!(
            sid,
            user = %user.username,
            peer = %peer,
            obfs = ?obfs_mode,
            negotiated_caps = format_args!("{negotiated:#x}"),
            short_header = session.short_header,
            pq = keys.chain.is_some(),
            "tsubasa server accepted handshake"
        );

        Some((session, wire_resp))
    }
}

/// Select the session ID to evict under `v314.03` DoS hardening:
/// find the user with the most active sessions, then pick that user's session
/// with the oldest `last_activity`.
pub fn select_eviction_victim<'a, I>(sessions: I) -> Option<u32>
where
    I: IntoIterator<Item = (u32, &'a str, Instant)>,
{
    let mut by_user: HashMap<&'a str, (usize, u32, Instant)> = HashMap::new();
    for (sid, user, last_activity) in sessions {
        by_user
            .entry(user)
            .and_modify(|(count, oldest_sid, oldest_ts)| {
                *count += 1;
                if last_activity < *oldest_ts {
                    *oldest_sid = sid;
                    *oldest_ts = last_activity;
                }
            })
            .or_insert((1, sid, last_activity));
    }

    by_user
        .into_values()
        .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.2.cmp(&a.2)))
        .map(|(_, sid, _)| sid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eviction_picks_oldest_idle_from_heaviest_user() {
        let now = Instant::now();
        let sessions = vec![
            (1, "alice", now - Duration::from_secs(100)), // oldest overall, but alice has only 1
            (2, "bob", now - Duration::from_secs(50)),    // bob has 3; this is bob's oldest
            (3, "bob", now - Duration::from_secs(10)),
            (4, "bob", now - Duration::from_secs(5)),
            (5, "carol", now - Duration::from_secs(80)),
            (6, "carol", now - Duration::from_secs(20)),
        ];
        assert_eq!(select_eviction_victim(sessions), Some(2));
    }

    /// Both ends of a session that needs no key exchange.
    fn ready_pair(obfs: ObfsMode, caps: u64) -> [LinkSession; 2] {
        let (_, obfs_key) = derive_obfs_key_cached(b"packet-size-test-pw");
        [Role::Initiator, Role::Responder].map(|role| {
            LinkSession::new(
                7,
                role,
                None,
                "127.0.0.1:39901".parse().unwrap(),
                obfs,
                obfs_key.clone(),
                caps,
                &[0x11; 32],
                &[0x22; 32],
                None,
                1440,
                1,
                Vec::new(),
            )
            .unwrap()
        })
    }

    /// Both ends of a session under the QUIC look.
    fn look_pair() -> [LinkSession; 2] {
        ready_pair(ObfsMode::None, local_caps(true)).map(|mut link| {
            let key = LookKey::from_psk(&[5; PSK_LEN]);
            link.put_on_look(key, &[0x33; 32], &[0x44; 32]);
            link
        })
    }

    #[test]
    fn a_look_is_under_the_second_keys_from_the_start() {
        let [mut client, mut server] = look_pair();
        assert!(client.is_ready() && server.is_ready());
        for _ in 0..2 {
            let wire = client.seal_outer(stream_packet(50)).unwrap();
            server.open_outer(&wire).unwrap();
            let wire = server.seal_outer(stream_packet(50)).unwrap();
            client.open_outer(&wire).unwrap();
        }
        client.tx_phase1 = false;
        let first_keys = client.seal_outer(stream_packet(50)).unwrap();
        assert!(server.open_outer(&first_keys).is_err());
    }

    #[test]
    fn a_look_keeps_to_a_browsers_lengths() {
        let [mut client, mut server] = look_pair();
        let longest = |link: &mut LinkSession| {
            let room = link.packet_room();
            let mut len = room;
            loop {
                let packet = stream_packet(len);
                if packet.encode(0).unwrap().len() <= room {
                    return link.seal_outer(packet).unwrap().len();
                }
                len -= 1;
            }
        };
        for _ in 0..200 {
            assert_eq!(longest(&mut client), 1250);
        }
        assert_eq!(client.size_rules().max, 1250);
        assert!(
            client
                .build_probe_replies(0, 1, &[(1251, 1)])
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            client
                .build_probe_replies(0, 1, &[(1250, 1)])
                .unwrap()
                .len(),
            1
        );

        let replies = server.build_probe_replies(0, 1, &[(1440, 1)]).unwrap();
        assert_eq!(replies.len(), 1);

        for _ in 0..200 {
            server.seal_outer(stream_packet(50)).unwrap(); // Short ones do not count.
        }
        let sizes: Vec<usize> = (0..200).map(|_| longest(&mut server)).collect();
        let browsers = sizes.iter().take_while(|&&len| len == 1250).count();
        assert!((89..180).contains(&browsers), "{browsers}");
        assert!(sizes[browsers..].iter().all(|&len| len == 1440));
        assert_eq!(server.size_rules().uncounted, 1);
        assert_eq!(client.size_rules().uncounted, 9);
    }

    fn stream_packet(len: usize) -> OuterPacket {
        OuterPacket::new(OuterFrame::Stream {
            token: 9,
            packet: vec![7; len],
        })
    }

    #[test]
    fn a_probe_is_as_long_as_it_says() {
        for obfs in [ObfsMode::None, ObfsMode::Random, ObfsMode::Tls] {
            for caps in [local_caps(false), local_caps(false) & !CAP_SHORT] {
                let [_, mut server] = ready_pair(obfs, caps);
                let asked = [(1440, 1), (700, 1)];
                let probes = server.build_probe_replies(0, 1, &asked).unwrap();
                let sizes: Vec<usize> = probes.iter().map(|(wire, _)| wire.len()).collect();
                assert_eq!(sizes, [1440, 700], "{obfs:?}");
                let counted = server.unwrap_data_packet(&probes[0].0).unwrap().len();
                assert_eq!(server.size_rules().uncounted, 1440 - counted, "{obfs:?}");
            }
        }
    }

    #[test]
    fn packets_keep_to_the_sizes_the_peer_declared() {
        let [mut client, mut server] = ready_pair(ObfsMode::Tls, local_caps(false));
        let mut declare = |version, low, high, largest| {
            client.take_peer_sizes(&OuterField::Sizes {
                version,
                low,
                high,
                largest,
            });
            client.packet_limit()
        };
        assert_eq!(declare(1, 100, 1440, 1440), 1440, "leaves nothing to send");
        assert_eq!(declare(1, 0, 0, 200), 1440, "too small");
        assert_eq!(declare(2, 1000, 1400, 1300), 999);
        assert_eq!(declare(1, 0, 0, 1440), 999, "older than the last one");
        assert_eq!(declare(3, 600, 900, 1300), 1300);
        assert_eq!(client.size_rules().max, 1300);

        let (wire, _) = client.seal_outer_on_path(0, stream_packet(650)).unwrap();
        assert_eq!(wire.len(), 901);
        let opened = server.open_outer(&wire).unwrap();
        assert_eq!(opened.frame, stream_packet(650).frame);
        client.set_path_limit(Some(1100));
        assert_eq!(client.packet_limit(), 1100);
    }

    #[test]
    fn a_small_first_link_limits_both_directions() {
        let [mut client, mut server] = ready_pair(ObfsMode::Tls, local_caps(false));
        client.limit_to_first_link(1500);
        assert_eq!(client.packet_limit(), 1440);
        client.limit_to_first_link(1000);
        assert_eq!(client.packet_limit(), 1000);
        let (wire, _) = client.seal_outer_on_path(0, stream_packet(20)).unwrap();
        server.open_outer(&wire).unwrap();
        assert_eq!(server.packet_limit(), 1000);
    }

    #[test]
    fn declarations_and_reports_wait_for_a_packet_with_room() {
        let [mut client, mut server] = ready_pair(ObfsMode::None, local_caps(false));
        let full = client.packet_room() - 7;
        let (wire, _) = client.seal_outer_on_path(0, stream_packet(full)).unwrap();
        assert_eq!(wire.len(), 1440);
        assert_eq!(server.open_outer(&wire).unwrap().fields, []);
        let (wire, _) = client.seal_outer_on_path(0, stream_packet(20)).unwrap();
        let fields = server.open_outer(&wire).unwrap().fields;
        assert!(matches!(
            fields[..],
            [OuterField::Sizes { largest: 1440, .. }]
        ));

        server.owe_report();
        assert!(server.should_send_report());
        server.seal_outer_on_path(0, stream_packet(full)).unwrap();
        assert!(server.should_send_report());
        server.seal_outer_on_path(0, stream_packet(20)).unwrap();
        assert!(!server.should_send_report());

        let repair = OuterFrame::Repair {
            last_lo: 1,
            how: 1,
            coded: vec![7; 1440],
        };
        assert!(
            client
                .seal_outer_on_path(0, OuterPacket::new(repair))
                .is_err()
        );
    }

    #[test]
    fn phase1_report_excludes_kem_packets_and_sets_phase_bit() {
        let peer: SocketAddr = "127.0.0.1:39900".parse().unwrap();
        let (_, obfs_key) = derive_obfs_key_cached(b"report-phase-test-pw");
        let caps = local_caps(true) & !CAP_SHORT_REPORT;
        let key_c2s = [0x11u8; 32];
        let key_s2c = [0x22u8; 32];
        let chain = [0x33u8; 32];

        let mut client = LinkSession::new(
            7,
            Role::Initiator,
            None,
            peer,
            ObfsMode::None,
            obfs_key.clone(),
            caps,
            &key_c2s,
            &key_s2c,
            Some(chain),
            1400,
            1,
            Vec::new(),
        )
        .unwrap();
        let mut server = LinkSession::new(
            7,
            Role::Responder,
            Some("alice".into()),
            peer,
            ObfsMode::None,
            obfs_key,
            caps,
            &key_c2s,
            &key_s2c,
            Some(chain),
            1400,
            1,
            Vec::new(),
        )
        .unwrap();

        // Exchange ML-KEM-768 under phase 0.
        let ek_pkts = client.start_client_kem().unwrap();
        assert!(!ek_pkts.is_empty());
        let mut ct_pkts = Vec::new();
        for wire in ek_pkts {
            let outer = server.open_outer(&wire).unwrap();
            if let OuterFrame::Kem {
                kind,
                n,
                index,
                seed,
                data,
            } = outer.frame
            {
                ct_pkts.extend(server.handle_kem_frame(kind, n, index, seed, data).unwrap());
            }
        }
        assert!(!ct_pkts.is_empty());

        let mut client_phase1_pkts = Vec::new();
        for wire in ct_pkts {
            let outer = client.open_outer(&wire).unwrap();
            if let OuterFrame::Kem {
                kind,
                n,
                index,
                seed,
                data,
            } = outer.frame
            {
                client_phase1_pkts
                    .extend(client.handle_kem_frame(kind, n, index, seed, data).unwrap());
            }
        }
        assert!(client.is_ready() && client.is_pq_active());
        // Phase-0 KEM CT packets must NOT have incremented client rx_packets / rx_bytes.
        assert!(client.rx_paths[0].is_none());

        // Deliver client's phase-1 keepalive so server switches TX to phase 1.
        assert!(!client_phase1_pkts.is_empty());
        for wire in client_phase1_pkts {
            let _ = server.open_outer(&wire).unwrap();
        }
        assert!(server.is_ready() && server.is_pq_active());
        assert_eq!(server.rx_paths[0].unwrap().packets, 1);

        // Server sends first phase-1 packet (counter = 0) requesting a report.
        let mut s_pkt = OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Empty));
        s_pkt.report_requested = true;
        let wire_from_server = server.seal_outer(s_pkt).unwrap();
        let _ = client.open_outer(&wire_from_server).unwrap();

        let report_wire = client
            .poll_standalone_report()
            .unwrap()
            .expect("client must emit outer Report when report_requested is set");
        let decoded = server.open_outer(&report_wire).unwrap();
        let report = decoded
            .fields
            .iter()
            .find_map(|f| match f {
                OuterField::Report(r) => Some(*r),
                _ => None,
            })
            .expect("decoded packet must contain OuterField::Report");

        assert_eq!(report.path, 0);
        assert_eq!(report.counter, 1u64 << 63);
        let pn = report.counter & ((1u64 << 56) - 1);
        assert_eq!(report.packets, 1);
        assert!(report.packets <= pn + 1);
        assert!(report.bytes > 0);

        // A late packet must not replace a newer one as the highest received.
        let mut keepalive = || {
            let pkt = OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Empty));
            server.seal_outer(pkt).unwrap()
        };
        let (older, newer, _lost) = (keepalive(), keepalive(), keepalive());
        client.open_outer(&newer).unwrap();
        let highest = client.rx_paths[0].unwrap().highest_counter;
        client.open_outer(&older).unwrap();
        assert_eq!(client.rx_paths[0].unwrap().highest_counter, highest);

        // Packets 0 to 2 arrived, 3 is lost and 4 carries a SOURCE.
        let mut came_after = |frame| {
            let mut pkt = OuterPacket::new(frame);
            pkt.report_requested = true;
            client.open_outer(&server.seal_outer(pkt).unwrap()).unwrap();
            let report = client.poll_standalone_report().unwrap().unwrap();
            let fields = server.open_outer(&report).unwrap().fields;
            (fields.iter())
                .find_map(|field| match field {
                    OuterField::Report(report) => Some(report.came),
                    _ => None,
                })
                .unwrap()
        };
        let source = OuterFrame::Source {
            n_lo: 70,
            inner: vec![1],
        };
        assert_eq!(came_after(source), Some([0b11101, 0]));
        let keepalive = OuterFrame::Keepalive(KeepaliveBody::Empty);
        assert_eq!(came_after(keepalive), None, "nobody asked");
        let probe = OuterFrame::Probe {
            round: u32::MAX,
            size: 1200,
        };
        assert_eq!(came_after(probe), Some([0b111_0111, 0]));
    }

    #[test]
    fn kem_recovers_when_too_few_ek_pieces_arrive() {
        let (_, obfs_key) = derive_obfs_key_cached(b"kem-loss-test-pw");
        let session = |role| {
            LinkSession::new(
                7,
                role,
                None,
                "127.0.0.1:39900".parse().unwrap(),
                ObfsMode::Tls,
                obfs_key.clone(),
                local_caps(true),
                &[0x11; 32],
                &[0x22; 32],
                Some([0x33; 32]),
                1400,
                1,
                Vec::new(),
            )
            .unwrap()
        };
        fn deliver(to: &mut LinkSession, wires: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
            let mut replies = Vec::new();
            for wire in wires {
                if let OuterFrame::Kem {
                    kind,
                    n,
                    index,
                    seed,
                    data,
                } = to.open_outer(&wire).unwrap().frame
                {
                    replies.extend(to.handle_kem_frame(kind, n, index, seed, data).unwrap());
                }
            }
            replies
        }
        let (mut client, mut server) = (session(Role::Initiator), session(Role::Responder));

        let mut ek = client.start_client_kem().unwrap();
        ek.drain(..KEM_PROACTIVE_REPAIRS as usize + 1);
        assert!(deliver(&mut server, ek).is_empty());

        for _ in 0..5 {
            if let KemState::Client { last_request, .. } = &mut client.kem {
                *last_request = Instant::now() - KEM_RETRY_INTERVAL;
            }
            let mut to_server: Vec<_> = client.poll_kem_retry().unwrap().into_iter().collect();
            while !to_server.is_empty() {
                let to_client = deliver(&mut server, to_server);
                to_server = deliver(&mut client, to_client);
            }
        }
        assert!(client.is_ready() && server.is_ready());
    }

    #[test]
    fn owed_report_goes_before_the_interval() {
        let (_, obfs_key) = derive_obfs_key_cached(b"owed-report-test-pw");
        let session = |role| {
            LinkSession::new(
                7,
                role,
                None,
                "127.0.0.1:39900".parse().unwrap(),
                ObfsMode::None,
                obfs_key.clone(),
                local_caps(false),
                &[0x11; 32],
                &[0x22; 32],
                None,
                1400,
                1,
                Vec::new(),
            )
            .unwrap()
        };
        let (mut client, mut server) = (session(Role::Initiator), session(Role::Responder));

        client.owe_report();
        assert!(!client.should_send_report(), "nothing has arrived yet");

        client
            .open_outer(&server.build_keepalive().unwrap())
            .unwrap();
        assert!(!client.should_send_report(), "the interval has not passed");
        client.owe_report();
        assert!(client.poll_standalone_report().unwrap().is_some());
        client.owe_report();
        assert!(!client.should_send_report(), "nothing new to report");

        client.peer_reports_wanted_us = 0;
        client
            .open_outer(&server.build_keepalive().unwrap())
            .unwrap();
        client.owe_report();
        assert!(!client.should_send_report(), "the peer wants no reports");
    }

    #[test]
    fn short_report_carry_ports_and_probe_replies() {
        let peer: SocketAddr = "127.0.0.1:39901".parse().unwrap();
        let (_, obfs_key) = derive_obfs_key_cached(b"m2b-link-test-pw");
        let caps = local_caps(false);
        assert_ne!(caps & CAP_SHORT_REPORT, 0);
        assert_ne!(caps & CAP_PROBED, 0);

        let mut client = LinkSession::new(
            9,
            Role::Initiator,
            None,
            peer,
            ObfsMode::None,
            obfs_key.clone(),
            caps,
            &[0x44; 32],
            &[0x55; 32],
            None,
            1350,
            4,
            Vec::new(),
        )
        .unwrap();
        let mut server = LinkSession::new(
            9,
            Role::Responder,
            Some("alice".into()),
            peer,
            ObfsMode::None,
            obfs_key,
            caps,
            &[0x44; 32],
            &[0x55; 32],
            None,
            1350,
            1,
            vec![443, 8443],
        )
        .unwrap();

        // Client sends keepalive on path 1 requesting a report; carries Carry { paths: 4 }.
        let (c_wire, _) = client.build_keepalive_on_path(1, true).unwrap();
        let c_decoded = server.open_outer(&c_wire).unwrap();
        assert_eq!(server.last_rx_path(), 1);
        assert!(
            c_decoded
                .fields
                .iter()
                .any(|f| matches!(f, OuterField::Carry { paths: 4, .. }))
        );

        // Server replies with standalone report on path 1; carries ShortReport(path=1) and Ports.
        let (s_wire, _) = server
            .poll_standalone_report_on_path(1)
            .unwrap()
            .expect("server must emit short report for path 1");
        let s_decoded = client.open_outer(&s_wire).unwrap();
        assert_eq!(client.last_rx_path(), 1);
        assert_eq!(client.take_new_peer_ports(), Some(vec![443, 8443]));
        assert_eq!(client.take_new_peer_ports(), None);
        assert!(
            s_decoded
                .fields
                .iter()
                .any(|f| matches!(f, OuterField::ShortReport(sr) if sr.path == 1))
        );
        let reports = client.take_incoming_reports();
        assert!(
            reports
                .iter()
                .any(|r| matches!(r, IncomingReport::Short(sr) if sr.path == 1))
        );

        // ProbeReq -> padded Probe replies.
        let replies = server.build_probe_replies(1, 42, &[(256, 2)]).unwrap();
        assert_eq!(replies.len(), 2);
        for (wire, _) in replies {
            assert_eq!(wire.len(), 256);
            let pkt = client.open_outer(&wire).unwrap();
            assert_eq!(
                pkt.frame,
                OuterFrame::Probe {
                    round: 42,
                    size: 256
                }
            );
        }
    }
}
