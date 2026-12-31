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
    CAP_DATAGRAM, CAP_DATAGRAM_PACKET, CAP_PQ, CAP_SHORT, CAP_STREAM, CAP_WIDE_TALLY, WIRE_VERSION,
    negotiate_caps, negotiate_version,
};
use honk_proto_tsubasa::crypto::{
    EphemeralKeyPair, MLKEM768_CT_LEN, MLKEM768_EK_LEN, MlKem768KeyPair, NONCE_LEN, PSK_LEN,
    PacketCipher, Role, SHORT_HEADER_LEN, derive_pq_keys, derive_session_keys,
    mlkem768_encapsulate, open_handshake_init, open_handshake_response, seal_handshake_init,
    seal_handshake_response,
};
use honk_proto_tsubasa::fec::{CoeffMode, FecBlock, encode_repair, repair_seed, split_kem_pieces};
use honk_proto_tsubasa::obfs::{ObfsKey, ObfsPrefix, has_tls_prefix};
use honk_proto_tsubasa::wire::{
    FIELD_CARRY, FIELD_FLOWS_CARRY, FIELD_IN_PLACE_OF, FIELD_PORTS, FIELD_REPAIRS,
    FIELD_REPORTS_WANTED, FIELD_SIZES, HelloPayload, KeepaliveBody, OuterField, OuterFrame,
    OuterPacket, ReportField,
};
use rand::RngExt as _;
use tokio::net::UdpSocket;

use crate::Error;
use crate::config::{ClientConfig, ObfsMode, ServerConfig};
use crate::psk_cache::derive_obfs_key_cached;

/// Maximum clock skew tolerated in handshake timestamps (§3.1: ±120 s).
pub const MAX_HANDSHAKE_SKEW_SECS: u64 = 120;
/// `ephC` replay cache TTL (240 s).
pub const EPHC_REPLAY_TTL: Duration = Duration::from_secs(240);

const HANDSHAKE_INITIAL_RETRY: Duration = Duration::from_millis(250);
const HANDSHAKE_MAX_RETRY: Duration = Duration::from_secs(5);
const KEM_EK_PIECES: usize = 14;
const KEM_CT_PIECES: usize = 13;
const KEM_PROACTIVE_REPAIRS: u32 = 2;
const KEM_RETRY_INTERVAL: Duration = Duration::from_millis(250);

