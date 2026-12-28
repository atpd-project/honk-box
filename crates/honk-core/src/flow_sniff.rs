//! Sniffs the first bytes of flows that userspace inbounds accept.
//!
//! The eBPF path sniffs in `control::connection`, where a kernel handoff also takes part.

use std::net::SocketAddr;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use honk_inbound::{InboundMeta, TargetAddr};
use honk_router::{SniffPlan, Sniffed};
use tokio::io::AsyncRead;
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;

use crate::control::packet_sniffer::{
    MAX_INITIAL_SNIFF_PACKETS, PacketSnifferKey, PacketSnifferPool, QuicSniffOutcome,
    UdpSniffProtocol, detect_udp_protocol,
};
use crate::control::tcp_sniff::{TcpSniffNegCache, is_conclusive, spawn_sniff_neg_cache_janitor};
use crate::sniffing;

/// The documented limit of a sniff rule's `timeout` on UDP.
const MAX_UDP_WAIT: Duration = Duration::from_secs(1);

/// `sniffed` with the name that DNS answered `target` for.
pub(crate) fn or_dns_name(
    mut sniffed: Sniffed,
    names: &honk_dns::ReverseMapping,
    target: &TargetAddr,
) -> Sniffed {
    if let TargetAddr::Ip(address) = target {
        sniffed.dns_name = names.domain(address.ip());
        sniffed.domain = sniffed.domain.or_else(|| sniffed.dns_name.clone());
    }
    sniffed
}

#[derive(Default)]
pub(crate) struct FlowSniffer {
    tcp_failures: Arc<TcpSniffNegCache>,
    quic: Arc<PacketSnifferPool>,
    /// Without them a client port reused later would be given the name of the flow before it.
    janitors: OnceLock<[JoinHandle<()>; 2]>,
}

impl Drop for FlowSniffer {
    fn drop(&mut self) {
        for janitor in self.janitors.get().into_iter().flatten() {
            janitor.abort();
        }
    }
}

impl FlowSniffer {
    fn start_janitors(&self) {
        self.janitors.get_or_init(|| {
            [
                self.quic.spawn_janitor(),
                spawn_sniff_neg_cache_janitor(Arc::clone(&self.tcp_failures)),
            ]
        });
    }

    /// Returns the bytes it read too; they have to be sent before the rest of `stream`.
    pub(crate) async fn tcp(
        &self,
        plan: Option<SniffPlan>,
        meta: &InboundMeta,
        dst: SocketAddr,
        mut stream: &mut (dyn AsyncRead + Unpin + Send),
    ) -> (Sniffed, Vec<u8>) {
        let key = (meta.src_addr.ip(), dst, 0);
        // Local programs share one address: failures of one must not stop sniffing for the rest.
        let learns = !honk_adapter::is_proxy_request_inbound(meta.inbound_type);
        let Some(plan) = plan.filter(|_| {
            !sniffing::is_server_first_port(dst.port())
                && !(learns && self.tcp_failures.should_skip_sniff(&key, Instant::now()))
        }) else {
            return Default::default();
        };
        self.start_janitors();
        let result = sniffing::sniff_tcp(&mut stream, &plan).await;
        if learns && is_conclusive(&plan, &result) {
            let named = result.domain.is_some() || result.has_ech;
            self.tcp_failures
                .record(key, result.traffic_type, named, Instant::now());
        }
        let sniffed = Sniffed {
            domain: result.domain,
            protocol: result.traffic_type.protocol(),
            is_ech: result.has_ech,
            by_rule: plan.by_rule,
            ..Default::default()
        };
        (sniffed, result.buffered)
    }

    /// `held` starts with the flow's first packet. While a QUIC ClientHello is
    /// incomplete, the packets it still needs move there from `more`.
    pub(crate) async fn udp(
        &self,
        plan: Option<SniffPlan>,
        src: SocketAddr,
        dst: SocketAddr,
        held: &mut Vec<Vec<u8>>,
        more: Option<&mut Receiver<Vec<u8>>>,
    ) -> Sniffed {
        let (Some(plan), Some(first)) = (plan, held.first()) else {
            return Sniffed::default();
        };
        let detected = detect_udp_protocol(first).filter(|found| plan.wants(found.as_str()));
        let mut sniffed = Sniffed {
            protocol: detected.map(UdpSniffProtocol::as_str),
            by_rule: plan.by_rule,
            ..Default::default()
        };
        if !matches!(detected, None | Some(UdpSniffProtocol::Quic)) || !plan.wants("quic") {
            return sniffed;
        }
        self.start_janitors();
        let key = PacketSnifferKey::new(src, dst);
        let max_packets = MAX_INITIAL_SNIFF_PACKETS as usize;
        let mut outcome = QuicSniffOutcome::Incomplete;
        for packet in held.iter().take(max_packets) {
            outcome = self.quic.feed_quic_initial(key, packet);
            if outcome != QuicSniffOutcome::Incomplete {
                break;
            }
        }
        if let Some(more) = more {
            let wait = plan.timeout.unwrap_or(sniffing::DEFAULT_SNIFF_TIMEOUT);
            let deadline = tokio::time::Instant::now() + wait.min(MAX_UDP_WAIT);
            for _ in held.len()..max_packets {
                if outcome != QuicSniffOutcome::Incomplete {
                    break;
                }
                let Ok(Some(packet)) = tokio::time::timeout_at(deadline, more.recv()).await else {
                    break;
                };
                outcome = self.quic.feed_quic_initial(key, &packet);
                held.push(packet);
            }
        }
        sniffed.is_ech = outcome == QuicSniffOutcome::CompleteEch;
        let is_quic = outcome.is_terminal();
        sniffed.domain = match outcome {
            QuicSniffOutcome::Incomplete | QuicSniffOutcome::NotQuic => {
                self.quic.lookup_positive_domain(src, dst)
            }
            outcome => outcome.into_domain(),
        };
        if is_quic || sniffed.domain.is_some() {
            sniffed.protocol = Some(UdpSniffProtocol::Quic.as_str());
        }
        sniffed
    }
}

#[cfg(test)]
pub(crate) mod test_packets {
    use crate::control::quic::test_utils::{
        build_client_hello_with, protect_initial_packet, wrap_crypto_frame,
    };

    pub(crate) const ECH: &[u8] = &[0xfe, 0x0d, 0x00, 0x04, 0x00, 0x01, 0x02, 0x03];

    pub(crate) fn tls_hello(sni: &str, extensions: &[u8]) -> Vec<u8> {
        let hello = build_client_hello_with(Some(sni), extensions);
        let mut record = vec![0x16, 0x03, 0x01];
        record.extend_from_slice(&(hello.len() as u16).to_be_bytes());
        record.extend(hello);
        record
    }

    /// A QUIC ClientHello, split over two Initial packets.
    pub(crate) fn quic_hello(sni: &str, extensions: &[u8]) -> [Vec<u8>; 2] {
        let hello = build_client_hello_with(Some(sni), extensions);
        let (head, tail) = hello.split_at(hello.len() / 2);
        [(0, 0, head), (1, head.len(), tail)].map(|(number, offset, data)| {
            let frame = wrap_crypto_frame(offset as u64, data);
            protect_initial_packet(b"dcid1234", b"", 1, number, 1, &frame)
        })
    }
}
