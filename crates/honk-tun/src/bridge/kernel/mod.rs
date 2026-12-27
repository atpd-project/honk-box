//! Bridges through the kernel's own router on Linux and rooted Android: packets go into a TUN of
//! the bridge, policy rules lead them out of the host, and nftables gives them its address there.

mod device;
mod routes;
mod sysctl;

use std::collections::{BTreeSet, HashSet};
use std::fs::File;
use std::io::{self, IoSlice, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use futures_util::{FutureExt, StreamExt};
use honk_netstack::frag::Reassembler;
use honk_netstack::wire::{
    L4Checksum, L4Kind, Parsed, build_udp, parse_packet, parse_udp_unverified,
};
use honk_nfqueue::MasqueradeTable;
use rtnetlink::MulticastGroup;
use rtnetlink::packet_core::NetlinkPayload;
use tokio::io::unix::AsyncFd;
use tokio_util::sync::CancellationToken;

use super::{BridgeOptions, Offload, Replies, Router, Wire};
use crate::compat::sync::lock;
use routes::Routes;
use sysctl::Forwarding;

/// Documentation ranges, which no host really has: [`INSIDE`](super::INSIDE).
const V4_BASE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 0);
const V6_BASE: Ipv6Addr = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0);
/// Each bridge takes two addresses out of them.
const MAX_BRIDGES: u8 = 100;
const DEFAULT_TABLE: u32 = 2200;
const DEFAULT_RULE_PRIORITY: u32 = 100;
/// The way out sets the limit, not the bridge's TUN.
const TUN_MTU: u32 = 65_535;
const ETHERNET_MTU: usize = 1500;
/// Ports below stay free for the check of the firewall.
const PORTS: RangeInclusive<u16> = 1024..=65_535;
const HEADER: usize = 10;
/// One change of a network brings many messages.
const SETTLE: Duration = Duration::from_millis(300);
const CHECK: &[u8] = b"honk bridge check";
const CHECK_TRIES: usize = 4;
const CHECK_WAIT: Duration = Duration::from_millis(250);

/// The numbers of the bridges in this process.
static NUMBERS: Mutex<Option<HashSet<u8>>> = Mutex::new(None);

/// The routing tables of the bridges in this process, which each empty their own.
static TABLES: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

struct Table(u32);

impl Drop for Table {
    fn drop(&mut self) {
        lock(&TABLES).remove(&self.0);
    }
}

impl Table {
    fn take(table: u32) -> io::Result<Self> {
        if !lock(&TABLES).insert(table) {
            let message = format!("another bridge has the routing table {table}");
            return Err(io::Error::new(io::ErrorKind::AddrInUse, message));
        }
        Ok(Table(table))
    }
}

struct Number(u8);

impl Drop for Number {
    fn drop(&mut self) {
        if let Some(numbers) = lock(&NUMBERS).as_mut() {
            numbers.remove(&self.0);
        }
    }
}

impl Number {
    fn take(is_free: impl Fn(u8) -> bool) -> io::Result<Self> {
        let mut numbers = lock(&NUMBERS);
        let numbers = numbers.get_or_insert_default();
        let number = (0..MAX_BRIDGES).find(|number| !numbers.contains(number) && is_free(*number));
        let number = number.ok_or_else(|| io::Error::other("no address left for a bridge"))?;
        numbers.insert(number);
        Ok(Number(number))
    }

    /// The address of the bridge's TUN, and the one that packets come from.
    fn addresses(number: u8, v6: bool) -> (IpAddr, IpAddr) {
        let own = u32::from(number) * 2 + 2;
        let address = |last: u32| -> IpAddr {
            if v6 {
                Ipv6Addr::from_bits(V6_BASE.to_bits() + u128::from(last)).into()
            } else {
                Ipv4Addr::from_bits(V4_BASE.to_bits() + last).into()
            }
        };
        (address(own), address(own + 1))
    }
}

struct Shared {
    file: Arc<File>,
    /// Cleared when the TUN is gone.
    open: AtomicBool,
    v4: IpAddr,
    v6: Option<IpAddr>,
    /// What the way out takes, IPv4 first.
    mtu: [AtomicUsize; 2],
}

impl Shared {
    fn sources(&self) -> impl Iterator<Item = IpAddr> {
        [Some(self.v4), self.v6].into_iter().flatten()
    }

    fn note_mtu(&self, v6: bool, mtu: Option<usize>) {
        let [first, second] = &self.mtu;
        let mtu = mtu.unwrap_or(ETHERNET_MTU).clamp(576, TUN_MTU as usize);
        (if v6 { second } else { first }).store(mtu, Ordering::Relaxed);
    }
}

