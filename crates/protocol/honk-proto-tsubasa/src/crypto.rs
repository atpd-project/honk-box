//! Cryptography, handshake sealing, X25519/ML-KEM-768 key schedule, data packet
//! AEAD (long & short headers), `in place of` proofs, and 8128-packet replay
//! window for Tsubasa v2 (PROTOCOL.md §§2–4, §5.8, §6, §8.1).

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{
    Algorithm as Argon2Algorithm, Argon2, Params as Argon2Params, Version as Argon2Version,
};
use boring::mlkem::{Algorithm as MlKemAlgorithm, MlKemPrivateKey, MlKemPublicKey};
use hkdf::Hkdf;
use rand::RngExt as _;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519StaticSecret};

use crate::Error;
use crate::caps::CAP_PQ;
use crate::wire::{KeepaliveBody, OuterFrame, OuterPacket};

/// Pre-shared key length (32 bytes, §2).
pub const PSK_LEN: usize = 32;
/// X25519 public/private key length (32 bytes).
pub const X25519_KEY_LEN: usize = 32;
/// ML-KEM-768 encapsulation key length (1184 bytes, FIPS 203).
pub const MLKEM768_EK_LEN: usize = 1184;
/// ML-KEM-768 ciphertext length (1088 bytes, FIPS 203).
pub const MLKEM768_CT_LEN: usize = 1088;
/// ML-KEM-768 shared secret length (32 bytes, FIPS 203).
pub const MLKEM768_SS_LEN: usize = 32;

/// AES-256-GCM nonce length (12 bytes).
pub const NONCE_LEN: usize = 12;
/// AES-256-GCM authentication tag length (16 bytes).
pub const TAG_LEN: usize = 16;
/// Session ID length (4 bytes).
pub const SESSION_ID_LEN: usize = 4;

/// Long data packet header length: `session_id u32 | counter u64` (§4).
pub const LONG_HEADER_LEN: usize = 12;
/// Short data packet header length: `session_id u32 | flags u8 | number_lo u24` (§4.2).
pub const SHORT_HEADER_LEN: usize = 8;
/// Long data packet overhead (12B header + 16B GCM tag = 28B, §4).
pub const LONG_OVERHEAD: usize = LONG_HEADER_LEN + TAG_LEN;
/// Short data packet overhead (8B header + 16B GCM tag = 24B, §4.2).
pub const SHORT_OVERHEAD: usize = SHORT_HEADER_LEN + TAG_LEN;

/// Maximum number of concurrent paths per session (`0..16`, §4.1).
pub const MAX_PATHS: usize = 16;
/// Key phase bit (bit 63 of the 64-bit counter, §4).
pub const PHASE_BIT: u64 = 1 << 63;
/// Bit width of the per-(phase, path) packet number (`bits 55..0`, §4).
pub const PACKET_NUMBER_BITS: u32 = 56;
/// Exclusive upper bound on packet numbers (`2^56`).
pub const PACKET_NUMBER_LIMIT: u64 = 1u64 << PACKET_NUMBER_BITS;
/// Bit width of the truncated packet number in short headers (§4.2).
pub const SHORT_NUMBER_BITS: u32 = 24;

/// Replay window size in packets (§4: 8128 numbers).
pub const REPLAY_WINDOW_SIZE: usize = 8128;
const REPLAY_BITMAP_BITS: usize = 8192;
const REPLAY_BITMAP_WORDS: usize = REPLAY_BITMAP_BITS / 64;

const PSK_SALT: &[u8; 16] = b"tsubasa-psk-v1\0\0";
const HANDSHAKE_INFO_PREFIX: &[u8] = b"tsubasa-handshake-v1|";
const HYBRID_INIT_PREFIX: &[u8] = b"tsubasa-hybrid-v1|init|";
const HYBRID_REPLY_PREFIX: &[u8] = b"tsubasa-hybrid-v1|reply|";
const HYBRID_HASH_PREFIX: &[u8] = b"tsubasa-hybrid-v1|";
const KEY_C2S_V0_PREFIX: &[u8] = b"tsubasa key c2s v0|";
const KEY_S2C_V0_PREFIX: &[u8] = b"tsubasa key s2c v0|";
const CHAIN_V1_PREFIX: &[u8] = b"tsubasa chain v1|";
const KEY_C2S_PQ_V1_PREFIX: &[u8] = b"tsubasa key c2s pq v1|";
const KEY_S2C_PQ_V1_PREFIX: &[u8] = b"tsubasa key s2c pq v1|";

/// Derive the 32-byte PSK from a password via Argon2id (§2):
/// `salt = "tsubasa-psk-v1\0\0"`, `t = 3`, `m = 65536 KiB (64 MiB)`, `p = 4`, `len = 32`.
pub fn derive_psk(password: &[u8]) -> [u8; PSK_LEN] {
    let params = Argon2Params::new(65536, 3, 4, Some(PSK_LEN)).expect("valid RFC 9106 params");
    let argon2 = Argon2::new(Argon2Algorithm::Argon2id, Argon2Version::V0x13, params);
    let mut out = [0u8; PSK_LEN];
    argon2
        .hash_password_into(password, PSK_SALT, &mut out)
        .expect("Argon2id derivation with valid params");
    out
}

/// HKDF-SHA256 `Extract(salt, ikm)` (§2).
#[inline]
pub fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    let (prk, _) = Hkdf::<Sha256>::extract(Some(salt), ikm);
    prk.into()
}