/// Local capability set announced by `honk-tsubasa` endpoints.
pub const fn local_caps(pq: bool) -> u64 {
    let base = CAP_STREAM | CAP_DATAGRAM | CAP_WIDE_TALLY | CAP_SHORT | CAP_DATAGRAM_PACKET;
    if pq { base | CAP_PQ } else { base }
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
#[derive(Debug, Default)]
struct DeclarationSync {
    local_sizes: Option<(u16, u16)>, // (version, mtu)
    local_sizes_acked: bool,
    peer_seen_to_echo: Vec<(u8, u16)>,
}

impl DeclarationSync {
    fn new(mtu: u16) -> Self {
        Self {
            local_sizes: Some((1, mtu)),
            local_sizes_acked: false,
            peer_seen_to_echo: Vec::new(),
        }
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

/// Authenticated single-path Tsubasa v2 UDP session.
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
    rx_highest_counter: u64,
    rx_highest_path: u8,
    rx_highest_at: Option<Instant>,
    rx_packets: u64,
    rx_bytes: u64,
    rx_bytes_since_report: u64,
    peer_reports_wanted_ver: u16,
    peer_reports_wanted_us: u32,
    report_due_now: bool,
    last_report_sent: Instant,
    phase0: PacketCipher,
    phase1: Option<PacketCipher>,
    tx_phase1: bool,
    kem: KemState,
    decl: DeclarationSync,
}

impl LinkSession {
    #[allow(clippy::too_many_arguments)]
    fn new(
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
            rx_highest_counter: 0,
            rx_highest_path: 0,
            rx_highest_at: None,
            rx_packets: 0,
            rx_bytes: 0,
            rx_bytes_since_report: 0,
            peer_reports_wanted_ver: 0,
            peer_reports_wanted_us: if (negotiated_caps & CAP_STREAM) != 0 {
                20_000
            } else {
                0
            },
            report_due_now: false,
            last_report_sent: now,
            phase0,
            phase1: None,
            tx_phase1: false,
            kem,
            decl: DeclarationSync::new(mtu),
        })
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
                            tracing::debug!(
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
                            tracing::debug!(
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

    /// Periodic client KEM retry: sends a kind-5 request if CT hasn't completed.
    pub fn poll_kem_retry(&mut self) -> Result<Option<Vec<u8>>, Error> {
        let req = match &mut self.kem {
            KemState::Client {
                ct_block,
                last_request,
                ..
            } if last_request.elapsed() >= KEM_RETRY_INTERVAL => {
                *last_request = Instant::now();
                Some(OuterFrame::Kem {
                    kind: 5,
                    n: KEM_CT_PIECES as u8,
                    index: ct_block.have_sources() as u8,
                    seed: 0,
                    data: Vec::new(),
                })
            }
            _ => None,
        };
        match req {
            Some(frame) => {
                tracing::debug!(
                    sid = self.session_id,
                    peer = %self.peer_addr,
                    "tsubasa client sending ML-KEM-768 kind-5 retry request"
                );
                Ok(Some(self.seal_outer(OuterPacket::new(frame))?))
            }
            None => Ok(None),
        }
    }

    /// True if an outer path `Report` (`0x01`, §5.3) should be sent now.
    pub fn should_send_report(&self) -> bool {
        if !self.is_ready() || self.rx_highest_at.is_none() {
            return false;
        }
        if self.report_due_now {
            return true;
        }
        if self.peer_reports_wanted_us == 0 || self.rx_bytes_since_report == 0 {
            return false;
        }
        let elapsed = self.last_report_sent.elapsed();
        (self.rx_bytes_since_report >= 3200
            && elapsed >= Duration::from_micros(u64::from(self.peer_reports_wanted_us)))
            || elapsed >= Duration::from_millis(250)
    }

    /// Owe the peer a path `Report` now if packets arrived since the last one.
    ///
    /// Called when a stream `TALLY` goes out: a v314 sender's congestion window
    /// opens on path reports only, so the 250 ms interval alone keeps it shut.
    pub fn owe_report(&mut self) {
        self.report_due_now |= self.peer_reports_wanted_us > 0 && self.rx_bytes_since_report > 0;
    }

    /// Emit a standalone `OuterFrame::None` packet carrying an outer path
    /// `Report` (`0x01`, §5.3) when due and not already piggybacked on TX traffic.
    pub fn poll_standalone_report(&mut self) -> Result<Option<Vec<u8>>, Error> {
        if self.should_send_report() {
            Ok(Some(self.seal_outer(OuterPacket::new(OuterFrame::None))?))
        } else {
            Ok(None)
        }
    }

    /// Seal an [`OuterPacket`] into an obfuscation-wrapped wire datagram.
    pub fn seal_outer(&mut self, mut pkt: OuterPacket) -> Result<Vec<u8>, Error> {
        let is_kem = matches!(pkt.frame, OuterFrame::Kem { .. });
        let pad_to = if is_kem {
            // §6: never attach declarations to KEM packets, and pad KEM datagrams
            // into the 128..=280 byte range.
            128
        } else {
            self.decl.attach_outgoing(&mut pkt.fields);
            if self.should_send_report()
                && let Some(highest_at) = self.rx_highest_at
            {
                let now = Instant::now();
                let received_at_us =
                    highest_at.saturating_duration_since(self.epoch).as_micros() as u64;
                let held_us = now
                    .saturating_duration_since(highest_at)
                    .as_micros()
                    .min(u128::from(u32::MAX)) as u32;
                pkt.fields.push(OuterField::Report(ReportField {
                    path: self.rx_highest_path,
                    counter: self.rx_highest_counter,
                    packets: self.rx_packets,
                    bytes: self.rx_bytes,
                    received_at_us,
                    held_us,
                    came: None,
                }));
                tracing::debug!(
                    sid = self.session_id,
                    packets = self.rx_packets,
                    held_us,
                    "tsubasa link tx Report"
                );
                self.report_due_now = false;
                self.rx_bytes_since_report = 0;
                self.last_report_sent = now;
            }
            0
        };
        let plain = pkt.encode(pad_to)?;
        let cipher = if self.tx_phase1 {
            self.phase1.as_mut().unwrap_or(&mut self.phase0)
        } else {
            &mut self.phase0
        };
        let (raw, _counter) = cipher.seal_packet(0, &plain)?;
        self.last_tx = Instant::now();
        self.wrap_data_packet(&raw)
    }

    /// Unwrap, authenticate, replay-check, and decode an incoming data datagram.
    pub fn open_outer(&mut self, wire: &[u8]) -> Result<OuterPacket, Error> {
        let raw = self.unwrap_data_packet(wire)?;
        if raw.len() < SHORT_HEADER_LEN {
            return Err(honk_proto_tsubasa::Error::Malformed("short data packet").into());
        }
        let pkt_phase = (raw[4] & 0x80) != 0;
        let opened = if pkt_phase {
            let p1 = self
                .phase1
                .as_mut()
                .ok_or(honk_proto_tsubasa::Error::SessionMismatch)?;
            let res = p1.open_packet(&raw)?;
            if self.role == Role::Responder && !self.tx_phase1 {
                self.tx_phase1 = true;
                self.kem = KemState::Done;
                tracing::debug!(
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
        if self.is_ready() && pkt_phase == self.tx_phase1 {
            self.rx_packets = self.rx_packets.saturating_add(1);
            self.rx_bytes = self.rx_bytes.saturating_add(raw.len() as u64);
            if self.rx_highest_at.is_none()
                || opened.path != self.rx_highest_path
                || opened.counter > self.rx_highest_counter
            {
                self.rx_highest_counter = opened.counter;
                self.rx_highest_path = opened.path;
                self.rx_highest_at = Some(now);
            }
            if !matches!(pkt.frame, OuterFrame::None) {
                self.rx_bytes_since_report =
                    self.rx_bytes_since_report.saturating_add(raw.len() as u64);
            }
            if pkt.report_requested {
                self.report_due_now = true;
            }
        }
        for field in &pkt.fields {
            if let OuterField::ReportsWanted {
                version,
                interval_us,
            } = *field
                && version >= self.peer_reports_wanted_ver
            {
                self.peer_reports_wanted_ver = version;
                self.peer_reports_wanted_us = interval_us;
                tracing::debug!(
                    sid = self.session_id,
                    interval_us,
                    "tsubasa link rx ReportsWanted"
                );
            }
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

    /// Seal a keepalive packet.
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
    users: Vec<UserAuth>,
    preferred_obfs_prefix: Option<ObfsPrefix>,
    mtu: u16,
    pq: bool,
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
            max_pending_handshakes: config.max_pending_handshakes.max(1),
            eph_c_replay: HashMap::new(),
        }
    }

    /// Prune expired `ephC` replay cache entries older than 240 s.
    pub fn prune_replay_cache(&mut self) {
        let now = Instant::now();
        self.eph_c_replay
            .retain(|_, seen_at| now.saturating_duration_since(*seen_at) < EPHC_REPLAY_TTL);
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
        if self.eph_c_replay.len() >= self.max_pending_handshakes * 4 {
            self.prune_replay_cache();
        }
        if self.eph_c_replay.len() >= self.max_pending_handshakes * 8 {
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

        // ±120 s timestamp check (§3.1).
        let now_secs = unix_now_secs();
        if now_secs.abs_diff(hello.timestamp) > MAX_HANDSHAKE_SKEW_SECS {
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
        let min_v = *hello.versions.first()?;
        let max_v = *hello.versions.get(1).unwrap_or(&min_v);
        let chosen_v = negotiate_version(min_v, max_v)?;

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

    #[test]
    fn phase1_report_excludes_kem_packets_and_sets_phase_bit() {
        let peer: SocketAddr = "127.0.0.1:39900".parse().unwrap();
        let (_, obfs_key) = derive_obfs_key_cached(b"report-phase-test-pw");
        let caps = local_caps(true);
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
        assert_eq!(client.rx_packets, 0);
        assert_eq!(client.rx_bytes, 0);

        // Deliver client's phase-1 keepalive so server switches TX to phase 1.
        assert!(!client_phase1_pkts.is_empty());
        for wire in client_phase1_pkts {
            let _ = server.open_outer(&wire).unwrap();
        }
        assert!(server.is_ready() && server.is_pq_active());
        assert_eq!(server.rx_packets, 1);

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
        assert_eq!(report.counter, (1u64 << 63) | 0);
        let pn = report.counter & ((1u64 << 56) - 1);
        assert_eq!(report.packets, 1);
        assert!(report.packets <= pn + 1);
        assert!(report.bytes > 0);

        // A late packet must not replace a newer one as the highest received.
        let mut keepalive = || {
            let pkt = OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Empty));
            server.seal_outer(pkt).unwrap()
        };
        let (older, newer) = (keepalive(), keepalive());
        client.open_outer(&newer).unwrap();
        let highest = client.rx_highest_counter;
        client.open_outer(&older).unwrap();
        assert_eq!(client.rx_highest_counter, highest);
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
}
