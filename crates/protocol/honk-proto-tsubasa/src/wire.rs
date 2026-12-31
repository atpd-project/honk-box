//! Handshake fields (§3.3, §3.7), outer data frames (§5), trailing fields (§5.2),
//! and stream datagram-in-DATA framing (§5.13).

use crate::Error;
use crate::crypto::{MLKEM768_CT_LEN, MLKEM768_EK_LEN};
use crate::fec::{SYMBOL_LENGTH_SIZE, splitmix_coefficients};
use crate::stream_wire::{decode_uvarint, encode_uvarint};

// ---------------------------------------------------------------------------
// Handshake fields (§3.3, §3.7)
// ---------------------------------------------------------------------------

pub const HELLO_FIELD_VERSIONS: u8 = 1;
pub const HELLO_FIELD_CAPABILITIES: u8 = 2;
pub const HELLO_FIELD_PATH: u8 = 3;
pub const HELLO_FIELD_HERE: u8 = 4;
pub const HELLO_FIELD_PIECE: u8 = 5;
pub const HELLO_FIELD_SPARE: u8 = 6;
pub const HELLO_FIELD_LONG_PIECE: u8 = 7;

/// Minimum handshake init plaintext length (§3.1: 64 bytes).
pub const MIN_INIT_PLAINTEXT_LEN: usize = 64;
/// Minimum handshake response plaintext length (§3.2: 68 bytes).
pub const MIN_RESPONSE_PLAINTEXT_LEN: usize = 68;

/// Maximum spare ports accepted in a handshake `spare` field.
pub const MAX_SPARE_PORTS: usize = 64;

/// A piece of an ML-KEM-768 encapsulation key or ciphertext carried in a
/// handshake `piece` (5) or `long piece` (7) field (§3.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloPiece {
    /// Total number of source pieces `n` (e.g. 8..=10, or 3 with `CAP_THIRDS`).
    pub total: u8,
    /// Piece index `which` (`0..n` are sources; `>= n` are repairs).
    pub index: u8,
    /// Source bytes (if `index < total`) or repair symbol bytes (if `index >= total`).
    pub data: Vec<u8>,
}

/// Decoded handshake init or response plaintext (§3.1–§3.3, §3.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloPayload {
    /// Unix timestamp in seconds.
    pub timestamp: u64,
    /// Session ID (`None` in init; `Some(id)` in response, `Some(0)` in refusal §3.4).
    pub session_id: Option<u32>,
    /// Version bytes: `[min, max]` in init; `[chosen]` in response (or `[min, max]` in refusal).
    pub versions: Vec<u8>,
    /// Announced capability bitset (little-endian `u64` on the wire).
    pub capabilities: u64,
    /// Optional `path` field (under a look, §8.6/§8.7): `(session_id, path_id, returning)`.
    pub path: Option<(u32, u8, bool)>,
    /// Optional `here` field (response to returning flow, §8.7).
    pub here: Option<bool>,
    /// Optional `piece` / `long piece` field (§3.7).
    pub piece: Option<HelloPiece>,
    /// Optional `spare` ports advertised by responder (§8.8).
    pub spare_ports: Vec<u16>,
}

impl HelloPayload {
    /// Encode the handshake plaintext padded to at least `target_len` bytes.
    ///
    /// Automatically uses field type 7 (`long piece`) when `2 + piece.data.len() > 255`,
    /// placing the piece bytes at the very end of the plaintext behind at least one
    /// zero terminator byte (§3.7).
    pub fn encode(&self, target_len: usize) -> Result<Vec<u8>, Error> {
        let min_len = if self.session_id.is_some() {
            MIN_RESPONSE_PLAINTEXT_LEN
        } else {
            MIN_INIT_PLAINTEXT_LEN
        };
        let mut out = Vec::with_capacity(target_len.max(min_len));
        out.extend_from_slice(&self.timestamp.to_be_bytes());
        if let Some(sid) = self.session_id {
            out.extend_from_slice(&sid.to_be_bytes());
        }

        if !self.versions.is_empty() {
            push_tlv(&mut out, HELLO_FIELD_VERSIONS, &self.versions)?;
        }
        push_tlv(
            &mut out,
            HELLO_FIELD_CAPABILITIES,
            &self.capabilities.to_le_bytes(),
        )?;

        if let Some((sid, path, returning)) = self.path {
            if returning {
                let mut val = [0u8; 6];
                val[..4].copy_from_slice(&sid.to_be_bytes());
                val[4] = path;
                val[5] = 1;
                push_tlv(&mut out, HELLO_FIELD_PATH, &val)?;
            } else {
                let mut val = [0u8; 5];
                val[..4].copy_from_slice(&sid.to_be_bytes());
                val[4] = path;
                push_tlv(&mut out, HELLO_FIELD_PATH, &val)?;
            }
        }

        if let Some(here) = self.here {
            push_tlv(&mut out, HELLO_FIELD_HERE, &[u8::from(here)])?;
        }

        let mut long_tail: Option<&[u8]> = None;
        if let Some(piece) = &self.piece {
            if 2 + piece.data.len() > usize::from(u8::MAX) {
                push_tlv(
                    &mut out,
                    HELLO_FIELD_LONG_PIECE,
                    &[piece.total, piece.index],
                )?;
                long_tail = Some(&piece.data);
            } else {
                let mut val = Vec::with_capacity(2 + piece.data.len());
                val.push(piece.total);
                val.push(piece.index);
                val.extend_from_slice(&piece.data);
                push_tlv(&mut out, HELLO_FIELD_PIECE, &val)?;
            }
        }

        if !self.spare_ports.is_empty() {
            if self.spare_ports.len() > MAX_SPARE_PORTS {
                return Err(Error::Malformed("too many spare ports"));
            }
            let mut val = Vec::with_capacity(self.spare_ports.len() * 2);
            for &port in &self.spare_ports {
                val.extend_from_slice(&port.to_be_bytes());
            }
            push_tlv(&mut out, HELLO_FIELD_SPARE, &val)?;
        }

        let desired = target_len.max(min_len);
        if let Some(tail) = long_tail {
            // At least one 0x00 byte terminates the TLV list before `tail`.
            let pad_until = desired.saturating_sub(tail.len()).max(out.len() + 1);
            out.resize(pad_until, 0);
            out.extend_from_slice(tail);
        } else if out.len() < desired {
            out.resize(desired, 0);
        }

        Ok(out)
    }

    /// Decode a handshake init (`is_response = false`) or response (`is_response = true`)
    /// plaintext.
    ///
    /// Unknown field types are skipped per §3.3. For `long piece` (type 7),
    /// `long_piece_total_size` overrides the expected total object length
    /// (defaults to `MLKEM768_EK_LEN` for init and `MLKEM768_CT_LEN` for response).
    pub fn decode(
        buf: &[u8],
        is_response: bool,
        long_piece_total_size: Option<usize>,
    ) -> Result<Self, Error> {
        let fixed_len = if is_response { 12 } else { 8 };
        if buf.len() < fixed_len {
            return Err(Error::Malformed(
                "handshake plaintext shorter than fixed header",
            ));
        }

        let timestamp = u64::from_be_bytes(buf[..8].try_into().expect("8 bytes"));
        let session_id = if is_response {
            Some(u32::from_be_bytes(buf[8..12].try_into().expect("4 bytes")))
        } else {
            None
        };

        let mut cur = &buf[fixed_len..];
        let mut versions = Vec::new();
        let mut capabilities = 0u64;
        let mut path = None;
        let mut here = None;
        let mut piece: Option<HelloPiece> = None;
        let mut is_long_piece = false;
        let mut spare_ports = Vec::new();

        while !cur.is_empty() && cur[0] != 0 {
            if cur.len() < 2 {
                return Err(Error::Malformed("truncated handshake field header"));
            }
            let tag = cur[0];
            let len = usize::from(cur[1]);
            cur = &cur[2..];
            if cur.len() < len {
                return Err(Error::Malformed("truncated handshake field value"));
            }
            let val = &cur[..len];
            cur = &cur[len..];

            match tag {
                HELLO_FIELD_VERSIONS => {
                    versions = val.to_vec();
                }
                HELLO_FIELD_CAPABILITIES => {
                    let mut raw = [0u8; 8];
                    let take = val.len().min(8);
                    raw[..take].copy_from_slice(&val[..take]);
                    capabilities = u64::from_le_bytes(raw);
                }
                HELLO_FIELD_PATH => {
                    if val.len() == 5 || val.len() == 6 {
                        let sid = u32::from_be_bytes(val[..4].try_into().expect("4 bytes"));
                        let pid = val[4];
                        let returning = val.len() == 6 && val[5] == 1;
                        path = Some((sid, pid, returning));
                    } else {
                        return Err(Error::Malformed("invalid handshake path field length"));
                    }
                }
                HELLO_FIELD_HERE => {
                    if val.len() != 1 {
                        return Err(Error::Malformed("invalid handshake here field length"));
                    }
                    here = Some(val[0] != 0);
                }
                HELLO_FIELD_PIECE => {
                    if piece.is_some() || val.len() < 2 {
                        return Err(Error::Malformed(
                            "invalid or duplicate handshake piece field",
                        ));
                    }
                    piece = Some(HelloPiece {
                        total: val[0],
                        index: val[1],
                        data: val[2..].to_vec(),
                    });
                }
                HELLO_FIELD_LONG_PIECE => {
                    if piece.is_some() || val.len() != 2 {
                        return Err(Error::Malformed(
                            "invalid or duplicate handshake long piece field",
                        ));
                    }
                    piece = Some(HelloPiece {
                        total: val[0],
                        index: val[1],
                        data: Vec::new(),
                    });
                    is_long_piece = true;
                }
                HELLO_FIELD_SPARE if val.len().is_multiple_of(2) => {
                    for chunk in val.as_chunks::<2>().0 {
                        if spare_ports.len() >= MAX_SPARE_PORTS {
                            break;
                        }
                        let port = u16::from_be_bytes(*chunk);
                        if port != 0 && !spare_ports.contains(&port) {
                            spare_ports.push(port);
                        }
                    }
                }
                _ => {
                    // Unknown field types are skipped per §3.3.
                }
            }
        }

        if is_long_piece {
            let p = piece.as_mut().expect("piece set when is_long_piece");
            let total_size = long_piece_total_size.unwrap_or(if is_response {
                MLKEM768_CT_LEN
            } else {
                MLKEM768_EK_LEN
            });
            let width = hello_piece_width(p.total, p.index, total_size)
                .ok_or(Error::Malformed("invalid long piece count"))?;
            // Remaining `cur` must include at least one 0x00 terminator before the tail.
            if cur.len() <= width {
                return Err(Error::Malformed(
                    "handshake plaintext too short for long piece",
                ));
            }
            p.data = cur[cur.len() - width..].to_vec();
        }

        Ok(Self {
            timestamp,
            session_id,
            versions,
            capabilities,
            path,
            here,
            piece,
            spare_ports,
        })
    }
}

