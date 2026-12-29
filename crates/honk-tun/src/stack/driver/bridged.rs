//! Flows whose packets leave through a [`Bridge`](crate::bridge::Bridge) instead of the stack.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;
use std::task::{Context, Poll};

use honk_netstack::Gather;
use honk_netstack::wire::{FLAG_ACK, FLAG_SYN, IpView, L4Kind, UDP_HEADER};
use tokio::sync::mpsc;

use super::dispatch::is_echo_request;
use super::{Driver, QueueRole};
use crate::bridge::{Batch, BridgedFlow, Client, Ends, Lease, Offload};
use crate::device::Device;
use crate::stack::FlowSink;
use crate::stack::queues::{BridgeClaim, BridgeKey as Key};

/// Packets that wait for a verdict: of one flow, and of all.
const MAX_HELD: usize = 32;
const MAX_HELD_TOTAL: usize = 512;
const MAX_PATHS: usize = 65_536;
/// How long the stack's flows are remembered, in microseconds. TCP only needs to outlive the
/// client's repeated SYNs.
const TCP_STACK_IDLE: u64 = 10_000_000;
const ECHO_STACK_IDLE: u64 = 60_000_000;
const VERDICT_TIMEOUT: u64 = 30_000_000;

type Answer = (Key, Option<BridgedFlow>);

enum Path {
    /// Its first packets, since this time, until the router answers.
    Held(Held),
    /// The stack has it. Last asked for at this time.
    Stack(u64),
    Bridge {
        lease: Box<Lease>,
        /// Keeps the flow on this queue.
        _claim: Option<BridgeClaim>,
    },
}

struct Held {
    packets: Vec<(Offload, Vec<u8>)>,
    since: u64,
    /// Set for a device with several queues.
    claim: Option<BridgeClaim>,
}

pub(super) struct Bridging {
    paths: HashMap<Key, Path>,
    held: usize,
    /// Whether some rule may lead to a bridge at all.
    wanted: bool,
    batch: Batch,
    client: Arc<dyn Client>,
    answers: mpsc::UnboundedReceiver<Answer>,
    answer: mpsc::UnboundedSender<Answer>,
}

impl Bridging {
    /// `None` for a device that takes packets only from the driver.
    pub fn new(dev: &impl Device) -> Option<Self> {
        let client = dev.bridge_client()?;
        let (answer, answers) = mpsc::unbounded_channel();
        Some(Bridging {
            paths: HashMap::new(),
            held: 0,
            wanted: false,
            batch: Batch::default(),
            client,
            answers,
            answer,
        })
    }

    pub fn begin_round(&mut self, sink: &dyn FlowSink) {
        self.wanted = sink.may_bridge();
    }

    pub fn end_round(&mut self) {
        self.batch.flush();
    }

    /// `true` once the packet is dealt with, `None` when nothing is known of its flow.
    fn known(
        &mut self,
        key: Key,
        ends: &Ends,
        (offload, packet): (Offload, &[u8]),
        now: u64,
    ) -> Option<bool> {
        let Entry::Occupied(mut path) = self.paths.entry(key) else {
            return None;
        };
        match path.get_mut() {
            Path::Held(Held { packets, .. }) => {
                if packets.len() < MAX_HELD && self.held < MAX_HELD_TOTAL {
                    packets.push((offload, packet.to_vec()));
                    self.held += 1;
                }
                Some(true)
            }
            Path::Stack(asked) => {
                if ends.kind != L4Kind::Tcp || ends.has(FLAG_SYN) {
                    *asked = now;
                }
                Some(false)
            }
            Path::Bridge { lease, .. } => {
                if lease.serves(ends) {
                    lease.forward(packet, offload, ends, &mut self.batch);
                    return Some(true);
                }
                path.remove();
                None
            }
        }
    }

    pub fn sweep(&mut self, now: u64, udp_timeout: u64) {
        let held = &mut self.held;
        self.paths.retain(|(kind, ..), path| match path {
            Path::Held(Held { packets, since, .. }) => {
                let waits = now.saturating_sub(*since) < VERDICT_TIMEOUT;
                if !waits {
                    *held -= packets.len();
                }
                waits
            }
            Path::Bridge { lease, .. } => !lease.expired(),
            Path::Stack(asked) => {
                now.saturating_sub(*asked)
                    < match kind {
                        L4Kind::Tcp => TCP_STACK_IDLE,
                        L4Kind::Udp => udp_timeout,
                        L4Kind::Icmp => ECHO_STACK_IDLE,
                    }
            }
        });
    }
}

