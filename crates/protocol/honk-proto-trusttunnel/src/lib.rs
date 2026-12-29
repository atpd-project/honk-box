//! TrustTunnel protocol primitives (codec, authentication, and constants).
//!
//! Covers the official `TrustTunnel/TrustTunnel` wire specification as well as
//! Surge (`trust-tunnel`) client compatibility (`Basic` auth and
//! `client_random_auth_key` TLS ClientHello anti-probing).

pub mod auth;
pub mod codec;
pub mod h2_client;
pub mod h2_stream;
pub mod server;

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
    CodecError, MAX_APP_NAME_LEN, MAX_UDP_FRAME_LEN, UdpPacket, UdpReply, decode_udp_frame,
    decode_udp_frame_from, decode_udp_reply_from, encode_udp_frame, encode_udp_reply,
};
pub use h2_client::{connect_tcp, expand_header_value, open_udp2, send_connect};
pub use h2_stream::H2TunnelStream;
pub use server::{
    ClientHelloInfo, ConnectTarget, InvalidClientHello, parse_client_hello_random_sni,
    parse_connect_authority, send_connect_ok, send_status, verify_request_auth,
};