/// Expected payload width of a handshake piece (`index < total` -> source width;
/// `index >= total` -> repair width = source width + 2) (§3.7).
pub fn hello_piece_width(total: u8, index: u8, object_size: usize) -> Option<usize> {
    if total == 0 || total > 20 {
        return None;
    }
    let n = usize::from(total);
    let mut width = object_size.div_ceil(n);
    if index >= total {
        width += SYMBOL_LENGTH_SIZE;
    }
    Some(width)
}

/// Generate repair coefficients for a §3.7 handshake `piece` / `long piece`
/// given its `seed` and total source count `n`.
#[inline]
pub fn handshake_piece_coefficients(seed: u32, n: usize) -> Vec<u8> {
    splitmix_coefficients(seed, n)
}

// ---------------------------------------------------------------------------
// Outer data packet frames (§5) & trailing fields (§5.2)
// ---------------------------------------------------------------------------

pub const FRAME_NONE: u8 = 0x00;
pub const FRAME_DATA: u8 = 0x01;
pub const FRAME_FRAG: u8 = 0x02;
pub const FRAME_KEEPALIVE: u8 = 0x03;
pub const FRAME_PROBEREQ: u8 = 0x04;
pub const FRAME_PROBE: u8 = 0x05;
pub const FRAME_FECDATA: u8 = 0x07;
pub const FRAME_FECREPAIR: u8 = 0x08;
pub const FRAME_NACK: u8 = 0x0D;
pub const FRAME_KEM: u8 = 0x0E;
pub const FRAME_STREAM: u8 = 0x0F;
pub const FRAME_MAP: u8 = 0x11;
pub const FRAME_VIA: u8 = 0x12;
pub const FRAME_SHORT_STREAM: u8 = 0x13;
pub const FRAME_SHORT_DATA: u8 = 0x14;
pub const FRAME_SHORT_FECDATA: u8 = 0x15;
pub const FRAME_SHORT_FECREPAIR: u8 = 0x16;
pub const FRAME_SOURCE: u8 = 0x17;
pub const FRAME_REPAIR: u8 = 0x18;

/// Low 6 bits of the frame type byte hold the frame type ID (§5).
pub const FRAME_TYPE_MASK: u8 = 0x3F;
/// Bit 6 of the frame type byte requests an immediate path report (§5, §5.3).
pub const FRAME_FLAG_REPORT_REQUESTED: u8 = 0x40;
/// Bit 7 of the frame type byte indicates trailing fields follow (§5, §5.2).
pub const FRAME_FLAG_HAS_FIELDS: u8 = 0x80;

pub const FIELD_REPORT: u8 = 0x01;
pub const FIELD_SEEN: u8 = 0x02;
pub const FIELD_HOPS_WANTED: u8 = 0x03;
pub const FIELD_HOPS: u8 = 0x04;
pub const FIELD_SHORT_REPORT: u8 = 0x05;
pub const FIELD_REPAIRS: u8 = 0x10;
pub const FIELD_SIZES: u8 = 0x11;
pub const FIELD_CARRY: u8 = 0x12;
pub const FIELD_PORTS: u8 = 0x13;
pub const FIELD_ADDRESSES_V4: u8 = 0x14;
pub const FIELD_ADDRESSES_V6: u8 = 0x15;
pub const FIELD_IN_PLACE_OF: u8 = 0x16;
pub const FIELD_REPORTS_WANTED: u8 = 0x17;
pub const FIELD_HELD: u8 = 0x18;
pub const FIELD_SEEN_FROM: u8 = 0x19;
pub const FIELD_FLOWS_CARRY: u8 = 0x1A;

/// `PROBE` round `0`: unsolicited drop-window hint (§5.4).
pub const PROBE_ROUND_UNSOLICITED: u32 = 0;

/// `PROBE` round `0xFFFF_FFFF`: unsolicited MTU discovery probe (§5.4, `CAP_PROBED`).
pub const PROBE_ROUND_MTU: u32 = 0xFFFF_FFFF;

/// Sentinel `held_lo` value (`2^24 - 1`) in [`ShortReportField`] meaning the
/// hold time overflowed 24 bits and no timing sample should be taken (§5.3).
pub const SHORT_REPORT_HELD_OVERFLOW: u32 = 0x00FF_FFFF;

/// Body of a `KEEPALIVE` (`0x03`) frame (§5.6, §5.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepaliveBody {
    /// Empty or zero-padded keepalive.
    Empty,
    /// Migration proof (`1 u8 | new_session_id u32`, §5.8).
    Proof { new_session_id: u32 },
    /// Session farewell (`2 u8 | anew u8`, §5.6).
    Farewell { anew: u8 },
}

/// Entry in a `NACK` (`0x0D`) frame (§5.5, §5.12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NackEntry {
    pub generation: u32,
    pub have: u16,
    pub try_count: u8,
}

/// Outer frame carried inside a Tsubasa data packet (§5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OuterFrame {
    /// `0x00`: no frame (carries trailing fields only).
    None,
    /// `0x01`: `length u16 | seq u32 | data[length]`.
    Data { seq: u32, data: Vec<u8> },
    /// `0x02`: `message u16 | seq u32 | offset u16 | total u16 | length u16 | data[length]`.
    Frag {
        message: u16,
        seq: u32,
        offset: u16,
        total: u16,
        data: Vec<u8>,
    },
    /// `0x03`: keepalive, farewell, or `in place of` proof.
    Keepalive(KeepaliveBody),
    /// `0x04`: `round u32 | n u8 | n * (size u16 | count u8)`.
    ProbeReq { round: u32, entries: Vec<(u16, u8)> },
    /// `0x05`: `round u32 | size u16`.
    Probe { round: u32, size: u16 },
    /// `0x07`: `generation u32 | index u16 | inner frame`.
    FecData {
        generation: u32,
        index: u16,
        inner: Vec<u8>,
    },
    /// `0x08`: `generation u32 | k u16 | e u16 | seed u32 | coded[e]`.
    FecRepair {
        generation: u32,
        k: u16,
        seed: u32,
        coded: Vec<u8>,
    },
    /// `0x0D`: `n u8 | n * (generation u32 | have u16 | try u8)`.
    Nack { entries: Vec<NackEntry> },
    /// `0x0E`: `kind u8 | n u8 | index u8 | seed u32 | length u8 | data[length]`.
    Kem {
        kind: u8,
        n: u8,
        index: u8,
        seed: u32,
        data: Vec<u8>,
    },
    /// `0x0F`: `length u16 | token u32 | packet[length]`.
    Stream { token: u32, packet: Vec<u8> },
    /// `0x13`: `token_lo u8 | packet[..]` (§5.11, unpadded).
    ShortStream { token_lo: u8, packet: Vec<u8> },
    /// `0x14`: `seq_lo u24 | data[..]` (§5.11, unpadded).
    ShortData { seq_lo: u32, data: Vec<u8> },
    /// `0x15`: `generation_lo u16 | index u8 | inner[..]` (§5.11, unpadded).
    ShortFecData {
        generation_lo: u16,
        index: u8,
        inner: Vec<u8>,
    },
    /// `0x16`: `generation_lo u16 | (k - 1) u8 | which u8 | coded[..]` (§5.11, unpadded).
    ShortFecRepair {
        generation_lo: u16,
        k: u16,
        which: u8,
        coded: Vec<u8>,
    },
    /// `0x17`: `n_lo u24 | inner[..]` (§5.12, unpadded).
    Source { n_lo: u32, inner: Vec<u8> },
    /// `0x18`: `last_lo u16 | how u16 | coded[..]` (§5.12, unpadded).
    Repair {
        last_lo: u16,
        how: u16,
        coded: Vec<u8>,
    },
    /// Unknown frame type (preserved while trailing fields are still parsed).
    Unknown { frame_type: u8, payload: Vec<u8> },
}

