//! Sends the packets of TUN flows out of the host unchanged but for their source, as a router
//! doing NAT would, so TCP, UDP and ping keep their own end-to-end behaviour.
//!
//! [`Bridge`] holds the flows; a [`Wire`] moves packets between it and the network, as in
//! sing-box's `bridge` outbound: WinDivert on 64-bit Windows, and the kernel's own router behind
//! a second TUN on Linux and rooted Android.

#[cfg(any(target_os = "linux", target_os = "android"))]
mod kernel;
mod packet;
#[cfg(all(windows, target_arch = "x86_64"))]
mod windivert;

use std::collections::{HashMap, HashSet};
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use honk_netstack::DirectTxSink;
use honk_netstack::wire::{
    FLAG_FIN, FLAG_RST, FLAG_SYN, IPV6_HEADER, L4Checksum, L4Kind, Parsed, TCP_HEADER, TcpHeader,
    TcpOptions, emit_tcp, parse_packet,
};

use crate::compat::sync::lock;
pub(crate) use packet::Ends;
use packet::{ICMP_ERROR_HEADER, Quoted, Side, Sum, TooBig};

/// No reservation covers echo identifiers. Programs on the host rarely use these, and a reply
/// must also come from an address honk pinged.
const ECHO_IDS: RangeInclusive<u16> = 0x8000..=0xffff;
/// How long a flow without replies keeps its source before the route is looked up again.
const SILENCE: Duration = Duration::from_secs(5);
const TCP_IDLE: Duration = Duration::from_secs(2 * 3600 + 240);
const TCP_OPENING_IDLE: Duration = Duration::from_secs(240);
const TCP_CLOSED_IDLE: Duration = Duration::from_secs(10);
const ECHO_IDLE: Duration = Duration::from_secs(60);
/// Packets and bytes one call of [`Wire::send`] takes.
const BATCH_PACKETS: usize = 255;
const BATCH_BYTES: usize = 256 * 1024;
/// The longest TCP header.
const TCP_HEADER_MOST: usize = 60;

const FIN_SENT: u8 = 1;
const FIN_RECEIVED: u8 = 2;
const RESET: u8 = 4;

/// Whether [`Bridge::open`] can work on this system.
pub const SUPPORTED: bool = PER_OUTBOUND || cfg!(all(windows, target_arch = "x86_64"));

/// Whether every outbound needs a bridge of its own; one serves all of them elsewhere.
pub const PER_OUTBOUND: bool = cfg!(any(target_os = "linux", target_os = "android"));

/// Where packets inside the host's router come from, until they leave with its own address.
pub const INSIDE: [&str; 2] = ["192.0.2.0/24", "2001:db8::/120"];

fn is_inside(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.octets().starts_with(&[192, 0, 2]),
        IpAddr::V6(ip) => ip.to_bits() >> 8 == 0x2001_0db8 << 88,
    }
}

/// How [`Bridge::open`] sets up the kernel's router. Not used on Windows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BridgeOptions {
    /// Every packet leaves by this interface instead of the one the host's routes give.
    pub interface: Option<String>,
    /// The name of the bridge's own TUN.
    pub name: Option<String>,
    /// The routing table that holds the way out.
    pub table: Option<u32>,
    /// The priority of the policy rules that select it.
    pub rule_priority: Option<u32>,
    /// The TUN whose flows it takes, which nothing it forwards may enter again.
    pub client: Option<String>,
    /// The mark that keeps honk's own sockets off that TUN.
    pub mark: u32,
}

/// What a TUN leaves undone of a packet, in the header it puts before each (`virtio_net_hdr`).
/// All zeros for a finished packet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offload(pub [u8; 10]);

impl Offload {
    const NEEDS_CHECKSUM: u8 = 1;
    const ECN: u8 = 0x80;

    fn sum(self) -> Sum {
        if self.0[0] & Self::NEEDS_CHECKSUM == 0 {
            Sum::Whole
        } else {
            Sum::Pseudo
        }
    }

