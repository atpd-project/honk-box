//! GF(256) arithmetic (`0x11D`), coefficient generators (§3.7, §5.5, §5.11, §5.12),
//! and generational FEC encoding/decoding (Gaussian elimination) for Tsubasa v2.

use std::sync::OnceLock;

use crate::Error;

/// Irreducible polynomial for GF(256): x^8 + x^4 + x^3 + x^2 + 1 (`0x11D`).
pub const GF256_POLY: u16 = 0x11D;

/// Each FEC symbol prepends a big-endian `u16` length to the source frame (§5.5).
pub const SYMBOL_LENGTH_SIZE: usize = 2;

/// Piece size for two-step ML-KEM-768 exchange frames (§6).
pub const KEM_PIECE_LEN: usize = 89;

struct GfTables {
    mul: Box<[[u8; 256]; 256]>,
    inv: [u8; 256],
}

fn gf_tables() -> &'static GfTables {
    static TABLES: OnceLock<GfTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut mul = Box::new([[0u8; 256]; 256]);
        let mut inv = [0u8; 256];
        for a in 1usize..256 {
            let mut v = a as u16;
            let mut bit = 1usize;
            while bit < 256 {
                for b in 0..bit {
                    let prod = mul[a][b] ^ (v as u8);
                    mul[a][bit + b] = prod;
                    if prod == 1 {
                        inv[a] = (bit + b) as u8;
                    }
                }
                v <<= 1;
                if v >= 256 {
                    v ^= GF256_POLY;
                }
                bit <<= 1;
            }
        }
        GfTables { mul, inv }
    })
}

/// Multiply two elements in GF(256) modulo `0x11D`.
#[inline]
pub fn gf_mul(a: u8, b: u8) -> u8 {
    gf_tables().mul[usize::from(a)][usize::from(b)]
}

/// Multiplicative inverse in GF(256) modulo `0x11D` (`0` maps to `0`).
#[inline]
pub fn gf_inv(a: u8) -> u8 {
    gf_tables().inv[usize::from(a)]
}

/// Compute `dst[i] ^= gf_mul(src[i], coeff)` for each byte in `src`.
///
/// # Panics
/// Panics if `dst.len() < src.len()`.
#[inline]
pub fn gf_mul_add_slice(dst: &mut [u8], src: &[u8], coeff: u8) {
    if coeff == 0 {
        return;
    }
    if coeff == 1 {
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            *d ^= s;
        }
        return;
    }
    let row = &gf_tables().mul[usize::from(coeff)];
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d ^= row[usize::from(s)];
    }
}

/// Coefficient generator mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoeffMode {
    /// Xorshift64* generator used by tunnel generations (§5.5) and two-step KEM (§6).
    Xorshift,
    /// SplitMix64 generator used by handshake pieces (§3.7), sliding repairs (§5.12),
    /// and stream stripes.
    Splitmix,
}

/// Derive a deterministic 32-bit repair seed from `(generation, which)` using
/// the MurmurHash3 64-bit finalizer (§5.11, §3.7, §5.12).
#[inline]
pub const fn repair_seed(generation: u32, which: u32) -> u32 {
    let mut z = ((generation as u64) << 32) | (which as u64);
    z ^= z >> 33;
    z = z.wrapping_mul(0xff51_afd7_ed55_8ccd);
    z ^= z >> 33;
    z = z.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    z ^= z >> 33;
    z as u32
}

/// Generate `count` non-zero GF(256) coefficients using Xorshift64 (§5.5).
pub fn xorshift_coefficients(seed: u32, count: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(count);
    let mut s = ((seed as u64) << 1) | 1;
    for _ in 0..count {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let c = s as u8;
        out.push(if c == 0 { 1 } else { c });
    }
    out
}

/// Generate `count` non-zero GF(256) coefficients using SplitMix64 (§3.7, §5.12).
pub fn splitmix_coefficients(seed: u32, count: usize) -> Vec<u8> {
    const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut out = Vec::with_capacity(count);
    let mut x = (seed as u64).wrapping_mul(STEP);
    let mut word = 0u64;
    for i in 0..count {
        if i % 8 == 0 {
            x = x.wrapping_add(STEP);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            word = z;
        }
        let c = word as u8;
        out.push(if c == 0 { 1 } else { c });
        word >>= 8;
    }
    out
}

/// Generate `count` coefficients under the selected [`CoeffMode`].
pub fn coefficients(seed: u32, count: usize, mode: CoeffMode) -> Vec<u8> {
    match mode {
        CoeffMode::Xorshift => xorshift_coefficients(seed, count),
        CoeffMode::Splitmix => splitmix_coefficients(seed, count),
    }
}