impl OuterFrame {
    /// Wire type ID (low 6 bits).
    pub fn frame_type(&self) -> u8 {
        match self {
            Self::None => FRAME_NONE,
            Self::Data { .. } => FRAME_DATA,
            Self::Frag { .. } => FRAME_FRAG,
            Self::Keepalive(_) => FRAME_KEEPALIVE,
            Self::ProbeReq { .. } => FRAME_PROBEREQ,
            Self::Probe { .. } => FRAME_PROBE,
            Self::FecData { .. } => FRAME_FECDATA,
            Self::FecRepair { .. } => FRAME_FECREPAIR,
            Self::Nack { .. } => FRAME_NACK,
            Self::Kem { .. } => FRAME_KEM,
            Self::Stream { .. } => FRAME_STREAM,
            Self::ShortStream { .. } => FRAME_SHORT_STREAM,
            Self::ShortData { .. } => FRAME_SHORT_DATA,
            Self::ShortFecData { .. } => FRAME_SHORT_FECDATA,
            Self::ShortFecRepair { .. } => FRAME_SHORT_FECREPAIR,
            Self::Source { .. } => FRAME_SOURCE,
            Self::Repair { .. } => FRAME_REPAIR,
            Self::Unknown { frame_type, .. } => *frame_type & FRAME_TYPE_MASK,
        }
    }

    /// True if this frame runs to the end of the frame section and must not be zero-padded.
    pub fn is_unpadded(&self) -> bool {
        matches!(
            self,
            Self::FecData { .. }
                | Self::ShortStream { .. }
                | Self::ShortData { .. }
                | Self::ShortFecData { .. }
                | Self::ShortFecRepair { .. }
                | Self::Source { .. }
                | Self::Repair { .. }
        )
    }

    /// Build a `PROBEREQ` (`0x04`) frame (§5.4).
    #[inline]
    pub fn probe_req(round: u32, entries: Vec<(u16, u8)>) -> Self {
        Self::ProbeReq { round, entries }
    }

    /// Build a `PROBE` (`0x05`) frame (§5.4).
    #[inline]
    pub const fn probe(round: u32, size: u16) -> Self {
        Self::Probe { round, size }
    }

    /// Build an unsolicited drop-window hint `PROBE` (`round = 0`, §5.4).
    #[inline]
    pub const fn unsolicited_probe(size: u16) -> Self {
        Self::Probe {
            round: PROBE_ROUND_UNSOLICITED,
            size,
        }
    }

    /// Build an unsolicited MTU discovery `PROBE` (`round = 0xFFFF_FFFF`, §5.4).
    #[inline]
    pub const fn mtu_probe(size: u16) -> Self {
        Self::Probe {
            round: PROBE_ROUND_MTU,
            size,
        }
    }

    /// True if this is an unsolicited drop-window hint `PROBE` (`round == 0`).
    #[inline]
    pub const fn is_unsolicited_probe(&self) -> bool {
        matches!(
            self,
            Self::Probe {
                round: PROBE_ROUND_UNSOLICITED,
                ..
            }
        )
    }

    /// True if this is an unsolicited MTU discovery `PROBE` (`round == 0xFFFF_FFFF`).
    #[inline]
    pub const fn is_mtu_probe(&self) -> bool {
        matches!(
            self,
            Self::Probe {
                round: PROBE_ROUND_MTU,
                ..
            }
        )
    }
}

/// Full path report field (`0x01`, §5.2–§5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportField {
    pub path: u8,
    pub counter: u64,
    pub packets: u64,
    pub bytes: u64,
    pub received_at_us: u64,
    pub held_us: u32,
    pub came: Option<[u64; 2]>,
}

/// Compact path report field (`0x05`, §5.2–§5.3, requires `CAP_SHORT_REPORT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortReportField {
    pub path: u8,
    /// Low 24 bits of `counter`.
    pub counter_lo: u32,
    /// Low 24 bits of `packets`.
    pub packets_lo: u32,
    /// Low 32 bits of `bytes`.
    pub bytes_lo: u32,
    /// Low 24 bits of `received_at_us`.
    pub received_at_lo: u32,
    /// 24-bit `held_us` (`0x00FF_FFFF` means overflow / unmeasurable).
    pub held_lo: u32,
    pub came: Option<[u64; 2]>,
}

impl ShortReportField {
    /// Compact a full [`ReportField`] into wire `ShortReportField` form (§5.3).
    #[inline]
    pub const fn from_report(r: &ReportField) -> Self {
        let held_lo = if r.held_us > SHORT_REPORT_HELD_OVERFLOW {
            SHORT_REPORT_HELD_OVERFLOW
        } else {
            r.held_us
        };
        Self {
            path: r.path,
            counter_lo: (r.counter as u32) & 0x00FF_FFFF,
            packets_lo: (r.packets as u32) & 0x00FF_FFFF,
            bytes_lo: r.bytes as u32,
            received_at_lo: (r.received_at_us as u32) & 0x00FF_FFFF,
            held_lo,
            came: r.came,
        }
    }

    /// True if `held_lo` saturated at `2^24 - 1` (`0x00FF_FFFF`, §5.3).
    #[inline]
    pub const fn is_held_overflow(&self) -> bool {
        (self.held_lo & 0x00FF_FFFF) == SHORT_REPORT_HELD_OVERFLOW
    }

    /// Reconstruct a full [`ReportField`] from this compact report per `PROTOCOL.md` §5.3.
    ///
    /// - `last_sent_counter`: highest full 64-bit counter sent on this path (preserving
    ///   key phase and path bits in the upper byte).
    /// - `prev`: previous reconstructed report on this path, if any.
    /// - `now_us`: reader's estimate of the peer's current clock in microseconds (or
    ///   local monotonic clock once anchored on the first report; `0` falls back to
    ///   `prev.received_at_us + prev.held_us`).
    pub fn reconstruct(
        &self,
        last_sent_counter: u64,
        prev: Option<&ReportField>,
        now_us: u64,
    ) -> ReportField {
        const MASK_24: u64 = 0x00FF_FFFF;
        const PERIOD_24: u64 = 1u64 << 24;
        const NUMBER_MASK: u64 = (1u64 << 56) - 1;

        // `counter`: the last counter sent on this path whose number ends in `counter_lo`.
        let upper_flags = last_sent_counter & !NUMBER_MASK;
        let last_sent_num = last_sent_counter & NUMBER_MASK;
        let counter_lo = u64::from(self.counter_lo) & MASK_24;
        let mut number = (last_sent_num & !MASK_24) | counter_lo;
        if number > last_sent_num && number >= PERIOD_24 {
            number -= PERIOD_24;
        }
        let counter = upper_flags | number;

        // `packets`: nearest to `number - (number' - packets')`, or `number` when no `prev`.
        let expected_packets = match prev {
            Some(p) => {
                let prev_number = p.counter & NUMBER_MASK;
                let est = (number as i128) - ((prev_number as i128) - (p.packets as i128));
                if est < 0 { 0 } else { est as u64 }
            }
            None => number,
        };
        let packets = crate::crypto::reconstruct_truncated(
            u64::from(self.packets_lo) & MASK_24,
            expected_packets,
            24,
        );

        // `bytes`: nearest to previous report's `bytes`, or 0.
        let expected_bytes = prev.map_or(0, |p| p.bytes);
        let bytes =
            crate::crypto::reconstruct_truncated(u64::from(self.bytes_lo), expected_bytes, 32);

        // `held`: 24-bit unsigned value (`0x00FF_FFFF` = overflow).
        let held_us = self.held_lo & 0x00FF_FFFF;

        // `received-at`: nearest to peer clock now less `held`.
        let peer_now_est = if now_us == 0 {
            prev.map_or(0, |p| p.received_at_us.saturating_add(u64::from(p.held_us)))
        } else {
            now_us
        };
        let expected_rx = if held_us == SHORT_REPORT_HELD_OVERFLOW {
            peer_now_est
        } else {
            peer_now_est.saturating_sub(u64::from(held_us))
        };
        let received_at_us = crate::crypto::reconstruct_truncated(
            u64::from(self.received_at_lo) & MASK_24,
            expected_rx,
            24,
        );

        ReportField {
            path: self.path,
            counter,
            packets,
            bytes,
            received_at_us,
            held_us,
            came: self.came,
        }
    }
}

