//! Inner `-streams` packet & frame wire codec (aligned with `MetaCubeX/mihomo`
//! `Alpha` `transport/tsubasa/stream_wire.go` and Tsubasa v2 `v314.03`).

use crate::Error;
use crate::crypto::{MAX_PATHS, PACKET_NUMBER_LIMIT};
use crate::fec::{SYMBOL_LENGTH_SIZE, repair_seed};

// ---------------------------------------------------------------------------
// Frame & report type constants
// ---------------------------------------------------------------------------

pub const STREAM_REPORT: u8 = 0x00;
pub const STREAM_DATA: u8 = 0x01;
pub const STREAM_MAXDATA: u8 = 0x03;
pub const STREAM_RESET: u8 = 0x04;
pub const STREAM_OPEN: u8 = 0x05;
pub const STREAM_PING: u8 = 0x06;
pub const STREAM_REPAIR: u8 = 0x07;
pub const STREAM_ACK_FREQ: u8 = 0x09;
pub const STREAM_DATAGRAM: u8 = 0x0A;
pub const STREAM_MEMBER: u8 = 0x0B;
pub const STREAM_SEEN: u8 = 0x0C;
pub const STREAM_TALLY: u8 = 0x0D;
pub const STREAM_WINDOWS: u8 = 0x0E;
pub const STREAM_GONE: u8 = 0x0F;
pub const STREAM_BMEMBER: u8 = 0x10;
pub const STREAM_BREPAIR: u8 = 0x11;
pub const STREAM_AGAIN: u8 = 0x12;
pub const STREAM_WAYS: u8 = 0x13;
pub const STREAM_WREPAIR: u8 = 0x14;
pub const STREAM_COPY: u8 = 0x15;
/// Compact `LAST` stream data + member frame (`0x18..=0x1B`: bit 0 = FIN, bit 1 = brief).
pub const STREAM_LAST: u8 = 0x18;
/// Compact `LREPAIR` frame (`0x1C..=0x1F`: bit 0 = whole, bit 1 = brief).
pub const STREAM_LREPAIR: u8 = 0x1C;

/// `FIN` flag on `STREAM_DATA` flags byte and `STREAM_LAST` type byte.
pub const STREAM_FIN_FLAG: u8 = 0x01;
/// `WHOLE` flag on `STREAM_LREPAIR` type byte and low bit of `STREAM_BREPAIR` count.
pub const REPAIR_WHOLE_FLAG: u8 = 0x01;
/// `BRIEF` flag on `STREAM_LAST` and `STREAM_LREPAIR` type bytes.
pub const LAST_BRIEF_FLAG: u8 = 0x02;

/// Trailer size for `STREAM_LAST`: `index u8 | back u16`.
pub const LAST_TRAILER_SIZE: usize = 3;
/// Per-mille scale for `AGAIN` (`0x12`).
pub const STREAM_AGAIN_SCALE: u64 = 1000;

pub const MAX_STREAM_FRAMES: usize = 1024;
pub const MAX_STRIPE_SIZE: usize = 256;
pub const MAX_STRIPE_SPAN: u64 = 1024;
pub const MAX_REPORT_STRIPES: usize = 400;

// ---------------------------------------------------------------------------
// Unsigned LEB128 varint (Go `encoding/binary.Uvarint` compatible)
// ---------------------------------------------------------------------------

/// Encode a `u64` as unsigned LEB128.
#[inline]
pub fn encode_uvarint(mut v: u64, dst: &mut Vec<u8>) {
    while v >= 0x80 {
        dst.push((v as u8) | 0x80);
        v >>= 7;
    }
    dst.push(v as u8);
}

/// Encoded byte length of `v` as unsigned LEB128.
#[inline]
pub const fn uvarint_len(v: u64) -> usize {
    let bits = 64 - (v | 1).leading_zeros() as usize;
    bits.div_ceil(7)
}

/// Decode an unsigned LEB128 `u64`, returning `(value, bytes_consumed)`.
/// Rejects truncated or >64-bit overflowing encodings.
#[inline]
pub fn decode_uvarint(buf: &[u8]) -> Result<(u64, usize), Error> {
    let mut val = 0u64;
    let mut shift = 0u32;
    for (i, &b) in buf.iter().enumerate() {
        if i == 9 && b > 1 {
            return Err(Error::Malformed("uvarint overflow"));
        }
        val |= u64::from(b & 0x7F) << shift;
        if b < 0x80 {
            return Ok((val, i + 1));
        }
        shift += 7;
    }
    Err(Error::Malformed("truncated uvarint"))
}

// ---------------------------------------------------------------------------
// Report header types (`0x00 | len | report...`)
// ---------------------------------------------------------------------------

/// Per-stripe status inside a `TALLY` (`0x0D`) report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripeStatus {
    pub first: u64,
    pub packets: usize,
    pub repairs: usize,
    pub whole: bool,
}

/// Receiver `TALLY` (`0x0D`) report, optionally annotated with `AGAIN` (`0x12`)
/// and `WAYS` (`0x13`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamTally {
    pub largest: u64,
    pub settled: u64,
    pub next: u64,
    pub more: bool,
    pub stripes: Vec<StripeStatus>,
    /// Optional `AGAIN` (`0x12`) duplicate rate in per-mille (`0..=1000`).
    pub again_per_mille: Option<u64>,
    /// Optional `WAYS` (`0x13`) per-path progress watermarks.
    pub paths: Option<[u64; MAX_PATHS]>,
}

