//! Core stream, packet transport, and inbound routing contracts shared across
//! `honk-outbound`, `honk-inbound`, `honk-endpoint`, and `honk-core`.

use std::fmt::{self, Debug};
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::task::AtomicWaker;
use tokio::io::{AsyncRead, AsyncWrite};

/// Object-safe trait combining `AsyncRead + AsyncWrite + Send + Unpin + Debug`.
///
/// The `as_any`/`into_any` accessors allow the relay layer to downcast back to
/// concrete `TcpStream` instances for zero-copy `splice(2)` datapaths.
pub trait AsyncReadWrite: AsyncRead + AsyncWrite + Send + Unpin + Debug {
    /// Borrow this stream as `Any` for type checks.
    fn as_any(&self) -> &dyn std::any::Any;
    /// Consume this boxed stream as `Any` for owned downcasts.
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any>;
}

impl<T> AsyncReadWrite for T
where
    T: AsyncRead + AsyncWrite + Send + Unpin + Debug + 'static,
{
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> {
        self
    }
}

/// How the packets of a `bridge` outbound leave the host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BridgeVia {
    /// The interface to send from instead of the one the routes give.
    pub interface: Option<String>,
    /// The bridge's own device, routing table and rule priority, which Linux needs.
    pub name: Option<String>,
    pub table: Option<u32>,
    pub rule_priority: Option<u32>,
}

/// Leave to pass on the packets of one flow.
pub struct BridgeGrant {
    pub via: BridgeVia,
    pub upload: Arc<AtomicU64>,
    pub download: Arc<AtomicU64>,
    pub close: Arc<StreamClose>,
    /// Lists the flow while it lives.
    pub guard: Box<dyn Send + Sync>,
}

impl BridgeGrant {
    /// For a flow that is not listed.
    pub fn unlisted(via: BridgeVia) -> Self {
        BridgeGrant {
            via,
            upload: Arc::default(),
            download: Arc::default(),
            close: Arc::default(),
            guard: Box::new(()),
        }
    }
}

/// Ends a stream from outside the task that relays it.
#[derive(Default)]
pub struct StreamClose {
    closed: AtomicBool,
    waker: AtomicWaker,
}

impl StreamClose {
    pub fn close(&self) {
        self.closed.store(true, Ordering::Release);
        self.waker.wake();
    }

    pub fn check(&self) -> io::Result<()> {
        if self.closed.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "connection closed on request",
            ));
        }
        Ok(())
    }

    /// Ready once closed; only the latest caller is woken.
    pub fn poll_closed(&self, cx: &mut Context<'_>) -> Poll<io::Error> {
        if let Err(err) = self.check() {
            return Poll::Ready(err);
        }
        self.waker.register(cx.waker());
        // Checked after registering, so a close in between is not lost.
        self.check().map_or_else(Poll::Ready, |()| Poll::Pending)
    }

    pub async fn closed(&self) -> io::Error {
        let mut registered: Option<Waker> = None;
        std::future::poll_fn(|cx| {
            if let Err(err) = self.check() {
                return Poll::Ready(err);
            }
            if registered
                .as_ref()
                .is_some_and(|waker| waker.will_wake(cx.waker()))
            {
                return Poll::Pending;
            }
            self.waker.register(cx.waker());
            // Checked after registering, so a close in between is not lost.
            if let Err(err) = self.check() {
                return Poll::Ready(err);
            }
            registered = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }

    /// Runs one read of a stream this can end, including while it waits for data.
    pub fn poll_read(
        &self,
        cx: &mut Context<'_>,
        read: impl FnOnce(&mut Context<'_>) -> Poll<io::Result<()>>,
    ) -> Poll<io::Result<()>> {
        self.check()?;
        let poll = read(cx);
        if poll.is_pending()
            && let Poll::Ready(error) = self.poll_closed(cx)
        {
            return Poll::Ready(Err(error));
        }
        poll
    }
}

/// Plain `TcpStream` paired with an opaque owner guard (e.g., connection-tracker
/// lifetime handle) and byte counters so Linux `splice(2)` zero-copy remains
/// active even when connection tracking is enabled.
pub struct GuardedPlainTcp {
    pub stream: tokio::net::TcpStream,
    pub guard: crate::SpliceGuard,
    pub upload: Arc<AtomicU64>,
    pub download: Arc<AtomicU64>,
    /// Whoever takes `stream` out must also stop when this closes.
    pub close: Arc<StreamClose>,
}

impl Debug for GuardedPlainTcp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GuardedPlainTcp").finish_non_exhaustive()
    }
}