/// Validated `sizes` (`0x11`) declaration helper (`PROTOCOL.md` §5.4).
///
/// Senders avoid UDP payload sizes in `[low..=high]` (when non-zero) and any
/// size strictly greater than `largest` (when non-zero).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizesField {
    pub version: u16,
    pub low: u16,
    pub high: u16,
    pub largest: u16,
}

impl SizesField {
    /// Construct and validate a [`SizesField`] (`low <= high`; zeroes mean no range).
    pub fn new(version: u16, low: u16, high: u16, largest: u16) -> Result<Self, Error> {
        let field = Self {
            version,
            low,
            high,
            largest,
        };
        field.validate()?;
        Ok(field)
    }

    /// Validate that `low <= high` and the drop range is not half-zero (`low == 0 && high > 0`).
    pub fn validate(&self) -> Result<(), Error> {
        if self.low > self.high {
            return Err(Error::Malformed("sizes field has low > high"));
        }
        if self.low == 0 && self.high != 0 {
            return Err(Error::Malformed(
                "sizes field has low == 0 with non-zero high",
            ));
        }
        Ok(())
    }

    /// True if `udp_payload_len` falls inside the avoided `[low..=high]` drop
    /// range or exceeds `largest` (when non-zero).
    #[inline]
    pub const fn avoids(&self, udp_payload_len: u16) -> bool {
        let in_drop_window =
            self.low > 0 && udp_payload_len >= self.low && udp_payload_len <= self.high;
        let exceeds_largest = self.largest > 0 && udp_payload_len > self.largest;
        in_drop_window || exceeds_largest
    }

    /// Convert into an [`OuterField::Sizes`].
    #[inline]
    pub const fn to_outer_field(self) -> OuterField {
        OuterField::Sizes {
            version: self.version,
            low: self.low,
            high: self.high,
            largest: self.largest,
        }
    }

    /// Extract and validate a [`SizesField`] from an [`OuterField::Sizes`].
    pub fn from_outer_field(field: &OuterField) -> Result<Option<Self>, Error> {
        match *field {
            OuterField::Sizes {
                version,
                low,
                high,
                largest,
            } => Ok(Some(Self::new(version, low, high, largest)?)),
            _ => Ok(None),
        }
    }
}

impl From<SizesField> for OuterField {
    #[inline]
    fn from(value: SizesField) -> Self {
        value.to_outer_field()
    }
}

/// Trailing field carried behind a data packet's frame (§5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OuterField {
    /// `0x01`: full path report.
    Report(ReportField),
    /// `0x02`: acknowledged declaration `(tag, version)` pairs.
    Seen(Vec<(u8, u16)>),
    /// `0x05`: compact path report.
    ShortReport(ShortReportField),
    /// `0x10`: FEC repair parameters declaration.
    Repairs {
        version: u16,
        repairs: u16,
        loss: u16,
        flags: u8,
    },
    /// `0x11`: datagram size avoidance & MTU declaration.
    Sizes {
        version: u16,
        low: u16,
        high: u16,
        largest: u16,
    },
    /// `0x12`: client multi-path carry count declaration.
    Carry { version: u16, paths: u8 },
    /// `0x13`: server port list declaration.
    Ports { version: u16, ports: Vec<u16> },
    /// `0x16`: session migration proof declaration (§5.8).
    InPlaceOf { version: u16, packet: Vec<u8> },
    /// `0x17`: desired report interval declaration (microseconds).
    ReportsWanted { version: u16, interval_us: u32 },
    /// `0x1A`: per-flow packet caps declaration (§5.9).
    FlowsCarry {
        version: u16,
        entries: Vec<(u8, u16)>,
    },
    /// Any other field tag (passed over by length per §5.2).
    Unknown { tag: u8, value: Vec<u8> },
}

/// Complete plaintext of an outer Tsubasa data packet (§5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OuterPacket {
    pub frame: OuterFrame,
    pub report_requested: bool,
    pub fields: Vec<OuterField>,
}

impl OuterPacket {
    /// Create a simple packet with no trailing fields and `report_requested = false`.
    pub fn new(frame: OuterFrame) -> Self {
        Self {
            frame,
            report_requested: false,
            fields: Vec::new(),
        }
    }

    /// Build an unsolicited MTU discovery `PROBE` packet (`round = 0xFFFF_FFFF`),
    /// optionally setting bit 6 to request an immediate report (§5.4).
    pub fn mtu_probe_packet(size: u16, request_report: bool) -> Self {
        Self {
            frame: OuterFrame::mtu_probe(size),
            report_requested: request_report,
            fields: Vec::new(),
        }
    }

    /// Encode this outer packet into plaintext bytes, optionally zero-padding the
    /// frame section so the total plaintext length is at least `pad_to` bytes
    /// (ignored for unpadded short frames).
    pub fn encode(&self, pad_to: usize) -> Result<Vec<u8>, Error> {
        let mut type_byte = self.frame.frame_type() & FRAME_TYPE_MASK;
        if self.report_requested {
            type_byte |= FRAME_FLAG_REPORT_REQUESTED;
        }
        if !self.fields.is_empty() {
            type_byte |= FRAME_FLAG_HAS_FIELDS;
        }

        let mut out = Vec::with_capacity(pad_to.max(16));
        out.push(type_byte);

        match &self.frame {
            OuterFrame::None => {}
            OuterFrame::Data { seq, data } => {
                let len = u16::try_from(data.len())
                    .map_err(|_| Error::Malformed("DATA length exceeds u16"))?;
                out.extend_from_slice(&len.to_be_bytes());
                out.extend_from_slice(&seq.to_be_bytes());
                out.extend_from_slice(data);
            }
            OuterFrame::Frag {
                message,
                seq,
                offset,
                total,
                data,
            } => {
                let len = u16::try_from(data.len())
                    .map_err(|_| Error::Malformed("FRAG length exceeds u16"))?;
                out.extend_from_slice(&message.to_be_bytes());
                out.extend_from_slice(&seq.to_be_bytes());
                out.extend_from_slice(&offset.to_be_bytes());
                out.extend_from_slice(&total.to_be_bytes());
                out.extend_from_slice(&len.to_be_bytes());
                out.extend_from_slice(data);
            }
            OuterFrame::Keepalive(body) => match *body {
                KeepaliveBody::Empty => {}
                KeepaliveBody::Proof { new_session_id } => {
                    out.push(1);
                    out.extend_from_slice(&new_session_id.to_be_bytes());
                }
                KeepaliveBody::Farewell { anew } => {
                    out.push(2);
                    out.push(anew);
                }
            },
            OuterFrame::ProbeReq { round, entries } => {
                let n = u8::try_from(entries.len())
                    .map_err(|_| Error::Malformed("PROBEREQ entry count exceeds u8"))?;
                out.extend_from_slice(&round.to_be_bytes());
                out.push(n);
                for &(size, count) in entries {
                    out.extend_from_slice(&size.to_be_bytes());
                    out.push(count);
                }
            }
            OuterFrame::Probe { round, size } => {
                out.extend_from_slice(&round.to_be_bytes());
                out.extend_from_slice(&size.to_be_bytes());
            }
            OuterFrame::FecData {
                generation,
                index,
                inner,
            } => {
                out.extend_from_slice(&generation.to_be_bytes());
                out.extend_from_slice(&index.to_be_bytes());
                out.extend_from_slice(inner);
            }
            OuterFrame::FecRepair {
                generation,
                k,
                seed,
                coded,
            } => {
                let e = u16::try_from(coded.len())
                    .map_err(|_| Error::Malformed("FECREPAIR coded length exceeds u16"))?;
                out.extend_from_slice(&generation.to_be_bytes());
                out.extend_from_slice(&k.to_be_bytes());
                out.extend_from_slice(&e.to_be_bytes());
                out.extend_from_slice(&seed.to_be_bytes());
                out.extend_from_slice(coded);
            }
            OuterFrame::Nack { entries } => {
                let n = u8::try_from(entries.len())
                    .map_err(|_| Error::Malformed("NACK entry count exceeds u8"))?;
                out.push(n);
                for e in entries {
                    out.extend_from_slice(&e.generation.to_be_bytes());
                    out.extend_from_slice(&e.have.to_be_bytes());
                    out.push(e.try_count);
                }
            }
            OuterFrame::Kem {
                kind,
                n,
                index,
                seed,
                data,
            } => {
                let len = u8::try_from(data.len())
                    .map_err(|_| Error::Malformed("KEM piece length exceeds u8"))?;
                out.push(*kind);
                out.push(*n);
                out.push(*index);
                out.extend_from_slice(&seed.to_be_bytes());
                out.push(len);
                out.extend_from_slice(data);
            }
            OuterFrame::Stream { token, packet } => {
                let len = u16::try_from(packet.len())
                    .map_err(|_| Error::Malformed("STREAM length exceeds u16"))?;
                out.extend_from_slice(&len.to_be_bytes());
                out.extend_from_slice(&token.to_be_bytes());
                out.extend_from_slice(packet);
            }
            OuterFrame::ShortStream { token_lo, packet } => {
                out.push(*token_lo);
                out.extend_from_slice(packet);
            }
            OuterFrame::ShortData { seq_lo, data } => {
                push_u24(&mut out, *seq_lo);
                out.extend_from_slice(data);
            }
            OuterFrame::ShortFecData {
                generation_lo,
                index,
                inner,
            } => {
                out.extend_from_slice(&generation_lo.to_be_bytes());
                out.push(*index);
                out.extend_from_slice(inner);
            }
            OuterFrame::ShortFecRepair {
                generation_lo,
                k,
                which,
                coded,
            } => {
                if *k == 0 || *k > 256 {
                    return Err(Error::Malformed("short FECREPAIR k must be in 1..=256"));
                }
                out.extend_from_slice(&generation_lo.to_be_bytes());
                out.push((*k - 1) as u8);
                out.push(*which);
                out.extend_from_slice(coded);
            }
            OuterFrame::Source { n_lo, inner } => {
                push_u24(&mut out, *n_lo);
                out.extend_from_slice(inner);
            }
            OuterFrame::Repair {
                last_lo,
                how,
                coded,
            } => {
                out.extend_from_slice(&last_lo.to_be_bytes());
                out.extend_from_slice(&how.to_be_bytes());
                out.extend_from_slice(coded);
            }
            OuterFrame::Unknown { payload, .. } => {
                out.extend_from_slice(payload);
            }
        }

        let fields_bytes = if self.fields.is_empty() {
            Vec::new()
        } else {
            encode_outer_fields(&self.fields)?
        };
        let trailer_len = if fields_bytes.is_empty() {
            0
        } else {
            fields_bytes.len() + 2
        };

        if !self.frame.is_unpadded() && out.len() + trailer_len < pad_to {
            out.resize(pad_to - trailer_len, 0);
        }

        if !fields_bytes.is_empty() {
            let fields_len = u16::try_from(fields_bytes.len())
                .map_err(|_| Error::Malformed("trailing fields exceed u16"))?;
            out.extend_from_slice(&fields_bytes);
            out.extend_from_slice(&fields_len.to_be_bytes());
        }

        Ok(out)
    }

