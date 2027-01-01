//! Pure, zero-network-I/O protocol and cryptography primitives for **Tsubasa v2**
//! (`v314.03` wire protocol).
//!
//! This crate implements the outer handshake, AEAD data packets (long and short
//! headers), replay window, ML-KEM-768 post-quantum key schedule, outer and
//! short-header obfuscation, GF(256) generational FEC, outer frames/fields, and
//! inner `-streams` packet/frame codecs.

pub mod along;
pub mod caps;
pub mod crypto;
pub mod fec;
pub mod fec_simd;
pub mod look;
pub mod obfs;
pub mod quic;
pub mod stream_wire;
pub mod wire;
mod wire_report;

/// Errors returned by Tsubasa v2 protocol and cryptographic operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Input buffer is truncated, structurally invalid, or violates protocol limits.
    #[error("malformed tsubasa packet or frame: {0}")]
    Malformed(&'static str),

    /// AEAD authentication, key derivation, or ML-KEM operation failed.
    #[error("tsubasa cryptographic failure: {0}")]
    Crypto(&'static str),

    /// Packet was rejected by the replay window (duplicate or too old).
    #[error("tsubasa replay detected")]
    Replay,

    /// Packet counter reached the 56-bit limit.
    #[error("tsubasa packet counter exhausted")]
    KeyExhausted,

    /// Path index exceeds the 0..15 protocol range.
    #[error("invalid tsubasa path id {0}")]
    InvalidPath(u8),

    /// Session ID or key phase did not match the expected session state.
    #[error("tsubasa session or phase mismatch")]
    SessionMismatch,

    /// Negotiated wire version is unsupported.
    #[error("unsupported tsubasa wire version")]
    UnsupportedVersion,

    /// Invalid FEC parameters or corrupted symbol length.
    #[error("tsubasa FEC error: {0}")]
    Fec(&'static str),
}