impl AsyncRead for GuardedPlainTcp {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        let this = self.get_mut();
        let before = buf.filled().len();
        let poll = this.close.poll_read(cx, |cx| {
            std::pin::Pin::new(&mut this.stream).poll_read(cx, buf)
        });
        if matches!(poll, std::task::Poll::Ready(Ok(()))) {
            let delta = buf.filled().len().saturating_sub(before);
            if delta > 0 {
                this.download.fetch_add(delta as u64, Ordering::Relaxed);
            }
        }
        poll
    }
}

impl AsyncWrite for GuardedPlainTcp {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<io::Result<usize>> {
        self.close.check()?;
        let poll = std::pin::Pin::new(&mut self.stream).poll_write(cx, buf);
        if let std::task::Poll::Ready(Ok(n)) = poll
            && n > 0
        {
            self.upload.fetch_add(n as u64, Ordering::Relaxed);
        }
        poll
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// A local packet refusal that must not be treated as transport health.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketRejection {
    Policy,
    InvalidSize,
    Capacity,
    Cancelled,
}

impl fmt::Display for PacketRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Policy => f.write_str("UDP target rejected by policy"),
            Self::InvalidSize => f.write_str("UDP packet size is invalid"),
            Self::Capacity => f.write_str("UDP transport capacity is exhausted"),
            Self::Cancelled => f.write_str("UDP transport preparation was cancelled"),
        }
    }
}

impl std::error::Error for PacketRejection {}

impl From<PacketRejection> for io::Error {
    fn from(rejection: PacketRejection) -> Self {
        let kind = match rejection {
            PacketRejection::Policy => io::ErrorKind::PermissionDenied,
            PacketRejection::InvalidSize => io::ErrorKind::InvalidInput,
            PacketRejection::Capacity => io::ErrorKind::WouldBlock,
            PacketRejection::Cancelled => io::ErrorKind::ConnectionAborted,
        };
        Self::new(kind, rejection)
    }
}

/// Snapshot identifying one asynchronous QUIC packet send.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct QuicSendToken {
    pub ack_epoch: u64,
    pub ack_baseline: u64,
    pub sent_baseline: u64,
    active: bool,
}

impl QuicSendToken {
    pub const INACTIVE: Self = Self {
        ack_epoch: 0,
        ack_baseline: 0,
        sent_baseline: 0,
        active: false,
    };

    pub const fn new(ack_epoch: u64, ack_baseline: u64, sent_baseline: u64) -> Self {
        Self {
            ack_epoch,
            ack_baseline,
            sent_baseline,
            active: true,
        }
    }

    pub const fn is_active(self) -> bool {
        self.active
    }
}

/// Framed UDP packet transport — the production UDP contract.
#[async_trait]
pub trait PacketTransport: Send + Sync + Debug {
    /// The relay target a flow reports as its destination.
    fn relay_addr(&self) -> SocketAddr;
    /// Whether server-carried metadata may authoritatively name a logical
    /// reply source before the endpoint has observed its first response.
    fn allows_full_cone_replies(&self) -> bool {
        false
    }
    /// Per-packet send deadline.
    fn send_timeout(&self) -> Duration {
        Duration::from_secs(5)
    }
    /// Capture the ACK baseline before an asynchronous QUIC send begins.
    fn record_quic_send_started(&self) -> QuicSendToken {
        QuicSendToken::INACTIVE
    }
    /// Record a packet accepted by the QUIC transport.
    fn record_quic_send_success(&self, _token: QuicSendToken) {}
    /// Record a QUIC packet wait that reached its deadline.
    fn record_quic_send_timeout(&self, _token: QuicSendToken) {}
    /// Record a non-timeout send failure.
    fn record_quic_send_failure(&self, _token: QuicSendToken) {}
    /// Whether this transport's shared QUIC path was retired by the watchdog.
    fn quic_path_stalled(&self) -> bool {
        false
    }
    /// Whether a driver send deadline is packet-local congestion rather than tunnel death.
    fn send_timeout_is_congestion(&self) -> bool {
        false
    }
    /// Attempt a non-blocking send without allocating or spawning a task.
    /// Returns `Ok(Some(()))` if sent, `Ok(None)` to fall back to `send_packet`.
    fn try_send_packet(&self, _data: &[u8]) -> io::Result<Option<()>> {
        Ok(None)
    }
    async fn send_packet(&self, data: &[u8]) -> io::Result<()>;
    /// Stronger admission for a flow's first datagram.
    async fn send_packet_confirmed(&self, data: &[u8]) -> io::Result<()> {
        self.send_packet(data).await
    }
    /// Admit the first datagram under its selecting route's authority.
    async fn send_packet_checked(
        &self,
        _data: &[u8],
        _current: &(dyn Fn() -> bool + Send + Sync),
    ) -> io::Result<()> {
        Err(PacketRejection::Policy.into())
    }
    async fn recv_packet(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)>;
}