    /// Decode an outer data packet plaintext (§5).
    pub fn decode(buf: &[u8]) -> Result<Self, Error> {
        if buf.is_empty() {
            return Err(Error::Malformed("empty outer packet plaintext"));
        }
        let type_byte = buf[0];
        let frame_type = type_byte & FRAME_TYPE_MASK;
        let report_requested = type_byte & FRAME_FLAG_REPORT_REQUESTED != 0;
        let has_fields = type_byte & FRAME_FLAG_HAS_FIELDS != 0;

        let (frame_body, fields) = if has_fields {
            if buf.len() < 3 {
                return Err(Error::Malformed("missing trailing fields length"));
            }
            let fields_len =
                usize::from(u16::from_be_bytes([buf[buf.len() - 2], buf[buf.len() - 1]]));
            if 1 + fields_len + 2 > buf.len() {
                return Err(Error::Malformed("trailing fields length exceeds packet"));
            }
            let fields_start = buf.len() - 2 - fields_len;
            let parsed_fields = decode_outer_fields(&buf[fields_start..buf.len() - 2])?;
            (&buf[1..fields_start], parsed_fields)
        } else {
            (&buf[1..], Vec::new())
        };

        let frame = decode_outer_frame(frame_type, frame_body)?;
        Ok(Self {
            frame,
            report_requested,
            fields,
        })
    }
}

fn decode_outer_frame(frame_type: u8, body: &[u8]) -> Result<OuterFrame, Error> {
    match frame_type {
        FRAME_NONE => Ok(OuterFrame::None),
        FRAME_DATA => {
            if body.len() < 6 {
                return Err(Error::Malformed("truncated DATA frame"));
            }
            let len = usize::from(u16::from_be_bytes([body[0], body[1]]));
            let seq = u32::from_be_bytes([body[2], body[3], body[4], body[5]]);
            if body.len() < 6 + len {
                return Err(Error::Malformed("DATA payload truncated"));
            }
            Ok(OuterFrame::Data {
                seq,
                data: body[6..6 + len].to_vec(),
            })
        }
        FRAME_FRAG => {
            if body.len() < 12 {
                return Err(Error::Malformed("truncated FRAG frame"));
            }
            let message = u16::from_be_bytes([body[0], body[1]]);
            let seq = u32::from_be_bytes([body[2], body[3], body[4], body[5]]);
            let offset = u16::from_be_bytes([body[6], body[7]]);
            let total = u16::from_be_bytes([body[8], body[9]]);
            let len = usize::from(u16::from_be_bytes([body[10], body[11]]));
            if body.len() < 12 + len {
                return Err(Error::Malformed("FRAG payload truncated"));
            }
            Ok(OuterFrame::Frag {
                message,
                seq,
                offset,
                total,
                data: body[12..12 + len].to_vec(),
            })
        }
        FRAME_KEEPALIVE => {
            if body.is_empty() || body[0] == 0 {
                Ok(OuterFrame::Keepalive(KeepaliveBody::Empty))
            } else if body[0] == 1 && body.len() >= 5 {
                let new_session_id = u32::from_be_bytes([body[1], body[2], body[3], body[4]]);
                Ok(OuterFrame::Keepalive(KeepaliveBody::Proof {
                    new_session_id,
                }))
            } else if body[0] == 2 && body.len() >= 2 {
                Ok(OuterFrame::Keepalive(KeepaliveBody::Farewell {
                    anew: body[1],
                }))
            } else {
                Ok(OuterFrame::Keepalive(KeepaliveBody::Empty))
            }
        }
        FRAME_PROBEREQ => {
            if body.len() < 5 {
                return Err(Error::Malformed("truncated PROBEREQ frame"));
            }
            let round = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
            let n = usize::from(body[4]);
            if body.len() < 5 + n * 3 {
                return Err(Error::Malformed("truncated PROBEREQ entries"));
            }
            let mut entries = Vec::with_capacity(n);
            for chunk in body[5..5 + n * 3].as_chunks::<3>().0 {
                entries.push((u16::from_be_bytes([chunk[0], chunk[1]]), chunk[2]));
            }
            Ok(OuterFrame::ProbeReq { round, entries })
        }
        FRAME_PROBE => {
            if body.len() < 6 {
                return Err(Error::Malformed("truncated PROBE frame"));
            }
            let round = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
            let size = u16::from_be_bytes([body[4], body[5]]);
            Ok(OuterFrame::Probe { round, size })
        }
        FRAME_FECDATA => {
            if body.len() < 6 {
                return Err(Error::Malformed("truncated FECDATA frame"));
            }
            let generation = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
            let index = u16::from_be_bytes([body[4], body[5]]);
            Ok(OuterFrame::FecData {
                generation,
                index,
                inner: body[6..].to_vec(),
            })
        }
        FRAME_FECREPAIR => {
            if body.len() < 12 {
                return Err(Error::Malformed("truncated FECREPAIR frame"));
            }
            let generation = u32::from_be_bytes([body[0], body[1], body[2], body[3]]);
            let k = u16::from_be_bytes([body[4], body[5]]);
            let e = usize::from(u16::from_be_bytes([body[6], body[7]]));
            let seed = u32::from_be_bytes([body[8], body[9], body[10], body[11]]);
            if body.len() < 12 + e {
                return Err(Error::Malformed("truncated FECREPAIR coded bytes"));
            }
            Ok(OuterFrame::FecRepair {
                generation,
                k,
                seed,
                coded: body[12..12 + e].to_vec(),
            })
        }
        FRAME_NACK => {
            if body.is_empty() {
                return Err(Error::Malformed("truncated NACK frame"));
            }
            let n = usize::from(body[0]);
            if body.len() < 1 + n * 7 {
                return Err(Error::Malformed("truncated NACK entries"));
            }
            let mut entries = Vec::with_capacity(n);
            for chunk in body[1..1 + n * 7].as_chunks::<7>().0 {
                entries.push(NackEntry {
                    generation: u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]),
                    have: u16::from_be_bytes([chunk[4], chunk[5]]),
                    try_count: chunk[6],
                });
            }
            Ok(OuterFrame::Nack { entries })
        }
        FRAME_KEM => {
            if body.len() < 8 {
                return Err(Error::Malformed("truncated KEM frame"));
            }
            let kind = body[0];
            let n = body[1];
            let index = body[2];
            let seed = u32::from_be_bytes([body[3], body[4], body[5], body[6]]);
            let len = usize::from(body[7]);
            if body.len() < 8 + len {
                return Err(Error::Malformed("truncated KEM payload"));
            }
            Ok(OuterFrame::Kem {
                kind,
                n,
                index,
                seed,
                data: body[8..8 + len].to_vec(),
            })
        }
        FRAME_STREAM => {
            if body.len() < 6 {
                return Err(Error::Malformed("truncated STREAM frame"));
            }
            let len = usize::from(u16::from_be_bytes([body[0], body[1]]));
            let token = u32::from_be_bytes([body[2], body[3], body[4], body[5]]);
            if body.len() < 6 + len {
                return Err(Error::Malformed("truncated STREAM payload"));
            }
            Ok(OuterFrame::Stream {
                token,
                packet: body[6..6 + len].to_vec(),
            })
        }
        FRAME_SHORT_STREAM => {
            if body.is_empty() {
                return Err(Error::Malformed("truncated short STREAM frame"));
            }
            Ok(OuterFrame::ShortStream {
                token_lo: body[0],
                packet: body[1..].to_vec(),
            })
        }
        FRAME_SHORT_DATA => {
            if body.len() < 3 {
                return Err(Error::Malformed("truncated short DATA frame"));
            }
            Ok(OuterFrame::ShortData {
                seq_lo: read_u24(&body[..3]),
                data: body[3..].to_vec(),
            })
        }
        FRAME_SHORT_FECDATA => {
            if body.len() < 3 {
                return Err(Error::Malformed("truncated short FECDATA frame"));
            }
            Ok(OuterFrame::ShortFecData {
                generation_lo: u16::from_be_bytes([body[0], body[1]]),
                index: body[2],
                inner: body[3..].to_vec(),
            })
        }
        FRAME_SHORT_FECREPAIR => {
            if body.len() < 4 {
                return Err(Error::Malformed("truncated short FECREPAIR frame"));
            }
            Ok(OuterFrame::ShortFecRepair {
                generation_lo: u16::from_be_bytes([body[0], body[1]]),
                k: u16::from(body[2]) + 1,
                which: body[3],
                coded: body[4..].to_vec(),
            })
        }
        FRAME_SOURCE => {
            if body.len() < 3 {
                return Err(Error::Malformed("truncated SOURCE frame"));
            }
            Ok(OuterFrame::Source {
                n_lo: read_u24(&body[..3]),
                inner: body[3..].to_vec(),
            })
        }
        FRAME_REPAIR => {
            if body.len() < 4 {
                return Err(Error::Malformed("truncated REPAIR frame"));
            }
            Ok(OuterFrame::Repair {
                last_lo: u16::from_be_bytes([body[0], body[1]]),
                how: u16::from_be_bytes([body[2], body[3]]),
                coded: body[4..].to_vec(),
            })
        }
        other => Ok(OuterFrame::Unknown {
            frame_type: other,
            payload: body.to_vec(),
        }),
    }
}