    /// Whether the kernel merged several segments into the packet.
    fn merged(self) -> bool {
        self.0[1] & !Self::ECN != 0
    }

    /// Of a finished packet that came in fragments of at most `size` bytes. The header has a
    /// field for the size of merged segments, which is free in a packet that is not merged.
    pub(crate) fn reassembled(size: usize) -> Self {
        let [a, b] = u16::try_from(size).unwrap_or(u16::MAX).to_ne_bytes();
        Self([0, 0, 0, 0, a, b, 0, 0, 0, 0])
    }

    fn fragment_size(self) -> Option<usize> {
        let size = u16::from_ne_bytes([self.0[4], self.0[5]]);
        (!self.merged() && size != 0).then_some(size.into())
    }
}

/// Where a flow's client takes its replies.
pub trait Client: Send + Sync {
    /// Whether it takes packets with something left to do.
    fn offloads(&self) -> bool {
        false
    }

    /// A packet that finds no room is lost, as in a router's queue.
    fn send(&self, offload: Offload, packet: &[u8]);
}

/// A device ring as a [`Client`].
pub(crate) struct Ring(pub Arc<dyn DirectTxSink>);

impl Client for Ring {
    fn send(&self, _: Offload, packet: &[u8]) {
        let _ = self
            .0
            .try_send_tcp_with(packet.len(), &mut |slot| slot.copy_from_slice(packet));
    }
}

/// The driver file, kept open so that nothing can replace it before the system loads it.
pub type DriverFile = (PathBuf, std::fs::File);

static DRIVER: OnceLock<fn() -> io::Result<DriverFile>> = OnceLock::new();

/// Names what finds and checks the WinDivert driver the first time a bridge opens. The first
/// call wins.
pub fn set_driver(open: fn() -> io::Result<DriverFile>) {
    let _ = DRIVER.set(open);
}

/// Moves whole IP packets between a [`Bridge`] and the network.
pub trait Wire: Send + Sync + 'static {
    /// Sends `count` packets, which lie back to back in `packets`: at most 255, and 256 KiB.
    fn send(&self, packets: &[u8], count: usize);

    /// Takes another block of TCP or UDP ports from the host. Packets that arrive on them go to
    /// [`Replies::claim`] from then on.
    fn reserve(&self, kind: L4Kind) -> io::Result<RangeInclusive<u16>>;

    /// Undoes everything now, even if flows are left.
    fn close(&self) {}

    /// Set when the packets go to a router, not onto the network itself.
    fn router(&self) -> Option<&dyn Router> {
        None
    }
}

/// The host's own router. It gives packets the address of the way out, cuts them to its size and
/// reports the ones too big.
pub trait Router {
    /// The address that packets must come from, `None` when it does not route the family.
    fn source(&self, v6: bool) -> Option<IpAddr>;

    /// The largest packet its way out takes.
    fn mtu(&self, v6: bool) -> usize;

    /// Sends the packet that starts with `head` and goes on with `rest`.
    fn send(&self, offload: Offload, head: &[u8], rest: &[u8]);
}

/// Counts a flow's bytes and may end it.
pub trait FlowMeter: Send + Sync + 'static {
    fn sent(&self, bytes: usize);
    fn received(&self, bytes: usize);
    fn closed(&self) -> bool;
}

/// The address of the host that packets of a flow now leave from, `None` without a route.
pub type SourceLookup = Box<dyn Fn() -> Option<IpAddr> + Send + Sync>;

/// What a [`FlowSink`](crate::FlowSink) answers for a flow whose packets go out by themselves.
pub struct BridgedFlow {
    pub bridge: Arc<Bridge>,
    pub source: IpAddr,
    /// The largest packet the interface of `source` sends.
    pub mtu: usize,
    pub lookup: SourceLookup,
    pub meter: Arc<dyn FlowMeter>,
    pub udp_timeout: Duration,
}

