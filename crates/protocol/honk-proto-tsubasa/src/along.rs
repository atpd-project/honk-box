//! Sliding-window FEC (`CAP_ALONG`, bit 17, `PROTOCOL.md` §5.12) and 128-bit
//! `came` arrival bitmap helpers (§5.3).
//!
//! When both peers negotiate `CAP_ALONG`, `DATA`/`FRAG` frames are carried
//! inside numbered `SOURCE` (`0x17`) frames and protected by ungrouped
//! `REPAIR` (`0x18`) frames covering a sliding window of up to 960 recent
//! sources with optional power-of-two thinning beyond the newest 32 packets.

use std::collections::{BTreeMap, VecDeque};

use crate::Error;
use crate::crypto::reconstruct_truncated;
use crate::fec::{
    SYMBOL_LENGTH_SIZE, gf_inv, gf_mul, gf_mul_add_slice, repair_seed, splitmix_coefficients,
};

/// Maximum sliding-window reach representable by [`AlongHow`] (`v = 63`).
pub const ALONG_MAX_REACH: usize = 960;

/// Number of newest packets always included without thinning (§5.12).
pub const ALONG_RECENT_UNTHINNED: usize = 32;

/// Packed 16-bit `how` descriptor carried in a `REPAIR` (`0x18`) frame (§5.12).
///
/// Bit layout (big-endian):
/// - Bits 15..10 (`v`, 6 bits): reach `k` (`v` if `< 16`, else `(8 + (v & 7)) << ((v >> 3) - 1)`), up to 960.
/// - Bits 9..7 (`t`, 3 bits): thinning stride `2^t` for packets older than the newest 32.
/// - Bits 6..0 (`diff`, 7 bits): repair differentiator / seed index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AlongHow(pub u16);

impl AlongHow {
    /// Construct from raw field components `(v, t, diff)`.
    ///
    /// `v` is masked to 6 bits, `t` to 3 bits, and `diff` to 7 bits.
    #[inline]
    pub const fn new(v: u8, t: u8, diff: u8) -> Self {
        let raw = ((v as u16 & 0x3F) << 10) | ((t as u16 & 0x07) << 7) | (diff as u16 & 0x7F);
        Self(raw)
    }

    /// Wrap a raw wire `u16`.
    #[inline]
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Return the raw wire `u16`.
    #[inline]
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// Upper 6-bit reach exponent/mantissa `v` (`0..=63`).
    #[inline]
    pub const fn v(self) -> u8 {
        ((self.0 >> 10) & 0x3F) as u8
    }

    /// Decoded reach `k` (`0..=960`) per `PROTOCOL.md` §5.12.
    #[inline]
    pub const fn reach(self) -> usize {
        decode_reach(self.v())
    }

    /// 3-bit thinning exponent `t` (`0..=7`).
    #[inline]
    pub const fn thin(self) -> u8 {
        ((self.0 >> 7) & 0x07) as u8
    }

    /// Thinning stride `2^t` (`1..=128`) for packets older than the newest 32.
    #[inline]
    pub const fn stride(self) -> usize {
        1usize << self.thin()
    }

    /// 7-bit repair differentiator (`0..=127`).
    #[inline]
    pub const fn diff(self) -> u8 {
        (self.0 & 0x7F) as u8
    }

    /// Return a copy with the 7-bit differentiator replaced by `diff & 0x7F`.
    #[inline]
    pub const fn with_diff(self, diff: u8) -> Self {
        Self((self.0 & !0x007F) | (diff as u16 & 0x007F))
    }

    /// Choose an [`AlongHow`] (with `diff = 0`) for a sliding window of `k`
    /// available packets, capped by `max_reach`, selecting the smallest thinning
    /// exponent `t` whose expected read cost `repair_share * included_packets`
    /// fits within `max_reads`.
    pub fn for_window(k: usize, max_reach: usize, repair_share: f64, max_reads: f64) -> Self {
        let target = k.min(max_reach).min(ALONG_MAX_REACH);
        let v = encode_reach(target);
        let actual_k = decode_reach(v);

        let mut t = 0u8;
        if actual_k > ALONG_RECENT_UNTHINNED
            && repair_share > 0.0
            && max_reads > 0.0
            && repair_share.is_finite()
            && max_reads.is_finite()
        {
            let older = actual_k - ALONG_RECENT_UNTHINNED;
            while t < 7 {
                let included = ALONG_RECENT_UNTHINNED + (older >> t);
                if repair_share * (included as f64) <= max_reads {
                    break;
                }
                t += 1;
            }
        }

        Self::new(v, t, 0)
    }