fn encode_outer_fields(fields: &[OuterField]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    for field in fields {
        match field {
            OuterField::Report(r) => {
                let mut val = Vec::with_capacity(if r.came.is_some() { 53 } else { 37 });
                val.push(r.path);
                val.extend_from_slice(&r.counter.to_be_bytes());
                val.extend_from_slice(&r.packets.to_be_bytes());
                val.extend_from_slice(&r.bytes.to_be_bytes());
                val.extend_from_slice(&r.received_at_us.to_be_bytes());
                val.extend_from_slice(&r.held_us.to_be_bytes());
                if let Some(came) = r.came {
                    val.extend_from_slice(&came[0].to_be_bytes());
                    val.extend_from_slice(&came[1].to_be_bytes());
                }
                push_tlv(&mut out, FIELD_REPORT, &val)?;
            }
            OuterField::Seen(entries) => {
                let mut val = Vec::with_capacity(entries.len() * 3);
                for &(tag, ver) in entries {
                    val.push(tag);
                    val.extend_from_slice(&ver.to_be_bytes());
                }
                push_tlv(&mut out, FIELD_SEEN, &val)?;
            }
            OuterField::ShortReport(r) => {
                let mut val = Vec::with_capacity(if r.came.is_some() { 33 } else { 17 });
                val.push(r.path);
                push_u24(&mut val, r.counter_lo);
                push_u24(&mut val, r.packets_lo);
                val.extend_from_slice(&r.bytes_lo.to_be_bytes());
                push_u24(&mut val, r.received_at_lo);
                push_u24(&mut val, r.held_lo);
                if let Some(came) = r.came {
                    val.extend_from_slice(&came[0].to_be_bytes());
                    val.extend_from_slice(&came[1].to_be_bytes());
                }
                push_tlv(&mut out, FIELD_SHORT_REPORT, &val)?;
            }
            OuterField::Repairs {
                version,
                repairs,
                loss,
                flags,
            } => {
                let mut val = [0u8; 7];
                val[0..2].copy_from_slice(&version.to_be_bytes());
                val[2..4].copy_from_slice(&repairs.to_be_bytes());
                val[4..6].copy_from_slice(&loss.to_be_bytes());
                val[6] = *flags;
                push_tlv(&mut out, FIELD_REPAIRS, &val)?;
            }
            OuterField::Sizes {
                version,
                low,
                high,
                largest,
            } => {
                let mut val = [0u8; 8];
                val[0..2].copy_from_slice(&version.to_be_bytes());
                val[2..4].copy_from_slice(&low.to_be_bytes());
                val[4..6].copy_from_slice(&high.to_be_bytes());
                val[6..8].copy_from_slice(&largest.to_be_bytes());
                push_tlv(&mut out, FIELD_SIZES, &val)?;
            }
            OuterField::Carry { version, paths } => {
                let mut val = [0u8; 3];
                val[0..2].copy_from_slice(&version.to_be_bytes());
                val[2] = *paths;
                push_tlv(&mut out, FIELD_CARRY, &val)?;
            }
            OuterField::Ports { version, ports } => {
                let mut val = Vec::with_capacity(2 + ports.len() * 2);
                val.extend_from_slice(&version.to_be_bytes());
                for &port in ports {
                    val.extend_from_slice(&port.to_be_bytes());
                }
                push_tlv(&mut out, FIELD_PORTS, &val)?;
            }
            OuterField::InPlaceOf { version, packet } => {
                let mut val = Vec::with_capacity(2 + packet.len());
                val.extend_from_slice(&version.to_be_bytes());
                val.extend_from_slice(packet);
                push_tlv(&mut out, FIELD_IN_PLACE_OF, &val)?;
            }
            OuterField::ReportsWanted {
                version,
                interval_us,
            } => {
                let mut val = [0u8; 6];
                val[0..2].copy_from_slice(&version.to_be_bytes());
                val[2..6].copy_from_slice(&interval_us.to_be_bytes());
                push_tlv(&mut out, FIELD_REPORTS_WANTED, &val)?;
            }
            OuterField::FlowsCarry { version, entries } => {
                let mut val = Vec::with_capacity(2 + entries.len() * 3);
                val.extend_from_slice(&version.to_be_bytes());
                for &(path, packets) in entries {
                    val.push(path);
                    val.extend_from_slice(&packets.to_be_bytes());
                }
                push_tlv(&mut out, FIELD_FLOWS_CARRY, &val)?;
            }
            OuterField::Unknown { tag, value } => {
                push_tlv(&mut out, *tag, value)?;
            }
        }
    }
    Ok(out)
}

