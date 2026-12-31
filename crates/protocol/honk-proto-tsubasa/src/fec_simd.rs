//! SIMD-accelerated GF(256) (`0x11D`) multiply-accumulate kernels.
//!
//! Uses 4-bit nibble lookup tables (`pshufb` on x86_64 SSSE3/AVX2 and
//! `vqtbl1q_u8` on aarch64 NEON) with runtime CPU feature detection and a
//! safe scalar fallback for tails and all other targets.

/// Multiply two GF(256) elements modulo `0x11D` at compile time.
const fn gf_mul_const(mut a: u8, mut b: u8) -> u8 {
    let mut prod = 0u8;
    let mut i = 0;
    while i < 8 {
        if (b & 1) != 0 {
            prod ^= a;
        }
        let carry = (a & 0x80) != 0;
        a <<= 1;
        if carry {
            a ^= 0x1D;
        }
        b >>= 1;
        i += 1;
    }
    prod
}

const fn build_low_tables() -> [[u8; 16]; 256] {
    let mut tables = [[0u8; 16]; 256];
    let mut coeff = 0usize;
    while coeff < 256 {
        let mut nib = 0usize;
        while nib < 16 {
            tables[coeff][nib] = gf_mul_const(nib as u8, coeff as u8);
            nib += 1;
        }
        coeff += 1;
    }
    tables
}

const fn build_high_tables() -> [[u8; 16]; 256] {
    let mut tables = [[0u8; 16]; 256];
    let mut coeff = 0usize;
    while coeff < 256 {
        let mut nib = 0usize;
        while nib < 16 {
            tables[coeff][nib] = gf_mul_const((nib as u8) << 4, coeff as u8);
            nib += 1;
        }
        coeff += 1;
    }
    tables
}

/// Precomputed 16-byte low-nibble multiplication tables for every `coeff` in `0..=255`.
static LOW_TABLES: [[u8; 16]; 256] = build_low_tables();

/// Precomputed 16-byte high-nibble multiplication tables for every `coeff` in `0..=255`.
static HIGH_TABLES: [[u8; 16]; 256] = build_high_tables();

/// Scalar fallback for `dst[i] ^= gf_mul(src[i], coeff)`.
///
/// # Panics
/// Panics if `dst.len() < src.len()`.
#[inline]
pub fn gf_mul_add_scalar(dst: &mut [u8], src: &[u8], coeff: u8) {
    assert!(dst.len() >= src.len(), "dst slice shorter than src slice");
    if coeff == 0 || src.is_empty() {
        return;
    }
    if coeff == 1 {
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            *d ^= s;
        }
        return;
    }
    let lo = &LOW_TABLES[usize::from(coeff)];
    let hi = &HIGH_TABLES[usize::from(coeff)];
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d ^= lo[usize::from(s & 0x0F)] ^ hi[usize::from(s >> 4)];
    }
}

/// Compute `dst[i] ^= gf_mul(src[i], coeff)` for each byte in `src`, dispatching
/// to the fastest SIMD kernel available on the current CPU.
///
/// # Panics
/// Panics if `dst.len() < src.len()`.
#[inline]
pub fn gf_mul_add_slice_simd(dst: &mut [u8], src: &[u8], coeff: u8) {
    assert!(dst.len() >= src.len(), "dst slice shorter than src slice");
    let len = src.len();
    if len == 0 || coeff == 0 {
        return;
    }
    let dst = &mut dst[..len];

    if coeff == 1 {
        gf_xor_slice_simd(dst, src);
        return;
    }

    let lo = &LOW_TABLES[usize::from(coeff)];
    let hi = &HIGH_TABLES[usize::from(coeff)];

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if len >= 32 && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 is verified at runtime and `dst.len() == src.len() == len`.
            unsafe { gf_mul_add_avx2(dst, src, lo, hi) };
            return;
        }
        if len >= 16 && std::arch::is_x86_feature_detected!("ssse3") {
            // SAFETY: SSSE3 is verified at runtime and `dst.len() == src.len() == len`.
            unsafe { gf_mul_add_ssse3(dst, src, lo, hi) };
            return;
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        if len >= 16 {
            // SAFETY: NEON is mandatory on aarch64 and `dst.len() == src.len() == len`.
            unsafe { gf_mul_add_neon(dst, src, lo, hi) };
            return;
        }
    }

    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d ^= lo[usize::from(s & 0x0F)] ^ hi[usize::from(s >> 4)];
    }
}

