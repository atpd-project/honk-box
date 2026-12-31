//! Outer obfuscation (§7) and short-header obfuscation (§7.1).

use aes::Aes256;
use aes::cipher::{BlockCipherEncrypt, KeyInit};
use rand::RngExt as _;
use sha2::{Digest, Sha256};

use crate::Error;
use crate::crypto::{PSK_LEN, SHORT_HEADER_LEN};

/// TLS application-data record type byte (`0x17`).
pub const TLS_APP_DATA: u8 = 0x17;
/// TLS legacy record version (`0x0303`).
pub const TLS_LEGACY_VERSION: u16 = 0x0303;
/// Length of the 5-byte TLS application-data prefix.
pub const TLS_PREFIX_LEN: usize = 5;
/// Length of the random nonce in long obfuscation (§7).
pub const OBFS_NONCE_LEN: usize = 12;
/// Total overhead of long obfuscation (`prefix[5] | nonce[12]`).
pub const LONG_OBFS_OVERHEAD: usize = TLS_PREFIX_LEN + OBFS_NONCE_LEN;

const OBFS_KEY_LABEL: &[u8] = b"tsubasa-obfs-v1\0";

/// Prefix style for long obfuscation (§7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObfsPrefix {
    /// 5 random bytes.
    Random,
    /// TLS application-data record header (`0x17 0x03 0x03 | len u16`).
    Tls,
}

/// Precomputed AES-256 block cipher for Tsubasa §7 / §7.1 obfuscation.
#[derive(Clone)]
pub struct ObfsKey {
    cipher: Aes256,
}

impl std::fmt::Debug for ObfsKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ObfsKey").finish_non_exhaustive()
    }
}

impl ObfsKey {
    /// Derive the obfuscation key `SHA-256("tsubasa-obfs-v1\0" || psk)` (§7).
    pub fn from_psk(psk: &[u8; PSK_LEN]) -> Self {
        let mut h = Sha256::new();
        h.update(OBFS_KEY_LABEL);
        h.update(psk);
        let key: [u8; 32] = h.finalize().into();
        let cipher = Aes256::new_from_slice(&key).expect("32-byte AES-256 key");
        Self { cipher }
    }

    /// Wrap an arbitrary datagram (handshake or long-header data packet) with
    /// §7 AES-256-CTR obfuscation using a caller-supplied 12-byte `nonce`.
    pub fn wrap_long(
        &self,
        datagram: &[u8],
        prefix: ObfsPrefix,
        nonce: &[u8; OBFS_NONCE_LEN],
    ) -> Vec<u8> {
        let mut out = vec![0u8; LONG_OBFS_OVERHEAD + datagram.len()];
        match prefix {
            ObfsPrefix::Random => {
                rand::rng().fill(&mut out[..TLS_PREFIX_LEN]);
            }
            ObfsPrefix::Tls => {
                write_tls_prefix(&mut out[..TLS_PREFIX_LEN], OBFS_NONCE_LEN + datagram.len());
            }
        }
        out[TLS_PREFIX_LEN..LONG_OBFS_OVERHEAD].copy_from_slice(nonce);
        self.apply_ctr(nonce, datagram, &mut out[LONG_OBFS_OVERHEAD..]);
        out
    }

    /// Wrap an arbitrary datagram with §7 AES-256-CTR obfuscation and a fresh
    /// random 12-byte nonce.
    pub fn wrap_long_random(&self, datagram: &[u8], prefix: ObfsPrefix) -> Vec<u8> {
        let mut nonce = [0u8; OBFS_NONCE_LEN];
        rand::rng().fill(&mut nonce);
        self.wrap_long(datagram, prefix, &nonce)
    }