fn decode_outer_fields(mut buf: &[u8]) -> Result<Vec<OuterField>, Error> {
    let mut fields = Vec::new();
    while !buf.is_empty() {
        if buf.len() < 2 {
            return Err(Error::Malformed("truncated trailing field header"));
        }
        let tag = buf[0];
        let len = usize::from(buf[1]);
        buf = &buf[2..];
        if buf.len() < len {
            return Err(Error::Malformed("truncated trailing field value"));
        }
        let val = &buf[..len];
        buf = &buf[len..];

        let field = match tag {
            FIELD_REPORT => {
                if val.len() != 37 && val.len() != 53 {
                    return Err(Error::Malformed("invalid report field length"));
                }
                let came = if val.len() == 53 {
                    Some([
                        u64::from_be_bytes(val[37..45].try_into().expect("8 bytes")),
                        u64::from_be_bytes(val[45..53].try_into().expect("8 bytes")),
                    ])
                } else {
                    None
                };
                OuterField::Report(ReportField {
                    path: val[0],
                    counter: u64::from_be_bytes(val[1..9].try_into().expect("8 bytes")),
                    packets: u64::from_be_bytes(val[9..17].try_into().expect("8 bytes")),
                    bytes: u64::from_be_bytes(val[17..25].try_into().expect("8 bytes")),
                    received_at_us: u64::from_be_bytes(val[25..33].try_into().expect("8 bytes")),
                    held_us: u32::from_be_bytes(val[33..37].try_into().expect("4 bytes")),
                    came,
                })
            }
            FIELD_SEEN => {
                if !val.len().is_multiple_of(3) {
                    return Err(Error::Malformed("invalid seen field length"));
                }
                let entries = val
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| (c[0], u16::from_be_bytes([c[1], c[2]])))
                    .collect();
                OuterField::Seen(entries)
            }
            FIELD_SHORT_REPORT => {
                if val.len() != 17 && val.len() != 33 {
                    return Err(Error::Malformed("invalid short report field length"));
                }
                let came = if val.len() == 33 {
                    Some([
                        u64::from_be_bytes(val[17..25].try_into().expect("8 bytes")),
                        u64::from_be_bytes(val[25..33].try_into().expect("8 bytes")),
                    ])
                } else {
                    None
                };
                OuterField::ShortReport(ShortReportField {
                    path: val[0],
                    counter_lo: read_u24(&val[1..4]),
                    packets_lo: read_u24(&val[4..7]),
                    bytes_lo: u32::from_be_bytes(val[7..11].try_into().expect("4 bytes")),
                    received_at_lo: read_u24(&val[11..14]),
                    held_lo: read_u24(&val[14..17]),
                    came,
                })
            }
            FIELD_REPAIRS => {
                if val.len() != 7 {
                    return Err(Error::Malformed("invalid repairs field length"));
                }
                OuterField::Repairs {
                    version: u16::from_be_bytes([val[0], val[1]]),
                    repairs: u16::from_be_bytes([val[2], val[3]]),
                    loss: u16::from_be_bytes([val[4], val[5]]),
                    flags: val[6],
                }
            }
            FIELD_SIZES => {
                if val.len() != 8 {
                    return Err(Error::Malformed("invalid sizes field length"));
                }
                OuterField::Sizes {
                    version: u16::from_be_bytes([val[0], val[1]]),
                    low: u16::from_be_bytes([val[2], val[3]]),
                    high: u16::from_be_bytes([val[4], val[5]]),
                    largest: u16::from_be_bytes([val[6], val[7]]),
                }
            }
            FIELD_CARRY => {
                if val.len() != 3 {
                    return Err(Error::Malformed("invalid carry field length"));
                }
                OuterField::Carry {
                    version: u16::from_be_bytes([val[0], val[1]]),
                    paths: val[2],
                }
            }
            FIELD_PORTS => {
                if val.len() < 2 || !(val.len() - 2).is_multiple_of(2) {
                    return Err(Error::Malformed("invalid ports field length"));
                }
                let version = u16::from_be_bytes([val[0], val[1]]);
                let ports = val[2..]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_be_bytes(*c))
                    .collect();
                OuterField::Ports { version, ports }
            }
            FIELD_IN_PLACE_OF => {
                if val.len() < 2 {
                    return Err(Error::Malformed("invalid in-place-of field length"));
                }
                OuterField::InPlaceOf {
                    version: u16::from_be_bytes([val[0], val[1]]),
                    packet: val[2..].to_vec(),
                }
            }
            FIELD_REPORTS_WANTED => {
                if val.len() != 6 {
                    return Err(Error::Malformed("invalid reports-wanted field length"));
                }
                OuterField::ReportsWanted {
                    version: u16::from_be_bytes([val[0], val[1]]),
                    interval_us: u32::from_be_bytes([val[2], val[3], val[4], val[5]]),
                }
            }
            FIELD_FLOWS_CARRY => {
                if val.len() < 2 || !(val.len() - 2).is_multiple_of(3) {
                    return Err(Error::Malformed("invalid flows-carry field length"));
                }
                let version = u16::from_be_bytes([val[0], val[1]]);
                let entries = val[2..]
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| (c[0], u16::from_be_bytes([c[1], c[2]])))
                    .collect();
                OuterField::FlowsCarry { version, entries }
            }
            other => OuterField::Unknown {
                tag: other,
                value: val.to_vec(),
            },
        };
        fields.push(field);
    }
    Ok(fields)
}

// ---------------------------------------------------------------------------
// Stream datagram-in-DATA framing (§5.13)
// ---------------------------------------------------------------------------

/// Leading marker byte (`0x01`) for stream datagrams carried inside outer `DATA` (§5.13).
pub const STREAM_DATAGRAM_MARKER: u8 = 0x01;

/// Encode a stream datagram for carriage inside an outer `DATA`/`SHORT_DATA` frame (§5.13):
/// `0x01 | token u32 | stream_id uvarint | datagram`.
pub fn encode_stream_datagram_in_data(token: u32, stream_id: u64, datagram: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(1 + 4 + 10 + datagram.len());
    out.push(STREAM_DATAGRAM_MARKER);
    out.extend_from_slice(&token.to_be_bytes());
    encode_uvarint(stream_id, &mut out);
    out.extend_from_slice(datagram);
    out
}

/// Decode a §5.13 stream datagram from an outer `DATA`/`SHORT_DATA` payload.
pub fn decode_stream_datagram_in_data(data: &[u8]) -> Result<(u32, u64, &[u8]), Error> {
    if data.len() < 6 || data[0] != STREAM_DATAGRAM_MARKER {
        return Err(Error::Malformed("invalid stream datagram-in-DATA header"));
    }
    let token = u32::from_be_bytes([data[1], data[2], data[3], data[4]]);
    let (stream_id, consumed) = decode_uvarint(&data[5..])?;
    Ok((token, stream_id, &data[5 + consumed..]))
}

#[inline]
fn push_tlv(out: &mut Vec<u8>, tag: u8, value: &[u8]) -> Result<(), Error> {
    let len = u8::try_from(value.len())
        .map_err(|_| Error::Malformed("TLV field value exceeds 255 bytes"))?;
    out.push(tag);
    out.push(len);
    out.extend_from_slice(value);
    Ok(())
}

#[inline]
fn push_u24(out: &mut Vec<u8>, val: u32) {
    out.push((val >> 16) as u8);
    out.push((val >> 8) as u8);
    out.push(val as u8);
}

