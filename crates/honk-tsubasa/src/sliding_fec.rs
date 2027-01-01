//! Thin M2 runtime bridge over M2a's GF(256) SIMD sliding-window FEC
//! ([`honk_proto_tsubasa::along`]).
//!
//! Translates congestion-controller loss estimates into adaptive [`OuterFrame::Source`]
//! and [`OuterFrame::Repair`] streams without duplicating the underlying GF(256) codec.
//! Sessions do not use the `came` helpers here: they count sources, reports count packets.

use std::collections::BTreeSet;
use std::net::SocketAddr;

use honk_proto_tsubasa::along::{
    ALONG_MAX_REACH, AlongDecoder, AlongEncoder, AlongHow, came_contains, pack_came_bitmap,
};
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};

use crate::Error;
use crate::cc::CcStats;
use crate::mux::MuxDriver;

/// Configuration for [`SlidingFecSender`].
#[derive(Debug, Clone, Copy)]
pub struct SlidingFecConfig {
    /// Maximum source packets retained in the sliding encoder window (`1..=960`).
    pub max_window: usize,
    /// Maximum reach `k` advertised in generated [`AlongHow`] descriptors (`1..=960`).
    pub max_reach: usize,
    /// Expected decoder read-cost budget passed to [`AlongHow::for_window`].
    pub max_reads: f64,
    /// Floor on proactive repair ratio (`0.0..=1.0`).
    pub min_repair_ratio: f64,
    /// Ceiling on proactive repair ratio (`0.0..=1.0`).
    pub max_repair_ratio: f64,
    /// Multiplier applied to observed loss rate to determine proactive repair ratio.
    pub loss_overhead_factor: f64,
}

impl Default for SlidingFecConfig {
    fn default() -> Self {
        Self {
            max_window: 128,
            max_reach: 64,
            max_reads: 6.0,
            min_repair_ratio: 0.0,
            max_repair_ratio: 0.5,
            loss_overhead_factor: 1.5,
        }
    }
}

/// Adaptive sliding-window FEC sender wrapping [`AlongEncoder`].
#[derive(Debug, Clone)]
pub struct SlidingFecSender {
    encoder: AlongEncoder,
    config: SlidingFecConfig,
    loss_rate: f64,
    repair_credit: f64,
    pending_on_demand: usize,
}

impl SlidingFecSender {
    /// Create a new [`SlidingFecSender`] with the given configuration.
    pub fn new(config: SlidingFecConfig) -> Self {
        let max_window = config.max_window.clamp(1, ALONG_MAX_REACH);
        let max_reach = config.max_reach.clamp(1, max_window);
        let min_ratio = config.min_repair_ratio.clamp(0.0, 1.0);
        let max_ratio = config.max_repair_ratio.clamp(min_ratio, 1.0);
        Self {
            encoder: AlongEncoder::new(max_window),
            config: SlidingFecConfig {
                max_window,
                max_reach,
                min_repair_ratio: min_ratio,
                max_repair_ratio: max_ratio,
                ..config
            },
            loss_rate: 0.0,
            repair_credit: 0.0,
            pending_on_demand: 0,
        }
    }

    /// Update the sender's target loss rate (`0.0..=1.0`).
    pub fn update_loss_rate(&mut self, loss_rate: f64) {
        if loss_rate.is_finite() {
            self.loss_rate = loss_rate.clamp(0.0, 1.0);
        }
    }

    /// Update the sender's loss rate directly from [`CcStats`].
    #[inline]
    pub fn update_from_cc(&mut self, stats: &CcStats) {
        self.update_loss_rate(stats.loss_rate);
    }

    /// Current proactive repair-to-source ratio derived from `loss_rate`.
    #[inline]
    pub fn target_repair_ratio(&self) -> f64 {
        (self.loss_rate * self.config.loss_overhead_factor)
            .clamp(self.config.min_repair_ratio, self.config.max_repair_ratio)
    }

    /// Push a source payload into the sliding window and return its full
    /// sequence number alongside the wire [`OuterFrame::Source`].
    pub fn push_source(&mut self, inner: Vec<u8>) -> (u64, OuterFrame) {
        let (seq, n_lo) = self.encoder.push_source(inner.clone());
        self.repair_credit += self.target_repair_ratio();
        (seq, OuterFrame::Source { n_lo, inner })
    }

