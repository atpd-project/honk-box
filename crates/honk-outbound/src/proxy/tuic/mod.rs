//! TUIC v5 proxy handler adapter (delegates wire framing and UDP fragmentation
//! to `honk-proto-tuic`).

#[cfg(feature = "quic")]
mod enabled;
#[cfg(all(feature = "quic", windows))]
pub(crate) use enabled::is_tcp_stream;
#[cfg(feature = "quic")]
pub use enabled::{TuicHandler, TuicUdpTransport};

#[cfg(not(feature = "quic"))]
mod disabled;
#[cfg(all(not(feature = "quic"), windows))]
pub(crate) use disabled::is_tcp_stream;
#[cfg(not(feature = "quic"))]
pub use disabled::{TuicHandler, TuicUdpTransport};