#[inline]
fn gf_xor_slice_simd(dst: &mut [u8], src: &[u8]) {
    let len = src.len();

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if len >= 32 && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 is verified at runtime and `dst.len() == src.len()`.
            unsafe { gf_xor_avx2(dst, src) };
            return;
        }
    }

    // Portable 8-byte word XOR with byte tail.
    let mut i = 0;
    while i + 8 <= len {
        let mut d = u64::from_ne_bytes(dst[i..i + 8].try_into().expect("8 bytes"));
        let s = u64::from_ne_bytes(src[i..i + 8].try_into().expect("8 bytes"));
        d ^= s;
        dst[i..i + 8].copy_from_slice(&d.to_ne_bytes());
        i += 8;
    }
    while i < len {
        dst[i] ^= src[i];
        i += 1;
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn gf_xor_avx2(dst: &mut [u8], src: &[u8]) {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    let len = src.len();
    let mut i = 0;
    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` and both slices have length `len`.
        unsafe {
            let s = _mm256_loadu_si256(src.as_ptr().add(i).cast::<__m256i>());
            let d = _mm256_loadu_si256(dst.as_ptr().add(i).cast::<__m256i>());
            _mm256_storeu_si256(
                dst.as_mut_ptr().add(i).cast::<__m256i>(),
                _mm256_xor_si256(d, s),
            );
        }
        i += 32;
    }
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len`.
        unsafe {
            let s = _mm_loadu_si128(src.as_ptr().add(i).cast::<__m128i>());
            let d = _mm_loadu_si128(dst.as_ptr().add(i).cast::<__m128i>());
            _mm_storeu_si128(
                dst.as_mut_ptr().add(i).cast::<__m128i>(),
                _mm_xor_si128(d, s),
            );
        }
        i += 16;
    }
    while i < len {
        dst[i] ^= src[i];
        i += 1;
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn gf_mul_add_avx2(dst: &mut [u8], src: &[u8], lo: &[u8; 16], hi: &[u8; 16]) {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    let len = src.len();
    // SAFETY: `lo` and `hi` are 16-byte arrays.
    let (lo_128, hi_128, lo_256, hi_256, mask_256, mask_128) = unsafe {
        let lo_128 = _mm_loadu_si128(lo.as_ptr().cast::<__m128i>());
        let hi_128 = _mm_loadu_si128(hi.as_ptr().cast::<__m128i>());
        let lo_256 = _mm256_broadcastsi128_si256(lo_128);
        let hi_256 = _mm256_broadcastsi128_si256(hi_128);
        let mask_256 = _mm256_set1_epi8(0x0F);
        let mask_128 = _mm_set1_epi8(0x0F);
        (lo_128, hi_128, lo_256, hi_256, mask_256, mask_128)
    };

    let mut i = 0;
    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` and both slices have length `len`.
        unsafe {
            let s = _mm256_loadu_si256(src.as_ptr().add(i).cast::<__m256i>());
            let d = _mm256_loadu_si256(dst.as_ptr().add(i).cast::<__m256i>());
            let s_lo = _mm256_and_si256(s, mask_256);
            let s_hi = _mm256_and_si256(_mm256_srli_epi16(s, 4), mask_256);
            let p_lo = _mm256_shuffle_epi8(lo_256, s_lo);
            let p_hi = _mm256_shuffle_epi8(hi_256, s_hi);
            let res = _mm256_xor_si256(d, _mm256_xor_si256(p_lo, p_hi));
            _mm256_storeu_si256(dst.as_mut_ptr().add(i).cast::<__m256i>(), res);
        }
        i += 32;
    }

    // Handle 16..31 byte tail with SSSE3 (guaranteed by AVX2).
    if i + 16 <= len {
        // SAFETY: `i + 16 <= len`.
        unsafe {
            let s = _mm_loadu_si128(src.as_ptr().add(i).cast::<__m128i>());
            let d = _mm_loadu_si128(dst.as_ptr().add(i).cast::<__m128i>());
            let s_lo = _mm_and_si128(s, mask_128);
            let s_hi = _mm_and_si128(_mm_srli_epi16(s, 4), mask_128);
            let p_lo = _mm_shuffle_epi8(lo_128, s_lo);
            let p_hi = _mm_shuffle_epi8(hi_128, s_hi);
            let res = _mm_xor_si128(d, _mm_xor_si128(p_lo, p_hi));
            _mm_storeu_si128(dst.as_mut_ptr().add(i).cast::<__m128i>(), res);
        }
        i += 16;
    }

    while i < len {
        let s = src[i];
        dst[i] ^= lo[usize::from(s & 0x0F)] ^ hi[usize::from(s >> 4)];
        i += 1;
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "ssse3")]
unsafe fn gf_mul_add_ssse3(dst: &mut [u8], src: &[u8], lo: &[u8; 16], hi: &[u8; 16]) {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    let len = src.len();
    // SAFETY: `lo` and `hi` are 16-byte arrays.
    let (lo_128, hi_128, mask_128) = unsafe {
        (
            _mm_loadu_si128(lo.as_ptr().cast::<__m128i>()),
            _mm_loadu_si128(hi.as_ptr().cast::<__m128i>()),
            _mm_set1_epi8(0x0F),
        )
    };

    let mut i = 0;
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` and both slices have length `len`.
        unsafe {
            let s = _mm_loadu_si128(src.as_ptr().add(i).cast::<__m128i>());
            let d = _mm_loadu_si128(dst.as_ptr().add(i).cast::<__m128i>());
            let s_lo = _mm_and_si128(s, mask_128);
            let s_hi = _mm_and_si128(_mm_srli_epi16(s, 4), mask_128);
            let p_lo = _mm_shuffle_epi8(lo_128, s_lo);
            let p_hi = _mm_shuffle_epi8(hi_128, s_hi);
            let res = _mm_xor_si128(d, _mm_xor_si128(p_lo, p_hi));
            _mm_storeu_si128(dst.as_mut_ptr().add(i).cast::<__m128i>(), res);
        }
        i += 16;
    }

    while i < len {
        let s = src[i];
        dst[i] ^= lo[usize::from(s & 0x0F)] ^ hi[usize::from(s >> 4)];
        i += 1;
    }
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn gf_mul_add_neon(dst: &mut [u8], src: &[u8], lo: &[u8; 16], hi: &[u8; 16]) {
    use std::arch::aarch64::*;

    let len = src.len();
    // SAFETY: `lo` and `hi` are 16-byte arrays.
    let (lo_vec, hi_vec, mask_0f) = unsafe {
        (
            vld1q_u8(lo.as_ptr()),
            vld1q_u8(hi.as_ptr()),
            vdupq_n_u8(0x0F),
        )
    };

    let mut i = 0;
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` and both slices have length `len`.
        unsafe {
            let s = vld1q_u8(src.as_ptr().add(i));
            let d = vld1q_u8(dst.as_ptr().add(i));
            let s_lo = vandq_u8(s, mask_0f);
            let s_hi = vshrq_n_u8(s, 4);
            let p_lo = vqtbl1q_u8(lo_vec, s_lo);
            let p_hi = vqtbl1q_u8(hi_vec, s_hi);
            let res = veorq_u8(d, veorq_u8(p_lo, p_hi));
            vst1q_u8(dst.as_mut_ptr().add(i), res);
        }
        i += 16;
    }

    while i < len {
        let s = src[i];
        dst[i] ^= lo[usize::from(s & 0x0F)] ^ hi[usize::from(s >> 4)];
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fec::gf_mul;

    #[test]
    fn const_nibble_tables_match_gf_mul_exhaustively() {
        for coeff in 0u8..=255 {
            let lo = &LOW_TABLES[usize::from(coeff)];
            let hi = &HIGH_TABLES[usize::from(coeff)];
            for x in 0u8..=255 {
                let via_nibble = lo[usize::from(x & 0x0F)] ^ hi[usize::from(x >> 4)];
                assert_eq!(via_nibble, gf_mul(x, coeff), "coeff={coeff} x={x}");
            }
        }
    }

    #[test]
    fn simd_matches_scalar_all_coeffs_and_lengths() {
        // Deterministic source and initial destination buffers of length 518
        // (we also slice at offset 1 to test unaligned pointers).
        let src_buf: Vec<u8> = (0..520).map(|i| ((i * 131 + 17) & 0xFF) as u8).collect();
        let init_dst: Vec<u8> = (0..520).map(|i| ((i * 73 + 91) & 0xFF) as u8).collect();

        // Exhaustive check across all 256 coefficients for representative
        // lengths covering 0, sub-16, 16..31, 32..63, unaligned, and 517.
        let key_lengths = [
            0, 1, 2, 7, 15, 16, 17, 23, 31, 32, 33, 47, 48, 63, 64, 65, 129, 255, 517,
        ];
        for coeff in 0u8..=255 {
            for &len in &key_lengths {
                let mut dst_simd = init_dst[1..1 + len].to_vec();
                let mut dst_ref = init_dst[1..1 + len].to_vec();
                let src = &src_buf[1..1 + len];

                gf_mul_add_slice_simd(&mut dst_simd, src, coeff);
                for (d, &s) in dst_ref.iter_mut().zip(src.iter()) {
                    *d ^= gf_mul(s, coeff);
                }
                assert_eq!(dst_simd, dst_ref, "coeff={coeff} len={len}");
            }
        }

        // Exhaustive check across every single length 0..=517 with varied coeffs.
        for len in 0..=517 {
            let coeff = ((len * 37 + 1) & 0xFF) as u8;
            let mut dst_simd = init_dst[..len].to_vec();
            let mut dst_scalar = init_dst[..len].to_vec();
            let src = &src_buf[..len];

            gf_mul_add_slice_simd(&mut dst_simd, src, coeff);
            gf_mul_add_scalar(&mut dst_scalar, src, coeff);
            assert_eq!(dst_simd, dst_scalar, "len={len} coeff={coeff}");
        }
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[test]
    fn ssse3_and_avx2_direct_parity() {
        let src: Vec<u8> = (0..131).map(|i| ((i * 53 + 3) & 0xFF) as u8).collect();
        let init: Vec<u8> = (0..131).map(|i| ((i * 19 + 7) & 0xFF) as u8).collect();

        for coeff in [0u8, 1, 2, 17, 128, 255] {
            let lo = &LOW_TABLES[usize::from(coeff)];
            let hi = &HIGH_TABLES[usize::from(coeff)];
            let mut expected = init.clone();
            gf_mul_add_scalar(&mut expected, &src, coeff);

            if std::arch::is_x86_feature_detected!("ssse3") {
                let mut out = init.clone();
                // SAFETY: SSSE3 checked at runtime.
                unsafe { gf_mul_add_ssse3(&mut out, &src, lo, hi) };
                assert_eq!(out, expected, "ssse3 coeff={coeff}");
            }
            if std::arch::is_x86_feature_detected!("avx2") {
                let mut out = init.clone();
                // SAFETY: AVX2 checked at runtime.
                unsafe { gf_mul_add_avx2(&mut out, &src, lo, hi) };
                assert_eq!(out, expected, "avx2 coeff={coeff}");
            }
        }
    }
}
