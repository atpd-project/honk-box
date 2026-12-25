//! TUIC v5 proxy handler adapter (delegates wire framing and UDP fragmentation
//! to `honk-proto-tuic`).

#[cfg(feature = "with_quic")]
mod enabled;
#[cfg(all(feature = "with_quic", windows))]
pub(crate) use enabled::is_tcp_stream;
#[cfg(feature = "with_quic")]
pub use enabled::{TuicHandler, TuicUdpTransport};

#[cfg(not(feature = "with_quic"))]
mod disabled;
#[cfg(all(not(feature = "with_quic"), windows))]
pub(crate) use disabled::is_tcp_stream;
#[cfg(not(feature = "with_quic"))]
pub use disabled::{TuicHandler, TuicUdpTransport};