/// A single FEC repair symbol with its generator seed and coded payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairSymbol {
    pub seed: u32,
    pub coded: Vec<u8>,
}

#[inline]
fn add_symbol(dst: &mut [u8], src: &[u8], coeff: u8) {
    let len_bytes = (src.len() as u16).to_be_bytes();
    dst[0] ^= gf_mul(len_bytes[0], coeff);
    dst[1] ^= gf_mul(len_bytes[1], coeff);
    gf_mul_add_slice(&mut dst[SYMBOL_LENGTH_SIZE..], src, coeff);
}

/// Encode a single FEC repair symbol over `sources` using `seed` and `mode`.
///
/// The returned buffer has length `max_source_len + 2`, with each source
/// encoded as `length_u16_be || source_bytes || zero_padding` (§5.5).
pub fn encode_repair(sources: &[&[u8]], seed: u32, mode: CoeffMode) -> Vec<u8> {
    let width = sources.iter().map(|s| s.len()).max().unwrap_or(0);
    let mut out = vec![0u8; width + SYMBOL_LENGTH_SIZE];
    let coeffs = coefficients(seed, sources.len(), mode);
    for (src, &coeff) in sources.iter().zip(coeffs.iter()) {
        add_symbol(&mut out, src, coeff);
    }
    out
}

/// Attempt to recover all missing (`None`) entries in `sources` from `repairs`
/// via Gaussian elimination over GF(256).
///
/// - Returns `Ok(true)` when every missing source has been recovered (or none
///   were missing).
/// - Returns `Ok(false)` when there are not enough linearly independent repairs
///   yet (`sources` is left unmodified).
/// - Returns `Err(Error::Fec(_))` on inconsistent repair widths, a source that
///   exceeds the repair symbol width, or a decoded length exceeding the symbol
///   payload capacity.
pub fn decode_generation(
    sources: &mut [Option<Vec<u8>>],
    repairs: &[RepairSymbol],
    mode: CoeffMode,
) -> Result<bool, Error> {
    let missing: Vec<usize> = sources
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.is_none().then_some(i))
        .collect();

    let n = missing.len();
    if n == 0 {
        return Ok(true);
    }
    if repairs.len() < n {
        return Ok(false);
    }

    let width = repairs[0].coded.len();
    if width < SYMBOL_LENGTH_SIZE {
        return Err(Error::Fec(
            "repair symbol shorter than 2-byte length prefix",
        ));
    }

    let mut basis: Vec<Option<Vec<u8>>> = vec![None; n];
    let mut rank = 0usize;

    for r in repairs {
        if r.coded.len() != width {
            return Err(Error::Fec("inconsistent repair symbol widths"));
        }
        let mut row = vec![0u8; n + width];
        row[n..].copy_from_slice(&r.coded);

        let coeffs = coefficients(r.seed, sources.len(), mode);
        for (i, src_opt) in sources.iter().enumerate() {
            if let Some(src) = src_opt {
                if src.len() + SYMBOL_LENGTH_SIZE > width {
                    return Err(Error::Fec("source length exceeds repair symbol width"));
                }
                add_symbol(&mut row[n..], src, coeffs[i]);
            }
        }
        for (col, &pos) in missing.iter().enumerate() {
            row[col] = coeffs[pos];
        }

        for col in 0..n {
            let v = row[col];
            if v == 0 {
                continue;
            }
            if let Some(pivot) = &basis[col] {
                gf_mul_add_slice(&mut row[col..], &pivot[col..], v);
            } else {
                let inv = gf_inv(v);
                if inv != 1 {
                    let mul_row = &gf_tables().mul[usize::from(inv)];
                    for byte in &mut row[col..] {
                        *byte = mul_row[usize::from(*byte)];
                    }
                }
                basis[col] = Some(row);
                rank += 1;
                break;
            }
        }

        if rank == n {
            break;
        }
    }

    if rank != n {
        return Ok(false);
    }

    // Back-substitution to reduced row echelon form.
    for i in (0..n).rev() {
        let pivot_payload = basis[i].as_ref().expect("full rank basis row")[n..].to_vec();
        for row_opt in basis.iter_mut().take(i) {
            let row_j = row_opt.as_mut().expect("full rank basis row");
            let c = row_j[i];
            if c != 0 {
                gf_mul_add_slice(&mut row_j[n..], &pivot_payload, c);
            }
        }
        let decoded_len = usize::from(u16::from_be_bytes([pivot_payload[0], pivot_payload[1]]));
        if decoded_len > width - SYMBOL_LENGTH_SIZE {
            return Err(Error::Fec("decoded source length exceeds symbol width"));
        }
    }

    for (i, &pos) in missing.iter().enumerate() {
        let body = &basis[i].as_ref().expect("full rank basis row")[n..];
        let decoded_len = usize::from(u16::from_be_bytes([body[0], body[1]]));
        sources[pos] = Some(body[SYMBOL_LENGTH_SIZE..SYMBOL_LENGTH_SIZE + decoded_len].to_vec());
    }

    Ok(true)
}