    /// Drain all currently earned proactive repairs plus any on-demand repairs
    /// queued by [`on_came_feedback`](Self::on_came_feedback).
    pub fn poll_repairs(&mut self) -> Vec<OuterFrame> {
        let proactive = self.repair_credit.floor().max(0.0) as usize;
        self.repair_credit -= proactive as f64;
        let total = proactive.saturating_add(self.pending_on_demand);
        self.pending_on_demand = 0;

        if total == 0 || self.encoder.is_empty() {
            return Vec::new();
        }

        let repair_share = self.target_repair_ratio().max(0.05);
        let base_how = AlongHow::for_window(
            self.encoder.len(),
            self.config.max_reach,
            repair_share,
            self.config.max_reads,
        );

        let mut repairs = Vec::with_capacity(total);
        for _ in 0..total {
            if let Some((last_lo, how, coded)) = self.encoder.generate_next_repair(base_how) {
                repairs.push(OuterFrame::Repair {
                    last_lo,
                    how: how.raw(),
                    coded,
                });
            }
        }
        repairs
    }

    /// Inspect a peer's 128-bit `came` bitmap anchored at `highest`, count how
    /// many packets still retained in the encoder window are missing, and queue
    /// that many on-demand repairs for the next [`poll_repairs`](Self::poll_repairs).
    pub fn on_came_feedback(&mut self, highest: u64, came: [u64; 2]) -> usize {
        let mut missing = 0usize;
        for delta in 0..128u64 {
            let Some(seq) = highest.checked_sub(delta) else {
                break;
            };
            if self.encoder.get(seq).is_some() && !came_contains(highest, came, seq) {
                missing += 1;
            }
        }
        self.pending_on_demand = self.pending_on_demand.saturating_add(missing);
        missing
    }

    /// Number of sources currently retained in the sliding encoder window.
    #[inline]
    pub fn window_len(&self) -> usize {
        self.encoder.len()
    }

    /// Next sequence number to be assigned by [`push_source`](Self::push_source).
    #[inline]
    pub fn next_seq(&self) -> u64 {
        self.encoder.next_seq()
    }
}

impl Default for SlidingFecSender {
    fn default() -> Self {
        Self::new(SlidingFecConfig::default())
    }
}

/// Sliding-window FEC receiver wrapping [`AlongDecoder`] and tracking the
/// recent 128-packet arrival set for `came` bitmap generation.
#[derive(Debug, Clone)]
pub struct SlidingFecReceiver {
    decoder: AlongDecoder,
    recent_arrived: BTreeSet<u64>,
}

impl SlidingFecReceiver {
    /// Create a new receiver retaining up to `max_window` recent sources
    /// (`1..=960`).
    pub fn new(max_window: usize) -> Self {
        Self {
            decoder: AlongDecoder::new(max_window),
            recent_arrived: BTreeSet::new(),
        }
    }

    /// Returns `false` if `seq` had arrived or been recovered before.
    fn record_arrived(&mut self, seq: u64) -> bool {
        let new = self.recent_arrived.insert(seq);
        if let Some(highest) = self.decoder.highest_seen() {
            let floor = highest.saturating_sub(127);
            while let Some(&oldest) = self.recent_arrived.first() {
                if oldest < floor {
                    self.recent_arrived.remove(&oldest);
                } else {
                    break;
                }
            }
        }
        new
    }

    /// Process an incoming wire `SOURCE` frame (`n_lo`, `inner`).
    ///
    /// Returns `(full_seq, recovered_sources)` where `recovered_sources` are
    /// any previously missing packets solved by this arrival.
    pub fn on_source(&mut self, n_lo: u32, inner: Vec<u8>) -> (u64, Vec<(u64, Vec<u8>)>) {
        let (seq, _, recovered) = self.add_source(n_lo, inner);
        (seq, recovered)
    }

    /// The packets to deliver after a wire `SOURCE` frame. A source that comes after a repair
    /// has already replaced it is not delivered twice.
    pub(crate) fn take_source(&mut self, n_lo: u32, inner: Vec<u8>) -> Vec<Vec<u8>> {
        let (_, new, recovered) = self.add_source(n_lo, inner.clone());
        let source = new.then_some(inner);
        (source.into_iter())
            .chain(recovered.into_iter().map(|(_, inner)| inner))
            .collect()
    }

    fn add_source(&mut self, n_lo: u32, inner: Vec<u8>) -> (u64, bool, Vec<(u64, Vec<u8>)>) {
        let (seq, recovered) = self.decoder.add_source_wire(n_lo, inner);
        let new = self.record_arrived(seq);
        for &(rseq, _) in &recovered {
            self.record_arrived(rseq);
        }
        (seq, new, recovered)
    }