struct Flow {
    kind: L4Kind,
    /// Its ends as the TUN sees them.
    client: SocketAddr,
    remote: SocketAddr,
    /// What the network sees instead of `client`.
    source: SocketAddr,
    client_mtu: usize,
    mtu: usize,
    mss: u16,
    to_client: Arc<dyn Client>,
    meter: Arc<dyn FlowMeter>,
    idle_limit: Duration,
    opened: Instant,
    /// Milliseconds since `opened`.
    active: AtomicU64,
    replied: AtomicU64,
    /// The TCP sequence number the client expects next, if nothing was lost.
    client_next: AtomicU32,
    state: AtomicU8,
}

impl Flow {
    fn now(&self) -> u64 {
        u64::try_from(self.opened.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn note(&self, ends: &Ends, fin: u8) {
        let mut state = 0;
        if ends.has(FLAG_FIN) {
            state |= fin;
        }
        if ends.has(FLAG_RST) {
            state |= RESET;
        }
        if state != 0 {
            self.state.fetch_or(state, Ordering::Relaxed);
        }
    }

    fn finished(&self) -> bool {
        let state = self.state.load(Ordering::Relaxed);
        state & RESET != 0 || state == FIN_SENT | FIN_RECEIVED
    }

    fn idle_limit(&self) -> Duration {
        if self.kind != L4Kind::Tcp {
            self.idle_limit
        } else if self.finished() {
            TCP_CLOSED_IDLE
        } else if self.replied.load(Ordering::Relaxed) == 0 {
            TCP_OPENING_IDLE
        } else {
            TCP_IDLE
        }
    }

    fn expired(&self, now: u64) -> bool {
        let idle = now.saturating_sub(self.active.load(Ordering::Relaxed));
        u128::from(idle) > self.idle_limit().as_millis()
    }

    /// Hands the client a packet whose addresses are already its own.
    fn deliver(&self, packet: &[u8]) {
        self.to_client.send(Offload::default(), packet);
    }

    /// Passes a reply on, cut to the size of the TUN.
    fn reply(&self, packet: &mut [u8], ends: &Ends, offload: Offload) {
        let now = self.now();
        self.active.store(now, Ordering::Relaxed);
        self.replied.store(now.max(1), Ordering::Relaxed);
        self.note(ends, FIN_RECEIVED);
        if ends.kind == L4Kind::Tcp
            && let Some(next) = packet::sequence_after(packet, ends)
        {
            let old = self.client_next.load(Ordering::Relaxed);
            if ends.has(FLAG_SYN) || next.wrapping_sub(old) < 1 << 31 {
                self.client_next.store(next, Ordering::Relaxed);
            }
        }
        self.meter.received(packet.len());
        if ends.has(FLAG_SYN) {
            let _ = packet::clamp_mss(packet, ends.l4, self.mss, offload.sum());
        }
        let ends = Ends {
            src: self.remote,
            dst: self.client,
            ..*ends
        };
        let fits = packet.len() <= self.client_mtu || offload.merged();
        if fits && self.to_client.offloads() {
            return self.to_client.send(offload, packet);
        }
        if offload.sum() == Sum::Pseudo {
            let (src, dst) = (ends.src.ip(), ends.dst.ip());
            let _ = packet::fill_checksum(packet, ends.l4, ends.kind, src, dst);
        }
        if ends.kind != L4Kind::Tcp && packet.len() > self.client_mtu {
            // The limit is the TUN's own, which no path MTU discovery is about.
            let _ = packet::allow_fragments(packet);
        }
        let _ = packet::fit(packet, &ends, self.client_mtu, next_ident(), |part| {
            self.deliver(part);
        });
    }

    /// Ends the client's side of a connection that is given up; it may only be listening.
    fn reset_client(&self) {
        let open = self.kind == L4Kind::Tcp
            && self.replied.load(Ordering::Relaxed) != 0
            && !self.finished();
        if !open {
            return;
        }
        let header = TcpHeader {
            src: self.remote,
            dst: self.client,
            seq: self.client_next.load(Ordering::Relaxed),
            ack: 0,
            flags: FLAG_RST,
            window: 0,
        };
        let mut packet = [0; IPV6_HEADER + TCP_HEADER];
        let options = TcpOptions::default();
        let len = emit_tcp(&mut packet, &header, &options, 0, L4Checksum::Full, |_| {
            Some(())
        });
        if let Some(packet) = len.and_then(|len| packet.get(..len)) {
            self.deliver(packet);
        }
    }
}

fn next_ident() -> u32 {
    static IDENT: AtomicU32 = AtomicU32::new(1);
    IDENT.fetch_add(1, Ordering::Relaxed)
}

/// What tells one flow's replies from another's: the local port and the remote end.
type ReplyKey = (L4Kind, u16, SocketAddr);

/// One UDP port of the host for each UDP socket of a client, whomever it talks to, so that peers
/// can find each other through it.
struct UdpPort {
    port: u16,
    flows: usize,
}

#[derive(Default)]
struct Table {
    flows: HashMap<ReplyKey, Arc<Flow>>,
    udp: HashMap<(SocketAddr, IpAddr), UdpPort>,
    udp_ports: HashSet<u16>,
    tcp_blocks: Vec<RangeInclusive<u16>>,
    udp_blocks: Vec<RangeInclusive<u16>>,
    /// Where the next search for a free port starts, so that a port just closed rests.
    next: usize,
}

impl Table {
    fn blocks(&self, kind: L4Kind) -> &[RangeInclusive<u16>] {
        const ECHO: &[RangeInclusive<u16>] = &[ECHO_IDS];
        match kind {
            L4Kind::Tcp => &self.tcp_blocks,
            L4Kind::Udp => &self.udp_blocks,
            L4Kind::Icmp => ECHO,
        }
    }

    fn free_port(&mut self, kind: L4Kind, remote: SocketAddr) -> Option<u16> {
        let ports = || self.blocks(kind).iter().cloned().flatten();
        let total = ports().count();
        if kind == L4Kind::Udp && self.udp_ports.len() >= total {
            return None;
        }
        let start = self.next % total.max(1);
        let (offset, port) = ports()
            .chain(ports())
            .skip(start)
            .take(total)
            .enumerate()
            .find(|(_, port)| match kind {
                L4Kind::Udp => !self.udp_ports.contains(port),
                _ => !self.flows.contains_key(&(kind, *port, remote)),
            })?;
        self.next = start + offset + 1;
        Some(port)
    }

    fn port(
        &mut self,
        kind: L4Kind,
        client: SocketAddr,
        remote: SocketAddr,
        source: IpAddr,
    ) -> Option<u16> {
        if kind != L4Kind::Udp {
            return self.free_port(kind, remote);
        }
        if let Some(shared) = self.udp.get_mut(&(client, source)) {
            let free = !self.flows.contains_key(&(kind, shared.port, remote));
            shared.flows += usize::from(free);
            return free.then_some(shared.port);
        }
        let port = self.free_port(kind, remote)?;
        self.udp_ports.insert(port);
        self.udp
            .insert((client, source), UdpPort { port, flows: 1 });
        Some(port)
    }

    fn release(&mut self, flow: &Flow) {
        let port = flow.source.port();
        self.flows.remove(&(flow.kind, port, flow.remote));
        if flow.kind != L4Kind::Udp {
            return;
        }
        let key = (flow.client, flow.source.ip());
        if let Some(shared) = self.udp.get_mut(&key) {
            shared.flows -= 1;
            if shared.flows == 0 {
                self.udp.remove(&key);
                self.udp_ports.remove(&port);
            }
        }
    }
}

/// The flows of a [`Bridge`] by what their replies look like.
#[derive(Default)]
pub struct Replies(Mutex<Table>);

impl Replies {
    /// Passes a packet from the network on to its client. `false` leaves it to the host, and
    /// unchanged. `checksum_ok` is false when a network card already checked the packet, whose
    /// own checksum may then be anything.
    pub fn claim(&self, packet: &mut [u8], checksum_ok: bool) -> bool {
        self.try_claim(packet, checksum_ok, Offload::default())
            .is_some()
    }

    /// [`claim`](Self::claim) for a packet that comes out of a TUN.
    pub fn claim_offloaded(&self, packet: &mut [u8], offload: Offload) -> bool {
        self.try_claim(packet, true, offload).is_some()
    }

    fn flow(&self, key: &ReplyKey, source: SocketAddr) -> Option<Arc<Flow>> {
        let table = lock(&self.0);
        let flow = table.flows.get(key).filter(|flow| {
            // The host's own stack then resets a closed connection.
            flow.source == source && !flow.meter.closed()
        })?;
        Some(Arc::clone(flow))
    }

    fn try_claim(&self, packet: &mut [u8], checksum_ok: bool, offload: Offload) -> Option<()> {
        if !checksum_ok {
            packet::fill_ip_checksum(packet)?;
        }
        let Ok(Parsed::Packet(view)) = parse_packet(packet) else {
            return None;
        };
        let (from, to, len) = (view.src, view.dst, view.packet.len());
        let Some(ends) = Ends::of(&view) else {
            let l4 = len.checked_sub(view.l4.len())?;
            let error = match (from, *view.l4.first()?) {
                _ if view.kind != L4Kind::Icmp => false,
                (IpAddr::V4(_), code) => matches!(code, 3 | 4 | 11 | 12),
                (IpAddr::V6(_), code) => matches!(code, 1..=4),
            };
            let packet = packet.get_mut(..len).filter(|_| error)?;
            return self.claim_error(packet, l4, from, to);
        };
        let packet = packet.get_mut(..len)?;
        let flow = self.flow(&(ends.kind, ends.dst.port(), ends.src), ends.dst)?;
        let side = Side::Destination;
        packet::set_end(packet, ends.l4, ends.kind, side, flow.client, offload.sum())?;
        if !checksum_ok {
            packet::fill_checksum(packet, ends.l4, ends.kind, from, flow.client.ip())?;
        }
        flow.reply(packet, &ends, offload);
        Some(())
    }

    /// Passes on an ICMP error about a packet that a client sent through the bridge.
    fn claim_error(&self, packet: &mut [u8], l4: usize, from: IpAddr, to: IpAddr) -> Option<()> {
        let inner = l4 + ICMP_ERROR_HEADER;
        let quoted = Quoted::parse(packet.get(inner..)?)?;
        let key = (quoted.kind, quoted.src.port(), quoted.dst);
        let flow = self
            .flow(&key, quoted.src)
            .filter(|_| quoted.src.ip() == to)?;
        let client = flow.client;
        let body = packet.get_mut(inner..)?;
        // The quoted checksum may be unfinished, and nobody checks it.
        packet::set_end(
            body,
            quoted.l4,
            quoted.kind,
            Side::Source,
            client,
            Sum::Whole,
        )?;
        packet::set_address(packet, Side::Destination, client.ip())?;
        let from = if is_inside(from) {
            // A host drops what comes in with an address of its own, which the bridge's TUN has.
            let remote = flow.remote.ip();
            packet::set_address(packet, Side::Source, remote)?;
            remote
        } else {
            from
        };
        packet::fill_checksum(packet, l4, L4Kind::Icmp, from, client.ip())?;
        flow.deliver(packet);
        Some(())
    }
}

/// Every flow that leaves as packets, and the way out.
pub struct Bridge {
    replies: Arc<Replies>,
    wire: Box<dyn Wire>,
    closed: AtomicBool,
}

impl std::fmt::Debug for Bridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bridge").finish_non_exhaustive()
    }
}

