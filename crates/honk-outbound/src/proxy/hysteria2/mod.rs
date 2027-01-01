//! Hysteria2 proxy handler adapter (delegates wire framing, Salamander/Gecko
//! obfuscation, port hopping, and UDP fragmentation to `honk-proto-hysteria2`).

#[cfg(feature = "quic")]
mod enabled;
#[cfg(all(feature = "quic", windows))]
pub(crate) use enabled::ReadDefer;
#[cfg(feature = "quic")]
pub use enabled::{Hy2UdpTransport, Hysteria2Handler};

#[cfg(not(feature = "quic"))]
mod disabled;
#[cfg(not(feature = "quic"))]
pub use disabled::{Hy2UdpTransport, Hysteria2Handler};