/// HKDF-SHA256 `Expand(prk, info, out.len())` (§2).
#[inline]
pub fn hkdf_expand(prk: &[u8], info: &[u8], out: &mut [u8]) -> Result<(), Error> {
    let hk = Hkdf::<Sha256>::from_prk(prk).map_err(|_| Error::Crypto("invalid HKDF PRK"))?;
    hk.expand(info, out)
        .map_err(|_| Error::Crypto("HKDF expand failed"))
}

/// HKDF-SHA256 `Expand(prk, parts[0] || parts[1] || ..., out.len())` (§2).
#[inline]
pub fn hkdf_expand_parts(prk: &[u8], parts: &[&[u8]], out: &mut [u8]) -> Result<(), Error> {
    let hk = Hkdf::<Sha256>::from_prk(prk).map_err(|_| Error::Crypto("invalid HKDF PRK"))?;
    hk.expand_multi_info(parts, out)
        .map_err(|_| Error::Crypto("HKDF expand_multi_info failed"))
}

// ---------------------------------------------------------------------------
// Handshake AEAD sealing & opening (§3.1, §3.2, §8.1)
// ---------------------------------------------------------------------------

/// Derive the AES-256-GCM key for handshake-init sealing (§3.1 / §8.1).
pub fn handshake_init_key(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    hybrid: bool,
) -> [u8; 32] {
    let mut key = [0u8; 32];
    if hybrid {
        hkdf_expand_parts(
            psk,
            &[HANDSHAKE_INFO_PREFIX, HYBRID_INIT_PREFIX, eph_c],
            &mut key,
        )
        .expect("32-byte HKDF expand");
    } else {
        hkdf_expand_parts(psk, &[HANDSHAKE_INFO_PREFIX, eph_c], &mut key)
            .expect("32-byte HKDF expand");
    }
    key
}

/// Derive the AES-256-GCM key for handshake-response sealing (§3.2 / §8.1).
pub fn handshake_response_key(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    eph_s: &[u8; X25519_KEY_LEN],
    hybrid: bool,
) -> [u8; 32] {
    let mut key = [0u8; 32];
    if hybrid {
        hkdf_expand_parts(
            psk,
            &[HANDSHAKE_INFO_PREFIX, HYBRID_REPLY_PREFIX, eph_c, eph_s],
            &mut key,
        )
        .expect("32-byte HKDF expand");
    } else {
        hkdf_expand_parts(psk, &[HANDSHAKE_INFO_PREFIX, eph_c, eph_s], &mut key)
            .expect("32-byte HKDF expand");
    }
    key
}