    /// Unwrap a §7 obfuscated datagram. The 5-byte prefix is always discarded
    /// without inspection.
    pub fn unwrap_long(&self, wire: &[u8]) -> Result<Vec<u8>, Error> {
        if wire.len() < LONG_OBFS_OVERHEAD {
            return Err(Error::Malformed(
                "obfuscated datagram shorter than 17-byte header",
            ));
        }
        let nonce: &[u8; OBFS_NONCE_LEN] = wire[TLS_PREFIX_LEN..LONG_OBFS_OVERHEAD]
            .try_into()
            .expect("12-byte obfs nonce");
        let body = &wire[LONG_OBFS_OVERHEAD..];
        let mut out = vec![0u8; body.len()];
        self.apply_ctr(nonce, body, &mut out);
        Ok(out)
    }

    /// Wrap a short-header data packet (§7.1): masks the 8-byte header using
    /// `AES-256(key, sealed[..12] || 0x00000000)` and optionally prepends a
    /// 5-byte TLS application-data record header.
    pub fn wrap_short(&self, short_packet: &[u8], tls_prefix: bool) -> Result<Vec<u8>, Error> {
        if short_packet.len() < SHORT_HEADER_LEN + OBFS_NONCE_LEN {
            return Err(Error::Malformed(
                "short packet too short for header mask sample",
            ));
        }
        let prefix_len = if tls_prefix { TLS_PREFIX_LEN } else { 0 };
        let mut out = vec![0u8; prefix_len + short_packet.len()];
        if tls_prefix {
            write_tls_prefix(&mut out[..TLS_PREFIX_LEN], short_packet.len());
        }
        out[prefix_len..].copy_from_slice(short_packet);
        self.mask_short_header_in_place(&mut out[prefix_len..])?;
        Ok(out)
    }

    /// Unwrap a short-header obfuscated packet (§7.1). Automatically strips a
    /// leading 5-byte TLS application-data prefix when its length matches the
    /// remaining datagram length.
    pub fn unwrap_short(&self, wire: &[u8]) -> Result<Vec<u8>, Error> {
        let body = if has_tls_prefix(wire) {
            &wire[TLS_PREFIX_LEN..]
        } else {
            wire
        };
        if body.len() < SHORT_HEADER_LEN + OBFS_NONCE_LEN {
            return Err(Error::Malformed(
                "short obfuscated packet too short for header mask sample",
            ));
        }
        let mut out = body.to_vec();
        self.mask_short_header_in_place(&mut out)?;
        Ok(out)
    }

    /// XOR-mask (or unmask) the 8-byte short header in place using the first
    /// 12 bytes of the sealed payload immediately following the header (§7.1).
    pub fn mask_short_header_in_place(&self, short_packet: &mut [u8]) -> Result<(), Error> {
        if short_packet.len() < SHORT_HEADER_LEN + OBFS_NONCE_LEN {
            return Err(Error::Malformed(
                "short packet too short for header mask sample",
            ));
        }
        let mut block = [0u8; 16];
        block[..OBFS_NONCE_LEN]
            .copy_from_slice(&short_packet[SHORT_HEADER_LEN..SHORT_HEADER_LEN + OBFS_NONCE_LEN]);
        self.cipher.encrypt_block((&mut block).into());
        for i in 0..SHORT_HEADER_LEN {
            short_packet[i] ^= block[i];
        }
        Ok(())
    }

    /// AES-256-CTR matching Go's `crypto/cipher.NewCTR` with initial counter
    /// block `nonce[12] || 0x00000000` incremented as a 128-bit big-endian int.
    fn apply_ctr(&self, nonce: &[u8; OBFS_NONCE_LEN], src: &[u8], dst: &mut [u8]) {
        debug_assert_eq!(src.len(), dst.len());
        let mut ctr_block = [0u8; 16];
        ctr_block[..OBFS_NONCE_LEN].copy_from_slice(nonce);

        let mut offset = 0;
        while offset < src.len() {
            let mut keystream = ctr_block;
            self.cipher.encrypt_block((&mut keystream).into());
            let take = (src.len() - offset).min(16);
            for i in 0..take {
                dst[offset + i] = src[offset + i] ^ keystream[i];
            }
            offset += take;
            increment_be128(&mut ctr_block);
        }
    }
}