/// Optional `SEEN` (`0x0C`) bitmap report `(top, mask)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamSeen {
    pub top: u64,
    pub mask: u64,
}

/// Unnumbered report header carried at the front of a stream packet (`0x00 | n uv | report[n]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamReportHeader {
    pub tally: Option<StreamTally>,
    pub seen: Option<StreamSeen>,
    pub gone: bool,
    pub copied: bool,
}

// ---------------------------------------------------------------------------
// Numbered packet frames & stripe metadata
// ---------------------------------------------------------------------------

/// Stripe membership declared by `MEMBER (0x0B)`, `BMEMBER (0x10)`, or `LAST (0x18..=0x1B)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripeMembership {
    pub first: u64,
    pub index: usize,
    pub brief: bool,
}

/// Stripe repair payload carried by `REPAIR (0x07)`, `BREPAIR (0x11)`,
/// `WREPAIR (0x14)`, or `LREPAIR (0x1C..=0x1F)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamParity {
    pub first: u64,
    pub span: u64,
    pub count: usize,
    pub seed: u32,
    pub coded: Vec<u8>,
    pub whole: bool,
    pub brief: bool,
    /// When `Some(idx)`, encodes using compact `LREPAIR` (`0x1C..=0x1F`) with
    /// `seed = repair_seed(0, idx as u32)`.
    pub compact_index: Option<u16>,
}

/// Inner frame inside a numbered `-streams` packet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamFrame {
    /// `STREAM (0x01)` or `LAST (0x18..=0x1B)`.
    Stream {
        id: u64,
        offset: u64,
        fin: bool,
        data: Vec<u8>,
    },
    /// `MAXDATA (0x03)`: stream or connection (`id = 0`) flow-control credit.
    MaxData { id: u64, max: u64 },
    /// `RESET (0x04)`: reset stream with error code.
    Reset { id: u64, code: u8 },
    /// `OPEN (0x05)`: open stream to target address (`len u8 | target`).
    Open { id: u64, target: Vec<u8> },
    /// `PING (0x06)`: keepalive / probe inside numbered packet.
    Ping,
    /// `ACK_FREQ (0x09)`: `(seq, max_ack_delay, threshold)`.
    AckFreq {
        seq: u64,
        max_ack_delay: u64,
        threshold: u64,
    },
    /// `DATAGRAM (0x0A)`: unreliable datagram on a stream.
    Datagram { id: u64, data: Vec<u8> },
    /// `WINDOWS (0x0E)`: advertised window update.
    Windows { id: u64, window: u64 },
}

/// Decoded or encodable `-streams` packet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamPacket {
    pub report: Option<StreamReportHeader>,
    /// Packet number `pn` (`None` for report-only unnumbered packets).
    pub number: Option<u64>,
    /// Lowest unacknowledged packet number (`pn - below`).
    pub base: u64,
    pub frames: Vec<StreamFrame>,
    pub membership: Option<StripeMembership>,
    pub parity: Option<StreamParity>,
}

/// Return the raw stream packet body slice following any optional leading
/// `0x00 | rlen | report[rlen]` header (i.e. starting at `pn uv | below uv`).
///
/// This exact byte slice is what Tsubasa v2 stripe FEC encodes as a source symbol.
pub fn strip_report_prefix(buf: &[u8]) -> Result<&[u8], Error> {
    if buf.first() != Some(&STREAM_REPORT) {
        return Ok(buf);
    }
    let cur = &buf[1..];
    let (rlen, n) = decode_uvarint(cur)?;
    let rlen = usize::try_from(rlen).map_err(|_| Error::Malformed("report length overflow"))?;
    let cur = &cur[n..];
    if cur.len() < rlen {
        return Err(Error::Malformed("truncated stream report header"));
    }
    Ok(&cur[rlen..])
}

/// Prepend an encoded `0x00 | rlen | report[rlen]` header to an already-encoded
/// stream packet body.
pub fn prepend_report_header(report: &StreamReportHeader, body: &[u8]) -> Result<Vec<u8>, Error> {
    let mut rbuf = Vec::new();
    encode_report_body(report, &mut rbuf)?;
    let mut out = Vec::with_capacity(1 + 4 + rbuf.len() + body.len());
    out.push(STREAM_REPORT);
    encode_uvarint(rbuf.len() as u64, &mut out);
    out.extend_from_slice(&rbuf);
    out.extend_from_slice(body);
    Ok(out)
}

impl StreamPacket {
    /// Encode this stream packet to bytes.
    ///
    /// If `use_last` is true and the last frame is `StreamFrame::Stream` with
    /// `membership` set, encodes that trailing frame using compact `LAST (0x18..=0x1B)`.
    pub fn encode(&self, use_last: bool) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();

        if let Some(report) = &self.report {
            let mut rbuf = Vec::new();
            encode_report_body(report, &mut rbuf)?;
            out.push(STREAM_REPORT);
            encode_uvarint(rbuf.len() as u64, &mut out);
            out.extend_from_slice(&rbuf);
        }

