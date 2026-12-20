//! TrustTunnel protocol primitives (codec, authentication, and constants).
//!
//! Covers the official `TrustTunnel/TrustTunnel` wire specification as well as
//! Surge (`trust-tunnel`) client compatibility (`Basic` auth and
//! `client_random_auth_key` TLS ClientHello anti-probing).

pub mod auth;
pub mod codec;

use std::time::Duration;

/// Reserved HTTP `CONNECT` authority for multiplexed UDP streams.
pub const UDP_PSEUDO_HOST: &str = "_udp2";

/// Reserved HTTP `CONNECT` authority for multiplexed ICMP streams.
pub const ICMP_PSEUDO_HOST: &str = "_icmp";

/// Default idle interval before sending a health check (`PROTOCOL.md` §8).
pub const HEALTH_CHECK_IDLE_TIMEOUT: Duration = Duration::from_secs(7);

pub use auth::{
    AuthError, ClientRandomAuthKey, encode_basic_auth, verify_basic_auth,
    verify_client_random_auth_key,
};
pub use codec::{
    CodecError, MAX_APP_NAME_LEN, MAX_UDP_FRAME_LEN, UdpPacket, decode_udp_frame,
    decode_udp_frame_from, encode_udp_frame,
};