impl Bridge {
    /// Loads the WinDivert driver unless it already runs, which needs administrator rights and
    /// may take seconds.
    #[cfg(all(windows, target_arch = "x86_64"))]
    pub fn open(_: &BridgeOptions) -> io::Result<Self> {
        let find = DRIVER.get().copied().ok_or(io::ErrorKind::NotFound)?;
        Self::over(|replies| {
            Ok(Box::new(windivert::WinDivert::open(replies, find)?) as Box<dyn Wire>)
        })
    }

    /// Sets up a TUN, policy routes, forwarding and source NAT, which needs `CAP_NET_ADMIN`.
    /// Dropping the bridge undoes all of it. Blocks for a moment.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn open(options: &BridgeOptions) -> io::Result<Self> {
        Self::over(|replies| {
            Ok(Box::new(kernel::KernelRouter::open(replies, options)?) as Box<dyn Wire>)
        })
    }

    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        all(windows, target_arch = "x86_64")
    )))]
    pub fn open(_: &BridgeOptions) -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// Ends every flow, and undoes what [`open`](Self::open) did to the system.
    pub fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
        self.wire.close();
    }

    /// The host's router, if packets go through one.
    pub fn router(&self) -> Option<&dyn Router> {
        self.wire.router()
    }

    /// A bridge over the wire that `connect` makes, which gives what arrives to the replies.
    pub fn over(
        connect: impl FnOnce(Arc<Replies>) -> io::Result<Box<dyn Wire>>,
    ) -> io::Result<Self> {
        let replies = Arc::new(Replies::default());
        let bridge = Bridge {
            wire: connect(Arc::clone(&replies))?,
            replies,
            closed: AtomicBool::new(false),
        };
        bridge.reserve(L4Kind::Tcp)?;
        bridge.reserve(L4Kind::Udp)?;
        Ok(bridge)
    }

    fn reserve(&self, kind: L4Kind) -> io::Result<()> {
        let block = self.wire.reserve(kind)?;
        let mut table = lock(&self.replies.0);
        match kind {
            L4Kind::Udp => table.udp_blocks.push(block),
            _ => table.tcp_blocks.push(block),
        }
        Ok(())
    }

    fn source_port(&self, ends: &Ends, source: IpAddr) -> Option<u16> {
        let free = || lock(&self.replies.0).port(ends.kind, ends.src, ends.dst, source);
        if let Some(port) = free() {
            return Some(port);
        }
        if ends.kind == L4Kind::Icmp {
            return None;
        }
        self.reserve(ends.kind)
            .inspect_err(|error| tracing::debug!(%error, "bridge has no free port"))
            .ok()?;
        free()
    }
}