    /// Compute the deterministic `(offset, coeff)` pairs covered by this
    /// `REPAIR` frame for wire `last: u16`, newest first (`PROTOCOL.md` §5.12).
    ///
    /// Offset `0` refers to packet `last`, offset `1` to `last - 1`, and so on.
    /// The newest `min(k, 32)` offsets are always included; older packets are
    /// partitioned into whole turns of `2^t` from offset `32` onward and one
    /// packet is chosen per turn using the SplitMix64 byte stream derived from
    /// `repair_seed(last as u32, how as u32)`.
    pub fn pick_offsets_and_coeffs(&self, last: u16) -> Vec<(u64, u8)> {
        let k = self.reach();
        if k == 0 {
            return Vec::new();
        }
        let t = self.thin();
        let stride = 1usize << t;
        let recent = k.min(ALONG_RECENT_UNTHINNED);
        let older = k.saturating_sub(ALONG_RECENT_UNTHINNED);
        let turns = older / stride;
        let included = recent + turns;

        let seed = repair_seed(u32::from(last), u32::from(self.0));
        let stream = splitmix_coefficients(seed, included + turns);

        let mut out = Vec::with_capacity(included);
        for (idx, &coeff) in stream.iter().take(recent).enumerate() {
            out.push((idx as u64, coeff));
        }
        for turn in 0..turns {
            let coeff = stream[recent + turn];
            let choice_byte = stream[included + turn];
            // floor(choice_byte / 2^(8 - t)): 0 when t == 0, else in 0..(2^t).
            let within = if t == 0 {
                0usize
            } else {
                usize::from(choice_byte >> (8 - t))
            };
            let offset = ALONG_RECENT_UNTHINNED + turn * stride + within;
            out.push((offset as u64, coeff));
        }
        out
    }
}

/// Decode 6-bit `v` into reach `k` (`0..=960`) per `PROTOCOL.md` §5.12.
#[inline]
pub const fn decode_reach(v: u8) -> usize {
    let v = (v & 0x3F) as usize;
    if v < 16 {
        v
    } else {
        (8 + (v & 7)) << ((v >> 3) - 1)
    }
}

/// Encode a desired reach into the largest 6-bit `v` whose decoded reach is `<= target`.
#[inline]
pub const fn encode_reach(target: usize) -> u8 {
    if target < 16 {
        return target as u8;
    }
    if target >= ALONG_MAX_REACH {
        return 63;
    }
    let msb = (usize::BITS - 1 - target.leading_zeros()) as usize;
    let shift = msb - 3;
    let mant = (target >> shift) - 8;
    (((shift + 1) << 3) | mant) as u8
}

#[inline]
fn add_symbol(dst: &mut [u8], src: &[u8], coeff: u8) {
    let len_bytes = (src.len() as u16).to_be_bytes();
    dst[0] ^= gf_mul(len_bytes[0], coeff);
    dst[1] ^= gf_mul(len_bytes[1], coeff);
    gf_mul_add_slice(&mut dst[SYMBOL_LENGTH_SIZE..], src, coeff);
}

/// Bounded sliding-window `CAP_ALONG` encoder (§5.12).
#[derive(Debug, Clone)]
pub struct AlongEncoder {
    max_window: usize,
    next_seq: u64,
    next_diff: u8,
    window: VecDeque<(u64, Vec<u8>)>,
}

impl AlongEncoder {
    /// Create a new sliding-window encoder retaining up to `max_window` recent
    /// sources (clamped to `1..=ALONG_MAX_REACH`).
    pub fn new(max_window: usize) -> Self {
        let max_window = max_window.clamp(1, ALONG_MAX_REACH);
        Self {
            max_window,
            next_seq: 0,
            next_diff: 0,
            window: VecDeque::with_capacity(max_window),
        }
    }