/// Seal a native UDP handshake-init datagram (§3.1):
/// `0x00000000 | ephC[32] | nonce[12] | AEAD(key, nonce, plaintext, aad = ephC)`.
pub fn seal_handshake_init(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
) -> Result<Vec<u8>, Error> {
    let key = handshake_init_key(psk, eph_c, false);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let sealed = cipher
        .encrypt(
            &Nonce::from(*nonce),
            Payload {
                msg: plaintext,
                aad: eph_c,
            },
        )
        .map_err(|_| Error::Crypto("handshake init seal failed"))?;

    let mut out = Vec::with_capacity(SESSION_ID_LEN + X25519_KEY_LEN + NONCE_LEN + sealed.len());
    out.extend_from_slice(&[0u8; SESSION_ID_LEN]);
    out.extend_from_slice(eph_c);
    out.extend_from_slice(nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// Open a native UDP handshake-init datagram (§3.1), returning `(ephC, plaintext)`.
pub fn open_handshake_init(
    psk: &[u8; PSK_LEN],
    datagram: &[u8],
) -> Result<([u8; X25519_KEY_LEN], Vec<u8>), Error> {
    let min_len = SESSION_ID_LEN + X25519_KEY_LEN + NONCE_LEN + TAG_LEN;
    if datagram.len() < min_len {
        return Err(Error::Malformed("handshake init datagram too short"));
    }
    if datagram[..SESSION_ID_LEN] != [0, 0, 0, 0] {
        return Err(Error::Malformed("handshake init missing zero session id"));
    }
    let eph_c: [u8; X25519_KEY_LEN] = datagram[4..36].try_into().expect("32 bytes");
    let nonce = Nonce::try_from(&datagram[36..48]).expect("12-byte nonce");
    let sealed = &datagram[48..];

    let key = handshake_init_key(psk, &eph_c, false);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let plaintext = cipher
        .decrypt(
            &nonce,
            Payload {
                msg: sealed,
                aad: &eph_c,
            },
        )
        .map_err(|_| Error::Crypto("handshake init authentication failed"))?;
    Ok((eph_c, plaintext))
}

/// Seal a native UDP handshake-response datagram (§3.2):
/// `ephS[32] | nonce[12] | AEAD(key, nonce, plaintext, aad = ephS)`.
pub fn seal_handshake_response(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    eph_s: &[u8; X25519_KEY_LEN],
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
) -> Result<Vec<u8>, Error> {
    let key = handshake_response_key(psk, eph_c, eph_s, false);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let sealed = cipher
        .encrypt(
            &Nonce::from(*nonce),
            Payload {
                msg: plaintext,
                aad: eph_s,
            },
        )
        .map_err(|_| Error::Crypto("handshake response seal failed"))?;

    let mut out = Vec::with_capacity(X25519_KEY_LEN + NONCE_LEN + sealed.len());
    out.extend_from_slice(eph_s);
    out.extend_from_slice(nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// Open a native UDP handshake-response datagram (§3.2), returning `(ephS, plaintext)`.
pub fn open_handshake_response(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    datagram: &[u8],
) -> Result<([u8; X25519_KEY_LEN], Vec<u8>), Error> {
    let min_len = X25519_KEY_LEN + NONCE_LEN + TAG_LEN;
    if datagram.len() < min_len {
        return Err(Error::Malformed("handshake response datagram too short"));
    }
    let eph_s: [u8; X25519_KEY_LEN] = datagram[..32].try_into().expect("32 bytes");
    let nonce = Nonce::try_from(&datagram[32..44]).expect("12-byte nonce");
    let sealed = &datagram[44..];

    let key = handshake_response_key(psk, eph_c, &eph_s, false);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let plaintext = cipher
        .decrypt(
            &nonce,
            Payload {
                msg: sealed,
                aad: &eph_s,
            },
        )
        .map_err(|_| Error::Crypto("handshake response authentication failed"))?;
    Ok((eph_s, plaintext))
}

/// Seal a hybrid handshake-init payload (`nonce || sealed`) with `aad = ephC || ek` (§8.1).
pub fn seal_hybrid_init_payload(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    ek: &[u8],
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
) -> Result<Vec<u8>, Error> {
    let key = handshake_init_key(psk, eph_c, true);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let mut aad = Vec::with_capacity(X25519_KEY_LEN + ek.len());
    aad.extend_from_slice(eph_c);
    aad.extend_from_slice(ek);
    let sealed = cipher
        .encrypt(
            &Nonce::from(*nonce),
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto("hybrid init seal failed"))?;
    let mut out = Vec::with_capacity(NONCE_LEN + sealed.len());
    out.extend_from_slice(nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// Open a hybrid handshake-init payload (`nonce || sealed`) with `aad = ephC || ek` (§8.1).
pub fn open_hybrid_init_payload(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    ek: &[u8],
    nonce_and_sealed: &[u8],
) -> Result<Vec<u8>, Error> {
    if nonce_and_sealed.len() < NONCE_LEN + TAG_LEN {
        return Err(Error::Malformed("hybrid init payload too short"));
    }
    let key = handshake_init_key(psk, eph_c, true);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let mut aad = Vec::with_capacity(X25519_KEY_LEN + ek.len());
    aad.extend_from_slice(eph_c);
    aad.extend_from_slice(ek);
    cipher
        .decrypt(
            &Nonce::try_from(&nonce_and_sealed[..NONCE_LEN]).expect("12-byte nonce"),
            Payload {
                msg: &nonce_and_sealed[NONCE_LEN..],
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto("hybrid init authentication failed"))
}

/// Seal a hybrid handshake-response payload (`nonce || sealed`) with `aad = ephS || ct` (§8.1).
pub fn seal_hybrid_response_payload(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    eph_s: &[u8; X25519_KEY_LEN],
    ct: &[u8],
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
) -> Result<Vec<u8>, Error> {
    let key = handshake_response_key(psk, eph_c, eph_s, true);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let mut aad = Vec::with_capacity(X25519_KEY_LEN + ct.len());
    aad.extend_from_slice(eph_s);
    aad.extend_from_slice(ct);
    let sealed = cipher
        .encrypt(
            &Nonce::from(*nonce),
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto("hybrid response seal failed"))?;
    let mut out = Vec::with_capacity(NONCE_LEN + sealed.len());
    out.extend_from_slice(nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// Open a hybrid handshake-response payload (`nonce || sealed`) with `aad = ephS || ct` (§8.1).
pub fn open_hybrid_response_payload(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    eph_s: &[u8; X25519_KEY_LEN],
    ct: &[u8],
    nonce_and_sealed: &[u8],
) -> Result<Vec<u8>, Error> {
    if nonce_and_sealed.len() < NONCE_LEN + TAG_LEN {
        return Err(Error::Malformed("hybrid response payload too short"));
    }
    let key = handshake_response_key(psk, eph_c, eph_s, true);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("32-byte AES-256-GCM key");
    let mut aad = Vec::with_capacity(X25519_KEY_LEN + ct.len());
    aad.extend_from_slice(eph_s);
    aad.extend_from_slice(ct);
    cipher
        .decrypt(
            &Nonce::try_from(&nonce_and_sealed[..NONCE_LEN]).expect("12-byte nonce"),
            Payload {
                msg: &nonce_and_sealed[NONCE_LEN..],
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto("hybrid response authentication failed"))
}

// ---------------------------------------------------------------------------
// X25519 ephemeral DH & Session keys (§3.5)
// ---------------------------------------------------------------------------

/// Ephemeral X25519 keypair used in a single handshake.
pub struct EphemeralKeyPair {
    secret: X25519StaticSecret,
    public: [u8; X25519_KEY_LEN],
}

impl std::fmt::Debug for EphemeralKeyPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EphemeralKeyPair")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

impl EphemeralKeyPair {
    /// Generate a fresh random X25519 keypair.
    pub fn generate() -> Self {
        let mut raw = [0u8; X25519_KEY_LEN];
        rand::rng().fill(&mut raw);
        Self::from_secret(raw)
    }

    /// Construct from a 32-byte secret key.
    pub fn from_secret(secret_bytes: [u8; X25519_KEY_LEN]) -> Self {
        let secret = X25519StaticSecret::from(secret_bytes);
        let public = X25519PublicKey::from(&secret).to_bytes();
        Self { secret, public }
    }

    /// Public key bytes (`ephC` or `ephS`).
    #[inline]
    pub fn public_bytes(&self) -> &[u8; X25519_KEY_LEN] {
        &self.public
    }

    /// Compute the 32-byte X25519 Diffie-Hellman shared secret.
    #[inline]
    pub fn diffie_hellman(&self, peer_public: &[u8; X25519_KEY_LEN]) -> [u8; X25519_KEY_LEN] {
        let peer = X25519PublicKey::from(*peer_public);
        self.secret.diffie_hellman(&peer).to_bytes()
    }
}

/// Session keys derived from the X25519 handshake (§3.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKeys {
    pub key_c2s: [u8; 32],
    pub key_s2c: [u8; 32],
    /// Present when `CAP_PQ` is in use (or forced for hybrid §8.1).
    pub chain: Option<[u8; 32]>,
}

/// Derive initial session keys (`key_c2s`, `key_s2c`, and optional `chain`) (§3.5).
///
/// For hybrid handshakes (§8.1) or piece handshakes (§3.7), pass `negotiated_caps | CAP_PQ`
/// so `chain` is always computed with `CAP_PQ` set in the transcript.
pub fn derive_session_keys(
    psk: &[u8; PSK_LEN],
    dh: &[u8; X25519_KEY_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    eph_s: &[u8; X25519_KEY_LEN],
    version: u8,
    negotiated_caps: u64,
) -> SessionKeys {
    let prk = hkdf_extract(psk, dh);
    let ver = [version];

    let mut key_c2s = [0u8; 32];
    let mut key_s2c = [0u8; 32];
    hkdf_expand_parts(&prk, &[KEY_C2S_V0_PREFIX, eph_c, eph_s, &ver], &mut key_c2s)
        .expect("32-byte HKDF expand");
    hkdf_expand_parts(&prk, &[KEY_S2C_V0_PREFIX, eph_c, eph_s, &ver], &mut key_s2c)
        .expect("32-byte HKDF expand");

    let chain = if negotiated_caps & CAP_PQ != 0 {
        let caps_le = negotiated_caps.to_le_bytes();
        let mut c = [0u8; 32];
        hkdf_expand_parts(
            &prk,
            &[CHAIN_V1_PREFIX, eph_c, eph_s, &ver, &caps_le],
            &mut c,
        )
        .expect("32-byte HKDF expand");
        Some(c)
    } else {
        None
    };

    SessionKeys {
        key_c2s,
        key_s2c,
        chain,
    }
}

// ---------------------------------------------------------------------------
// ML-KEM-768 via `boring::mlkem` (§6 & §8.1)
// ---------------------------------------------------------------------------

/// ML-KEM-768 keypair backed by BoringSSL (`boring::mlkem`).
pub struct MlKem768KeyPair {
    private: MlKemPrivateKey,
    ek: [u8; MLKEM768_EK_LEN],
}

impl std::fmt::Debug for MlKem768KeyPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MlKem768KeyPair").finish_non_exhaustive()
    }
}

impl MlKem768KeyPair {
    /// Generate a fresh ML-KEM-768 keypair.
    pub fn generate() -> Result<Self, Error> {
        let (pub_key, private) = MlKemPrivateKey::generate(MlKemAlgorithm::MlKem768)
            .map_err(|_| Error::Crypto("ML-KEM-768 keygen failed"))?;
        let ek: [u8; MLKEM768_EK_LEN] = pub_key
            .as_bytes()
            .try_into()
            .map_err(|_| Error::Crypto("unexpected ML-KEM-768 encapsulation key length"))?;
        Ok(Self { private, ek })
    }

    /// The 1184-byte ML-KEM-768 encapsulation key.
    #[inline]
    pub fn encapsulation_key(&self) -> &[u8; MLKEM768_EK_LEN] {
        &self.ek
    }

    /// Decapsulate a 1088-byte ML-KEM-768 ciphertext into a 32-byte shared secret.
    pub fn decapsulate(&self, ciphertext: &[u8]) -> Result<[u8; MLKEM768_SS_LEN], Error> {
        if ciphertext.len() != MLKEM768_CT_LEN {
            return Err(Error::Malformed("invalid ML-KEM-768 ciphertext length"));
        }
        let ss = self
            .private
            .decapsulate(ciphertext)
            .map_err(|_| Error::Crypto("ML-KEM-768 decapsulation failed"))?;
        ss.as_slice()
            .try_into()
            .map_err(|_| Error::Crypto("unexpected ML-KEM-768 shared secret length"))
    }
}

/// Encapsulate to a peer's 1184-byte ML-KEM-768 encapsulation key, returning
/// `(ciphertext[1088], shared_secret[32])`.
pub fn mlkem768_encapsulate(
    ek: &[u8],
) -> Result<([u8; MLKEM768_CT_LEN], [u8; MLKEM768_SS_LEN]), Error> {
    if ek.len() != MLKEM768_EK_LEN {
        return Err(Error::Malformed(
            "invalid ML-KEM-768 encapsulation key length",
        ));
    }
    let pub_key = MlKemPublicKey::from_slice(MlKemAlgorithm::MlKem768, ek)
        .map_err(|_| Error::Crypto("invalid ML-KEM-768 encapsulation key"))?;
    let (ct_vec, ss_vec) = pub_key
        .encapsulate()
        .map_err(|_| Error::Crypto("ML-KEM-768 encapsulation failed"))?;
    let ct: [u8; MLKEM768_CT_LEN] = ct_vec
        .as_slice()
        .try_into()
        .map_err(|_| Error::Crypto("unexpected ML-KEM-768 ciphertext length"))?;
    let ss: [u8; MLKEM768_SS_LEN] = ss_vec
        .as_slice()
        .try_into()
        .map_err(|_| Error::Crypto("unexpected ML-KEM-768 shared secret length"))?;
    Ok((ct, ss))
}

/// Derive phase-1 post-quantum traffic keys `(key_c2s, key_s2c)` from `chain`
/// and the ML-KEM-768 exchange (§6 for `hybrid = false`; §8.1 / §3.7 for `hybrid = true`).
pub fn derive_pq_keys(
    chain: &[u8; 32],
    shared_secret: &[u8; MLKEM768_SS_LEN],
    ek: &[u8],
    ct: &[u8],
    hybrid: bool,
) -> ([u8; 32], [u8; 32]) {
    let prk2 = hkdf_extract(chain, shared_secret);
    let mut hasher = Sha256::new();
    if hybrid {
        hasher.update(HYBRID_HASH_PREFIX);
    }
    hasher.update(ek);
    hasher.update(ct);
    let h: [u8; 32] = hasher.finalize().into();

    let mut key_c2s = [0u8; 32];
    let mut key_s2c = [0u8; 32];
    hkdf_expand_parts(&prk2, &[KEY_C2S_PQ_V1_PREFIX, &h], &mut key_c2s)
        .expect("32-byte HKDF expand");
    hkdf_expand_parts(&prk2, &[KEY_S2C_PQ_V1_PREFIX, &h], &mut key_s2c)
        .expect("32-byte HKDF expand");
    (key_c2s, key_s2c)
}

// ---------------------------------------------------------------------------
// Counter packing, truncated reconstruction (§4.2) & ReplayWindow (§4)
// ---------------------------------------------------------------------------

/// Pack `(phase, path, number)` into a 64-bit Tsubasa counter (§4).
#[inline]
pub fn pack_counter(phase: bool, path: u8, number: u64) -> Result<u64, Error> {
    if usize::from(path) >= MAX_PATHS {
        return Err(Error::InvalidPath(path));
    }
    if number >= PACKET_NUMBER_LIMIT {
        return Err(Error::KeyExhausted);
    }
    let phase_bits = if phase { PHASE_BIT } else { 0 };
    Ok(phase_bits | (u64::from(path) << PACKET_NUMBER_BITS) | number)
}

/// Unpack a 64-bit Tsubasa counter into `(phase, path, number)` (§4).
#[inline]
pub const fn unpack_counter(counter: u64) -> (bool, u8, u64) {
    let phase = (counter & PHASE_BIT) != 0;
    let path = ((counter >> PACKET_NUMBER_BITS) & 0x7F) as u8;
    let number = counter & (PACKET_NUMBER_LIMIT - 1);
    (phase, path, number)
}

/// Reconstruct a full counter value from its low `bits` bits, choosing the
/// value ending in `low` that is nearest to `expected` (§4.2, §5.3, §5.11).
#[inline]
pub const fn reconstruct_truncated(low: u64, expected: u64, bits: u32) -> u64 {
    let period = 1u64 << bits;
    let mask = period - 1;
    let candidate = (expected & !mask) | (low & mask);
    let half = period >> 1;
    if candidate + half < expected {
        candidate + period
    } else if candidate > expected + half && candidate >= period {
        candidate - period
    } else {
        candidate
    }
}

/// Reconstruct a 56-bit packet number from a 24-bit short-header suffix (§4.2).
#[inline]
pub const fn reconstruct_short_number(low24: u32, expected: u64) -> u64 {
    reconstruct_truncated(low24 as u64, expected, SHORT_NUMBER_BITS)
}

/// 8128-packet sliding replay window per `(phase, path)` (§4).
#[derive(Debug, Clone)]
pub struct ReplayWindow {
    next: u64,
    seen: [u64; REPLAY_BITMAP_WORDS],
}

impl Default for ReplayWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl ReplayWindow {
    /// Create a fresh replay window expecting packet number 0.
    pub const fn new() -> Self {
        Self {
            next: 0,
            seen: [0u64; REPLAY_BITMAP_WORDS],
        }
    }

    /// The packet number immediately after the highest accepted so far (0 initially).
    #[inline]
    pub const fn next_expected(&self) -> u64 {
        self.next
    }

    /// True if `n` would be a new high watermark on this path.
    #[inline]
    pub const fn is_fresh(&self, n: u64) -> bool {
        n >= self.next
    }

    /// Read-only check whether `n` would be accepted without mutating state.
    pub fn would_accept(&self, n: u64) -> bool {
        if n >= PACKET_NUMBER_LIMIT || n.saturating_add(REPLAY_WINDOW_SIZE as u64) < self.next {
            return false;
        }
        if n >= self.next {
            return true;
        }
        let pos = (n as usize) & (REPLAY_BITMAP_BITS - 1);
        let word = self.seen[pos >> 6];
        (word & (1u64 << (pos & 63))) == 0
    }

    /// Record `n` in the window. Call ONLY after AEAD authentication succeeds (§4).
    ///
    /// Returns `true` if `n` is accepted, or `false` if duplicate, out of range,
    /// or older than the 8128-packet window.
    pub fn accept(&mut self, n: u64) -> bool {
        if n >= PACKET_NUMBER_LIMIT || n.saturating_add(REPLAY_WINDOW_SIZE as u64) < self.next {
            return false;
        }
        if n >= self.next {
            if n - self.next >= REPLAY_BITMAP_BITS as u64 {
                self.seen = [0u64; REPLAY_BITMAP_WORDS];
            } else {
                let mut i = self.next;
                while i <= n {
                    let pos = (i as usize) & (REPLAY_BITMAP_BITS - 1);
                    if (pos & 63) == 0 && n - i >= 63 {
                        self.seen[pos >> 6] = 0;
                        i += 64;
                    } else {
                        self.seen[pos >> 6] &= !(1u64 << (pos & 63));
                        i += 1;
                    }
                }
            }
            self.next = n + 1;
        }
        let pos = (n as usize) & (REPLAY_BITMAP_BITS - 1);
        let mask = 1u64 << (pos & 63);
        let word = &mut self.seen[pos >> 6];
        if (*word & mask) != 0 {
            return false;
        }
        *word |= mask;
        true
    }
}

// ---------------------------------------------------------------------------
// Data packet cipher (§4, §4.2, §5.8)
// ---------------------------------------------------------------------------

/// Endpoint role determining send/receive key assignment (§3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Initiator,
    Responder,
}

/// Authenticated and replay-checked data packet returned by [`PacketCipher::open_packet`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedPacket {
    pub path: u8,
    pub counter: u64,
    pub number: u64,
    /// True if this packet advanced the high watermark on its path (§4.1).
    pub is_newest: bool,
    pub plaintext: Vec<u8>,
}

/// Stateful per-phase data packet AEAD sealer/opener with per-path counters and
/// 8128-packet replay windows (§4, §4.2).
pub struct PacketCipher {
    session_id: u32,
    phase: bool,
    short_header: bool,
    tx: Aes256Gcm,
    rx: Aes256Gcm,
    tx_seq: [u64; MAX_PATHS],
    rx_windows: [ReplayWindow; MAX_PATHS],
}

impl std::fmt::Debug for PacketCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PacketCipher")
            .field("session_id", &self.session_id)
            .field("phase", &self.phase)
            .field("short_header", &self.short_header)
            .finish_non_exhaustive()
    }
}

impl PacketCipher {
    /// Create a data packet cipher for a session phase.
    pub fn new(
        session_id: u32,
        key_c2s: &[u8; 32],
        key_s2c: &[u8; 32],
        role: Role,
        phase: bool,
        short_header: bool,
    ) -> Self {
        let (tx_key, rx_key) = match role {
            Role::Initiator => (key_c2s, key_s2c),
            Role::Responder => (key_s2c, key_c2s),
        };
        Self {
            session_id,
            phase,
            short_header,
            tx: Aes256Gcm::new_from_slice(tx_key).expect("32-byte AES-256-GCM key"),
            rx: Aes256Gcm::new_from_slice(rx_key).expect("32-byte AES-256-GCM key"),
            tx_seq: [0u64; MAX_PATHS],
            rx_windows: std::array::from_fn(|_| ReplayWindow::new()),
        }
    }

    #[inline]
    pub const fn session_id(&self) -> u32 {
        self.session_id
    }

    #[inline]
    pub const fn phase(&self) -> bool {
        self.phase
    }

    #[inline]
    pub const fn short_header(&self) -> bool {
        self.short_header
    }

    #[inline]
    pub const fn header_len(&self) -> usize {
        if self.short_header {
            SHORT_HEADER_LEN
        } else {
            LONG_HEADER_LEN
        }
    }

    /// Seal a plaintext frame on `path`, advancing the per-path TX counter.
    /// Returns `(wire_packet, full_counter)`.
    pub fn seal_packet(&mut self, path: u8, plaintext: &[u8]) -> Result<(Vec<u8>, u64), Error> {
        let idx = usize::from(path);
        if idx >= MAX_PATHS {
            return Err(Error::InvalidPath(path));
        }
        let number = self.tx_seq[idx];
        let counter = pack_counter(self.phase, path, number)?;
        let packet = self.seal_packet_with_number(path, number, plaintext)?;
        self.tx_seq[idx] = number + 1;
        Ok((packet, counter))
    }

    /// Seal a plaintext frame on `path` with an explicit 56-bit `number`
    /// (does not mutate `tx_seq`).
    pub fn seal_packet_with_number(
        &self,
        path: u8,
        number: u64,
        plaintext: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let counter = pack_counter(self.phase, path, number)?;
        let mut nonce_bytes = [0u8; NONCE_LEN];
        nonce_bytes[4..12].copy_from_slice(&counter.to_be_bytes());

        let mut header = [0u8; LONG_HEADER_LEN];
        header[..4].copy_from_slice(&self.session_id.to_be_bytes());
        let aad: &[u8] = if self.short_header {
            header[4] = (counter >> PACKET_NUMBER_BITS) as u8;
            header[5] = (number >> 16) as u8;
            header[6] = (number >> 8) as u8;
            header[7] = number as u8;
            &header[..SHORT_HEADER_LEN]
        } else {
            header[4..12].copy_from_slice(&counter.to_be_bytes());
            &header[..LONG_HEADER_LEN]
        };

        let sealed = self
            .tx
            .encrypt(
                &Nonce::from(nonce_bytes),
                Payload {
                    msg: plaintext,
                    aad,
                },
            )
            .map_err(|_| Error::Crypto("data packet seal failed"))?;

        let mut out = Vec::with_capacity(aad.len() + sealed.len());
        out.extend_from_slice(aad);
        out.extend_from_slice(&sealed);
        Ok(out)
    }

    /// Authenticate and open a data packet (long or short header matching
    /// `self.short_header`), checking AEAD BEFORE mutating the replay window (§4).
    pub fn open_packet(&mut self, packet: &[u8]) -> Result<OpenedPacket, Error> {
        let hlen = self.header_len();
        if packet.len() < hlen + TAG_LEN {
            return Err(Error::Malformed("data packet shorter than header + tag"));
        }

        let header = &packet[..hlen];
        let sid = u32::from_be_bytes(header[..4].try_into().expect("4 bytes"));
        if sid != self.session_id {
            return Err(Error::SessionMismatch);
        }

        let flags = header[4];
        let pkt_phase = (flags & 0x80) != 0;
        if pkt_phase != self.phase {
            return Err(Error::SessionMismatch);
        }
        let path = flags & 0x7F;
        let path_idx = usize::from(path);
        if path_idx >= MAX_PATHS {
            return Err(Error::InvalidPath(path));
        }

        let number = if self.short_header {
            let low24 =
                (u32::from(header[5]) << 16) | (u32::from(header[6]) << 8) | u32::from(header[7]);
            reconstruct_short_number(low24, self.rx_windows[path_idx].next_expected())
        } else {
            let full = u64::from_be_bytes(header[4..12].try_into().expect("8 bytes"));
            full & (PACKET_NUMBER_LIMIT - 1)
        };

        let counter = pack_counter(pkt_phase, path, number)?;
        let mut nonce_bytes = [0u8; NONCE_LEN];
        nonce_bytes[4..12].copy_from_slice(&counter.to_be_bytes());

        // Check AEAD BEFORE touching the replay window (§4).
        let plaintext = self
            .rx
            .decrypt(
                &Nonce::from(nonce_bytes),
                Payload {
                    msg: &packet[hlen..],
                    aad: header,
                },
            )
            .map_err(|_| Error::Crypto("data packet authentication failed"))?;

        let window = &mut self.rx_windows[path_idx];
        let is_newest = window.is_fresh(number);
        if !window.accept(number) {
            return Err(Error::Replay);
        }

        Ok(OpenedPacket {
            path,
            counter,
            number,
            is_newest,
            plaintext,
        })
    }

    /// Seal an `in place of` session migration proof under this (old) session's keys (§5.8):
    /// a data packet carrying `KEEPALIVE(1 | new_session_id)`.
    pub fn seal_in_place_of_proof(&mut self, new_session_id: u32) -> Result<Vec<u8>, Error> {
        let frame = OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Proof {
            new_session_id,
        }))
        .encode(0)?;
        let (packet, _) = self.seal_packet(0, &frame)?;
        Ok(packet)
    }

    /// Verify an `in place of` session migration proof against this (old) session's keys (§5.8).
    pub fn verify_in_place_of_proof(
        &mut self,
        proof_packet: &[u8],
        expected_new_session_id: u32,
    ) -> Result<(), Error> {
        let opened = self.open_packet(proof_packet)?;
        let outer = OuterPacket::decode(&opened.plaintext)?;
        match outer.frame {
            OuterFrame::Keepalive(KeepaliveBody::Proof { new_session_id })
                if new_session_id == expected_new_session_id =>
            {
                Ok(())
            }
            _ => Err(Error::Crypto("invalid in-place-of proof payload")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caps::{CAP_SHORT, WIRE_VERSION};

    #[test]
    fn derive_psk_is_deterministic() {
        let a = derive_psk(b"correct-horse-battery-staple");
        let b = derive_psk(b"correct-horse-battery-staple");
        let c = derive_psk(b"different-password");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn handshake_and_pq_key_agreement() {
        let psk = [0x33u8; PSK_LEN];
        let client_eph = EphemeralKeyPair::generate();
        let server_eph = EphemeralKeyPair::generate();
        let nonce_c = [0x11u8; NONCE_LEN];
        let nonce_s = [0x22u8; NONCE_LEN];

        let init_plain = vec![0xAA; 64];
        let init_wire =
            seal_handshake_init(&psk, client_eph.public_bytes(), &nonce_c, &init_plain).unwrap();
        let (eph_c, opened_init) = open_handshake_init(&psk, &init_wire).unwrap();
        assert_eq!(eph_c, *client_eph.public_bytes());
        assert_eq!(opened_init, init_plain);

        let resp_plain = vec![0xBB; 68];
        let resp_wire = seal_handshake_response(
            &psk,
            &eph_c,
            server_eph.public_bytes(),
            &nonce_s,
            &resp_plain,
        )
        .unwrap();
        let (eph_s, opened_resp) = open_handshake_response(&psk, &eph_c, &resp_wire).unwrap();
        assert_eq!(eph_s, *server_eph.public_bytes());
        assert_eq!(opened_resp, resp_plain);

        // X25519 session keys match.
        let dh_c = client_eph.diffie_hellman(&eph_s);
        let dh_s = server_eph.diffie_hellman(&eph_c);
        assert_eq!(dh_c, dh_s);

        let caps = CAP_PQ | CAP_SHORT;
        let keys_c = derive_session_keys(&psk, &dh_c, &eph_c, &eph_s, WIRE_VERSION, caps);
        let keys_s = derive_session_keys(&psk, &dh_s, &eph_c, &eph_s, WIRE_VERSION, caps);
        assert_eq!(keys_c, keys_s);
        let chain = keys_c.chain.expect("CAP_PQ produces chain");

        // ML-KEM-768 two-step PQ key agreement (§6) and hybrid (§8.1).
        let kem_c = MlKem768KeyPair::generate().unwrap();
        let (ct, ss_s) = mlkem768_encapsulate(kem_c.encapsulation_key()).unwrap();
        let ss_c = kem_c.decapsulate(&ct).unwrap();
        assert_eq!(ss_c, ss_s);

        for hybrid in [false, true] {
            let pq_c = derive_pq_keys(&chain, &ss_c, kem_c.encapsulation_key(), &ct, hybrid);
            let pq_s = derive_pq_keys(&chain, &ss_s, kem_c.encapsulation_key(), &ct, hybrid);
            assert_eq!(pq_c, pq_s);
            assert_ne!(pq_c.0, keys_c.key_c2s);
        }

        // Hybrid handshake AEAD payloads (§8.1).
        let hyb_init = seal_hybrid_init_payload(
            &psk,
            &eph_c,
            kem_c.encapsulation_key(),
            &nonce_c,
            &init_plain,
        )
        .unwrap();
        assert_eq!(
            open_hybrid_init_payload(&psk, &eph_c, kem_c.encapsulation_key(), &hyb_init).unwrap(),
            init_plain
        );
        let hyb_resp =
            seal_hybrid_response_payload(&psk, &eph_c, &eph_s, &ct, &nonce_s, &resp_plain).unwrap();
        assert_eq!(
            open_hybrid_response_payload(&psk, &eph_c, &eph_s, &ct, &hyb_resp).unwrap(),
            resp_plain
        );
    }

    #[test]
    fn data_packet_long_and_short_headers_and_wraparound() {
        let key_c2s = [0x12u8; 32];
        let key_s2c = [0x34u8; 32];
        let sid = 0x5566_7788;

        for short_header in [false, true] {
            let mut client =
                PacketCipher::new(sid, &key_c2s, &key_s2c, Role::Initiator, true, short_header);
            let mut server =
                PacketCipher::new(sid, &key_c2s, &key_s2c, Role::Responder, true, short_header);

            let (pkt, ctr) = client.seal_packet(3, b"frame-payload").unwrap();
            let expected_overhead = if short_header {
                SHORT_OVERHEAD
            } else {
                LONG_OVERHEAD
            };
            assert_eq!(pkt.len(), b"frame-payload".len() + expected_overhead);
            let opened = server.open_packet(&pkt).unwrap();
            assert_eq!(opened.path, 3);
            assert_eq!(opened.counter, ctr);
            assert_eq!(opened.number, 0);
            assert!(opened.is_newest);
            assert_eq!(opened.plaintext, b"frame-payload");

            // Replay must be rejected.
            assert!(matches!(server.open_packet(&pkt), Err(Error::Replay)));
        }

        // Test 24-bit counter wraparound across 0x00FF_FFFF -> 0x0100_0000.
        let client = PacketCipher::new(sid, &key_c2s, &key_s2c, Role::Initiator, true, true);
        let mut server = PacketCipher::new(sid, &key_c2s, &key_s2c, Role::Responder, true, true);

        let before_wrap = (1u64 << 24) - 2;
        let at_wrap = 1u64 << 24;
        let after_wrap = (1u64 << 24) + 5;

        // Advance receiver window near the 24-bit wrap boundary.
        let p0 = client
            .seal_packet_with_number(0, before_wrap - 10, b"seed")
            .unwrap();
        // Manually jump window to before_wrap - 10 (simulating prior packets).
        server.rx_windows[0].accept(before_wrap - 11);
        let o0 = server.open_packet(&p0).unwrap();
        assert_eq!(o0.number, before_wrap - 10);

        let p_after = client
            .seal_packet_with_number(0, after_wrap, b"after")
            .unwrap();
        let o_after = server.open_packet(&p_after).unwrap();
        assert_eq!(o_after.number, after_wrap);

        // Out-of-order packet arriving from just before the wrap boundary.
        let p_before = client
            .seal_packet_with_number(0, before_wrap, b"before")
            .unwrap();
        let o_before = server.open_packet(&p_before).unwrap();
        assert_eq!(o_before.number, before_wrap);
        assert!(!o_before.is_newest);

        let p_at = client.seal_packet_with_number(0, at_wrap, b"at").unwrap();
        let o_at = server.open_packet(&p_at).unwrap();
        assert_eq!(o_at.number, at_wrap);
    }

    #[test]
    fn replay_window_8128_edge_cases_and_aead_isolation() {
        let mut w = ReplayWindow::new();
        assert!(w.accept(0));
        assert!(!w.accept(0)); // duplicate

        // Advance to 8128 (next = 8129): 0 is now 8129 behind next -> rejected,
        // while 1 is 8128 behind next -> accepted.
        assert!(w.accept(8128));
        assert!(!w.accept(0));
        assert!(w.accept(1));
        assert!(!w.accept(1)); // duplicate

        // Large jump clears old bitmap cleanly.
        assert!(w.accept(50_000));
        assert!(!w.accept(41_871)); // 41871 + 8128 = 49999 < 50001
        assert!(w.accept(41_873)); // 41873 + 8128 = 50001 >= 50001

        // Tampered packet must fail AEAD without poisoning the replay window.
        let key_c2s = [0x55u8; 32];
        let key_s2c = [0x66u8; 32];
        let mut client = PacketCipher::new(99, &key_c2s, &key_s2c, Role::Initiator, false, false);
        let mut server = PacketCipher::new(99, &key_c2s, &key_s2c, Role::Responder, false, false);

        let (pkt, _) = client.seal_packet(0, b"valid").unwrap();
        let mut bad = pkt.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0x01;
        assert!(matches!(server.open_packet(&bad), Err(Error::Crypto(_))));
        assert_eq!(server.rx_windows[0].next_expected(), 0);
        assert!(server.open_packet(&pkt).is_ok());
    }

    #[test]
    fn in_place_of_proof_round_trip() {
        let key_c2s = [0x77u8; 32];
        let key_s2c = [0x88u8; 32];
        let mut old_client =
            PacketCipher::new(100, &key_c2s, &key_s2c, Role::Initiator, true, true);
        let mut old_server =
            PacketCipher::new(100, &key_c2s, &key_s2c, Role::Responder, true, true);

        let proof = old_client.seal_in_place_of_proof(200).unwrap();
        assert!(old_server.verify_in_place_of_proof(&proof, 200).is_ok());
        // Replaying the same proof fails.
        assert!(matches!(
            old_server.verify_in_place_of_proof(&proof, 200),
            Err(Error::Replay)
        ));

        let proof2 = old_client.seal_in_place_of_proof(201).unwrap();
        // Wrong expected new session id fails.
        assert!(old_server.verify_in_place_of_proof(&proof2, 999).is_err());
    }
}