/// One flow's place in a [`Bridge`], given back on drop.
pub(crate) struct Lease {
    bridge: Arc<Bridge>,
    flow: Arc<Flow>,
    lookup: SourceLookup,
    /// When the route was last looked up, in the flow's time.
    checked: AtomicU64,
}

impl Drop for Lease {
    fn drop(&mut self) {
        lock(&self.bridge.replies.0).release(&self.flow);
        self.flow.reset_client();
    }
}

impl Lease {
    /// `ends` are those of the flow's first packet; its replies go to `to_client`, cut to
    /// `client_mtu`. `None` when no port is left.
    pub fn open(
        bridged: BridgedFlow,
        ends: &Ends,
        client_mtu: usize,
        to_client: Arc<dyn Client>,
    ) -> Option<Self> {
        let BridgedFlow {
            bridge,
            source,
            mtu,
            lookup,
            meter,
            udp_timeout,
        } = bridged;
        let port = bridge.source_port(ends, source)?;
        let headers = if source.is_ipv4() { 40 } else { 60 };
        let mss = mtu.min(client_mtu).saturating_sub(headers);
        let flow = Arc::new(Flow {
            kind: ends.kind,
            client: ends.src,
            remote: ends.dst,
            source: SocketAddr::new(source, port),
            client_mtu,
            mtu,
            mss: u16::try_from(mss).unwrap_or(u16::MAX),
            to_client,
            meter,
            idle_limit: if ends.kind == L4Kind::Icmp {
                ECHO_IDLE
            } else {
                udp_timeout
            },
            opened: Instant::now(),
            active: AtomicU64::new(0),
            replied: AtomicU64::new(0),
            client_next: AtomicU32::new(0),
            state: AtomicU8::new(0),
        });
        tracing::debug!(kind = ?flow.kind, remote = %flow.remote, source = %flow.source, "flow is bridged");
        lock(&bridge.replies.0)
            .flows
            .insert((ends.kind, port, ends.dst), Arc::clone(&flow));
        Some(Lease {
            bridge,
            flow,
            lookup,
            checked: AtomicU64::new(0),
        })
    }