    /// Number of sources currently retained in the sliding window.
    #[inline]
    pub fn len(&self) -> usize {
        self.window.len()
    }

    /// True if no sources have been pushed yet.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.window.is_empty()
    }

    /// Next sequence number that will be assigned by [`push_source`](Self::push_source).
    #[inline]
    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    /// Push a new `SOURCE` payload into the sliding window, returning
    /// `(full_seq, wire_n_lo_u24)`.
    pub fn push_source(&mut self, inner: Vec<u8>) -> (u64, u32) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        if self.window.len() == self.max_window {
            self.window.pop_front();
        }
        self.window.push_back((seq, inner));
        (seq, (seq & 0x00FF_FFFF) as u32)
    }

    /// Lookup a source packet currently retained in the window by full sequence number.
    pub fn get(&self, seq: u64) -> Option<&[u8]> {
        let first_seq = self.window.front()?.0;
        let idx = seq.checked_sub(first_seq)? as usize;
        self.window.get(idx).map(|(_, data)| data.as_slice())
    }

    /// Generate a `REPAIR` symbol anchored at the newest source in the window
    /// using `how` verbatim. Returns `(last_lo, how, coded)`.
    pub fn generate_repair(&self, how: AlongHow) -> Option<(u16, AlongHow, Vec<u8>)> {
        let last = self.window.back()?.0;
        let coded = self.generate_repair_at(last, how)?;
        Some((last as u16, how, coded))
    }

    /// Generate a `REPAIR` symbol anchored at the newest source, automatically
    /// advancing the 7-bit differentiator in `base_how`.
    pub fn generate_next_repair(&mut self, base_how: AlongHow) -> Option<(u16, AlongHow, Vec<u8>)> {
        let diff = self.next_diff;
        self.next_diff = (self.next_diff + 1) & 0x7F;
        let how = base_how.with_diff(diff);
        self.generate_repair(how)
    }

    /// Generate a `REPAIR` symbol anchored at a specific `last` sequence number
    /// (useful for answering §5.12 `NACK` requests).
    pub fn generate_repair_at(&self, last: u64, how: AlongHow) -> Option<Vec<u8>> {
        let picks = how.pick_offsets_and_coeffs(last as u16);
        if picks.is_empty() {
            return None;
        }
        let mut selected: Vec<(&[u8], u8)> = Vec::with_capacity(picks.len());
        let mut max_len = 0usize;
        for (offset, coeff) in picks {
            let Some(seq) = last.checked_sub(offset) else {
                continue;
            };
            if let Some(src) = self.get(seq) {
                max_len = max_len.max(src.len());
                selected.push((src, coeff));
            }
        }
        if selected.is_empty() {
            return None;
        }

        let mut coded = vec![0u8; max_len + SYMBOL_LENGTH_SIZE];
        for (src, coeff) in selected {
            add_symbol(&mut coded, src, coeff);
        }
        Some(coded)
    }
}

#[derive(Debug, Clone)]
struct PendingRepair {
    last: u64,
    terms: Vec<(u64, u8)>,
    coded: Vec<u8>,
}

/// Bounded sliding-window `CAP_ALONG` decoder (§5.12) using unit propagation
/// and partial-RREF GF(256) Gaussian elimination.
#[derive(Debug, Clone)]
pub struct AlongDecoder {
    max_window: usize,
    highest_seen: Option<u64>,
    sources: BTreeMap<u64, Vec<u8>>,
    pending: Vec<PendingRepair>,
}

impl AlongDecoder {
    /// Create a new sliding-window decoder retaining up to `max_window` recent
    /// sources (clamped to `1..=ALONG_MAX_REACH`).
    pub fn new(max_window: usize) -> Self {
        let max_window = max_window.clamp(1, ALONG_MAX_REACH);
        Self {
            max_window,
            highest_seen: None,
            sources: BTreeMap::new(),
            pending: Vec::new(),
        }
    }

    /// Highest `SOURCE` sequence number observed so far.
    #[inline]
    pub fn highest_seen(&self) -> Option<u64> {
        self.highest_seen
    }

    /// Check whether `seq` is currently present (received or recovered).
    #[inline]
    pub fn has_source(&self, seq: u64) -> bool {
        self.sources.contains_key(&seq)
    }