/// Owns the thread that has set everything up and undoes it when this is dropped.
pub struct KernelRouter {
    shared: Arc<Shared>,
    reserved: Mutex<Vec<L4Kind>>,
    stop: CancellationToken,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Drop for KernelRouter {
    fn drop(&mut self) {
        self.close();
    }
}

impl KernelRouter {
    /// Fails without anything left behind.
    pub fn open(replies: Arc<Replies>, options: &BridgeOptions) -> io::Result<Self> {
        let (ready, opened) = mpsc::sync_channel(1);
        let stop = CancellationToken::new();
        let (options, stopped) = (options.clone(), stop.clone());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        // A thread of its own outlives the caller's runtime, which may end before the cleanup.
        let thread = std::thread::Builder::new()
            .name("honk-bridge".into())
            .spawn(move || runtime.block_on(run(&options, &replies, ready, stopped)))?;
        let shared = opened
            .recv()
            .unwrap_or_else(|_| Err(io::Error::other("the bridge ended")));
        match shared {
            Ok(shared) => Ok(KernelRouter {
                shared,
                reserved: Mutex::default(),
                stop,
                thread: Mutex::new(Some(thread)),
            }),
            Err(error) => {
                let _ = thread.join();
                Err(error)
            }
        }
    }
}

impl Wire for KernelRouter {
    // The router takes every packet.
    fn send(&self, _: &[u8], _: usize) {}

    fn close(&self) {
        self.shared.open.store(false, Ordering::Relaxed);
        self.stop.cancel();
        let thread = lock(&self.thread).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }

    /// The address is the bridge's alone, so all of its ports are free from the start.
    fn reserve(&self, kind: L4Kind) -> io::Result<RangeInclusive<u16>> {
        let mut reserved = lock(&self.reserved);
        if reserved.contains(&kind) {
            return Err(io::ErrorKind::AddrInUse.into());
        }
        reserved.push(kind);
        Ok(PORTS)
    }

    fn router(&self) -> Option<&dyn Router> {
        Some(&*self.shared)
    }
}

impl Router for Shared {
    fn source(&self, v6: bool) -> Option<IpAddr> {
        let source = if v6 { self.v6 } else { Some(self.v4) };
        source.filter(|_| self.open.load(Ordering::Relaxed))
    }

    fn mtu(&self, v6: bool) -> usize {
        let [first, second] = &self.mtu;
        (if v6 { second } else { first }).load(Ordering::Relaxed)
    }

