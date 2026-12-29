use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::compat::Network;
use honk_netstack::wire::{
    DropReason, IpView, L4Checksum, L4Kind, Parsed, UdpView, build_echo_reply, parse_packet,
    parse_udp, parse_udp_unverified,
};
use honk_netstack::{Admit, Gather, TcpInput};

use super::{Driver, PoolEgress, QueueRole};
use crate::bridge::Offload;
use crate::device::Device;
use crate::dns;
use crate::stack::pool::TxPool;
use crate::stack::stats::StackStats;
use crate::stack::udp::try_write_local_reply;
use crate::stack::{DnsConfig, Verdict, flow_key};

const TAG_FLOW: u32 = 0;
const TAG_DNS: u32 = 1;

enum Route {
    Local,
    Reserved,
    Forwarded,
}

impl QueueRole {
    /// Hands a segment to its owner, or records a new local reservation for admission.
    fn route_unbound(
        &self,
        local: SocketAddr,
        remote: SocketAddr,
        syn: bool,
        packet: &[u8],
        offload: Offload,
        stats: &StackStats,
    ) -> Route {
        let QueueRole::Multi { index, queues } = self else {
            return Route::Local;
        };
        let owner = if syn {
            queues.claim((local, remote), *index)
        } else {
            queues.owner(&(local, remote)).unwrap_or(*index)
        };
        if owner == *index {
            return if syn { Route::Reserved } else { Route::Local };
        }
        if !queues.forward(owner, offload, packet) {
            stats.rx_handoff.fetch_add(1, Ordering::Relaxed);
        }
        Route::Forwarded
    }
}

fn echo_reply(pool: &TxPool, stats: &StackStats, view: &IpView<'_>) {
    let Some(mut slot) = pool.take_free() else {
        return;
    };
    match build_echo_reply(&mut slot.buf, view) {
        Some(len) => {
            slot.len = len;
            pool.push_filled(slot);
            stats.icmp_echo.fetch_add(1, Ordering::Relaxed);
        }
        None => pool.release(slot),
    }
}

pub(super) fn is_echo_request(view: &IpView<'_>) -> bool {
    matches!(
        (view.dst, view.l4.first()),
        (IpAddr::V4(_), Some(8)) | (IpAddr::V6(_), Some(128))
    )
}

/// Each query holds a task for up to `DNS_TIMEOUT`.
pub(super) const MAX_DNS_INFLIGHT: usize = 1024;

/// Caps the ICMP forwards or DNS queries in flight (cf. reF1nd/sing-tun `87b44c01`).
struct InflightGuard {
    counter: Arc<std::sync::atomic::AtomicUsize>,
}

impl InflightGuard {
    fn try_acquire(counter: &Arc<std::sync::atomic::AtomicUsize>, limit: usize) -> Option<Self> {
        use std::sync::atomic::Ordering;
        if limit == 0 {
            return None;
        }
        let mut current = counter.load(Ordering::Relaxed);
        loop {
            if current >= limit {
                return None;
            }
            match counter.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    return Some(Self {
                        counter: Arc::clone(counter),
                    });
                }
                Err(observed) => current = observed,
            }
        }
    }
}