/// Stateful generational FEC collector/decoder for tunnel generations (§5.5),
/// handshake pieces (§3.7), and two-step ML-KEM-768 exchange pieces (§6).
#[derive(Debug, Clone)]
pub struct FecBlock {
    sources: Vec<Option<Vec<u8>>>,
    repairs: Vec<RepairSymbol>,
    mode: CoeffMode,
    received_sources: usize,
}

impl FecBlock {
    /// Create a new FEC block expecting `k` source symbols.
    pub fn new(k: usize, mode: CoeffMode) -> Self {
        Self {
            sources: vec![None; k],
            repairs: Vec::new(),
            mode,
            received_sources: 0,
        }
    }

    /// Number of source symbols `k` in this generation.
    #[inline]
    pub fn k(&self) -> usize {
        self.sources.len()
    }

    /// Number of source symbols currently present (received or recovered).
    #[inline]
    pub fn have_sources(&self) -> usize {
        self.received_sources
    }

    /// Total symbols collected so far (sources + repairs).
    #[inline]
    pub fn have_total(&self) -> usize {
        self.received_sources + self.repairs.len()
    }

    /// True if all `k` source symbols are available.
    #[inline]
    pub fn is_complete(&self) -> bool {
        self.received_sources == self.sources.len()
    }

    /// Insert a received source symbol. Duplicate indices are ignored.
    pub fn add_source(&mut self, index: usize, data: Vec<u8>) -> Result<(), Error> {
        if index >= self.sources.len() {
            return Err(Error::Fec("source index out of bounds"));
        }
        if self.sources[index].is_none() {
            self.sources[index] = Some(data);
            self.received_sources += 1;
        }
        Ok(())
    }

    /// Insert a received repair symbol. Duplicate seeds are ignored.
    pub fn add_repair(&mut self, seed: u32, coded: Vec<u8>) -> Result<(), Error> {
        if coded.len() < SYMBOL_LENGTH_SIZE {
            return Err(Error::Fec("repair symbol shorter than 2 bytes"));
        }
        if !self.repairs.iter().any(|r| r.seed == seed) {
            self.repairs.push(RepairSymbol { seed, coded });
        }
        Ok(())
    }

    /// Attempt to decode any missing sources. Returns `Ok(true)` once complete.
    pub fn try_decode(&mut self) -> Result<bool, Error> {
        if self.is_complete() {
            return Ok(true);
        }
        let solved = decode_generation(&mut self.sources, &self.repairs, self.mode)?;
        if solved {
            self.received_sources = self.sources.len();
        }
        Ok(solved)
    }

    /// Borrow the source slots.
    #[inline]
    pub fn sources(&self) -> &[Option<Vec<u8>>] {
        &self.sources
    }

    /// Consume the block and return all `k` recovered sources, or `None` if incomplete.
    pub fn into_sources(self) -> Option<Vec<Vec<u8>>> {
        if !self.is_complete() {
            return None;
        }
        self.sources.into_iter().collect()
    }
}

/// Split `data` into `n` equal-length zero-padded pieces (used by §3.7 handshake pieces).
pub fn split_padded(data: &[u8], n: usize) -> Result<Vec<Vec<u8>>, Error> {
    if n == 0 {
        return Err(Error::Fec("piece count must be non-zero"));
    }
    let piece_len = data.len().div_ceil(n);
    let mut padded = vec![0u8; n * piece_len];
    padded[..data.len()].copy_from_slice(data);
    Ok(padded.chunks(piece_len).map(|c| c.to_vec()).collect())
}

