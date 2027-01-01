//! Shared asynchronous Client + Server transport engine for **Tsubasa v2**
//! (`v314.03`), built on top of [`honk_proto_tsubasa`].
//!
//! This crate is cleanly layered with zero dependency on `honk-outbound`,
//! `honk-inbound`, or `honk-core`.

pub mod cc;
mod chrome_hello;
pub mod client;
pub mod config;
mod conn_window;
pub mod datagram;
pub mod link;
mod look;
pub mod multipath;
pub mod mux;
mod mux_wire;
mod packet_size;
pub mod psk_cache;
mod resend;
pub mod server;
pub mod sliding_fec;
pub mod socket;
pub mod stream;

pub use cc::{
    CcPhase, CcStats, CongestionController, DelayMin, OwdEstimator, OwdRateConfig,
    OwdRateController, Pacer, PathFeedback, SentPacket,
};
pub use client::TsubasaClient;
pub use config::{
    ClientConfig, ObfsMode, ServerConfig, is_blocked_metadata_ip, is_blocked_metadata_target,
};
pub use datagram::TsubasaDatagram;
pub use honk_proto_tsubasa::crypto::MAX_PATHS;
pub use link::IncomingReport;
pub use multipath::{
    LowestRttScheduler, PathId, PathManager, PathRole, PathScheduler, PathSnapshot, PathState,
    PathStatus, PrimaryFailoverScheduler, WeightedBandwidthScheduler,
};
pub use mux::{RESET_DIAL_FAILED, RESET_NO_ADDRESS, RESET_NOT_GIVEN, StreamMux};
pub use psk_cache::{derive_obfs_key_cached, derive_psk_cached};
pub use server::{IncomingStream, TsubasaServer};
pub use sliding_fec::{SlidingFecConfig, SlidingFecReceiver, SlidingFecSender};
pub use socket::{DefaultUdpSocketFactory, UdpSocketFactory, tune_udp_socket};
pub use stream::TsubasaStream;

/// Errors returned by the asynchronous Tsubasa v2 transport engine.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Underlying protocol or cryptographic error from `honk-proto-tsubasa`.
    #[error(transparent)]
    Proto(#[from] honk_proto_tsubasa::Error),

    /// Underlying I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Handshake did not complete within the configured timeout.
    #[error("tsubasa handshake timed out")]
    HandshakeTimeout,

    /// Handshake was refused by the server (e.g. unsupported version).
    #[error("tsubasa handshake refused: {0}")]
    HandshakeRefused(&'static str),

    /// Session or stream has been closed.
    #[error("tsubasa session closed")]
    Closed,

    /// Peer reset the stream with a protocol error code.
    #[error("tsubasa stream reset by peer (code {0})")]
    StreamReset(u8),

    /// Invalid configuration or runtime argument.
    #[error("invalid tsubasa configuration: {0}")]
    Config(&'static str),

    /// Target address was rejected by policy (e.g. cloud metadata SSRF guard).
    #[error("tsubasa target rejected: {0}")]
    TargetBlocked(&'static str),

    /// Datagram exceeds maximum fragmented size.
    #[error("tsubasa datagram too large ({0} bytes)")]
    DatagramTooLarge(usize),
}