    /// Process an incoming wire `REPAIR` frame (`last_lo`, `how`, `coded`).
    ///
    /// Returns any missing sources recovered by this repair symbol.
    pub fn on_repair(
        &mut self,
        last_lo: u16,
        how: u16,
        coded: Vec<u8>,
    ) -> Result<Vec<(u64, Vec<u8>)>, Error> {
        let recovered = self.decoder.add_repair_wire(last_lo, how, coded)?;
        for &(rseq, _) in &recovered {
            self.record_arrived(rseq);
        }
        Ok(recovered)
    }

    /// Build the 128-bit `came` arrival bitmap anchored at the highest seen
    /// sequence number, or `None` if no packets have arrived yet.
    pub fn build_came_bitmap(&self) -> Option<(u64, [u64; 2])> {
        let highest = self.decoder.highest_seen()?;
        let arrived: Vec<u64> = self.recent_arrived.iter().copied().collect();
        let came = pack_came_bitmap(highest, &arrived);
        Some((highest, came))
    }

    /// Highest sequence number observed so far.
    #[inline]
    pub fn highest_seen(&self) -> Option<u64> {
        self.decoder.highest_seen()
    }

    /// True if `seq` has been received or recovered and is still in the window.
    #[inline]
    pub fn has_source(&self, seq: u64) -> bool {
        self.decoder.has_source(seq)
    }

    /// Number of currently unsolved buffered repair equations.
    #[inline]
    pub fn pending_repairs(&self) -> usize {
        self.decoder.pending_repairs()
    }
}

/// Wrap an outbound [`OuterPacket`] through [`SlidingFecSender`] when it carries
/// application data and ALONG is enabled, returning the packet(s) to transmit.
pub(crate) fn wrap_outbound_along(
    along_tx: &mut Option<SlidingFecSender>,
    pkt: OuterPacket,
) -> Vec<OuterPacket> {
    if let Some(tx) = along_tx.as_mut()
        && matches!(pkt.frame, OuterFrame::Data { .. } | OuterFrame::Frag { .. })
    {
        match OuterPacket::new(pkt.frame).encode(0) {
            Ok(inner) => {
                let (_, source_frame) = tx.push_source(inner);
                let mut out = vec![OuterPacket::new(source_frame)];
                for repair_frame in tx.poll_repairs() {
                    out.push(OuterPacket::new(repair_frame));
                }
                return out;
            }
            Err(_) => return Vec::new(),
        }
    }
    vec![pkt]
}