impl<D: Device> Driver<D> {
    /// Takes a packet of a flow that is, or may become, bridged. `false` leaves it to the stack.
    pub(super) fn bridge(&mut self, view: &IpView<'_>) -> bool {
        let Some(bridging) = &mut self.bridging else {
            return false;
        };
        if !bridging.wanted && bridging.paths.is_empty() {
            return false;
        }
        let Some(ends) = Ends::of(view) else {
            return false;
        };
        let now = self.tcp.now();
        let key = (ends.kind, ends.src, ends.dst);
        if let Some(taken) = bridging.known(key, &ends, (self.offload, view.packet), now) {
            return taken;
        }
        // Fragments and packets of an old kernel may come in on a queue that has not got the flow.
        if let QueueRole::Multi { index, queues } = &self.queue
            && let Some(owner) = queues.bridged_on(&key).filter(|owner| owner != index)
        {
            queues.forward(owner, self.offload, view.packet);
            return true;
        }
        let dns = self.options.dns.as_deref().map(|dns| &dns.matcher);
        let in_stack = || match &self.queue {
            QueueRole::Single => self.tcp.owns(ends.dst, ends.src),
            QueueRole::Multi { queues, .. } => queues.owner(&(ends.dst, ends.src)).is_some(),
        };
        let starts = match ends.kind {
            L4Kind::Tcp => ends.has(FLAG_SYN) && !ends.has(FLAG_ACK) && !in_stack(),
            L4Kind::Udp => true,
            L4Kind::Icmp => {
                is_echo_request(view)
                    && !self.options.disable_icmp_forwarding
                    && !dns.is_some_and(|dns| dns.matches_explicit_ip(view.dst))
            }
        };
        if !starts
            || !bridging.wanted
            || bridging.paths.len() >= MAX_PATHS
            || (ends.kind != L4Kind::Icmp && dns.is_some_and(|dns| dns.matches(ends.dst)))
        {
            return false;
        }
        let first = match ends.kind {
            L4Kind::Udp => view.l4.get(UDP_HEADER..).unwrap_or_default(),
            _ => &[],
        };
        // With no room left to wait, a flow the bridge could have taken connects as usual.
        let room = bridging.held < MAX_HELD_TOTAL;
        let ask = || self.sink.bridge(ends.kind, ends.src, ends.dst, first);
        let Some(verdict) = room.then(ask).flatten() else {
            bridging.paths.insert(key, Path::Stack(now));
            return false;
        };
        let claim = match &self.queue {
            QueueRole::Single => None,
            QueueRole::Multi { index, queues } => match queues.claim_bridged(key, *index) {
                Ok(claim) => Some(claim),
                Err(owner) => {
                    queues.forward(owner, self.offload, view.packet);
                    return true;
                }
            },
        };
        bridging.held += 1;
        let first = Held {
            packets: vec![(self.offload, view.packet.to_vec())],
            since: now,
            claim,
        };
        bridging.paths.insert(key, Path::Held(first));
        let answer = bridging.answer.clone();
        self.handlers.spawn(async move {
            let _ = answer.send((key, verdict.await));
        });
        true
    }