    /// Borrow a received or recovered source payload.
    #[inline]
    pub fn get_source(&self, seq: u64) -> Option<&[u8]> {
        self.sources.get(&seq).map(Vec::as_slice)
    }

    /// Number of currently buffered unsolved repair equations.
    #[inline]
    pub fn pending_repairs(&self) -> usize {
        self.pending.len()
    }

    /// Reconstruct a 24-bit wire `SOURCE` sequence number `n_lo` relative to
    /// the highest seen sequence number (§5.12).
    #[inline]
    pub fn reconstruct_source_seq(&self, n_lo: u32) -> u64 {
        reconstruct_truncated(
            u64::from(n_lo & 0x00FF_FFFF),
            self.highest_seen.unwrap_or(0),
            24,
        )
    }

    /// Reconstruct a 16-bit wire `REPAIR` `last_lo` relative to the highest
    /// seen sequence number (§5.12).
    #[inline]
    pub fn reconstruct_repair_last(&self, last_lo: u16) -> u64 {
        reconstruct_truncated(u64::from(last_lo), self.highest_seen.unwrap_or(0), 16)
    }

    /// Insert a received wire `SOURCE` frame (`n_lo: u24`, `inner`).
    ///
    /// Returns `(full_seq, recovered_sources)` where `recovered_sources` are any
    /// previously missing sources solved by this arrival.
    pub fn add_source_wire(&mut self, n_lo: u32, inner: Vec<u8>) -> (u64, Vec<(u64, Vec<u8>)>) {
        let seq = self.reconstruct_source_seq(n_lo);
        let recovered = self.add_source(seq, inner);
        (seq, recovered)
    }

    /// Insert a received `SOURCE` with its full `u64` sequence number.
    ///
    /// Returns any previously missing sources recovered as a result, sorted by sequence.
    pub fn add_source(&mut self, seq: u64, inner: Vec<u8>) -> Vec<(u64, Vec<u8>)> {
        if let Some(floor) = self.eviction_floor()
            && seq < floor
        {
            return Vec::new();
        }
        if self.sources.contains_key(&seq) {
            return Vec::new();
        }

        self.highest_seen = Some(self.highest_seen.map_or(seq, |h| h.max(seq)));
        self.substitute_known(seq, &inner);
        self.sources.insert(seq, inner);

        let recovered = self.try_solve();
        self.evict_old();
        recovered
    }

    /// Insert a received wire `REPAIR` frame (`last_lo: u16`, `how: u16`, `coded`).
    ///
    /// Returns any missing sources recovered as a result, sorted by sequence.
    pub fn add_repair_wire(
        &mut self,
        last_lo: u16,
        how: u16,
        coded: Vec<u8>,
    ) -> Result<Vec<(u64, Vec<u8>)>, Error> {
        let last = self.reconstruct_repair_last(last_lo);
        self.add_repair(last, AlongHow::from_raw(how), coded)
    }

    /// Insert a received `REPAIR` symbol anchored at full sequence number `last`.
    ///
    /// Returns any missing sources recovered as a result, sorted by sequence.
    pub fn add_repair(
        &mut self,
        last: u64,
        how: AlongHow,
        mut coded: Vec<u8>,
    ) -> Result<Vec<(u64, Vec<u8>)>, Error> {
        if coded.len() < SYMBOL_LENGTH_SIZE {
            return Err(Error::Fec(
                "along repair symbol shorter than 2-byte length prefix",
            ));
        }
        if let Some(floor) = self.eviction_floor()
            && last < floor
        {
            return Ok(Vec::new());
        }

        self.highest_seen = Some(self.highest_seen.map_or(last, |h| h.max(last)));

        let picks = how.pick_offsets_and_coeffs(last as u16);
        let mut unknown = Vec::new();
        for (offset, coeff) in picks {
            let Some(seq) = last.checked_sub(offset) else {
                continue;
            };
            if let Some(known) = self.sources.get(&seq) {
                let needed = known.len() + SYMBOL_LENGTH_SIZE;
                if coded.len() < needed {
                    coded.resize(needed, 0);
                }
                add_symbol(&mut coded, known, coeff);
            } else {
                unknown.push((seq, coeff));
            }
        }

        // A source below the floor may have been received and forgotten; it must not come twice.
        let floor = self.eviction_floor().unwrap_or(0);
        if unknown.is_empty() || unknown.iter().any(|&(seq, _)| seq < floor) {
            return Ok(Vec::new());
        }

        self.pending.push(PendingRepair {
            last,
            terms: unknown,
            coded,
        });
        if self.pending.len() > self.max_window {
            let drop_n = self.pending.len() - self.max_window;
            self.pending.drain(..drop_n);
        }

        let recovered = self.try_solve();
        self.evict_old();
        Ok(recovered)
    }