/// Decode an inner [`OuterPacket`] payload carried inside `OuterFrame::Source`
/// or recovered by `OuterFrame::Repair` and forward it to [`MuxDriver`].
pub(crate) fn deliver_along_inner(mux: &mut MuxDriver, bytes: &[u8], sid: u32, peer: SocketAddr) {
    match OuterPacket::decode(bytes) {
        Ok(inner_pkt) => {
            if let Err(err) = mux.on_outer_packet(inner_pkt) {
                tracing::warn!(
                    sid,
                    peer = %peer,
                    %err,
                    "tsubasa ALONG inner mux delivery failed"
                );
            }
        }
        Err(err) => {
            tracing::debug!(
                sid,
                peer = %peer,
                error = %err,
                "tsubasa ALONG inner OuterPacket decode failed"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_proto_tsubasa::along::unpack_came_bitmap;

    #[test]
    fn pieces_of_long_datagrams_are_protected() {
        let mut sender = Some(SlidingFecSender::new(SlidingFecConfig::default()));
        let piece = OuterPacket::new(OuterFrame::Frag {
            message: 1,
            seq: 1,
            offset: 0,
            total: 9,
            data: vec![7; 5],
        });
        let inner = piece.encode(0).unwrap();
        let sent = wrap_outbound_along(&mut sender, piece);
        assert!(matches!(&sent[0].frame, OuterFrame::Source { inner: i, .. } if *i == inner));
    }

    #[test]
    fn adaptive_repair_rate_scales_with_loss() {
        let mut sender = SlidingFecSender::new(SlidingFecConfig {
            min_repair_ratio: 0.0,
            max_repair_ratio: 0.5,
            loss_overhead_factor: 1.5,
            ..SlidingFecConfig::default()
        });

        // At 0% loss, no proactive repairs are emitted.
        for i in 0..10u8 {
            let _ = sender.push_source(vec![i; 64]);
        }
        assert!(sender.poll_repairs().is_empty());

        // At 20% loss -> 30% repair ratio -> 10 sources produce 3 repairs.
        sender.update_loss_rate(0.20);
        assert!((sender.target_repair_ratio() - 0.30).abs() < 1e-9);
        for i in 0..10u8 {
            let _ = sender.push_source(vec![i + 10; 64]);
        }
        let repairs = sender.poll_repairs();
        assert_eq!(repairs.len(), 3);
        assert!(
            repairs
                .iter()
                .all(|f| matches!(f, OuterFrame::Repair { .. }))
        );
    }

    #[test]
    fn came_bitmap_round_trip_and_on_demand_recovery() {
        let mut sender = SlidingFecSender::new(SlidingFecConfig {
            max_window: 64,
            max_reach: 32,
            ..SlidingFecConfig::default()
        });
        let mut receiver = SlidingFecReceiver::new(64);

        let mut originals = Vec::new();
        for seq in 0..12u8 {
            let payload = vec![seq.wrapping_mul(17); 48 + usize::from(seq)];
            originals.push(payload.clone());
            let (_s, frame) = sender.push_source(payload);
            // Drop seq 3 and seq 7.
            if seq == 3 || seq == 7 {
                continue;
            }
            if let OuterFrame::Source { n_lo, inner } = frame {
                receiver.on_source(n_lo, inner);
            }
        }

        let (highest, came) = receiver.build_came_bitmap().expect("bitmap present");
        assert_eq!(highest, 11);
        let unpacked = unpack_came_bitmap(highest, came);
        assert!(!unpacked.contains(&3));
        assert!(!unpacked.contains(&7));
        assert_eq!(unpacked.len(), 10);

        // Sender counts 2 missing packets and queues 2 on-demand repairs.
        let missing = sender.on_came_feedback(highest, came);
        assert_eq!(missing, 2);
        let repairs = sender.poll_repairs();
        assert_eq!(repairs.len(), 2);

        let mut recovered_map = std::collections::BTreeMap::new();
        for r in repairs {
            if let OuterFrame::Repair {
                last_lo,
                how,
                coded,
            } = r
            {
                for (seq, data) in receiver.on_repair(last_lo, how, coded).unwrap() {
                    recovered_map.insert(seq, data);
                }
            }
        }

        assert_eq!(recovered_map.get(&3), Some(&originals[3]));
        assert_eq!(recovered_map.get(&7), Some(&originals[7]));
        assert!(receiver.has_source(3));
        assert!(receiver.has_source(7));
    }

    #[test]
    fn a_source_that_was_recovered_is_not_delivered_again() {
        let mut sender = SlidingFecSender::default();
        let mut receiver = SlidingFecReceiver::new(64);
        sender.update_loss_rate(1.0);
        let mut late = None;
        let mut delivered = Vec::new();
        for byte in 0..4u8 {
            let (_, OuterFrame::Source { n_lo, inner }) = sender.push_source(vec![byte; 64]) else {
                panic!("expected a source");
            };
            if byte == 2 {
                late = Some((n_lo, inner));
            } else {
                delivered.extend(receiver.take_source(n_lo, inner));
            }
            for repair in sender.poll_repairs() {
                let OuterFrame::Repair {
                    last_lo,
                    how,
                    coded,
                } = repair
                else {
                    panic!("expected a repair");
                };
                let recovered = receiver.on_repair(last_lo, how, coded).unwrap();
                delivered.extend(recovered.into_iter().map(|(_, inner)| inner));
            }
        }
        let (n_lo, inner) = late.unwrap();
        delivered.extend(receiver.take_source(n_lo, inner));
        delivered.sort();
        assert_eq!(delivered, [0, 1, 2, 3].map(|byte| vec![byte; 64]));
    }

    #[test]
    fn outer_frame_source_and_repair_wire_round_trip() {
        let mut sender = SlidingFecSender::default();
        sender.update_loss_rate(0.5); // 0.5 * 1.5 clamped to 0.5 -> 1 repair per 2 sources

        let (_, src1) = sender.push_source(b"hello-along-1".to_vec());
        let (_, src2) = sender.push_source(b"hello-along-2".to_vec());
        let repairs = sender.poll_repairs();
        assert_eq!(repairs.len(), 1);

        for frame in [src1, src2, repairs.into_iter().next().unwrap()] {
            let pkt = OuterPacket::new(frame);
            let encoded = pkt.encode(0).unwrap();
            let decoded = OuterPacket::decode(&encoded).unwrap();
            assert_eq!(decoded, pkt);
        }
    }
}
