//! TUIC v5 proxy handler adapter (delegates wire framing and UDP fragmentation
//! to `honk-proto-tuic`).

#[cfg(feature = "quic")]
mod enabled;
#[cfg(feature = "quic")]
pub use enabled::{TuicHandler, TuicUdpTransport};

#[cfg(not(feature = "quic"))]
mod disabled;
#[cfg(not(feature = "quic"))]
pub use disabled::{TuicHandler, TuicUdpTransport};