    fn eviction_floor(&self) -> Option<u64> {
        let highest = self.highest_seen?;
        Some(highest.saturating_sub(self.max_window as u64))
    }

    fn evict_old(&mut self) {
        let Some(floor) = self.eviction_floor() else {
            return;
        };
        while let Some(&oldest) = self.sources.keys().next() {
            if oldest < floor {
                self.sources.remove(&oldest);
            } else {
                break;
            }
        }
        self.pending.retain(|eq| {
            !eq.terms.is_empty() && eq.last >= floor && eq.terms.iter().all(|&(s, _)| s >= floor)
        });
    }

    fn substitute_known(&mut self, seq: u64, data: &[u8]) {
        let needed = data.len() + SYMBOL_LENGTH_SIZE;
        for eq in &mut self.pending {
            if let Some(pos) = eq.terms.iter().position(|&(s, _)| s == seq) {
                let (_, coeff) = eq.terms.swap_remove(pos);
                if eq.coded.len() < needed {
                    eq.coded.resize(needed, 0);
                }
                add_symbol(&mut eq.coded, data, coeff);
            }
        }
        self.pending.retain(|eq| !eq.terms.is_empty());
    }

    fn try_solve(&mut self) -> Vec<(u64, Vec<u8>)> {
        let mut all_recovered = Vec::new();

        loop {
            // Fast path: peel all 1-unknown equations (unit propagation).
            let mut progressed = false;
            while let Some(idx) = self.pending.iter().position(|eq| eq.terms.len() == 1) {
                let eq = self.pending.swap_remove(idx);
                let (seq, coeff) = eq.terms[0];
                if let Some(data) = decode_single_unknown(&eq.coded, coeff)
                    && !self.sources.contains_key(&seq)
                {
                    self.substitute_known(seq, &data);
                    self.sources.insert(seq, data.clone());
                    all_recovered.push((seq, data));
                    progressed = true;
                }
            }

            if progressed {
                continue;
            }

            // General path: partial-RREF Gaussian elimination over GF(256).
            if self.pending.len() < 2 {
                break;
            }
            let newly_solved = self.solve_gaussian();
            if newly_solved.is_empty() {
                break;
            }
            for (seq, data) in newly_solved {
                if !self.sources.contains_key(&seq) {
                    self.substitute_known(seq, &data);
                    self.sources.insert(seq, data.clone());
                    all_recovered.push((seq, data));
                }
            }
        }

        all_recovered.sort_by_key(|(seq, _)| *seq);
        all_recovered
    }