    /// Whether `ends`, the next packet of the flow, still belongs on this lease.
    pub fn serves(&self, ends: &Ends) -> bool {
        let flow = &self.flow;
        if self.ended() || ends.has(FLAG_SYN) && flow.finished() {
            return false;
        }
        let now = flow.now();
        let checked = self.checked.load(Ordering::Relaxed);
        let heard = flow.replied.load(Ordering::Relaxed).max(checked);
        if Duration::from_millis(now.saturating_sub(heard)) >= SILENCE {
            self.checked.store(now, Ordering::Relaxed);
            // Replies to an address the host has left never arrive. It may get the same one back
            // after a moment without any.
            return (self.lookup)().is_none_or(|source| source == flow.source.ip());
        }
        true
    }

    fn ended(&self) -> bool {
        self.bridge.closed.load(Ordering::Relaxed) || self.flow.meter.closed()
    }

    pub fn expired(&self) -> bool {
        self.ended() || self.flow.expired(self.flow.now())
    }

    /// Sends `packet`, whose ends are `ends`, as the network shall see it; `batch` may hold it back
    /// until it is flushed.
    pub fn forward(&self, packet: &[u8], offload: Offload, ends: &Ends, batch: &mut Batch) {
        let flow = &self.flow;
        flow.active.store(flow.now(), Ordering::Relaxed);
        flow.note(ends, FIN_SENT);
        flow.meter.sent(packet.len());
        let router = self.bridge.wire.router();
        let changed = match router {
            Some(_) => packet.len().min(ends.l4 + TCP_HEADER_MOST),
            None => packet.len(),
        };
        let (head, rest) = packet.split_at(changed);
        let (mut out, sum) = (head.to_vec(), offload.sum());
        let side = Side::Source;
        if packet::set_end(&mut out, ends.l4, ends.kind, side, flow.source, sum).is_none() {
            return;
        }
        if ends.has(FLAG_SYN) {
            let _ = packet::clamp_mss(&mut out, ends.l4, flow.mss, sum);
        }
        let outside = Ends {
            src: flow.source,
            ..*ends
        };
        if let Some(router) = router {
            let Some(size) = offload.fragment_size() else {
                return router.send(offload, &out, rest);
            };
            out.extend_from_slice(rest);
            let _ = packet::fit(&mut out, &outside, size, next_ident(), |part| {
                router.send(Offload::default(), part, &[]);
            });
            return;
        }
        let fitted = packet::fit(&mut out, &outside, flow.mtu, next_ident(), |part| {
            batch.push(&self.bridge, part);
        });
        if fitted == Err(TooBig::Refused)
            && let Some(error) = packet::too_big(packet, ends, flow.mtu)
        {
            flow.deliver(&error);
        }
    }
}

/// Packets on their way out, sent together.
#[derive(Default)]
pub(crate) struct Batch {
    bridge: Option<Arc<Bridge>>,
    packets: Vec<u8>,
    count: usize,
}

impl Batch {
    fn push(&mut self, bridge: &Arc<Bridge>, packet: &[u8]) {
        let same = self
            .bridge
            .as_ref()
            .is_some_and(|own| Arc::ptr_eq(own, bridge));
        if !same || self.count == BATCH_PACKETS || self.packets.len() + packet.len() > BATCH_BYTES {
            self.flush();
            self.bridge = Some(Arc::clone(bridge));
        }
        self.packets.extend_from_slice(packet);
        self.count += 1;
    }

    pub fn flush(&mut self) {
        if self.count > 0
            && let Some(bridge) = &self.bridge
        {
            bridge.wire.send(&self.packets, self.count);
        }
        self.packets.clear();
        self.count = 0;
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test setup and assertions"
)]
pub(crate) mod tests;