#[inline]
fn read_u24(b: &[u8]) -> u32 {
    (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caps::{CAP_PQ, CAP_SHORT, CAP_STREAM, WIRE_VERSION};

    #[test]
    fn hello_payload_round_trip_short_and_long_piece() {
        let init = HelloPayload {
            timestamp: 1_750_000_000,
            session_id: None,
            versions: vec![WIRE_VERSION, WIRE_VERSION],
            capabilities: CAP_PQ | CAP_SHORT | CAP_STREAM,
            path: Some((0x1234_5678, 2, true)),
            here: None,
            piece: Some(HelloPiece {
                total: 8,
                index: 3,
                data: vec![0xAB; 148],
            }),
            spare_ports: Vec::new(),
        };
        let encoded = init.encode(200).unwrap();
        assert_eq!(encoded.len(), 200);
        let decoded = HelloPayload::decode(&encoded, false, None).unwrap();
        assert_eq!(decoded, init);

        // Long piece (>255 bytes, e.g. 3-piece ML-KEM-768 EK -> 395 bytes each).
        let long_init = HelloPayload {
            timestamp: 1_750_000_001,
            session_id: None,
            versions: vec![WIRE_VERSION, WIRE_VERSION],
            capabilities: CAP_PQ | CAP_SHORT,
            path: None,
            here: None,
            piece: Some(HelloPiece {
                total: 3,
                index: 0,
                data: vec![0xCD; 395],
            }),
            spare_ports: Vec::new(),
        };
        let encoded_long = long_init.encode(460).unwrap();
        let decoded_long = HelloPayload::decode(&encoded_long, false, None).unwrap();
        assert_eq!(decoded_long, long_init);

        // Response with spare ports and `here`.
        let resp = HelloPayload {
            timestamp: 1_750_000_002,
            session_id: Some(0xdead_beef),
            versions: vec![WIRE_VERSION],
            capabilities: CAP_PQ | CAP_SHORT,
            path: None,
            here: Some(true),
            piece: None,
            spare_ports: vec![443, 8443, 9443],
        };
        let encoded_resp = resp.encode(84).unwrap();
        let decoded_resp = HelloPayload::decode(&encoded_resp, true, None).unwrap();
        assert_eq!(decoded_resp, resp);
    }

    #[test]
    fn outer_packet_frames_and_trailing_fields_round_trip() {
        let pkt = OuterPacket {
            frame: OuterFrame::Data {
                seq: 42,
                data: b"hello tsubasa".to_vec(),
            },
            report_requested: true,
            fields: vec![
                OuterField::Report(ReportField {
                    path: 1,
                    counter: 100,
                    packets: 99,
                    bytes: 12345,
                    received_at_us: 999_000,
                    held_us: 450,
                    came: Some([0xFFFF, 0x0001]),
                }),
                OuterField::Seen(vec![(FIELD_SIZES, 3), (FIELD_CARRY, 1)]),
                OuterField::ShortReport(ShortReportField {
                    path: 2,
                    counter_lo: 0x12_3456,
                    packets_lo: 0x01_0203,
                    bytes_lo: 0x89ab_cdef,
                    received_at_lo: 0x0a_bcde,
                    held_lo: 0x00_0100,
                    came: None,
                }),
                OuterField::Repairs {
                    version: 1,
                    repairs: 2,
                    loss: 500,
                    flags: 0x09,
                },
                OuterField::Sizes {
                    version: 2,
                    low: 500,
                    high: 600,
                    largest: 1400,
                },
                OuterField::Carry {
                    version: 3,
                    paths: 4,
                },
                OuterField::Ports {
                    version: 4,
                    ports: vec![443, 444],
                },
                OuterField::ReportsWanted {
                    version: 5,
                    interval_us: 250_000,
                },
                OuterField::FlowsCarry {
                    version: 6,
                    entries: vec![(0, 1000), (1, 500)],
                },
            ],
        };

        let encoded = pkt.encode(300).unwrap();
        assert!(encoded.len() >= 300);
        let decoded = OuterPacket::decode(&encoded).unwrap();
        assert_eq!(decoded, pkt);
    }

    #[test]
    fn outer_short_frames_and_keepalive_variants() {
        let cases = vec![
            OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Empty)),
            OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Farewell { anew: 1 })),
            OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Proof {
                new_session_id: 0x1122_3344,
            })),
            OuterPacket::new(OuterFrame::ShortStream {
                token_lo: 7,
                packet: vec![1, 2, 3, 4],
            }),
            OuterPacket::new(OuterFrame::ShortData {
                seq_lo: 0xab_cdef,
                data: b"payload".to_vec(),
            }),
            OuterPacket::new(OuterFrame::ShortFecData {
                generation_lo: 12,
                index: 3,
                inner: vec![0x14, 0, 0, 1, 9],
            }),
            OuterPacket::new(OuterFrame::ShortFecRepair {
                generation_lo: 12,
                k: 16,
                which: 2,
                coded: vec![0xaa; 20],
            }),
            OuterPacket::new(OuterFrame::Source {
                n_lo: 0x01_2345,
                inner: vec![0x14, 0, 0, 1],
            }),
            OuterPacket::new(OuterFrame::Repair {
                last_lo: 0x2345,
                how: 0x4201,
                coded: vec![0xbb; 16],
            }),
        ];
        for pkt in cases {
            let encoded = pkt.encode(0).unwrap();
            let decoded = OuterPacket::decode(&encoded).unwrap();
            assert_eq!(decoded, pkt);
        }
    }

    #[test]
    fn stream_datagram_in_data_round_trip() {
        let raw = encode_stream_datagram_in_data(0xdead_beef, 12345, b"udp-payload");
        let (tok, sid, body) = decode_stream_datagram_in_data(&raw).unwrap();
        assert_eq!(tok, 0xdead_beef);
        assert_eq!(sid, 12345);
        assert_eq!(body, b"udp-payload");
    }

    #[test]
    fn short_report_reconstruct_modular_wraparound() {
        // Path 3, phase 1, crossing 24-bit counter/packets/received_at and 32-bit bytes boundaries.
        let prev_counter = crate::crypto::pack_counter(true, 3, 0x00FF_FF00).unwrap();
        let prev = ReportField {
            path: 3,
            counter: prev_counter,
            packets: 0x00FF_FE80, // 128 packets lost before prev
            bytes: 0x0000_0001_FFFF_FC00,
            received_at_us: 0x0000_0002_00FF_F000,
            held_us: 500,
            came: None,
        };

        // Advance past 2^24 in counter, packets, and received_at_us, and past 2^32 in bytes.
        let next_counter = crate::crypto::pack_counter(true, 3, 0x0100_0120).unwrap();
        let expected = ReportField {
            path: 3,
            counter: next_counter,
            packets: 0x0100_0098, // 8 more lost out of 0x220 sent
            bytes: 0x0000_0002_0000_1400,
            received_at_us: 0x0000_0002_0100_2000,
            held_us: 1_200,
            came: Some([0xDEAD_BEEF, 0x0123_4567]),
        };

        let short = ShortReportField::from_report(&expected);
        assert!(!short.is_held_overflow());

        // Last sent counter is slightly ahead of the reported counter.
        let last_sent = crate::crypto::pack_counter(true, 3, 0x0100_0150).unwrap();
        let now_us = expected.received_at_us + u64::from(expected.held_us) + 15_000;
        let reconstructed = short.reconstruct(last_sent, Some(&prev), now_us);
        assert_eq!(reconstructed, expected);

        // Counter wraparound where last_sent already crossed 2^24 while report is just below it.
        let below_wrap = crate::crypto::pack_counter(true, 3, 0x00FF_FFF0).unwrap();
        let short_old = ShortReportField {
            path: 3,
            counter_lo: (below_wrap & 0x00FF_FFFF) as u32,
            packets_lo: 0x00FF_FF70,
            bytes_lo: 0xFFFF_FE00,
            received_at_lo: 0x00FF_F800,
            held_lo: SHORT_REPORT_HELD_OVERFLOW,
            came: None,
        };
        assert!(short_old.is_held_overflow());
        let rec_old = short_old.reconstruct(last_sent, Some(&prev), now_us);
        assert_eq!(rec_old.counter, below_wrap);
        assert_eq!(rec_old.held_us, SHORT_REPORT_HELD_OVERFLOW);

        // First report (`prev = None`) reconstructs cleanly from 0-based counters.
        let first_counter = crate::crypto::pack_counter(false, 0, 42).unwrap();
        let first_full = ReportField {
            path: 0,
            counter: first_counter,
            packets: 43,
            bytes: 54_321,
            received_at_us: 1_000_000,
            held_us: 250,
            came: None,
        };
        let first_short = ShortReportField::from_report(&first_full);
        let first_rec = first_short.reconstruct(first_counter + 2, None, 1_000_500);
        assert_eq!(first_rec, first_full);
    }

    #[test]
    fn probe_and_sizes_field_validation_and_round_trip() {
        let req = OuterPacket::new(OuterFrame::probe_req(7, vec![(600, 3), (1200, 2)]));
        let decoded_req = OuterPacket::decode(&req.encode(0).unwrap()).unwrap();
        assert_eq!(decoded_req, req);

        let unsolicited = OuterFrame::unsolicited_probe(900);
        assert!(unsolicited.is_unsolicited_probe());
        assert!(!unsolicited.is_mtu_probe());

        let mtu_pkt = OuterPacket::mtu_probe_packet(1350, true);
        assert!(mtu_pkt.frame.is_mtu_probe());
        assert!(mtu_pkt.report_requested);
        let decoded_mtu = OuterPacket::decode(&mtu_pkt.encode(1350).unwrap()).unwrap();
        assert_eq!(decoded_mtu, mtu_pkt);

        // SizesField validation
        assert!(SizesField::new(1, 700, 600, 1400).is_err());
        assert!(SizesField::new(1, 0, 600, 1400).is_err());

        let sizes = SizesField::new(4, 500, 650, 1380).unwrap();
        assert!(!sizes.avoids(499));
        assert!(sizes.avoids(500));
        assert!(sizes.avoids(650));
        assert!(!sizes.avoids(651));
        assert!(!sizes.avoids(1380));
        assert!(sizes.avoids(1381));

        let pkt = OuterPacket {
            frame: OuterFrame::None,
            report_requested: false,
            fields: vec![sizes.into()],
        };
        let decoded = OuterPacket::decode(&pkt.encode(0).unwrap()).unwrap();
        let extracted = SizesField::from_outer_field(&decoded.fields[0])
            .unwrap()
            .unwrap();
        assert_eq!(extracted, sizes);
    }
}