impl Drop for InflightGuard {
    fn drop(&mut self) {
        self.counter
            .fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

impl<D: Device> Driver<D> {
    pub(super) fn handle_packet<'a>(&mut self, packet: &'a [u8], gather: &mut Gather<'a>) {
        let parsed = match parse_packet(packet) {
            Ok(parsed) => parsed,
            Err(reason) => return self.pool.stats.count_drop(reason),
        };
        let dst = match &parsed {
            Parsed::Packet(view) => view.dst,
            Parsed::Fragment(view) => view.dst,
        };
        if self.options.broadcast == Some(dst) {
            return self.pool.stats.count_drop(DropReason::Martian);
        }
        match parsed {
            Parsed::Packet(view) => self.dispatch(&view, gather),
            Parsed::Fragment(frag) => {
                self.tcp.flush(gather);
                let mut whole = std::mem::take(&mut self.reassembled);
                if self.fragments.push(&frag, self.tcp.now(), &mut whole) {
                    // No router cuts an IPv6 packet, so a bridge has to send it in fragments again.
                    self.offload = if frag.src.is_ipv6() {
                        Offload::reassembled(self.fragments.largest_fragment())
                    } else {
                        Offload::default()
                    };
                    match parse_packet(&whole) {
                        Ok(Parsed::Packet(view)) => {
                            let mut own = Gather::default();
                            self.dispatch(&view, &mut own);
                            self.tcp.flush(&mut own);
                        }
                        Ok(Parsed::Fragment(_)) => self.pool.stats.count_drop(DropReason::Fragment),
                        Err(reason) => self.pool.stats.count_drop(reason),
                    }
                }
                self.reassembled = whole;
            }
        }
    }

    fn parse_udp<'a>(&self, view: &IpView<'a>) -> Result<UdpView<'a>, DropReason> {
        match self.pool.checksum {
            L4Checksum::Full => parse_udp(view),
            L4Checksum::Pseudo => parse_udp_unverified(view),
        }
    }

    fn dispatch<'a>(&mut self, view: &IpView<'a>, gather: &mut Gather<'a>) {
        if self.bridge(view) {
            return;
        }
        match view.kind {
            L4Kind::Icmp => self.on_icmp(view, gather),
            L4Kind::Udp => match self.parse_udp(view) {
                Ok(udp) => self.on_udp(view, udp.src_port, udp.dst_port, udp.payload),
                Err(reason) => self.pool.stats.count_drop(reason),
            },
            L4Kind::Tcp => self.on_tcp(view, gather),
        }
    }

    fn on_icmp<'a>(&mut self, view: &IpView<'a>, gather: &mut Gather<'a>) {
        // A forwarded UDP session gets no ICMP error, as in sing-tun (`stack_go_dial.go:217-222`).
        if !is_echo_request(view) {
            self.tcp.flush(gather);
            let mut egress = PoolEgress::new(&self.pool, &self.dev, self.tx_empty());
            self.tcp.icmp_error(view, &mut egress);
            return;
        }
        let is_virtual_dns_ip = self
            .options
            .dns
            .as_deref()
            .is_some_and(|dns| dns.matcher.matches_explicit_ip(view.dst));
        if !self.options.disable_icmp_forwarding
            && !is_virtual_dns_ip
            && let Some(slot_guard) =
                InflightGuard::try_acquire(&self.icmp_inflight, self.options.max_icmp_inflight)
        {
            let request = view.packet.to_vec();
            let pool = Arc::clone(&self.pool);
            let stats = Arc::clone(&self.pool.stats);
            let answer = Box::new(move || {
                let _guard = slot_guard;
                if let Ok(Parsed::Packet(view)) = parse_packet(&request) {
                    echo_reply(&pool, &stats, &view);
                }
            });
            if self.sink.icmp(view.dst, view.l4, answer) {
                return;
            }
        }
        echo_reply(&self.pool, &self.pool.stats, view);
    }

    fn hijacks(dns: Option<&DnsConfig>, dst: SocketAddr) -> bool {
        dns.is_some_and(|dns| dns.matcher.matches(dst))
    }

    fn on_udp(&mut self, view: &IpView<'_>, src_port: u16, dst_port: u16, payload: &[u8]) {
        let src = SocketAddr::new(view.src, src_port);
        let dst = SocketAddr::new(view.dst, dst_port);
        self.pool.stats.udp_packets.fetch_add(1, Ordering::Relaxed);
        if Self::hijacks(self.dns.as_deref(), dst) {
            self.pool.stats.dns_hijacked.fetch_add(1, Ordering::Relaxed);
            // Over the cap the query is lost, and the client asks again.
            if let Some(dns) = self.dns.as_ref()
                && let Some(slot) = InflightGuard::try_acquire(&self.dns_inflight, MAX_DNS_INFLIGHT)
            {
                let handler = Arc::clone(&dns.handler);
                let query = payload.to_vec();
                let pool = Arc::clone(&self.pool);
                let mtu = self.options.mtu;
                self.handlers.spawn(async move {
                    let _slot = slot;
                    if let Some(answer) = dns::answer_udp(handler.as_ref(), src, &query).await {
                        try_write_local_reply(&pool, mtu, src, dst, &answer);
                    }
                });
            }
            return;
        }
        let reply = self.udp.reply_for(src);
        self.sink
            .udp(flow_key(Network::Udp, src, dst), payload, reply);
    }

    pub(super) fn drain_handoffs(&mut self) -> bool {
        let QueueRole::Multi { index, queues } = &self.queue else {
            return false;
        };
        let packets = queues.take(*index);
        let any = !packets.is_empty();
        if any {
            let mut gather = Gather::default();
            for (offload, packet) in &packets {
                self.offload = *offload;
                self.handle_packet(packet, &mut gather);
            }
            self.tcp.flush(&mut gather);
        }
        any
    }

    fn on_tcp<'a>(&mut self, view: &IpView<'a>, gather: &mut Gather<'a>) {
        let tx_empty = self.tx_empty();
        let arrival = match self.tcp.arrival(view.src, view.dst, view.l4) {
            Ok(arrival) => arrival,
            Err(reason) => return self.pool.stats.count_drop(reason),
        };
        let reserved = if let Some((local, remote, syn)) = arrival.unbound() {
            match self.queue.route_unbound(
                local,
                remote,
                syn,
                view.packet,
                self.offload,
                &self.pool.stats,
            ) {
                Route::Forwarded => return,
                Route::Reserved => Some((local, remote)),
                Route::Local => None,
            }
        } else {
            None
        };
        let dns = self.dns.as_deref();
        let sink = &self.sink;
        let packet = view.packet;
        let mut egress = PoolEgress::new(&self.pool, &self.dev, tx_empty);
        let result = arrival.deliver(
            &mut egress,
            |remote, local| {
                if Self::hijacks(dns, local) {
                    return Admit::Accept(TAG_DNS);
                }
                match sink.judge(&flow_key(Network::Tcp, remote, local), packet) {
                    Verdict::Accept => Admit::Accept(TAG_FLOW),
                    Verdict::Reject => Admit::Reject,
                    Verdict::Drop => Admit::Drop,
                }
            },
            gather,
        );
        if let Some(key) = reserved
            && let QueueRole::Multi { index, queues } = &self.queue
            && !self.tcp.owns(key.0, key.1)
        {
            queues.release_unopened(&key, *index);
        }
        match result {
            TcpInput::Refused => {
                self.pool.stats.tcp_refused.fetch_add(1, Ordering::Relaxed);
            }
            TcpInput::Dropped(reason) => self.pool.stats.count_drop(reason),
            TcpInput::Handled | TcpInput::Opened | TcpInput::Reset => {}
        }
    }

    pub(super) fn announce(&mut self) {
        while let Some(accepted) = self.tcp.take_accepted() {
            self.pool.stats.tcp_accepted.fetch_add(1, Ordering::Relaxed);
            if accepted.tag == TAG_DNS {
                self.pool.stats.dns_hijacked.fetch_add(1, Ordering::Relaxed);
                if let Some(dns) = &self.dns {
                    self.handlers.spawn(dns::serve_tcp(
                        accepted.stream,
                        accepted.remote,
                        Arc::clone(&dns.handler),
                    ));
                }
                continue;
            }
            self.sink.tcp(
                flow_key(Network::Tcp, accepted.remote, accepted.local),
                Box::new(accepted.stream),
            );
        }
    }
}

#[cfg(test)]
mod icmp_guard_tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::InflightGuard;

    #[test]
    fn icmp_inflight_guard_caps_concurrency_and_releases_on_drop() {
        let counter = Arc::new(AtomicUsize::new(0));
        assert!(InflightGuard::try_acquire(&counter, 0).is_none());

        let g1 = InflightGuard::try_acquire(&counter, 2).expect("slot 1");
        let g2 = InflightGuard::try_acquire(&counter, 2).expect("slot 2");
        assert!(InflightGuard::try_acquire(&counter, 2).is_none());
        assert_eq!(counter.load(Ordering::Acquire), 2);

        drop(g1);
        assert_eq!(counter.load(Ordering::Acquire), 1);
        let g3 = InflightGuard::try_acquire(&counter, 2).expect("reclaimed slot");
        assert_eq!(counter.load(Ordering::Acquire), 2);

        drop((g2, g3));
        assert_eq!(counter.load(Ordering::Acquire), 0);
    }
}