    fn send(&self, offload: Offload, head: &[u8], rest: &[u8]) {
        let parts = [offload.0.as_slice(), head, rest].map(IoSlice::new);
        // Refused only when the kernel has no memory, or the bridge has ended.
        let _ = (&*self.file).write_vectored(&parts);
    }
}

async fn run(
    options: &BridgeOptions,
    replies: &Replies,
    ready: mpsc::SyncSender<io::Result<Arc<Shared>>>,
    stop: CancellationToken,
) {
    let mut setup = match Setup::connect(options).await {
        Ok(setup) => setup,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    match setup.start().await {
        Ok(shared) => {
            tracing::info!(
                device = %setup.routes.name,
                interface = setup.routes.interface.as_deref().unwrap_or("default"),
                table = setup.routes.table,
                ipv6 = shared.v6.is_some(),
                "bridge forwards packets"
            );
            let sources: Vec<IpAddr> = shared.sources().collect();
            let _ = ready.send(Ok(Arc::clone(&shared)));
            tokio::select! {
                () = stop.cancelled() => {}
                error = read_replies(&setup.tun, replies) => {
                    shared.open.store(false, Ordering::Relaxed);
                    tracing::warn!(%error, device = %setup.routes.name, "bridge ended");
                }
                () = watch(&setup.routes, &mut setup.changes, &shared, &sources) => {}
            }
            setup.undo().await;
        }
        Err(error) => {
            // Before the answer: a failed bridge leaves nothing behind.
            setup.undo().await;
            let _ = ready.send(Err(error));
        }
    }
}

type Changes = futures_util::stream::BoxStream<'static, ()>;

/// What there is to undo, whether or not all of it was done.
struct Setup {
    routes: Routes,
    changes: Changes,
    connection: tokio::task::JoinHandle<()>,
    tun: AsyncFd<Arc<File>>,
    /// The TUN's own address and the source of packets for IPv4 and IPv6.
    addresses: [(IpAddr, IpAddr); 2],
    client: Option<String>,
    forwarding: Vec<Forwarding>,
    masquerade: Option<MasqueradeTable>,
    _number: Number,
    _table: Table,
}

impl Setup {
    async fn connect(options: &BridgeOptions) -> io::Result<Self> {
        let (connection, handle, changes) = rtnetlink::new_multicast_connection(&[
            MulticastGroup::Link,
            MulticastGroup::Ipv4Route,
            MulticastGroup::Ipv6Route,
            MulticastGroup::Ipv4Rule,
            MulticastGroup::Ipv6Rule,
        ])?;
        // Ends with the runtime of this thread at the latest.
        let connection = tokio::spawn(connection);
        let changes = changes.filter_map(|(message, _)| {
            std::future::ready(match message.payload {
                NetlinkPayload::InnerMessage(change) => routes::matters(&change).then_some(()),
                // Some were lost.
                NetlinkPayload::Overrun(_) => Some(()),
                _ => None,
            })
        });

        let used = Routes::addresses(&handle).await?;
        let name = |number: u8| {
            let name = options.name.clone();
            name.unwrap_or_else(|| format!("honk-bridge{number}"))
        };
        let number = Number::take(|number| {
            let own = [false, true].map(|v6| Number::addresses(number, v6).0);
            let named = Path::new("/sys/class/net").join(name(number)).exists();
            let table = DEFAULT_TABLE + u32::from(number);
            !own.iter().any(|ip| used.contains(ip))
                && (options.name.is_some() || !named)
                && (options.table.is_some() || !lock(&TABLES).contains(&table))
        })?;
        let table = options.table.unwrap_or(DEFAULT_TABLE + u32::from(number.0));
        let held = Table::take(table)?;
        let name = name(number.0);
        let tun = Arc::new(device::create(&name)?);
        #[allow(unsafe_code, reason = "AsyncFd has no safe constructor")]
        // SAFETY: the `Arc` keeps this one file open for as long as the `AsyncFd` has it.
        let tun = unsafe { AsyncFd::register(tun) }?;
        let index = Routes::index_of(&handle, &name).await?;
        Ok(Setup {
            addresses: [false, true].map(|v6| Number::addresses(number.0, v6)),
            routes: Routes {
                handle,
                name,
                index,
                interface: options.interface.clone(),
                table,
                priority: options.rule_priority.unwrap_or(DEFAULT_RULE_PRIORITY),
                mark: options.mark,
            },
            changes: changes.boxed(),
            connection,
            tun,
            client: options.client.clone(),
            forwarding: Vec::new(),
            masquerade: None,
            _number: number,
            _table: held,
        })
    }

    async fn start(&mut self) -> io::Result<Arc<Shared>> {
        let sources = self.addresses.map(|(_, source)| source);
        self.routes.clear(&sources).await;
        self.routes.up(TUN_MTU).await?;
        self.masquerade = Some(MasqueradeTable::install(
            &format!("honk-bridge-{}", self.routes.name),
            &sources,
            &self.routes.name,
            self.client.as_deref(),
        )?);
        let [v4, v6] = self.addresses;
        let mtu = self.family(v4, false).await?;
        let second = self.family(v6, true).await;
        if let Err(error) = &second {
            tracing::debug!(%error, "bridge forwards no IPv6");
            self.forwarding.truncate(1);
        }
        let shared = Shared {
            file: Arc::clone(self.tun.get_ref()),
            open: AtomicBool::new(true),
            v4: v4.1,
            v6: second.is_ok().then_some(v6.1),
            mtu: Default::default(),
        };
        shared.note_mtu(false, mtu);
        shared.note_mtu(true, second.ok().flatten());
        Ok(Arc::new(shared))
    }

    /// Makes one IP version work, and returns the size of the packets that its way out takes.
    async fn family(
        &mut self,
        (own, source): (IpAddr, IpAddr),
        v6: bool,
    ) -> io::Result<Option<usize>> {
        self.forwarding.push(if v6 {
            Forwarding::v6()?
        } else {
            Forwarding::v4()?
        });
        let mtu = self.routes.sync(v6).await?;
        self.routes.attach(own, source).await?;
        self.check(source).await?;
        Ok(mtu)
    }

    /// Sends a packet that the router must hand right back. Docker and Android have it drop
    /// everything it should forward, and no table of the bridge's own can allow that again.
    async fn check(&self, source: IpAddr) -> io::Result<()> {
        let (from, to) = (SocketAddr::new(source, 9), SocketAddr::new(source, 10));
        let mut packet = [0; 128];
        let len = build_udp(&mut packet, from, to, CHECK, L4Checksum::Full)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        let packet = packet.get(..len).unwrap_or_default();
        let mut buffer = vec![0; HEADER + TUN_MTU as usize];
        let returned = async {
            loop {
                let read = read(&self.tun, &mut buffer).await?;
                let whole = buffer.get(HEADER..read).unwrap_or_default();
                if let Ok(Parsed::Packet(view)) = parse_packet(whole)
                    && view.kind == L4Kind::Udp
                    && view.dst == source
                    && parse_udp_unverified(&view).is_ok_and(|udp| udp.payload == CHECK)
                {
                    return Ok(());
                }
            }
        };
        let send = async {
            for _ in 0..CHECK_TRIES {
                let parts = [[0; HEADER].as_slice(), packet].map(IoSlice::new);
                let _ = (&**self.tun.get_ref()).write_vectored(&parts)?;
                tokio::time::sleep(CHECK_WAIT).await;
            }
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "the host's firewall drops forwarded packets; let it accept what comes from \
                     and goes to the interface '{}'",
                    self.routes.name
                ),
            ))
        };
        tokio::select! {
            returned = returned => returned,
            failed = send => failed,
        }
    }

    async fn undo(&mut self) {
        self.routes
            .clear(&self.addresses.map(|(_, source)| source))
            .await;
        // Open flows keep the file, and with it a name that the next bridge may want.
        let device = self.routes.handle.link().del(self.routes.index);
        if let Err(error) = device.execute().await {
            tracing::debug!(%error, "bridge device not removed");
        }
        self.masquerade = None;
        self.forwarding.clear();
        self.connection.abort();
    }
}

