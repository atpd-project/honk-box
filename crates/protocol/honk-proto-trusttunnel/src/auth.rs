//! TrustTunnel Basic Auth and TLS `client_random_auth_key` helpers.

use aes::Aes128;
use aes::cipher::{BlockCipherEncrypt, KeyInit};
use base64::Engine as _;
use hkdf::Hkdf;
use honk_adapter::constant_time_eq;
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Length of a TLS `ClientHello.random` field.
pub const TLS_CLIENT_RANDOM_LEN: usize = 32;
/// Length of the random salt prefix in `client_random[0..16]`.
pub const CLIENT_RANDOM_SALT_LEN: usize = 16;
/// Length of the derived authentication tag in `client_random[16..32]`.
pub const CLIENT_RANDOM_TAG_LEN: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AuthError {
    #[error("client_random_auth_key must not be empty")]
    EmptyKey,
    #[error("client_random_auth_key must contain an even number of hex digits")]
    OddHexLength,
    #[error("client_random_auth_key contains invalid hex character")]
    InvalidHex,
}

/// Decoded shared secret used for `client_random_auth_key` handshake checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientRandomAuthKey {
    bytes: Vec<u8>,
}

impl ClientRandomAuthKey {
    /// Parse a hex-encoded `client_random_auth_key` (case-insensitive).
    pub fn from_hex(raw: &str) -> Result<Self, AuthError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(AuthError::EmptyKey);
        }
        if !trimmed.len().is_multiple_of(2) {
            return Err(AuthError::OddHexLength);
        }
        let mut bytes = Vec::with_capacity(trimmed.len() / 2);
        let raw_bytes = trimmed.as_bytes();
        for &[hi_byte, lo_byte] in raw_bytes.as_chunks::<2>().0 {
            let hi = decode_nibble(hi_byte).ok_or(AuthError::InvalidHex)?;
            let lo = decode_nibble(lo_byte).ok_or(AuthError::InvalidHex)?;
            bytes.push((hi << 4) | lo);
        }
        Ok(Self { bytes })
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Generate a 32-byte TLS `client_random` carrying a valid authentication
    /// tag for `sni` using a freshly generated 16-byte salt.
    pub fn generate_client_random(&self, sni: &str) -> [u8; TLS_CLIENT_RANDOM_LEN] {
        let mut salt = [0u8; CLIENT_RANDOM_SALT_LEN];
        rand::fill(&mut salt);
        self.build_client_random(sni, &salt)
    }

    /// Build a 32-byte TLS `client_random` from an explicit 16-byte salt and `sni`.
    pub fn build_client_random(
        &self,
        sni: &str,
        salt: &[u8; CLIENT_RANDOM_SALT_LEN],
    ) -> [u8; TLS_CLIENT_RANDOM_LEN] {
        let tag = derive_client_random_tag(self.as_bytes(), sni, salt);
        let mut random = [0u8; TLS_CLIENT_RANDOM_LEN];
        random[..CLIENT_RANDOM_SALT_LEN].copy_from_slice(salt);
        random[CLIENT_RANDOM_SALT_LEN..].copy_from_slice(&tag);
        random
    }

    /// Verify a 32-byte TLS `client_random` against `sni` in constant time.
    pub fn verify(&self, sni: &str, client_random: &[u8]) -> bool {
        verify_client_random_auth_key(self.as_bytes(), sni, client_random)
    }
}

fn decode_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Derive `client_random[16..32]`:
/// `AES-128-ECB(key = SHA256(SNI)[0..16], data = HKDF-SHA256(ikm = key, salt = salt)[0..16])`.
pub fn derive_client_random_tag(
    auth_key: &[u8],
    sni: &str,
    salt: &[u8; CLIENT_RANDOM_SALT_LEN],
) -> [u8; CLIENT_RANDOM_TAG_LEN] {
    let sni_hash = Sha256::digest(sni.trim().to_ascii_lowercase().as_bytes());
    let aes_key = &sni_hash[..16];

    let hk = Hkdf::<Sha256>::new(Some(salt), auth_key);
    let mut block = [0u8; CLIENT_RANDOM_TAG_LEN];
    hk.expand(&[], &mut block)
        .expect("16-byte HKDF-SHA256 output is always valid");

    let cipher = Aes128::new_from_slice(aes_key).expect("16-byte AES-128 key is always valid");
    cipher.encrypt_block((&mut block).into());
    block
}

/// Verify `client_random` against `auth_key` and `sni` in constant time.
pub fn verify_client_random_auth_key(auth_key: &[u8], sni: &str, client_random: &[u8]) -> bool {
    if auth_key.is_empty() || client_random.len() != TLS_CLIENT_RANDOM_LEN {
        return false;
    }
    let Ok(salt) =
        <&[u8; CLIENT_RANDOM_SALT_LEN]>::try_from(&client_random[..CLIENT_RANDOM_SALT_LEN])
    else {
        return false;
    };
    let expected = derive_client_random_tag(auth_key, sni, salt);
    constant_time_eq(&expected, &client_random[CLIENT_RANDOM_SALT_LEN..])
}

/// Encode `username:password` into an HTTP `Proxy-Authorization` header value.
pub fn encode_basic_auth(username: &str, password: &str) -> String {
    let raw = format!("{username}:{password}");
    let encoded = base64::engine::general_purpose::STANDARD.encode(raw.as_bytes());
    format!("Basic {encoded}")
}

/// Verify a `Proxy-Authorization` header value against expected values in constant time.
pub fn verify_basic_auth(header_value: &str, expected_headers: &[(String, String)]) -> bool {
    let presented = header_value.as_bytes();
    let mut matched = false;
    for (_, expected) in expected_headers {
        matched |= constant_time_eq(presented, expected.as_bytes());
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_random_auth_key_round_trip_and_rejections() {
        let key = ClientRandomAuthKey::from_hex("deadBEEF01020304").expect("valid hex");
        let salt = [7u8; CLIENT_RANDOM_SALT_LEN];
        let random = key.build_client_random("Example.COM", &salt);

        assert!(key.verify("example.com", &random));
        assert!(key.verify("Example.COM", &random));
        assert!(!key.verify("other.example", &random));

        let mut tampered = random;
        tampered[20] ^= 0x01;
        assert!(!key.verify("example.com", &tampered));
        assert!(!key.verify("example.com", &random[..31]));

        assert_eq!(ClientRandomAuthKey::from_hex(""), Err(AuthError::EmptyKey));
        assert_eq!(
            ClientRandomAuthKey::from_hex("abc"),
            Err(AuthError::OddHexLength)
        );
        assert_eq!(
            ClientRandomAuthKey::from_hex("zz"),
            Err(AuthError::InvalidHex)
        );
    }

    #[test]
    fn basic_auth_encoding_and_constant_time_verify() {
        let header = encode_basic_auth("alice", "secret");
        assert_eq!(header, "Basic YWxpY2U6c2VjcmV0");
        let allowed = vec![("alice".to_owned(), header.clone())];
        assert!(verify_basic_auth(&header, &allowed));
        assert!(!verify_basic_auth("Basic YWxpY2U6d3Jvbmc=", &allowed));
    }
}