        let Some(pn) = self.number else {
            if self.report.is_none() {
                return Err(Error::Malformed(
                    "stream packet has neither report nor number",
                ));
            }
            return Ok(out);
        };

        if pn == 0 || pn == u64::MAX || pn >= PACKET_NUMBER_LIMIT {
            return Err(Error::Malformed("invalid stream packet number"));
        }
        if self.base == 0 || self.base > pn {
            return Err(Error::Malformed("invalid stream packet base"));
        }
        let below = pn - self.base;
        encode_uvarint(pn, &mut out);
        encode_uvarint(below, &mut out);

        let can_use_last = use_last
            && self.parity.is_none()
            && self.membership.is_some()
            && matches!(self.frames.last(), Some(StreamFrame::Stream { .. }));

        let regular_count = if can_use_last {
            self.frames.len() - 1
        } else {
            self.frames.len()
        };

        for frame in &self.frames[..regular_count] {
            encode_stream_frame(frame, &mut out)?;
        }

        if can_use_last {
            let m = self.membership.expect("checked");
            if m.first == 0 || m.first > pn || pn - m.first >= MAX_STRIPE_SPAN {
                return Err(Error::Malformed("invalid LAST stripe back offset"));
            }
            let back = u16::try_from(pn - m.first)
                .map_err(|_| Error::Malformed("LAST back offset exceeds u16"))?;
            let idx = u8::try_from(m.index)
                .map_err(|_| Error::Malformed("LAST stripe index exceeds u8"))?;
            if let Some(StreamFrame::Stream {
                id,
                offset,
                fin,
                data,
            }) = self.frames.last()
            {
                let mut kind = STREAM_LAST;
                if *fin {
                    kind |= STREAM_FIN_FLAG;
                }
                if m.brief {
                    kind |= LAST_BRIEF_FLAG;
                }
                out.push(kind);
                encode_uvarint(*id, &mut out);
                encode_uvarint(*offset, &mut out);
                out.extend_from_slice(data);
                out.push(idx);
                out.extend_from_slice(&back.to_be_bytes());
            }
            return Ok(out);
        }

        if let Some(parity) = &self.parity {
            encode_stream_parity(pn, parity, &mut out)?;
        }

        if let Some(m) = &self.membership {
            if m.first == 0 || m.first > pn || pn - m.first >= MAX_STRIPE_SPAN {
                return Err(Error::Malformed("invalid stripe membership back offset"));
            }
            if m.index >= MAX_STRIPE_SIZE {
                return Err(Error::Malformed("stripe index exceeds limit"));
            }
            out.push(if m.brief {
                STREAM_BMEMBER
            } else {
                STREAM_MEMBER
            });
            encode_uvarint(m.index as u64, &mut out);
            encode_uvarint(pn - m.first, &mut out);
        }