/// Write a 5-byte TLS 1.2 application-data record header (`0x17 0x03 0x03 | len u16`).
#[inline]
pub fn write_tls_prefix(dst: &mut [u8], payload_len: usize) {
    debug_assert_eq!(dst.len(), TLS_PREFIX_LEN);
    dst[0] = TLS_APP_DATA;
    dst[1..3].copy_from_slice(&TLS_LEGACY_VERSION.to_be_bytes());
    dst[3..5].copy_from_slice(&(payload_len as u16).to_be_bytes());
}

/// Return `true` if `wire` begins with a 5-byte TLS application-data record
/// header whose length field equals `wire.len() - 5` (§7.1).
#[inline]
pub fn has_tls_prefix(wire: &[u8]) -> bool {
    if wire.len() < TLS_PREFIX_LEN {
        return false;
    }
    wire[0] == TLS_APP_DATA
        && u16::from_be_bytes([wire[1], wire[2]]) == TLS_LEGACY_VERSION
        && usize::from(u16::from_be_bytes([wire[3], wire[4]])) == wire.len() - TLS_PREFIX_LEN
}

#[inline]
fn increment_be128(block: &mut [u8; 16]) {
    for b in block.iter_mut().rev() {
        let (next, overflow) = b.overflowing_add(1);
        *b = next;
        if !overflow {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_obfs_round_trip_both_prefixes() {
        let psk = [0x42u8; 32];
        let key = ObfsKey::from_psk(&psk);
        let payload: Vec<u8> = (0..137).map(|i| i as u8).collect();
        let nonce = [0x11u8; 12];

        let wrapped_tls = key.wrap_long(&payload, ObfsPrefix::Tls, &nonce);
        assert!(has_tls_prefix(&wrapped_tls));
        assert_eq!(wrapped_tls.len(), LONG_OBFS_OVERHEAD + payload.len());
        assert_eq!(key.unwrap_long(&wrapped_tls).unwrap(), payload);

        let wrapped_rand = key.wrap_long(&payload, ObfsPrefix::Random, &nonce);
        assert_eq!(wrapped_rand.len(), LONG_OBFS_OVERHEAD + payload.len());
        assert_eq!(key.unwrap_long(&wrapped_rand).unwrap(), payload);
        // Same nonce + payload produces identical ciphertext body regardless of prefix.
        assert_eq!(
            &wrapped_tls[LONG_OBFS_OVERHEAD..],
            &wrapped_rand[LONG_OBFS_OVERHEAD..]
        );
    }

    #[test]
    fn short_obfs_round_trip_with_and_without_tls_prefix() {
        let psk = [0x99u8; 32];
        let key = ObfsKey::from_psk(&psk);
        let mut packet = vec![0u8; SHORT_HEADER_LEN + 32];
        for (i, b) in packet.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(7).wrapping_add(3);
        }

        let wrapped_plain = key.wrap_short(&packet, false).unwrap();
        assert_eq!(wrapped_plain.len(), packet.len());
        assert_ne!(
            &wrapped_plain[..SHORT_HEADER_LEN],
            &packet[..SHORT_HEADER_LEN]
        );
        assert_eq!(
            &wrapped_plain[SHORT_HEADER_LEN..],
            &packet[SHORT_HEADER_LEN..]
        );
        assert_eq!(key.unwrap_short(&wrapped_plain).unwrap(), packet);

        let wrapped_tls = key.wrap_short(&packet, true).unwrap();
        assert_eq!(wrapped_tls.len(), TLS_PREFIX_LEN + packet.len());
        assert!(has_tls_prefix(&wrapped_tls));
        assert_eq!(key.unwrap_short(&wrapped_tls).unwrap(), packet);
    }

    #[test]
    fn short_obfs_rejects_too_short_input() {
        let key = ObfsKey::from_psk(&[1u8; 32]);
        assert!(key.wrap_short(&[0u8; 19], false).is_err());
        assert!(key.unwrap_short(&[0u8; 19]).is_err());
        assert!(key.unwrap_long(&[0u8; 16]).is_err());
    }
}
