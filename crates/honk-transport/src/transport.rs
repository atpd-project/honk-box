//! Shared stream transport constants and framing utilities used by both
//! `honk-outbound` clients and `honk-inbound` servers (`ws`, `httpupgrade`,
//! `grpc`, `http`, `xhttp`), mirroring `sing-box/transport/`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{Notify, Semaphore, SemaphorePermit};

/// HTTP/2 client connection preface (RFC 9113 §3.4).
pub const H2_PREFACE: &[u8; 24] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

/// RFC 6455 WebSocket `Sec-WebSocket-Accept` GUID.
pub const WS_MAGIC: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// Default maximum HTTP/2 DATA frame payload written per chunk.
pub const H2_MAX_WRITE: usize = 16 * 1024;

/// Initial HTTP/2 per-stream receive window.
pub const H2_STREAM_WINDOW: u32 = 256 * 1024;

/// HTTP/2 per-stream receive window of a connection with sustained uploads.
pub const H2_LARGE_STREAM_WINDOW: u32 = 1024 * 1024;

/// Connection window per stream window. Streams whose destination is slow hold their data
/// in the connection window, and this many of them must stall before the others do.
pub const H2_CONNECTION_WINDOW_FACTOR: u32 = 16;

/// Maximum HTTP/2 header block size accepted on server stream transports.
pub const H2_MAX_HEADER_LIST_SIZE: u32 = 16 * 1024;

/// Maximum concurrent HTTP/2 streams accepted per server transport connection.
pub const H2_MAX_CONCURRENT_STREAMS: u32 = 256;

/// Bounds what slow destinations can make the large windows hold: 16 MiB per connection.
static LARGE_H2_CONNECTIONS: Semaphore = Semaphore::const_new(64);

/// Try to reserve a global large-window slot for an active HTTP/2 connection.
pub fn try_acquire_large_h2_window() -> Option<SemaphorePermit<'static>> {
    LARGE_H2_CONNECTIONS.try_acquire().ok()
}

/// Tracks sustained HTTP/2 receive consumption and notifies the connection driver
/// once a stream consumes at least `2 * H2_STREAM_WINDOW` within one second.
pub struct H2WindowDemand {
    signal: Arc<Notify>,
    since: Instant,
    consumed: usize,
}

impl H2WindowDemand {
    pub fn new(signal: Arc<Notify>) -> Self {
        Self {
            signal,
            since: Instant::now(),
            consumed: 0,
        }
    }

    pub fn consume(&mut self, bytes: usize) {
        self.consume_at(bytes, Instant::now());
    }

    fn consume_at(&mut self, bytes: usize, now: Instant) {
        self.consumed = self.consumed.saturating_add(bytes);
        if self.consumed >= 2 * H2_STREAM_WINDOW as usize {
            if now.duration_since(self.since) <= Duration::from_secs(1) {
                self.signal.notify_one();
            }
            self.since = now;
            self.consumed = 0;
        }
    }
}

/// Normalize a stream transport path (`ws`, `http`, `httpupgrade`, `xhttp`),
/// ensuring a leading `/` and falling back to `default_path` when empty.
pub fn normalize_transport_path(raw: Option<&str>, default_path: &str) -> String {
    let trimmed = raw
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_path);
    if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    }
}

/// Build the canonical gRPC `GunService` HTTP/2 `:path` (`/<service>/Tun`).
pub fn grpc_service_path(service_name: Option<&str>) -> String {
    let svc = service_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("GunService");
    format!("/{svc}/Tun")
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::FutureExt;

    #[test]
    fn h2_window_demand_notifies_on_sustained_consumption() {
        let signal = Arc::new(Notify::new());
        let mut demand = H2WindowDemand::new(Arc::clone(&signal));
        let start = demand.since;

        demand.consume_at(
            H2_STREAM_WINDOW as usize,
            start + Duration::from_millis(100),
        );
        assert!(signal.notified().now_or_never().is_none());

        demand.consume_at(
            H2_STREAM_WINDOW as usize,
            start + Duration::from_millis(500),
        );
        assert!(signal.notified().now_or_never().is_some());
    }

    #[test]
    fn h2_window_demand_skips_notify_when_consumption_is_slow() {
        let signal = Arc::new(Notify::new());
        let mut demand = H2WindowDemand::new(Arc::clone(&signal));
        let start = demand.since;

        demand.consume_at(
            2 * H2_STREAM_WINDOW as usize,
            start + Duration::from_secs(2),
        );
        assert!(signal.notified().now_or_never().is_none());
    }
}