    fn solve_gaussian(&self) -> Vec<(u64, Vec<u8>)> {
        // Collect all distinct unknown sequence numbers in ascending order.
        let mut vars: Vec<u64> = self
            .pending
            .iter()
            .flat_map(|eq| eq.terms.iter().map(|&(s, _)| s))
            .collect();
        vars.sort_unstable();
        vars.dedup();

        let num_vars = vars.len();
        if num_vars == 0 {
            return Vec::new();
        }
        let width = self
            .pending
            .iter()
            .map(|eq| eq.coded.len())
            .max()
            .unwrap_or(0);
        if width < SYMBOL_LENGTH_SIZE {
            return Vec::new();
        }

        // Maintain an echelon basis indexed by pivot column.
        let mut basis: Vec<Option<Vec<u8>>> = vec![None; num_vars];
        for eq in &self.pending {
            let mut row = vec![0u8; num_vars + width];
            for &(seq, coeff) in &eq.terms {
                if let Ok(col) = vars.binary_search(&seq) {
                    row[col] ^= coeff;
                }
            }
            row[num_vars..num_vars + eq.coded.len()].copy_from_slice(&eq.coded);

            for col in 0..num_vars {
                let v = row[col];
                if v == 0 {
                    continue;
                }
                if let Some(pivot) = &basis[col] {
                    gf_mul_add_slice(&mut row[col..], &pivot[col..], v);
                } else {
                    let inv = gf_inv(v);
                    if inv != 1 {
                        for byte in &mut row[col..] {
                            *byte = gf_mul(*byte, inv);
                        }
                    }
                    basis[col] = Some(row);
                    break;
                }
            }
        }

        // Back-substitute upwards so every pivot column is cleared above it.
        for col in (0..num_vars).rev() {
            let Some(pivot) = basis[col].clone() else {
                continue;
            };
            for row_opt in basis.iter_mut().take(col) {
                if let Some(row_j) = row_opt.as_mut() {
                    let c = row_j[col];
                    if c != 0 {
                        gf_mul_add_slice(&mut row_j[col..], &pivot[col..], c);
                    }
                }
            }
        }

        // Any basis row whose only non-zero variable coefficient is its own
        // pivot column (`1`) directly yields that variable's plaintext!
        let mut solved = Vec::new();
        for col in 0..num_vars {
            let Some(row) = &basis[col] else {
                continue;
            };
            let is_singleton = row[col + 1..num_vars].iter().all(|&c| c == 0);
            if !is_singleton {
                continue;
            }
            if let Some(data) = decode_single_unknown(&row[num_vars..], 1) {
                solved.push((vars[col], data));
            }
        }
        solved
    }
}

fn decode_single_unknown(coded: &[u8], coeff: u8) -> Option<Vec<u8>> {
    if coeff == 0 || coded.len() < SYMBOL_LENGTH_SIZE {
        return None;
    }
    let inv = gf_inv(coeff);
    let len_hi = gf_mul(coded[0], inv);
    let len_lo = gf_mul(coded[1], inv);
    let decoded_len = usize::from(u16::from_be_bytes([len_hi, len_lo]));
    if decoded_len > coded.len() - SYMBOL_LENGTH_SIZE {
        return None;
    }
    let mut out = vec![0u8; decoded_len];
    gf_mul_add_slice(
        &mut out,
        &coded[SYMBOL_LENGTH_SIZE..SYMBOL_LENGTH_SIZE + decoded_len],
        inv,
    );
    Some(out)
}

/// Pack a set of arrived packet sequence numbers into the 128-bit `came` bitmap
/// anchored at `highest` (`PROTOCOL.md` §5.3).
///
/// Bit 0 of `came[0]` corresponds to `highest`, bit 1 to `highest - 1`, ...,
/// bit 63 of `came[0]` to `highest - 63`, and bit `k` of `came[1]` to
/// `highest - (64 + k)`.
pub fn pack_came_bitmap(highest: u64, arrived: &[u64]) -> [u64; 2] {
    let mut came = [0u64; 2];
    for &seq in arrived {
        if let Some(delta) = highest.checked_sub(seq)
            && delta < 128
        {
            if delta < 64 {
                came[0] |= 1u64 << delta;
            } else {
                came[1] |= 1u64 << (delta - 64);
            }
        }
    }
    came
}

/// Unpack a 128-bit `came` bitmap anchored at `highest` into the arrived
/// sequence numbers, newest first (`highest` down to `highest - 127`).
pub fn unpack_came_bitmap(highest: u64, came: [u64; 2]) -> Vec<u64> {
    let mut out = Vec::new();
    for delta in 0..128u64 {
        let bit_set = if delta < 64 {
            (came[0] & (1u64 << delta)) != 0
        } else {
            (came[1] & (1u64 << (delta - 64))) != 0
        };
        if bit_set && let Some(seq) = highest.checked_sub(delta) {
            out.push(seq);
        }
    }
    out
}