        Ok(out)
    }

    /// Decode a `-streams` packet from bytes.
    ///
    /// Enforces the `v314.03` DoS guard rejecting `pn == u64::MAX`, `pn == 0`,
    /// `pn >= PACKET_NUMBER_LIMIT`, and `below >= pn`.
    pub fn decode(buf: &[u8]) -> Result<Self, Error> {
        if buf.is_empty() {
            return Err(Error::Malformed("empty stream packet"));
        }

        let mut cur = buf;
        let mut report = None;

        if cur[0] == STREAM_REPORT {
            cur = &cur[1..];
            let (rlen, n) = decode_uvarint(cur)?;
            cur = &cur[n..];
            let rlen =
                usize::try_from(rlen).map_err(|_| Error::Malformed("report length overflow"))?;
            if cur.len() < rlen {
                return Err(Error::Malformed("truncated stream report header"));
            }
            report = Some(decode_report_body(&cur[..rlen])?);
            cur = &cur[rlen..];
            if cur.is_empty() {
                return Ok(Self {
                    report,
                    number: None,
                    base: 0,
                    frames: Vec::new(),
                    membership: None,
                    parity: None,
                });
            }
        }

        let (pn, n1) = decode_uvarint(cur)?;
        cur = &cur[n1..];
        let (below, n2) = decode_uvarint(cur)?;
        cur = &cur[n2..];

        // v314.03 DoS guard: explicitly reject pn == u64::MAX as well as 0 or >= 2^56.
        if pn == u64::MAX || pn == 0 || pn >= PACKET_NUMBER_LIMIT || below >= pn || cur.is_empty() {
            return Err(Error::Malformed("invalid stream packet number or base"));
        }
        let base = pn - below;

        let mut frames = Vec::new();
        let mut membership: Option<StripeMembership> = None;
        let mut parity: Option<StreamParity> = None;

        while !cur.is_empty() {
            let kind = cur[0];
            cur = &cur[1..];

            match kind {
                STREAM_DATA => {
                    if cur.is_empty() {
                        return Err(Error::Malformed("truncated STREAM frame flags"));
                    }
                    let fin = cur[0] & STREAM_FIN_FLAG != 0;
                    cur = &cur[1..];
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (offset, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    let (dlen, c3) = decode_uvarint(cur)?;
                    cur = &cur[c3..];
                    let dlen = usize::try_from(dlen)
                        .map_err(|_| Error::Malformed("STREAM len overflow"))?;
                    if cur.len() < dlen {
                        return Err(Error::Malformed("truncated STREAM data"));
                    }
                    let data = cur[..dlen].to_vec();
                    cur = &cur[dlen..];
                    push_frame(
                        &mut frames,
                        StreamFrame::Stream {
                            id,
                            offset,
                            fin,
                            data,
                        },
                    )?;
                }
                STREAM_MAXDATA => {
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (max, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    push_frame(&mut frames, StreamFrame::MaxData { id, max })?;
                }
                STREAM_WINDOWS => {
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (window, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    push_frame(&mut frames, StreamFrame::Windows { id, window })?;
                }
                STREAM_RESET => {
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    if cur.is_empty() {
                        return Err(Error::Malformed("truncated RESET code"));
                    }
                    let code = cur[0];
                    cur = &cur[1..];
                    push_frame(&mut frames, StreamFrame::Reset { id, code })?;
                }
                STREAM_OPEN => {
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    if cur.is_empty() {
                        return Err(Error::Malformed("truncated OPEN length"));
                    }
                    let len = usize::from(cur[0]);
                    cur = &cur[1..];
                    if cur.len() < len {
                        return Err(Error::Malformed("truncated OPEN target"));
                    }
                    let target = cur[..len].to_vec();
                    cur = &cur[len..];
                    push_frame(&mut frames, StreamFrame::Open { id, target })?;
                }
                STREAM_DATAGRAM => {
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (dlen, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    let dlen = usize::try_from(dlen)
                        .map_err(|_| Error::Malformed("DATAGRAM len overflow"))?;
                    if cur.len() < dlen {
                        return Err(Error::Malformed("truncated DATAGRAM payload"));
                    }
                    let data = cur[..dlen].to_vec();
                    cur = &cur[dlen..];
                    push_frame(&mut frames, StreamFrame::Datagram { id, data })?;
                }
                STREAM_PING => {
                    push_frame(&mut frames, StreamFrame::Ping)?;
                }
                STREAM_ACK_FREQ => {
                    let (seq, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (max_ack_delay, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    let (threshold, c3) = decode_uvarint(cur)?;
                    cur = &cur[c3..];
                    push_frame(
                        &mut frames,
                        StreamFrame::AckFreq {
                            seq,
                            max_ack_delay,
                            threshold,
                        },
                    )?;
                }
                STREAM_MEMBER | STREAM_BMEMBER => {
                    let brief = kind == STREAM_BMEMBER;
                    let (index, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (back, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    if index >= MAX_STRIPE_SIZE as u64
                        || back >= MAX_STRIPE_SPAN
                        || back >= pn
                        || !cur.is_empty()
                    {
                        return Err(Error::Malformed("invalid MEMBER frame"));
                    }
                    membership = Some(StripeMembership {
                        first: pn - back,
                        index: index as usize,
                        brief,
                    });
                }
                k if (STREAM_LAST..=STREAM_LAST + 3).contains(&k) => {
                    let fin = k & STREAM_FIN_FLAG != 0;
                    let brief = k & LAST_BRIEF_FLAG != 0;
                    let (id, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (offset, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    if cur.len() < LAST_TRAILER_SIZE {
                        return Err(Error::Malformed("truncated LAST trailer"));
                    }
                    let split = cur.len() - LAST_TRAILER_SIZE;
                    let data = cur[..split].to_vec();
                    let trailer = &cur[split..];
                    let index = usize::from(trailer[0]);
                    let back = u64::from(u16::from_be_bytes([trailer[1], trailer[2]]));
                    if back >= pn || back >= MAX_STRIPE_SPAN {
                        return Err(Error::Malformed("invalid LAST back offset"));
                    }
                    cur = &[];
                    membership = Some(StripeMembership {
                        first: pn - back,
                        index,
                        brief,
                    });
                    push_frame(
                        &mut frames,
                        StreamFrame::Stream {
                            id,
                            offset,
                            fin,
                            data,
                        },
                    )?;
                }
                STREAM_REPAIR | STREAM_BREPAIR | STREAM_WREPAIR => {
                    if parity.is_some() {
                        return Err(Error::Malformed("duplicate stream repair frame"));
                    }
                    let (first, c1) = decode_uvarint(cur)?;
                    cur = &cur[c1..];
                    let (span, c2) = decode_uvarint(cur)?;
                    cur = &cur[c2..];
                    let (raw_count, c3) = decode_uvarint(cur)?;
                    cur = &cur[c3..];
                    let (whole, brief, count) = match kind {
                        STREAM_BREPAIR => (
                            raw_count & u64::from(REPAIR_WHOLE_FLAG) != 0,
                            true,
                            raw_count >> 1,
                        ),
                        STREAM_WREPAIR => (true, false, raw_count),
                        _ => (false, false, raw_count),
                    };
                    if count == 0 || count > MAX_STRIPE_SIZE as u64 || cur.len() < 4 {
                        return Err(Error::Malformed("invalid REPAIR count or truncated seed"));
                    }
                    let seed = u32::from_be_bytes(cur[..4].try_into().expect("4 bytes"));
                    cur = &cur[4..];
                    let (dlen, c4) = decode_uvarint(cur)?;
                    cur = &cur[c4..];
                    let dlen = usize::try_from(dlen)
                        .map_err(|_| Error::Malformed("REPAIR len overflow"))?;
                    if cur.len() < dlen {
                        return Err(Error::Malformed("truncated REPAIR coded payload"));
                    }
                    let coded = cur[..dlen].to_vec();
                    cur = &cur[dlen..];
                    validate_parity(pn, first, span, count as usize, &coded)?;
                    parity = Some(StreamParity {
                        first,
                        span,
                        count: count as usize,
                        seed,
                        coded,
                        whole,
                        brief,
                        compact_index: None,
                    });
                }
                k if (STREAM_LREPAIR..=STREAM_LREPAIR + 3).contains(&k) => {
                    if parity.is_some() {
                        return Err(Error::Malformed("duplicate stream LREPAIR frame"));
                    }
                    // Header: back u24 | span u16 | (count - 1) u8 | index u16 | coded[..]
                    if cur.len() < 8 {
                        return Err(Error::Malformed("truncated LREPAIR header"));
                    }
                    let whole = k & REPAIR_WHOLE_FLAG != 0;
                    let brief = k & LAST_BRIEF_FLAG != 0;
                    let back =
                        (u64::from(cur[0]) << 16) | (u64::from(cur[1]) << 8) | u64::from(cur[2]);
                    if back >= pn {
                        return Err(Error::Malformed(
                            "LREPAIR back offset exceeds packet number",
                        ));
                    }
                    let first = pn - back;
                    let span = u64::from(u16::from_be_bytes([cur[3], cur[4]]));
                    let count = usize::from(cur[5]) + 1;
                    let compact_idx = u16::from_be_bytes([cur[6], cur[7]]);
                    let seed = repair_seed(0, u32::from(compact_idx));
                    let coded = cur[8..].to_vec();
                    cur = &[];
                    validate_parity(pn, first, span, count, &coded)?;
                    parity = Some(StreamParity {
                        first,
                        span,
                        count,
                        seed,
                        coded,
                        whole,
                        brief,
                        compact_index: Some(compact_idx),
                    });
                }
                _ => return Err(Error::Malformed("unknown stream frame type")),
            }
        }

        if let Some(m) = membership
            && (m.first < base || (m.index as u64) > pn - m.first)
        {
            return Err(Error::Malformed("stripe membership out of packet bounds"));
        }

        Ok(Self {
            report,
            number: Some(pn),
            base,
            frames,
            membership,
            parity,
        })
    }
}

fn push_frame(frames: &mut Vec<StreamFrame>, frame: StreamFrame) -> Result<(), Error> {
    if frames.len() >= MAX_STREAM_FRAMES {
        return Err(Error::Malformed("stream frame count exceeds limit"));
    }
    frames.push(frame);
    Ok(())
}

fn validate_parity(
    pn: u64,
    first: u64,
    span: u64,
    count: usize,
    coded: &[u8],
) -> Result<(), Error> {
    if count < 1
        || first == 0
        || first > pn
        || span >= MAX_STRIPE_SPAN
        || first.saturating_add(span) >= pn
        || (count as u64) > span + 1
        || coded.len() < SYMBOL_LENGTH_SIZE
    {
        return Err(Error::Malformed("invalid stream parity bounds"));
    }
    Ok(())
}

fn encode_stream_frame(frame: &StreamFrame, out: &mut Vec<u8>) -> Result<(), Error> {
    match frame {
        StreamFrame::Stream {
            id,
            offset,
            fin,
            data,
        } => {
            out.push(STREAM_DATA);
            out.push(if *fin { STREAM_FIN_FLAG } else { 0 });
            encode_uvarint(*id, out);
            encode_uvarint(*offset, out);
            encode_uvarint(data.len() as u64, out);
            out.extend_from_slice(data);
        }
        StreamFrame::MaxData { id, max } => {
            out.push(STREAM_MAXDATA);
            encode_uvarint(*id, out);
            encode_uvarint(*max, out);
        }
        StreamFrame::Reset { id, code } => {
            out.push(STREAM_RESET);
            encode_uvarint(*id, out);
            out.push(*code);
        }
        StreamFrame::Open { id, target } => {
            let len = u8::try_from(target.len())
                .map_err(|_| Error::Malformed("OPEN target exceeds 255 bytes"))?;
            out.push(STREAM_OPEN);
            encode_uvarint(*id, out);
            out.push(len);
            out.extend_from_slice(target);
        }
        StreamFrame::Ping => {
            out.push(STREAM_PING);
        }
        StreamFrame::AckFreq {
            seq,
            max_ack_delay,
            threshold,
        } => {
            out.push(STREAM_ACK_FREQ);
            encode_uvarint(*seq, out);
            encode_uvarint(*max_ack_delay, out);
            encode_uvarint(*threshold, out);
        }
        StreamFrame::Datagram { id, data } => {
            out.push(STREAM_DATAGRAM);
            encode_uvarint(*id, out);
            encode_uvarint(data.len() as u64, out);
            out.extend_from_slice(data);
        }
        StreamFrame::Windows { id, window } => {
            out.push(STREAM_WINDOWS);
            encode_uvarint(*id, out);
            encode_uvarint(*window, out);
        }
    }
    Ok(())
}

fn encode_stream_parity(pn: u64, p: &StreamParity, out: &mut Vec<u8>) -> Result<(), Error> {
    validate_parity(pn, p.first, p.span, p.count, &p.coded)?;
    if let Some(idx) = p.compact_index {
        let back = pn - p.first;
        if back > 0x00FF_FFFF || p.span > u64::from(u16::MAX) || p.count > 256 {
            return Err(Error::Malformed("LREPAIR field out of range"));
        }
        let mut kind = STREAM_LREPAIR;
        if p.whole {
            kind |= REPAIR_WHOLE_FLAG;
        }
        if p.brief {
            kind |= LAST_BRIEF_FLAG;
        }
        out.push(kind);
        out.push((back >> 16) as u8);
        out.push((back >> 8) as u8);
        out.push(back as u8);
        out.extend_from_slice(&(p.span as u16).to_be_bytes());
        out.push((p.count - 1) as u8);
        out.extend_from_slice(&idx.to_be_bytes());
        out.extend_from_slice(&p.coded);
        return Ok(());
    }

    if p.brief {
        out.push(STREAM_BREPAIR);
        encode_uvarint(p.first, out);
        encode_uvarint(p.span, out);
        let packed = ((p.count as u64) << 1) | u64::from(p.whole);
        encode_uvarint(packed, out);
    } else if p.whole {
        out.push(STREAM_WREPAIR);
        encode_uvarint(p.first, out);
        encode_uvarint(p.span, out);
        encode_uvarint(p.count as u64, out);
    } else {
        out.push(STREAM_REPAIR);
        encode_uvarint(p.first, out);
        encode_uvarint(p.span, out);
        encode_uvarint(p.count as u64, out);
    }
    out.extend_from_slice(&p.seed.to_be_bytes());
    encode_uvarint(p.coded.len() as u64, out);
    out.extend_from_slice(&p.coded);
    Ok(())
}

fn encode_report_body(report: &StreamReportHeader, out: &mut Vec<u8>) -> Result<(), Error> {
    if let Some(tally) = &report.tally {
        if tally.largest >= PACKET_NUMBER_LIMIT
            || tally.settled > tally.largest + 1
            || tally.next > tally.largest + 1
            || tally.stripes.len() > MAX_REPORT_STRIPES
        {
            return Err(Error::Malformed("invalid TALLY values"));
        }
        out.push(STREAM_TALLY);
        encode_uvarint(tally.largest, out);
        encode_uvarint(tally.largest + 1 - tally.settled, out);
        encode_uvarint(tally.largest + 1 - tally.next, out);
        let flags = ((tally.stripes.len() as u64) << 1) | u64::from(tally.more);
        encode_uvarint(flags, out);

        let mut prev_first = 0u64;
        for (i, s) in tally.stripes.iter().enumerate() {
            if s.first == 0 || s.first > tally.largest {
                return Err(Error::Malformed("invalid TALLY stripe first"));
            }
            if i == 0 {
                encode_uvarint(tally.largest - s.first, out);
            } else {
                if s.first <= prev_first {
                    return Err(Error::Malformed("TALLY stripes must be strictly ascending"));
                }
                encode_uvarint(s.first - prev_first, out);
            }
            prev_first = s.first;
            if s.whole {
                encode_uvarint(0, out);
            } else {
                encode_uvarint((s.packets as u64) + 1, out);
                encode_uvarint(s.repairs as u64, out);
            }
        }

        if let Some(again) = tally.again_per_mille {
            out.push(STREAM_AGAIN);
            encode_uvarint(again.min(STREAM_AGAIN_SCALE), out);
        }

        if let Some(paths) = &tally.paths {
            let active: Vec<(u8, u64)> = paths
                .iter()
                .enumerate()
                .filter_map(|(id, &val)| (val > 0).then_some((id as u8, val)))
                .collect();
            if !active.is_empty() {
                out.push(STREAM_WAYS);
                encode_uvarint(active.len() as u64, out);
                for (id, val) in active {
                    if val > tally.largest + 1 {
                        return Err(Error::Malformed("WAYS path watermark exceeds largest + 1"));
                    }
                    out.push(id);
                    encode_uvarint(tally.largest + 1 - val, out);
                }
            }
        }
    }

    if let Some(seen) = report.seen {
        out.push(STREAM_SEEN);
        encode_uvarint(seen.top, out);
        encode_uvarint(seen.mask, out);
    }

    if report.gone {
        out.push(STREAM_GONE);
    }
    if report.copied {
        out.push(STREAM_COPY);
    }
    Ok(())
}

fn decode_report_body(mut cur: &[u8]) -> Result<StreamReportHeader, Error> {
    let mut header = StreamReportHeader::default();
    while !cur.is_empty() {
        let tag = cur[0];
        cur = &cur[1..];
        match tag {
            STREAM_TALLY => {
                let (top, c1) = decode_uvarint(cur)?;
                cur = &cur[c1..];
                let (late, c2) = decode_uvarint(cur)?;
                cur = &cur[c2..];
                let (gap, c3) = decode_uvarint(cur)?;
                cur = &cur[c3..];
                let (flags, c4) = decode_uvarint(cur)?;
                cur = &cur[c4..];
                let n = flags >> 1;
                if top == u64::MAX
                    || top >= PACKET_NUMBER_LIMIT
                    || late > top + 1
                    || gap > top + 1
                    || n > MAX_REPORT_STRIPES as u64
                    || n > (cur.len() / 2) as u64
                {
                    return Err(Error::Malformed("invalid TALLY header"));
                }
                let mut stripes: Vec<StripeStatus> = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let (delta, cd) = decode_uvarint(cur)?;
                    cur = &cur[cd..];
                    let first = if i == 0 {
                        top.checked_sub(delta)
                            .ok_or(Error::Malformed("TALLY first stripe delta underflow"))?
                    } else {
                        let prev = stripes[i as usize - 1].first;
                        if delta == 0 || delta > top - prev {
                            return Err(Error::Malformed("TALLY stripe delta out of order"));
                        }
                        prev + delta
                    };
                    if first == 0 || first > top {
                        return Err(Error::Malformed("TALLY stripe first out of range"));
                    }
                    let (held, ch) = decode_uvarint(cur)?;
                    cur = &cur[ch..];
                    let status = if held == 0 {
                        StripeStatus {
                            first,
                            packets: 0,
                            repairs: 0,
                            whole: true,
                        }
                    } else {
                        let (repairs, cr) = decode_uvarint(cur)?;
                        cur = &cur[cr..];
                        if held > MAX_STRIPE_SIZE as u64 + 1 || repairs > MAX_STRIPE_SIZE as u64 * 4
                        {
                            return Err(Error::Malformed("TALLY stripe counts out of range"));
                        }
                        StripeStatus {
                            first,
                            packets: (held - 1) as usize,
                            repairs: repairs as usize,
                            whole: false,
                        }
                    };
                    stripes.push(status);
                }
                header.tally = Some(StreamTally {
                    largest: top,
                    settled: top + 1 - late,
                    next: top + 1 - gap,
                    more: flags & 1 != 0,
                    stripes,
                    again_per_mille: None,
                    paths: None,
                });
            }
            STREAM_SEEN => {
                let (top, c1) = decode_uvarint(cur)?;
                cur = &cur[c1..];
                let (mask, c2) = decode_uvarint(cur)?;
                cur = &cur[c2..];
                if top == u64::MAX || top >= PACKET_NUMBER_LIMIT {
                    return Err(Error::Malformed("invalid SEEN top"));
                }
                header.seen = Some(StreamSeen { top, mask });
            }
            STREAM_GONE => {
                header.gone = true;
            }
            STREAM_AGAIN => {
                let (v, c) = decode_uvarint(cur)?;
                cur = &cur[c..];
                if let Some(tally) = header.tally.as_mut() {
                    tally.again_per_mille = Some(v.min(STREAM_AGAIN_SCALE));
                }
            }
            STREAM_WAYS => {
                let (n, c) = decode_uvarint(cur)?;
                cur = &cur[c..];
                let Some(tally) = header.tally.as_mut() else {
                    return Err(Error::Malformed("WAYS without preceding TALLY"));
                };
                if n > MAX_PATHS as u64 {
                    return Err(Error::Malformed("WAYS path count exceeds MAX_PATHS"));
                }
                let mut paths = [0u64; MAX_PATHS];
                for _ in 0..n {
                    if cur.is_empty() {
                        return Err(Error::Malformed("truncated WAYS entry"));
                    }
                    let id = usize::from(cur[0]);
                    cur = &cur[1..];
                    let (delta, cd) = decode_uvarint(cur)?;
                    cur = &cur[cd..];
                    if id >= MAX_PATHS || delta > tally.largest + 1 {
                        return Err(Error::Malformed("invalid WAYS path id or delta"));
                    }
                    paths[id] = tally.largest + 1 - delta;
                }
                tally.paths = Some(paths);
            }
            STREAM_COPY => {
                header.copied = true;
            }
            _ => return Err(Error::Malformed("unknown stream report tag")),
        }
    }
    Ok(header)
}

// ---------------------------------------------------------------------------
// Stream datagram fragmentation header (PROTOCOL.md §10)
// ---------------------------------------------------------------------------

/// Datagram framing on a UDP stream: `0` for a whole datagram, or
/// `id (1..=255) | index (0..count) | count (1..=255)` for a fragment piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatagramFragment<'a> {
    Whole(&'a [u8]),
    Piece {
        id: u8,
        index: u8,
        count: u8,
        data: &'a [u8],
    },
}

/// Encode a stream datagram fragmentation header + payload.
pub fn encode_datagram_fragment(frag: &DatagramFragment<'_>) -> Result<Vec<u8>, Error> {
    match *frag {
        DatagramFragment::Whole(data) => {
            let mut out = Vec::with_capacity(1 + data.len());
            out.push(0);
            out.extend_from_slice(data);
            Ok(out)
        }
        DatagramFragment::Piece {
            id,
            index,
            count,
            data,
        } => {
            if id == 0 || count == 0 || index >= count {
                return Err(Error::Malformed("invalid datagram fragment header"));
            }
            let mut out = Vec::with_capacity(3 + data.len());
            out.push(id);
            out.push(index);
            out.push(count);
            out.extend_from_slice(data);
            Ok(out)
        }
    }
}

/// Decode a stream datagram fragmentation header + payload.
pub fn decode_datagram_fragment(buf: &[u8]) -> Result<DatagramFragment<'_>, Error> {
    if buf.is_empty() {
        return Err(Error::Malformed("empty datagram fragment"));
    }
    if buf[0] == 0 {
        return Ok(DatagramFragment::Whole(&buf[1..]));
    }
    if buf.len() < 3 {
        return Err(Error::Malformed("truncated datagram piece header"));
    }
    let id = buf[0];
    let index = buf[1];
    let count = buf[2];
    if count == 0 || index >= count {
        return Err(Error::Malformed("invalid datagram piece index/count"));
    }
    Ok(DatagramFragment::Piece {
        id,
        index,
        count,
        data: &buf[3..],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_pn_u64_max_dos() {
        // Construct a packet with pn = u64::MAX, below = 0, followed by PING.
        let mut raw = Vec::new();
        encode_uvarint(u64::MAX, &mut raw);
        encode_uvarint(0, &mut raw);
        raw.push(STREAM_PING);
        assert!(StreamPacket::decode(&raw).is_err());

        // Also reject pn == PACKET_NUMBER_LIMIT.
        let mut raw2 = Vec::new();
        encode_uvarint(PACKET_NUMBER_LIMIT, &mut raw2);
        encode_uvarint(0, &mut raw2);
        raw2.push(STREAM_PING);
        assert!(StreamPacket::decode(&raw2).is_err());
    }

    #[test]
    fn stream_packet_round_trip_with_report_and_frames() {
        let mut paths = [0u64; MAX_PATHS];
        paths[0] = 50;
        paths[2] = 48;

        let pkt = StreamPacket {
            report: Some(StreamReportHeader {
                tally: Some(StreamTally {
                    largest: 50,
                    settled: 45,
                    next: 49,
                    more: true,
                    stripes: vec![
                        StripeStatus {
                            first: 46,
                            packets: 3,
                            repairs: 1,
                            whole: false,
                        },
                        StripeStatus {
                            first: 50,
                            packets: 0,
                            repairs: 0,
                            whole: true,
                        },
                    ],
                    again_per_mille: Some(25),
                    paths: Some(paths),
                }),
                seen: Some(StreamSeen {
                    top: 50,
                    mask: 0x0F0F,
                }),
                gone: false,
                copied: true,
            }),
            number: Some(55),
            base: 50,
            frames: vec![
                StreamFrame::Open {
                    id: 1,
                    target: b"example.com:443".to_vec(),
                },
                StreamFrame::MaxData { id: 0, max: 65536 },
                StreamFrame::Windows {
                    id: 1,
                    window: 32768,
                },
                StreamFrame::AckFreq {
                    seq: 2,
                    max_ack_delay: 25,
                    threshold: 4,
                },
                StreamFrame::Datagram {
                    id: 3,
                    data: b"dgram".to_vec(),
                },
                StreamFrame::Reset { id: 9, code: 5 },
                StreamFrame::Ping,
                StreamFrame::Stream {
                    id: 1,
                    offset: 0,
                    fin: true,
                    data: b"GET / HTTP/1.1\r\n\r\n".to_vec(),
                },
            ],
            membership: Some(StripeMembership {
                first: 52,
                index: 3,
                brief: true,
            }),
            parity: None,
        };

        // Standard encoding (BMEMBER).
        let encoded = pkt.encode(false).unwrap();
        let decoded = StreamPacket::decode(&encoded).unwrap();
        assert_eq!(decoded, pkt);

        // Compact LAST encoding.
        let encoded_last = pkt.encode(true).unwrap();
        assert!(encoded_last.len() < encoded.len());
        let decoded_last = StreamPacket::decode(&encoded_last).unwrap();
        assert_eq!(decoded_last, pkt);
    }

    #[test]
    fn stream_parity_variants_round_trip() {
        for (whole, brief, compact_index) in [
            (false, false, None),
            (true, false, None),
            (false, true, None),
            (true, true, None),
            (false, false, Some(0)),
            (true, true, Some(7)),
        ] {
            let seed = compact_index.map_or(0x1234_5678, |idx| repair_seed(0, u32::from(idx)));
            let pkt = StreamPacket {
                report: None,
                number: Some(120),
                base: 100,
                frames: Vec::new(),
                membership: None,
                parity: Some(StreamParity {
                    first: 105,
                    span: 10,
                    count: 8,
                    seed,
                    coded: vec![0x55; 64],
                    whole,
                    brief,
                    compact_index,
                }),
            };
            let encoded = pkt.encode(false).unwrap();
            let decoded = StreamPacket::decode(&encoded).unwrap();
            assert_eq!(decoded, pkt);
        }
    }

    #[test]
    fn datagram_fragment_round_trip() {
        let whole = encode_datagram_fragment(&DatagramFragment::Whole(b"hello")).unwrap();
        assert_eq!(
            decode_datagram_fragment(&whole).unwrap(),
            DatagramFragment::Whole(b"hello")
        );

        let piece = encode_datagram_fragment(&DatagramFragment::Piece {
            id: 7,
            index: 1,
            count: 3,
            data: b"chunk",
        })
        .unwrap();
        assert_eq!(
            decode_datagram_fragment(&piece).unwrap(),
            DatagramFragment::Piece {
                id: 7,
                index: 1,
                count: 3,
                data: b"chunk",
            }
        );

        assert!(decode_datagram_fragment(&[]).is_err());
        assert!(decode_datagram_fragment(&[1, 2]).is_err());
        assert!(decode_datagram_fragment(&[1, 3, 3, 0xaa]).is_err());
    }
}