/// Target address decoded from an inbound protocol handshake or L3 endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TargetAddr {
    Ip(SocketAddr),
    Domain(String, u16),
}

impl TargetAddr {
    pub fn port(&self) -> u16 {
        match self {
            Self::Ip(addr) => addr.port(),
            Self::Domain(_, port) => *port,
        }
    }

    pub fn host_string(&self) -> String {
        match self {
            Self::Ip(addr) => addr.ip().to_string(),
            Self::Domain(host, _) => host.clone(),
        }
    }
}

/// Metadata attached to every accepted inbound connection/flow.
#[derive(Debug, Clone)]
pub struct InboundMeta {
    pub inbound_name: String,
    pub inbound_type: &'static str,
    pub protocol: &'static str,
    pub auth_user: Option<String>,
    pub src_addr: SocketAddr,
}

/// Whether `inbound_type` is a `mixed`, `socks` or `http` listener, whose client names its
/// destination in a proxy request and shares its address with other local programs.
pub fn is_proxy_request_inbound(inbound_type: &str) -> bool {
    matches!(inbound_type, "mixed" | "socks" | "http")
}

/// An inbound that started, as the control API reports it.
pub struct InboundStatus {
    pub tag: String,
    pub kind: &'static str,
    /// `None` for a TUN.
    pub listen: Option<SocketAddr>,
    /// False once the inbound stopped on its own.
    pub running: Box<dyn Fn() -> bool + Send + Sync>,
    /// Settings and live counters of a TUN.
    pub tun: Option<Box<dyn Fn() -> serde_json::Value + Send + Sync>>,
}

/// Bridge from inbound/endpoint listeners into `Router` & outbounds.
#[async_trait]
pub trait InboundRouter: Send + Sync + 'static {
    async fn open_tcp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Box<dyn AsyncReadWrite>>;

    async fn open_udp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Arc<dyn PacketTransport>>;

    /// Optionally sniff initial bytes from `stream` before opening the outbound TCP connection.
    ///
    /// Returns `(upstream, buffered_prefix)` where `buffered_prefix` holds any bytes consumed
    /// during sniffing that the caller must write to `upstream` before relaying the remainder
    /// of `stream`. Default skips sniffing and delegates directly to [`open_tcp`](Self::open_tcp).
    async fn open_tcp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        _stream: &mut (dyn AsyncRead + Unpin + Send),
    ) -> io::Result<(Box<dyn AsyncReadWrite>, Vec<u8>)> {
        Ok((self.open_tcp(meta, target).await?, Vec::new()))
    }

    /// Optionally sniff the flow's first packets before opening the outbound UDP transport.
    ///
    /// `held` starts with the first packet. A router that needs more to decide moves them there
    /// from `more`; the caller sends all of `held`, in order, on the returned transport.
    /// Default skips sniffing and delegates directly to [`open_udp`](Self::open_udp).
    async fn open_udp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        _held: &mut Vec<Vec<u8>>,
        _more: Option<&mut tokio::sync::mpsc::Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.open_udp(meta, target).await
    }

    /// Every way that [`bridge_flow`](Self::bridge_flow) may now grant, `None` without any.
    /// Asked very often, so it is the same `Arc` until a reload.
    fn bridges(&self) -> Option<Arc<[BridgeVia]>> {
        None
    }

    /// Whether the packets of a new `tcp`, `udp` or `icmp` flow leave the host by themselves,
    /// and where. `first` is a datagram's payload. An inbound that gets `None`, or cannot do it,
    /// opens the flow as usual.
    async fn bridge_flow(
        &self,
        _meta: &InboundMeta,
        _network: &'static str,
        _dst: SocketAddr,
        _first: &[u8],
    ) -> Option<BridgeGrant> {
        None
    }

    /// Told of every inbound that starts; a TUN that starts again replaces its earlier status.
    fn inbound_started(&self, _status: InboundStatus) {}

    /// Told when an inbound listener stops during reload or shutdown.
    fn inbound_stopped(&self, _tag: &str) {}

    /// Whether [`handle_dns`](Self::handle_dns) is wired to a live DNS resolver.
    fn supports_dns(&self) -> bool {
        false
    }

    /// Answers a DNS query an inbound intercepted. `stream` is set for a client that asked over
    /// TCP and so takes an answer of any size.
    async fn handle_dns(
        &self,
        _query: &[u8],
        _src_addr: SocketAddr,
        _stream: bool,
    ) -> Option<Vec<u8>> {
        None
    }
}