/// Split an ML-KEM-768 encapsulation key (1184B -> 14 pieces) or ciphertext
/// (1088B -> 13 pieces) into 89-byte zero-padded pieces (§6).
pub fn split_kem_pieces(data: &[u8]) -> Vec<Vec<u8>> {
    let n = data.len().div_ceil(KEM_PIECE_LEN);
    let mut padded = vec![0u8; n * KEM_PIECE_LEN];
    padded[..data.len()].copy_from_slice(data);
    padded.chunks(KEM_PIECE_LEN).map(|c| c.to_vec()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gf256_identities() {
        for a in 1u8..=255 {
            assert_eq!(gf_mul(a, 0), 0);
            assert_eq!(gf_mul(0, a), 0);
            assert_eq!(gf_mul(a, 1), a);
            assert_eq!(gf_mul(1, a), a);
            let inv = gf_inv(a);
            assert_ne!(inv, 0);
            assert_eq!(gf_mul(a, inv), 1);
            assert_eq!(gf_mul(inv, a), 1);
        }
        assert_eq!(gf_inv(0), 0);
    }

    #[test]
    fn coefficient_generators_never_zero() {
        for seed in [0u32, 1, 42, 0xdead_beef, u32::MAX] {
            let xs = xorshift_coefficients(seed, 64);
            assert_eq!(xs.len(), 64);
            assert!(xs.iter().all(|&c| c != 0));

            let sm = splitmix_coefficients(seed, 64);
            assert_eq!(sm.len(), 64);
            assert!(sm.iter().all(|&c| c != 0));
        }
    }

    #[test]
    fn fec_recovers_variable_length_sources_xorshift_and_splitmix() {
        let raw_sources: Vec<Vec<u8>> = (0..10)
            .map(|i| {
                (0..(17 + i * 13))
                    .map(|b| ((b + i * 31) & 0xff) as u8)
                    .collect()
            })
            .collect();
        let refs: Vec<&[u8]> = raw_sources.iter().map(Vec::as_slice).collect();

        for mode in [CoeffMode::Xorshift, CoeffMode::Splitmix] {
            let mut block = FecBlock::new(raw_sources.len(), mode);
            // Drop indices 1, 4, 7 (30% loss).
            for (i, s) in raw_sources.iter().enumerate() {
                if i != 1 && i != 4 && i != 7 {
                    block.add_source(i, s.clone()).unwrap();
                }
            }
            assert!(!block.try_decode().unwrap());

            for r_idx in 0..3u32 {
                let seed = repair_seed(7, r_idx);
                let coded = encode_repair(&refs, seed, mode);
                block.add_repair(seed, coded).unwrap();
            }
            assert!(block.try_decode().unwrap());
            assert_eq!(block.into_sources().unwrap(), raw_sources);
        }
    }

    #[test]
    fn fec_recovers_30_percent_random_loss_over_32_sources() {
        let k = 32usize;
        let raw_sources: Vec<Vec<u8>> = (0..k)
            .map(|i| vec![(i as u8).wrapping_mul(11).wrapping_add(5); 40 + (i % 19) * 3])
            .collect();
        let refs: Vec<&[u8]> = raw_sources.iter().map(Vec::as_slice).collect();

        // Deterministic PRNG loss pattern (~30% dropped: 10 of 32).
        let dropped = [0, 3, 6, 9, 13, 17, 20, 24, 28, 31];
        let mut block = FecBlock::new(k, CoeffMode::Xorshift);
        for (i, s) in raw_sources.iter().enumerate() {
            if !dropped.contains(&i) {
                block.add_source(i, s.clone()).unwrap();
            }
        }
        // Add 12 repairs (2 extra for full-rank margin over GF(256)).
        for r_idx in 0..12u32 {
            let seed = repair_seed(100, r_idx);
            let coded = encode_repair(&refs, seed, CoeffMode::Xorshift);
            block.add_repair(seed, coded).unwrap();
        }
        assert!(block.try_decode().unwrap());
        assert_eq!(block.into_sources().unwrap(), raw_sources);
    }

    #[test]
    fn kem_piece_splitting_and_recovery() {
        let ek: Vec<u8> = (0..1184).map(|i| (i * 7 + 1) as u8).collect();
        let pieces = split_kem_pieces(&ek);
        assert_eq!(pieces.len(), 14);
        assert!(pieces.iter().all(|p| p.len() == KEM_PIECE_LEN));

        let refs: Vec<&[u8]> = pieces.iter().map(Vec::as_slice).collect();
        let mut block = FecBlock::new(14, CoeffMode::Xorshift);
        for (i, p) in pieces.iter().enumerate().skip(4) {
            block.add_source(i, p.clone()).unwrap();
        }
        for r_idx in 0..6u32 {
            let seed = repair_seed(0, r_idx);
            block
                .add_repair(seed, encode_repair(&refs, seed, CoeffMode::Xorshift))
                .unwrap();
        }
        assert!(block.try_decode().unwrap());
        let rebuilt: Vec<u8> = block
            .into_sources()
            .unwrap()
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(&rebuilt[..1184], &ek[..]);
    }
}