    /// Sends on the packets of the flows the router has judged since.
    pub(super) fn drain_verdicts(&mut self, cx: &mut Context<'_>) -> bool {
        let mut any = false;
        loop {
            let Some(bridging) = &mut self.bridging else {
                return false;
            };
            let Poll::Ready(Some((key, bridged))) = bridging.answers.poll_recv(cx) else {
                return any;
            };
            any = true;
            let Some(path) = bridging.paths.get_mut(&key) else {
                continue;
            };
            let Path::Held(Held { packets, claim, .. }) = path else {
                continue;
            };
            let (packets, claim) = (std::mem::take(packets), claim.take());
            bridging.held -= packets.len();
            let (kind, src, dst) = key;
            let ends = Ends {
                kind,
                src,
                dst,
                l4: 0,
                flags: 0,
            };
            let lease = bridged.and_then(|bridged| {
                let client = Arc::clone(&bridging.client);
                Lease::open(bridged, &ends, self.options.mtu, client)
            });
            *path = match lease {
                Some(lease) => Path::Bridge {
                    lease: Box::new(lease),
                    _claim: claim,
                },
                None => Path::Stack(self.tcp.now()),
            };
            for (offload, packet) in packets {
                self.offload = offload;
                let mut own = Gather::default();
                self.handle_packet(&packet, &mut own);
                self.tcp.flush(&mut own);
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use std::net::SocketAddr;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use futures_util::future::BoxFuture;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::bridge::Bridge;
    use crate::bridge::tests::{FakeWire, Meter, bridged, echo, fake_bridge, tcp, udp};
    use crate::compat::sync::lock;
    use crate::compat::{BoxStream, FlowKey, Tasks, UdpReply};
    use crate::stack::StackOptions;
    use crate::testing::{FakeNet, fake_device, fake_queues};

    /// Bridges what goes to 192.0.2.1, takes its time to refuse 192.0.2.2, and the rest at once.
    struct Sink {
        bridge: Arc<Bridge>,
        asked: AtomicUsize,
        stack: Mutex<Vec<(SocketAddr, usize)>>,
    }

    impl FlowSink for Sink {
        fn tcp(&self, flow: FlowKey, _: BoxStream) {
            lock(&self.stack).push((flow.dst, 0));
        }

        fn udp(&self, flow: FlowKey, payload: &[u8], _: &Arc<dyn UdpReply>) {
            lock(&self.stack).push((flow.dst, payload.len()));
        }

        fn may_bridge(&self) -> bool {
            true
        }

        fn bridge(
            &self,
            _: L4Kind,
            _: SocketAddr,
            dst: SocketAddr,
            _: &[u8],
        ) -> Option<BoxFuture<'static, Option<BridgedFlow>>> {
            self.asked.fetch_add(1, Ordering::Relaxed);
            let last = dst.ip().to_string().pop();
            let flow = bridged(&self.bridge, "198.51.100.7", &Arc::<Meter>::default());
            (last != Some('3')).then(|| -> BoxFuture<'static, _> {
                Box::pin(async move {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    (last == Some('1')).then_some(flow)
                })
            })
        }
    }

    struct Running {
        net: FakeNet,
        sink: Arc<Sink>,
        wire: Arc<FakeWire>,
        _stop: tokio_util::sync::DropGuard,
    }

    fn start() -> Running {
        let (device, net) = fake_device(64, 2048);
        start_on(device.direct(), net)
    }

    fn start_on(device: impl Device, net: FakeNet) -> Running {
        let (bridge, wire) = fake_bridge();
        let sink = Arc::new(Sink {
            bridge,
            asked: AtomicUsize::new(0),
            stack: Mutex::default(),
        });
        let options = StackOptions::new(Tasks::current(Default::default(), Default::default()));
        let stop = CancellationToken::new();
        let flows = Arc::clone(&sink) as Arc<dyn FlowSink>;
        tokio::spawn(super::super::run(options, device, flows, stop.clone()));
        Running {
            net,
            sink,
            wire,
            _stop: stop.drop_guard(),
        }
    }

    async fn until(what: &str, done: impl Fn() -> bool) {
        let wait = async {
            while !done() {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(10), wait)
            .await
            .unwrap_or_else(|_| panic!("no {what}"));
    }

    #[tokio::test]
    async fn a_bridged_flow_skips_the_stack_both_ways() {
        let running = start();
        for payload in [&b"one"[..], b"two"] {
            let packet = udp("10.0.0.2:5000", "192.0.2.1:53", payload);
            assert!(running.net.inject(&packet));
        }
        let syn = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, None, b"");
        assert!(running.net.inject(&syn));
        assert!(running.net.inject(&echo("10.0.0.2", "192.0.2.1", 8, 9)));
        until("packets", || lock(&running.wire.sent).len() == 4).await;
        assert_eq!(running.sink.asked.load(Ordering::Relaxed), 3);

        let port = {
            let sent = lock(&running.wire.sent);
            let ends = |packet: &Vec<u8>| {
                Ends::of(&honk_netstack::wire::parse_ip(packet).unwrap()).unwrap()
            };
            let udp = sent.iter().map(ends).find(|ends| ends.kind == L4Kind::Udp);
            udp.unwrap().src
        };
        let mut reply = udp("192.0.2.1:53", &port.to_string(), b"answer");
        assert!(running.wire.replies.get().unwrap().claim(&mut reply, true));
        let received = running.net.take_vec().await;
        assert_eq!(received, udp("192.0.2.1:53", "10.0.0.2:5000", b"answer"));
        assert!(lock(&running.sink.stack).is_empty());
    }

    #[tokio::test]
    async fn the_stack_gets_every_packet_of_a_flow_that_is_not_bridged() {
        let running = start();
        for dst in ["192.0.2.2:53", "192.0.2.3:53"] {
            for payload in [&b"1"[..], b"22", b"333"] {
                assert!(running.net.inject(&udp("10.0.0.2:5000", dst, payload)));
            }
            until("datagrams", || lock(&running.sink.stack).len() == 3).await;
            let got = std::mem::take(&mut *lock(&running.sink.stack));
            let dst: SocketAddr = dst.parse().unwrap();
            assert_eq!(got, [(dst, 1), (dst, 2), (dst, 3)]);
        }
        let syn = tcp("10.0.0.2:5000", "192.0.2.2:80", FLAG_SYN, None, b"");
        assert!(running.net.inject(&syn));
        assert!(running.net.inject(&syn));
        let answer = running.net.take_vec().await;
        let view = honk_netstack::wire::parse_ip(&answer).unwrap();
        assert!(Ends::of(&view).unwrap().has(FLAG_ACK));
        assert_eq!(running.sink.asked.load(Ordering::Relaxed), 3);
        assert!(lock(&running.wire.sent).is_empty());
    }

    #[tokio::test]
    async fn a_flow_stays_on_the_queue_that_saw_it_first() {
        let (device, nets) = fake_queues(2, 64, 2048);
        let running = start_on(device, nets.first().unwrap().clone());
        let packet = |payload: &[u8]| udp("10.0.0.2:5000", "192.0.2.1:53", payload);
        assert!(running.net.inject(&packet(b"one")));
        until("question", || {
            running.sink.asked.load(Ordering::Relaxed) == 1
        })
        .await;
        let other = nets.last().unwrap();
        assert!(other.inject(&packet(b"two")));
        until("packets", || lock(&running.wire.sent).len() == 2).await;
        assert!(other.inject(&packet(b"three")));
        until("packets", || lock(&running.wire.sent).len() == 3).await;
        assert_eq!(running.sink.asked.load(Ordering::Relaxed), 1);
    }
}
