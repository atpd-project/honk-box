//! The delivery-rate estimator of `tcp_rate.c` and the BBR send pacing, as sing-tun's Go stack has
//! them (`stack_go_tcp_rate.go`, `stack_go_tcp_output.go`), counted in bytes.

use crate::bbr::{CaState, Flow, PACING_SHIFT, RateSample};
use crate::bbr3::Lost;
use crate::seq::Seq;

use super::{Phase, Sent, Tcb};

const PACING_UNPACED_SEGMENTS: u64 = 10;
const PACING_TICK: u64 = 1_000;
const TSO_RTT_SHIFT: u32 = 9;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Delivery {
    delivered: u64,
    delivered_at: u64,
    first_sent_at: u64,
    /// The delivered count past which sending stops being application-limited; 0 when it is not.
    app_limited: u64,
    lost: u64,
}

/// The delivery state a segment was sent in.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stamp {
    delivered: u64,
    delivered_at: u64,
    first_sent_at: u64,
    app_limited: bool,
    in_flight: u32,
    lost: u32,
}

impl Stamp {
    /// The stamp of the next segment of one send, `len` bytes further into the flight.
    pub(super) fn with(self, len: u32) -> Stamp {
        Stamp {
            in_flight: self.in_flight.saturating_add(len),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Newest {
    stamp: Stamp,
    end: Seq,
    send_interval: u64,
}

/// What one ACK delivered: the RTT sample and the newest-sent delivered segment.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Acked {
    pub rtt: Option<(u64, u64)>,
    pub sacked: bool,
    /// Data was outstanding when the ACK arrived; BBR runs only on such ACKs.
    pub outstanding: bool,
    prior_lost: u64,
    newest: Option<Newest>,
    segments: u32,
    retrans: bool,
}

impl Tcb {
    pub(super) fn acked(&self) -> Acked {
        Acked {
            outstanding: self.snd_una != self.snd_nxt,
            prior_lost: self.delivery.lost,
            ..Acked::default()
        }
    }

    pub(super) fn stamp(&mut self, now: u64) -> Stamp {
        if !self.cc.paced() {
            return Stamp::default();
        }
        let in_flight = self.inflight();
        let delivery = &mut self.delivery;
        if self.snd_una == self.snd_nxt {
            delivery.first_sent_at = now;
            delivery.delivered_at = now;
        }
        Stamp {
            delivered: delivery.delivered,
            delivered_at: delivery.delivered_at,
            first_sent_at: delivery.first_sent_at,
            app_limited: delivery.app_limited != 0,
            in_flight,
            lost: delivery.lost as u32,
        }
    }

    pub(super) fn count_lost(&mut self, seg: &Sent, now: Option<u64>) {
        if now.is_none() && self.cc.judges_losses() {
            return;
        }
        self.delivery.lost += u64::from(seg.len());
        let Some(now) = now else {
            return;
        };
        let loss = Lost {
            len: seg.len(),
            tx_in_flight: seg.stamp.in_flight,
            lost: self.lost_since(&seg.stamp),
            app_limited: seg.stamp.app_limited,
        };
        self.cc.on_segment_lost(now, self.delivery.delivered, &loss);
    }

    fn lost_since(&self, stamp: &Stamp) -> u32 {
        (self.delivery.lost as u32).wrapping_sub(stamp.lost)
    }

    pub(super) fn probe_lost(&mut self) {
        self.cc.on_probe_loss(self.delivery.delivered);
    }

    pub(super) fn rate_delivered(&mut self, seg: &Sent, acked: &mut Acked) {
        acked.segments += 1;
        acked.retrans |= seg.retrans;
        let first = self.delivery.first_sent_at;
        let newer = acked.newest.is_none_or(|newest| {
            seg.sent_at > first || (seg.sent_at == first && seg.end.gt(newest.end))
        });
        if newer {
            self.delivery.first_sent_at = seg.sent_at;
            acked.newest = Some(Newest {
                stamp: seg.stamp,
                end: seg.end,
                send_interval: seg.sent_at.saturating_sub(seg.stamp.first_sent_at),
            });
        }
    }

    /// Marks the flight application-limited when the application has nothing more to send.
    pub(super) fn check_app_limited(&mut self) {
        let inflight = self.inflight();
        if inflight < self.cc.cwnd {
            self.delivery.app_limited = (self.delivery.delivered + u64::from(inflight)).max(1);
        }
    }

    pub(super) fn mark_app_limited(&mut self, mark: u64) {
        self.delivery.app_limited = mark;
    }

    pub(super) fn count_delivered(&mut self, delivered: u32, now: u64) {
        let delivery = &mut self.delivery;
        delivery.delivered += u64::from(delivered);
        if delivered > 0 {
            delivery.delivered_at = now;
        }
        if delivery.app_limited != 0 && delivery.delivered > delivery.app_limited {
            delivery.app_limited = 0;
        }
    }

    pub(super) fn rate_sample(
        &self,
        delivered: u32,
        prior_inflight: u32,
        acked: &Acked,
        now: u64,
    ) -> RateSample {
        let mut sample = RateSample {
            acked_sacked: delivered,
            losses: u32::try_from(self.delivery.lost - acked.prior_lost).unwrap_or(u32::MAX),
            prior_inflight,
            rtt: acked
                .rtt
                .map_or(-1, |(rtt, _)| i64::try_from(rtt).unwrap_or(i64::MAX)),
            ack_delayed: acked.segments == 1
                && !acked.sacked
                && !acked.retrans
                && delivered < self.mss,
            ..RateSample::default()
        };
        let Some(newest) = acked.newest else {
            return sample;
        };
        sample.prior_delivered = newest.stamp.delivered;
        sample.app_limited = newest.stamp.app_limited;
        sample.tx_in_flight = newest.stamp.in_flight;
        sample.lost = self.lost_since(&newest.stamp);
        sample.delivered =
            i64::try_from(self.delivery.delivered - newest.stamp.delivered).unwrap_or(i64::MAX);
        let interval = newest
            .send_interval
            .max(now.saturating_sub(newest.stamp.delivered_at));
        if interval >= self.rtt.min_rtt {
            sample.interval = i64::try_from(interval).unwrap_or(i64::MAX);
        }
        sample
    }

    pub(super) fn flow(&self, now: u64) -> Flow {
        Flow {
            now,
            delivered: self.delivery.delivered,
            delivered_time: self.delivery.delivered_at,
            lost: self.delivery.lost,
            inflight: self.inflight(),
            mss: self.mss,
            srtt: self.rtt.sampled.then_some(self.rtt.srtt),
            min_rtt: (self.rtt.min_rtt != u64::MAX).then_some(self.rtt.min_rtt),
            state: match self.phase {
                Phase::Open => CaState::Open,
                Phase::Recovery => CaState::Recovery,
                Phase::Loss => CaState::Loss,
            },
            pace_next: self.pace_next / 1000,
            app_limited: self.delivery.app_limited != 0,
            cwnd_limited: self.cwnd_limited(),
            sack: self.sack_ok,
        }
    }

    /// The first send after the flight emptied.
    pub(super) fn tx_start(&mut self, now: u64) {
        if self.cc.paced() {
            let flow = self.flow(now);
            self.cc.on_tx_start(&flow);
        } else if now.saturating_sub(self.last_send) > self.rto() {
            self.cc.on_idle();
        }
    }

    /// Whether the pacing clock holds the next send back; if so, arms the pacing timer.
    pub(super) fn pace_blocked(&mut self, now: u64) -> bool {
        if !self.cc.paced()
            || self.segs_out < PACING_UNPACED_SEGMENTS
            || self.pace_next <= (now + PACING_TICK) * 1000
        {
            return false;
        }
        self.pace_at = Some(self.pace_next.div_ceil(1000) - PACING_TICK);
        true
    }

    pub(super) fn advance_pacing(&mut self, now: u64, len: u32, segments: u64) {
        let Some(rate) = self.cc.pacing_rate() else {
            return;
        };
        self.segs_out += segments;
        let now = now * 1000;
        if rate == 0 || self.segs_out < PACING_UNPACED_SEGMENTS {
            self.pace_next = now;
            return;
        }
        let stamp = self.pace_next.max(now);
        let cost = u64::from(len) * 1_000_000_000 / rate;
        let credit = stamp - self.pace_next;
        self.pace_next = stamp + cost - (cost / 2).min(credit);
    }

    /// Bytes the pacing clock allows to leave now without tripping `pace_blocked(now)`.
    /// `None` means unpaced (CUBIC/Reno or initial unpaced burst).
    pub(super) fn pacing_budget(&self, now: u64, room: u32) -> Option<u32> {
        let rate = self.cc.pacing_rate()?;
        if rate == 0 || self.segs_out < PACING_UNPACED_SEGMENTS {
            return None;
        }
        let horizon = now.saturating_add(PACING_TICK).saturating_mul(1000);
        if self.pace_next > horizon {
            return Some(0);
        }
        let start = self.pace_next.max(now.saturating_mul(1000));
        let avail_ns = horizon.saturating_sub(start);
        let bytes = (u128::from(avail_ns) * u128::from(rate) / 1_000_000_000)
            .min(u128::from(u32::MAX)) as u32;
        Some(if bytes >= room { bytes } else { 0 })
    }

    /// `tcp_tso_autosize`: under pacing, a frame carries about a millisecond of the pacing rate.
    pub(super) fn frame_cap(&self, frame: u32, room: u32) -> u32 {
        let Some(rate) = self.cc.pacing_rate() else {
            return frame;
        };
        let frame = u64::from(frame);
        let mut bytes = rate >> PACING_SHIFT;
        let shift = self.rtt.min_rtt >> TSO_RTT_SHIFT;
        if shift < 64 {
            bytes += frame >> shift;
        }
        let room = u64::from(room.max(1));
        let segments = (bytes.min(frame) / room).max(u64::from(self.cc.min_tso_segments()));
        u32::try_from((segments * room).min(frame)).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::ChunkPool;
    use crate::cc::Congestion;
    use crate::stream::SharedState;
    use crate::tcp::{State, TcpConfig};
    use crate::wire::{FLAG_ACK, FLAG_SYN, TcpOptions, TcpSegment};

    fn accepted(congestion: Congestion) -> Tcb {
        let syn = TcpSegment {
            src_port: 5000,
            dst_port: 80,
            seq: 1,
            ack: 0,
            flags: FLAG_SYN,
            window: 65_535,
            options: TcpOptions::default(),
            payload: &[],
        };
        let config = TcpConfig {
            congestion,
            ..TcpConfig::default()
        };
        Tcb::passive(
            "10.0.0.1:80".parse().unwrap(),
            "10.0.0.2:5000".parse().unwrap(),
            &syn,
            config,
            Seq(500),
            0,
        )
    }

    fn with_one_segment_out(congestion: Congestion) -> Tcb {
        let mut tcb = accepted(congestion);
        let start = tcb.snd_nxt;
        let stamp = tcb.stamp(10).with(1000);
        tcb.sent.push_back(Sent {
            start,
            end: start + 1000,
            fin: false,
            sent_at: 10,
            sacked: false,
            lost: false,
            retrans: false,
            stamp,
        });
        tcb.snd_nxt = start + 1000;
        tcb
    }

    #[test]
    fn the_pacing_timer_fires_once_the_send_is_due() {
        let mut tcb = accepted(Congestion::Bbr);
        let now = 1_000_000;
        tcb.segs_out = PACING_UNPACED_SEGMENTS;
        tcb.pace_next = (now + PACING_TICK) * 1000 + 1;
        assert!(tcb.pace_blocked(now));
        let at = tcb.pace_at.unwrap();
        assert!(
            !tcb.pace_blocked(at),
            "the pacing timer at {at} µs still finds the send held"
        );
    }

    #[test]
    fn each_segment_of_one_send_records_the_flight_it_leaves_behind_it() {
        let stamp = Stamp {
            in_flight: 5000,
            ..Stamp::default()
        };
        let first = stamp.with(1000);
        assert_eq!(first.in_flight, 6000);
        assert_eq!(first.with(500).in_flight, 6500);
    }

    #[test]
    fn bbr3_hears_of_every_lost_transmission_but_not_of_an_oversized_one() {
        for (congestion, lost, heard) in [
            (Congestion::Bbr, 1000, None),
            (Congestion::Bbr3, 2000, Some(2)),
        ] {
            let mut tcb = with_one_segment_out(congestion);
            tcb.mark_lost_at(0, Some(20));
            tcb.sent[0].retrans = true;
            tcb.retrans_bytes = 1000;
            tcb.mark_lost_at(0, Some(30));
            assert_eq!(tcb.delivery.lost, lost, "{congestion:?}");
            assert_eq!(tcb.cc.bbr3().map(|bbr| bbr.loss_events), heard);
        }

        let mut tcb = with_one_segment_out(Congestion::Bbr3);
        tcb.mark_lost_at(0, None);
        assert_eq!((tcb.lost_bytes, tcb.delivery.lost), (1000, 0));
    }

    /// A device that cuts frames into segments itself.
    struct Cutter;

    impl crate::tcp::Egress for Cutter {
        fn send(&mut self, build: &mut dyn FnMut(&mut [u8]) -> Option<usize>) -> bool {
            build(&mut vec![0; 70_000]);
            true
        }

        fn segment_limit(&self) -> usize {
            64 * 1024
        }
    }

    fn sending(congestion: Congestion, segments: u32) -> (Tcb, SharedState, ChunkPool) {
        let mut tcb = accepted(congestion);
        let mut state = SharedState::default();
        state.send_base = tcb.send_base.0;
        state.established = true;
        tcb.output(0, &mut state, &mut Cutter);
        tcb.state = State::Established;
        tcb.sack_ok = true;
        tcb.snd_una = tcb.send_base;
        tcb.snd_nxt = tcb.send_base;
        tcb.sent.clear();
        let pool = ChunkPool::default();
        state
            .send
            .push(&pool, &vec![7; (segments * tcb.mss) as usize]);
        (tcb, state, pool)
    }

    #[test]
    fn segments_of_one_frame_and_a_retransmission_record_flight_and_losses() {
        let (mut tcb, mut state, _) = sending(Congestion::Bbr3, 5);
        let mss = tcb.mss;
        tcb.output(10, &mut state, &mut Cutter);
        let flights: Vec<u32> = tcb.sent.iter().map(|s| s.stamp.in_flight / mss).collect();
        assert_eq!(flights, [1, 2, 3, 4, 5]);

        tcb.mark_lost_at(0, Some(20));
        let mut acked = tcb.acked();
        let last = tcb.sent[4];
        tcb.rate_delivered(&last, &mut acked);
        let sample = tcb.rate_sample(mss, 5 * mss, &acked, 20);
        assert_eq!((sample.tx_in_flight, sample.lost), (5 * mss, mss));

        tcb.output(30, &mut state, &mut Cutter);
        let resent = tcb.sent[0];
        assert!(resent.retrans);
        assert_eq!(
            (resent.stamp.in_flight, resent.stamp.lost),
            (5 * mss, mss),
            "four segments out and this one, sent after the loss"
        );
    }

    #[test]
    fn bbr3_sees_the_window_as_the_limit_on_every_ack_until_the_next_send() {
        for (congestion, until_the_next_send) in
            [(Congestion::Cubic, false), (Congestion::Bbr3, true)]
        {
            let (mut tcb, mut state, pool) = sending(congestion, 11);
            tcb.output(10, &mut state, &mut Cutter);
            assert_eq!(tcb.inflight(), 10 * tcb.mss);
            let ack = TcpSegment {
                src_port: 5000,
                dst_port: 80,
                seq: tcb.rcv_nxt.0,
                ack: (tcb.send_base + 8 * tcb.mss).0,
                flags: FLAG_ACK,
                window: 65_535,
                options: TcpOptions::default(),
                payload: &[],
            };
            tcb.input(
                &ack,
                crate::tcp::RecvPayload::raw(&[]),
                10_000,
                &mut state,
                &pool,
                &mut crate::tcp::Wakes::default(),
                &mut crate::attach::Gather::default(),
            );
            assert_eq!(tcb.flow(10_000).cwnd_limited, until_the_next_send);
            tcb.output(20_000, &mut state, &mut Cutter);
            assert!(!tcb.flow(20_000).cwnd_limited);
        }
    }

    #[test]
    fn the_model_learns_whether_the_peer_sends_sack() {
        let mut tcb = accepted(Congestion::Bbr3);
        for sack in [false, true] {
            tcb.sack_ok = sack;
            assert_eq!(tcb.flow(0).sack, sack);
        }
    }
}