/// Check whether `seq` is marked as arrived in `came` anchored at `highest`.
#[inline]
pub const fn came_contains(highest: u64, came: [u64; 2], seq: u64) -> bool {
    if seq > highest {
        return false;
    }
    let delta = highest - seq;
    if delta < 64 {
        (came[0] & (1u64 << delta)) != 0
    } else if delta < 128 {
        (came[1] & (1u64 << (delta - 64))) != 0
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forgotten_source_is_not_recovered_again() {
        let mut encoder = AlongEncoder::new(64);
        let mut decoder = AlongDecoder::new(8);
        for byte in 0..10u8 {
            let (seq, _) = encoder.push_source(vec![byte; 32]);
            assert!(decoder.add_source(seq, vec![byte; 32]).is_empty());
        }
        // All ten arrived, but the decoder keeps only the newest: source 0 is the one it lacks.
        let (last, how, coded) = encoder
            .generate_next_repair(AlongHow::new(10, 0, 0))
            .unwrap();
        let recovered = decoder.add_repair_wire(last, how.raw(), coded).unwrap();
        assert!(recovered.is_empty(), "{recovered:?}");
    }

    #[test]
    fn along_how_reach_and_thin_decoding() {
        // v < 16 -> exact reach
        for v in 0u8..16 {
            let how = AlongHow::new(v, 3, 42);
            assert_eq!(how.v(), v);
            assert_eq!(how.reach(), usize::from(v));
            assert_eq!(how.thin(), 3);
            assert_eq!(how.stride(), 8);
            assert_eq!(how.diff(), 42);
            assert_eq!(encode_reach(usize::from(v)), v);
        }

        // v >= 16 -> (8 + (v & 7)) << ((v >> 3) - 1)
        assert_eq!(decode_reach(16), 16);
        assert_eq!(decode_reach(17), 18);
        assert_eq!(decode_reach(23), 30);
        assert_eq!(decode_reach(24), 32);
        assert_eq!(decode_reach(32), 64);
        assert_eq!(decode_reach(48), 256);
        assert_eq!(decode_reach(62), 896);
        assert_eq!(decode_reach(63), 960);

        // Monotonicity and encode_reach <= target invariant for 0..=1024
        for target in 0..=1024 {
            let v = encode_reach(target);
            let k = decode_reach(v);
            assert!(k <= target.min(ALONG_MAX_REACH), "target={target} k={k}");
            if v < 63 {
                assert!(
                    decode_reach(v + 1) > target,
                    "v={v} was not maximal for target={target}"
                );
            }
        }
    }

    #[test]
    fn along_how_pick_offsets_and_coeffs_deterministic() {
        // Case 1: k <= 32 -> all k included, offsets 0..k
        let small = AlongHow::new(10, 2, 5);
        let picks = small.pick_offsets_and_coeffs(100);
        assert_eq!(picks.len(), 10);
        for (i, &(off, coeff)) in picks.iter().enumerate() {
            assert_eq!(off, i as u64);
            assert_ne!(coeff, 0);
        }

        // Case 2: k = 64, t = 2 (stride 4) -> 32 recent + (32 / 4) = 40 total
        let thinned = AlongHow::new(32, 2, 7);
        assert_eq!(thinned.reach(), 64);
        let picks2 = thinned.pick_offsets_and_coeffs(0x1234);
        assert_eq!(picks2.len(), 40);
        for (i, &(off, coeff)) in picks2.iter().take(32).enumerate() {
            assert_eq!(off, i as u64);
            assert_ne!(coeff, 0);
        }
        for (turn, &(off, coeff)) in picks2.iter().skip(32).enumerate() {
            let lo = (32 + turn * 4) as u64;
            let hi = lo + 4;
            assert!(
                off >= lo && off < hi,
                "turn {turn}: offset {off} outside [{lo}, {hi})"
            );
            assert_ne!(coeff, 0);
        }

        // Determinism and differentiator sensitivity
        assert_eq!(picks2, thinned.pick_offsets_and_coeffs(0x1234));
        assert_ne!(picks2, thinned.with_diff(8).pick_offsets_and_coeffs(0x1234));
    }

    #[test]
    fn along_how_for_window_respects_read_budget() {
        let h_small = AlongHow::for_window(20, 960, 0.25, 4.0);
        assert_eq!(h_small.reach(), 20);
        assert_eq!(h_small.thin(), 0);

        let h_large = AlongHow::for_window(256, 960, 0.25, 16.0);
        assert_eq!(h_large.reach(), 256);
        // 0.25 * (32 + 224 / 2^t) <= 16 -> 32 + 224/2^t <= 64 -> 224/2^t <= 32 -> 2^t >= 7 -> t = 3
        assert_eq!(h_large.thin(), 3);
    }

    #[test]
    fn along_sliding_window_recovers_random_and_burst_loss_over_200_packets() {
        let total = 200usize;
        let mut enc = AlongEncoder::new(256);
        let mut dec = AlongDecoder::new(256);

        let payloads: Vec<Vec<u8>> = (0..total)
            .map(|i| {
                let len = 24 + (i % 41) * 5;
                (0..len)
                    .map(|b| ((i * 29 + b * 13 + 7) & 0xFF) as u8)
                    .collect()
            })
            .collect();

        // Deterministic ~20% loss including a 4-packet burst (60..64) and scattered drops.
        let is_lost = |i: usize| -> bool {
            (60..64).contains(&i) || (130..133).contains(&i) || i % 7 == 2 || i % 19 == 5
        };

        let mut lost_indices = Vec::new();
        let mut recovered_map: BTreeMap<u64, Vec<u8>> = BTreeMap::new();

        for (i, payload) in payloads.iter().enumerate() {
            let (seq, n_lo) = enc.push_source(payload.clone());
            assert_eq!(seq, i as u64);

            if is_lost(i) {
                lost_indices.push(seq);
            } else {
                let (_, rec) = dec.add_source_wire(n_lo, payload.clone());
                for (rseq, rdata) in rec {
                    recovered_map.insert(rseq, rdata);
                }
            }

            // Emit repairs periodically (~35% redundancy) covering a 32-packet reach.
            let how_base = AlongHow::for_window(enc.len(), 32, 0.35, 32.0);
            if i % 3 == 2 || i == total - 1 {
                let (last_lo, how, coded) = enc.generate_next_repair(how_base).unwrap();
                let rec = dec.add_repair_wire(last_lo, how.raw(), coded).unwrap();
                for (rseq, rdata) in rec {
                    recovered_map.insert(rseq, rdata);
                }
            }
            if i % 9 == 8 || i == total - 1 {
                let (last_lo, how, coded) = enc.generate_next_repair(how_base).unwrap();
                let rec = dec.add_repair_wire(last_lo, how.raw(), coded).unwrap();
                for (rseq, rdata) in rec {
                    recovered_map.insert(rseq, rdata);
                }
            }
        }

        // Flush a couple trailing repairs at the end of the stream to close final losses.
        let tail_how = AlongHow::for_window(enc.len(), 32, 0.35, 32.0);
        for _ in 0..4 {
            let (last_lo, how, coded) = enc.generate_next_repair(tail_how).unwrap();
            let rec = dec.add_repair_wire(last_lo, how.raw(), coded).unwrap();
            for (rseq, rdata) in rec {
                recovered_map.insert(rseq, rdata);
            }
        }

        assert!(
            lost_indices.len() >= 35,
            "expected >=17.5% loss, got {}",
            lost_indices.len()
        );
        for &seq in &lost_indices {
            let got = recovered_map
                .get(&seq)
                .unwrap_or_else(|| panic!("failed to recover lost packet {seq}"));
            assert_eq!(
                got, &payloads[seq as usize],
                "mismatch on recovered seq {seq}"
            );
        }
    }

    #[test]
    fn came_bitmap_pack_unpack_and_contains() {
        let highest = 500u64;
        let arrived = [500, 499, 495, 437, 436, 373, 372, 200];
        let came = pack_came_bitmap(highest, &arrived);

        assert!(came_contains(highest, came, 500));
        assert!(came_contains(highest, came, 499));
        assert!(!came_contains(highest, came, 498));
        assert!(came_contains(highest, came, 437)); // delta 63 -> came[0] bit 63
        assert!(came_contains(highest, came, 436)); // delta 64 -> came[1] bit 0
        assert!(came_contains(highest, came, 373)); // delta 127 -> came[1] bit 63
        assert!(!came_contains(highest, came, 372)); // delta 128 -> out of range
        assert!(!came_contains(highest, came, 501)); // > highest

        let unpacked = unpack_came_bitmap(highest, came);
        assert_eq!(unpacked, vec![500, 499, 495, 437, 436, 373]);
    }
}