async fn read(tun: &AsyncFd<Arc<File>>, buffer: &mut [u8]) -> io::Result<usize> {
    loop {
        let mut ready = tun.readable().await?;
        let result = ready.try_io(|tun| {
            let mut file: &File = tun.get_ref();
            file.read(buffer)
        });
        match result {
            Ok(Err(error)) if error.kind() == io::ErrorKind::Interrupted => {}
            Ok(result) => return result,
            Err(_) => {}
        }
    }
}

/// Gives the replies to their flows until the TUN is gone.
async fn read_replies(tun: &AsyncFd<Arc<File>>, replies: &Replies) -> io::Error {
    // shortcut: one queue, add more if one core cannot carry a host's downloads.
    let mut buffer = vec![0; HEADER + TUN_MTU as usize];
    let mut fragments = Reassembler::default();
    let mut whole = Vec::new();
    let start = Instant::now();
    loop {
        // Reading alone never lets others on this thread run while packets keep coming.
        tokio::task::coop::consume_budget().await;
        let len = match read(tun, &mut buffer).await {
            Ok(len) => len,
            Err(error) => return error,
        };
        let frame = buffer.get_mut(..len).unwrap_or_default();
        let Some((header, packet)) = frame.split_first_chunk_mut::<HEADER>() else {
            continue;
        };
        if let Ok(Parsed::Fragment(fragment)) = parse_packet(packet) {
            let now = u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX);
            if fragments.push(&fragment, now, &mut whole) {
                replies.claim_offloaded(&mut whole, Offload::default());
            }
            continue;
        }
        replies.claim_offloaded(packet, Offload(*header));
    }
}

/// Follows the way out when links, routes or rules change.
async fn watch(routes: &Routes, changes: &mut Changes, shared: &Shared, sources: &[IpAddr]) {
    while changes.next().await.is_some() {
        tokio::time::sleep(SETTLE).await;
        while let Some(Some(_)) = changes.next().now_or_never() {}
        for source in sources {
            match routes.sync(source.is_ipv6()).await {
                Ok(mtu) => shared.note_mtu(source.is_ipv6(), mtu),
                Err(error) => tracing::debug!(%error, "bridge routes not updated"),
            }
        }
    }
    std::future::pending().await
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use super::*;

    #[test]
    fn each_bridge_has_addresses_of_its_own() {
        let all: HashSet<IpAddr> = (0..MAX_BRIDGES)
            .flat_map(|number| {
                let [(a, b), (c, d)] = [false, true].map(|v6| Number::addresses(number, v6));
                [a, b, c, d]
            })
            .collect();
        assert_eq!(all.len(), usize::from(MAX_BRIDGES) * 4);
        assert!(all.iter().all(|ip| match ip {
            IpAddr::V4(ip) => ip.octets()[..3] == V4_BASE.octets()[..3],
            IpAddr::V6(ip) => ip.octets()[..4] == V6_BASE.octets()[..4],
        }));
        let first = Number::take(|number| number > 95).unwrap();
        let second = Number::take(|number| number > 95).unwrap();
        assert_eq!((first.0, second.0), (96, 97));
        drop(first);
        assert_eq!(Number::take(|number| number > 95).unwrap().0, 96);
    }

    #[test]
    fn two_bridges_do_not_share_a_routing_table() {
        let first = Table::take(77).unwrap();
        assert!(Table::take(77).is_err());
        drop(first);
        assert!(Table::take(77).is_ok());
    }
}
