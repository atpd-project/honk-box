use super::*;
use crate::cc::{Congestion, Controller};

const MSS: u32 = 1000;

#[derive(Clone, Copy)]
struct Packet {
    sent_at: u64,
    leaves_at: u64,
    dropped: bool,
    delivered: u64,
    delivered_at: u64,
    first_sent_at: u64,
    lost: u64,
    in_flight: u32,
    app_limited: bool,
}

/// A paced sender behind one bottleneck of `bw` bytes per µs with a tail-drop buffer. The base
/// round trip is all on the return path, and the sender learns of a loss when that packet's
/// acknowledgement would have come.
struct Link {
    cc: Controller,
    bw: f64,
    rtt: u64,
    buffer: u32,
    loss_per_mille: u32,
    now: u64,
    pipe: std::collections::VecDeque<Packet>,
    link_free: u64,
    pace_next: u64,
    sent: u64,
    delivered: u64,
    delivered_at: u64,
    first_sent_at: u64,
    lost: u64,
    app_limited: u64,
    state: CaState,
    recover: u64,
    acked: u64,
    noise: u32,
    sack: bool,
}

impl Link {
    fn new(kind: Congestion, bw: f64, rtt: u64, buffer: u32) -> Link {
        let now = 1_000_000;
        Link {
            cc: Controller::new(kind, MSS, 7, now),
            bw,
            rtt,
            buffer,
            loss_per_mille: 0,
            now,
            pipe: std::collections::VecDeque::new(),
            link_free: now,
            pace_next: now,
            sent: 0,
            delivered: 0,
            delivered_at: now,
            first_sent_at: now,
            lost: 0,
            app_limited: 0,
            state: CaState::Open,
            recover: 0,
            acked: 0,
            noise: 0x2545_f491,
            sack: true,
        }
    }

    fn model(&self) -> &Bbr3 {
        self.cc.bbr3().expect("the link runs BBRv3")
    }

    fn bdp(&self) -> u32 {
        (self.bw * self.rtt as f64) as u32
    }

    fn inflight(&self) -> u32 {
        self.pipe.len() as u32 * MSS
    }

    fn unlucky(&mut self) -> bool {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.noise % 1000 < self.loss_per_mille
    }

    fn flow(&self) -> Flow {
        Flow {
            now: self.now,
            delivered: self.delivered,
            delivered_time: self.delivered_at,
            lost: self.lost,
            inflight: self.inflight(),
            mss: MSS,
            srtt: Some(self.rtt),
            min_rtt: None,
            state: self.state,
            pace_next: self.pace_next,
            app_limited: self.app_limited != 0,
            cwnd_limited: self.inflight() + 2 * MSS > self.cc.cwnd,
            sack: self.sack,
        }
    }

    fn send(&mut self) {
        if self.pipe.is_empty() {
            self.first_sent_at = self.now;
            self.delivered_at = self.now;
        }
        let queue = (self.link_free.saturating_sub(self.now) as f64 * self.bw) as u32;
        let dropped = queue + MSS > self.buffer || self.unlucky();
        if !dropped {
            let serve = (f64::from(MSS) / self.bw) as u64;
            self.link_free = self.link_free.max(self.now) + serve;
        }
        self.pipe.push_back(Packet {
            sent_at: self.now,
            leaves_at: self.link_free.max(self.now) + self.rtt,
            dropped,
            delivered: self.delivered,
            delivered_at: self.delivered_at,
            first_sent_at: self.first_sent_at,
            lost: self.lost,
            in_flight: self.inflight() + MSS,
            app_limited: self.app_limited != 0,
        });
        self.sent += 1;
        let rate = self.cc.pacing_rate().unwrap_or(1).max(1);
        self.pace_next = if self.sent < 10 {
            self.now
        } else {
            self.pace_next.max(self.now) + u64::from(MSS) * 1_000_000 / rate
        };
    }

    fn acknowledge(&mut self, packet: Packet) {
        self.acked += 1;
        let prior_inflight = self.inflight() + MSS;
        let mut losses = 0;
        if packet.dropped {
            self.lost += u64::from(MSS);
            losses = MSS;
            let loss = Lost {
                len: MSS,
                tx_in_flight: packet.in_flight,
                lost: (self.lost - packet.lost) as u32,
                app_limited: packet.app_limited,
            };
            self.cc.on_segment_lost(self.now, self.delivered, &loss);
            if self.state == CaState::Open {
                self.state = CaState::Recovery;
                self.recover = self.sent;
                self.cc.on_loss();
            }
        } else {
            self.delivered += u64::from(MSS);
            self.delivered_at = self.now;
        }
        if self.state == CaState::Recovery && self.acked >= self.recover {
            self.state = CaState::Open;
        }
        if self.app_limited != 0 && self.delivered > self.app_limited {
            self.app_limited = 0;
        }
        let mut sample = RateSample {
            prior_inflight,
            losses,
            ..RateSample::default()
        };
        if !packet.dropped {
            let send_interval = packet.sent_at - packet.first_sent_at;
            self.first_sent_at = packet.sent_at;
            let interval = send_interval.max(self.now - packet.delivered_at);
            sample = RateSample {
                delivered: (self.delivered - packet.delivered) as i64,
                interval: if interval < self.rtt {
                    -1
                } else {
                    interval as i64
                },
                prior_delivered: packet.delivered,
                app_limited: packet.app_limited,
                rtt: (self.now - packet.sent_at) as i64,
                acked_sacked: MSS,
                tx_in_flight: packet.in_flight,
                lost: (self.lost - packet.lost) as u32,
                ..sample
            };
        }
        let flow = self.flow();
        if let Some(mark) = self.cc.on_rate_sample(&flow, &sample) {
            self.app_limited = mark;
        }
    }

    fn step(&mut self) {
        let can_send = self.inflight() + MSS <= self.cc.cwnd;
        let send_at = can_send.then_some(self.pace_next.max(self.now));
        let ack_at = self.pipe.front().map(|p| p.leaves_at);
        match (send_at, ack_at) {
            (Some(send), Some(ack)) if ack <= send => self.take_ack(ack),
            (Some(send), _) => {
                self.now = send;
                self.send();
            }
            (None, Some(ack)) => self.take_ack(ack),
            (None, None) => unreachable!("an empty pipe always has window"),
        }
    }

    fn take_ack(&mut self, at: u64) {
        self.now = at.max(self.now);
        if let Some(packet) = self.pipe.pop_front() {
            self.acknowledge(packet);
        }
    }

    /// Runs for at most `micros` of simulated time; true once `done` holds.
    fn run_until(&mut self, micros: u64, mut done: impl FnMut(&Link) -> bool) -> bool {
        let end = self.now + micros;
        while self.now < end {
            self.step();
            if done(self) {
                return true;
            }
        }
        false
    }

    /// Runs for `micros`: the share of the bandwidth delivered, and of the bytes sent lost.
    fn measure(&mut self, micros: u64) -> (f64, f64) {
        let (delivered, lost, from) = (self.delivered, self.lost, self.now);
        self.run_until(micros, |_| false);
        let delivered = (self.delivered - delivered) as f64;
        let lost = (self.lost - lost) as f64;
        (
            delivered / (self.bw * (self.now - from) as f64),
            lost / (delivered + lost),
        )
    }
}

fn steady() -> Link {
    let mut link = Link::new(Congestion::Bbr3, 10.0, 10_000, 200_000);
    assert!(link.run_until(1_000_000, |l| l.model().mode == Mode::Cruise));
    link
}

#[test]
fn startup_finds_the_bandwidth_then_probes_through_every_phase() {
    let mut link = Link::new(Congestion::Bbr3, 10.0, 10_000, 200_000);
    let mut modes = vec![link.model().mode];
    link.run_until(5_000_000, |l| {
        if modes.last() != Some(&l.model().mode) {
            modes.push(l.model().mode);
        }
        modes.len() == 8
    });
    assert_eq!(
        modes,
        [
            Mode::Startup,
            Mode::Drain,
            Mode::Down,
            Mode::Cruise,
            Mode::Refill,
            Mode::Up,
            Mode::Down,
            Mode::Cruise
        ]
    );
    let bw = link.model().bw() as f64 / 1e7;
    assert!((bw - 1.0).abs() < 0.05, "bandwidth estimate {bw}");
}

#[test]
fn a_shallow_buffer_loses_less_than_under_bbr_v1_at_a_like_rate() {
    let run = |kind| {
        let mut link = Link::new(kind, 10.0, 40_000, 40_000);
        link.run_until(3_000_000, |_| false);
        link.measure(30_000_000)
    };
    let (v1, v3) = (run(Congestion::Bbr), run(Congestion::Bbr3));
    assert!(
        v3.1 < 0.02 && v3.1 < v1.1 / 4.0,
        "loss {v3:?} against {v1:?}"
    );
    assert!(v3.0 > 0.85, "rate {v3:?} against {v1:?}");
}

#[test]
fn random_loss_below_the_threshold_costs_little_bandwidth() {
    let mut link = steady();
    link.loss_per_mille = 5;
    let (rate, _) = link.measure(30_000_000);
    assert!(rate > 0.8, "delivered {rate} of the bandwidth");
}

#[test]
fn probe_rtt_halves_the_flight_and_restores_it() {
    let mut link = steady();
    assert!(link.run_until(12_000_000, |l| l.model().mode == Mode::ProbeRtt));
    let entered = link.now;
    let before = link.model().prior_cwnd;
    let half = link.bdp() / 2;
    let mut least = u32::MAX;
    assert!(link.run_until(1_000_000, |l| {
        least = least.min(l.inflight());
        l.model().mode != Mode::ProbeRtt
    }));
    assert!(link.now - entered >= PROBE_RTT_TIME);
    assert!(
        least > half * 8 / 10 && least <= half * 11 / 10,
        "drained to {least} against {half}"
    );
    assert!(
        link.cc.cwnd >= before * 8 / 10,
        "{} of {before}",
        link.cc.cwnd
    );
}

fn probing_up() -> Link {
    let mut link = steady();
    assert!(link.run_until(5_000_000, |l| l.model().mode == Mode::Up));
    link
}

fn lose(link: &mut Link, lost: u32, tx_in_flight: u32) {
    let loss = Lost {
        len: MSS,
        tx_in_flight,
        lost,
        app_limited: false,
    };
    link.cc.on_segment_lost(link.now, link.delivered, &loss);
}

#[test]
fn a_probe_that_loses_over_two_percent_caps_the_flight_and_ends() {
    let mut link = probing_up();
    lose(&mut link, 2 * MSS, 100 * MSS);
    assert_eq!(link.model().mode, Mode::Up, "2 % is still tolerated");
    lose(&mut link, 3 * MSS, 101 * MSS);
    let model = link.model();
    assert_eq!(model.mode, Mode::Down);
    assert!(model.too_high);
    assert_eq!(
        model.inflight_longterm,
        100 * MSS,
        "the flight before the segment that crossed the threshold"
    );
    let cap = model.inflight_longterm;
    link.run_until(link.rtt * 3, |_| false);
    assert!(link.cc.cwnd <= cap);
}

#[test]
fn one_heavy_loss_cannot_cap_the_flight_below_seven_tenths_of_the_target() {
    let mut link = probing_up();
    let target = link.model().target_inflight();
    lose(&mut link, 5 * MSS, 10 * MSS);
    assert_eq!(link.model().inflight_longterm, percent(target, 70));
}

#[test]
fn losses_while_cruising_lower_only_the_short_term_bounds() {
    let mut link = steady();
    let (bw, cap) = (link.model().max_bw(), link.model().inflight_longterm);
    lose(&mut link, 50 * MSS, 100 * MSS);
    let round = link.delivered + u64::from(link.inflight());
    link.run_until(100_000, |l| l.delivered > round);
    let model = link.model();
    assert!(model.inflight_shortterm < u32::MAX && model.bw_shortterm < u64::MAX);
    assert!(model.bw_shortterm >= bw * 7 / 10);
    assert_eq!((model.max_bw(), model.inflight_longterm), (bw, cap));
}

#[test]
fn the_window_comes_back_when_a_timeout_episode_ends() {
    let mut link = steady();
    let before = link.cc.cwnd;
    let flow = link.flow();
    link.cc.on_rto(true, &flow);
    assert_eq!(link.cc.cwnd, MSS);
    link.state = CaState::Loss;
    let flow = link.flow();
    link.cc.on_rate_sample(&flow, &RateSample::default());
    assert_eq!(link.cc.cwnd, MSS, "still in the episode");
    link.state = CaState::Open;
    let flow = link.flow();
    link.cc.on_rate_sample(&flow, &RateSample::default());
    assert_eq!(link.cc.cwnd, before);
}

#[test]
fn a_send_after_idle_paces_at_the_bandwidth_and_skips_probe_rtt() {
    let mut link = probing_up();
    let fast = link.cc.pacing_rate();
    link.now += 20 * SECOND;
    link.app_limited = 1;
    let flow = link.flow();
    link.cc.on_tx_start(&flow);
    assert!(link.cc.pacing_rate() < fast);
    assert_eq!(link.cc.pacing_rate(), Some(link.model().rate(100)));
    let flow = link.flow();
    let sample = RateSample {
        rtt: 10_000,
        acked_sacked: MSS,
        ..RateSample::default()
    };
    link.cc.on_rate_sample(&flow, &sample);
    assert_ne!(link.model().mode, Mode::ProbeRtt);
}

#[test]
fn a_precautionary_stop_that_lost_nothing_is_followed_by_another_probe() {
    let mut link = probing_up();
    lose(&mut link, 3 * MSS, 101 * MSS);
    assert!(link.run_until(5_000_000, |l| l.model().mode == Mode::Up));
    assert!(link.model().too_high, "the next probe still minds the loss");
    assert!(link.run_until(1_000_000, |l| l.model().mode == Mode::Down));
    assert!(link.model().precautionary);
    assert!(link.run_until(100_000, |l| l.model().mode != Mode::Down));
    assert_eq!(link.model().mode, Mode::Refill);
}

#[test]
fn an_application_limited_loss_ends_the_probe_but_sets_no_limit() {
    let mut link = probing_up();
    let limit = link.model().inflight_longterm;
    let loss = Lost {
        len: MSS,
        tx_in_flight: 10 * MSS,
        lost: 5 * MSS,
        app_limited: true,
    };
    link.cc.on_segment_lost(link.now, link.delivered, &loss);
    assert_eq!(link.model().mode, Mode::Down);
    assert_eq!(link.model().inflight_longterm, limit);
}

#[test]
fn without_sack_any_loss_ends_a_probe() {
    let mut link = probing_up();
    link.sack = false;
    link.run_until(link.rtt / 10, |_| false);
    assert_eq!(link.model().mode, Mode::Up);
    lose(&mut link, MSS, 100 * MSS);
    assert_eq!(link.model().mode, Mode::Down);
}

#[test]
fn a_loss_only_a_tail_probe_saw_lowers_the_short_term_bounds() {
    let mut link = steady();
    link.cc.on_probe_loss(link.delivered);
    let round = link.delivered + u64::from(link.inflight());
    link.run_until(100_000, |l| l.delivered > round);
    assert!(link.model().bw_shortterm < u64::MAX);
}

#[test]
fn a_window_over_the_controllers_cap_is_not_slow_start() {
    let mut link = Link::new(Congestion::Bbr3, 1000.0, 10_000, 20_000_000);
    assert!(link.run_until(1_000_000, |l| l.model().filled
        && l.cc.cwnd == crate::cc::MAX_CWND));
    assert!(!link.cc.in_slow_start());
}

/// A model on its own, the flow it sees, and a clean sample of 100 segments in one 10 ms round.
fn alone(mode: Mode) -> (Bbr3, Flow, RateSample) {
    let link = Link::new(Congestion::Bbr3, 10.0, 10_000, 200_000);
    let flow = Flow {
        delivered: 1_000_000,
        ..link.flow()
    };
    let mut bbr = Bbr3::new(100 * MSS, MSS, 7, link.now);
    bbr.mode = mode;
    bbr.filled = mode != Mode::Startup;
    bbr.max_bw = [10_000_000; 2];
    bbr.min_rtt = 10_000;
    bbr.sack = true;
    bbr.probe_at = u64::MAX;
    let sample = RateSample {
        delivered: i64::from(100 * MSS),
        interval: 10_000,
        rtt: 10_000,
        acked_sacked: MSS,
        tx_in_flight: 100 * MSS,
        ..RateSample::default()
    };
    (bbr, flow, sample)
}

#[test]
fn startup_ends_in_a_recovery_round_that_lost_enough() {
    use CaState::{Open, Recovery};
    for (state, sack, events, lost, ends) in [
        (Recovery, true, 5, 3, false),
        (Recovery, true, 6, 2, false),
        (Recovery, true, 6, 3, true),
        (Open, true, 6, 3, false),
        (Recovery, false, 0, 1, false),
        (Recovery, false, 1, 1, true),
    ] {
        let (mut bbr, mut flow, mut sample) = alone(Mode::Startup);
        bbr.recovery = state;
        bbr.loss_events = events;
        flow.state = state;
        flow.sack = sack;
        sample.lost = lost * MSS;
        bbr.update(&flow, &sample);
        let seen = (bbr.filled, bbr.inflight_longterm != u32::MAX);
        assert_eq!(
            seen,
            (ends, ends),
            "{state:?}: {lost} lost in {events} events, sack {sack}"
        );
    }
}

#[test]
fn a_larger_flight_that_lost_little_raises_the_long_term_limit() {
    for (lost, limit) in [(2, 100), (3, 50)] {
        let (mut bbr, flow, mut sample) = alone(Mode::Cruise);
        bbr.inflight_longterm = 50 * MSS;
        sample.lost = lost * MSS;
        bbr.update(&flow, &sample);
        assert_eq!(bbr.inflight_longterm, limit * MSS);
    }
}

#[test]
fn drain_gives_up_after_three_rounds() {
    let (mut bbr, mut flow, mut sample) = alone(Mode::Drain);
    flow.inflight = 1000 * MSS;
    let mut rounds = 0;
    while bbr.mode == Mode::Drain {
        rounds += 1;
        sample.prior_delivered = flow.delivered;
        flow.delivered += u64::from(1000 * MSS);
        bbr.update(&flow, &sample);
    }
    assert_eq!((rounds, bbr.mode), (4, Mode::Down));
}

#[test]
fn a_sample_shorter_than_the_round_trip_measures_no_bandwidth() {
    let (bbr, _, mut sample) = alone(Mode::Cruise);
    assert_eq!(bbr.delivery_rate(&sample, None, false), 10_000_000);
    sample.interval = 9_999;
    assert_eq!(bbr.delivery_rate(&sample, None, false), 0);
    assert_eq!(bbr.delivery_rate(&sample, Some(20_000), false), 0);
    sample.interval = 15_000;
    assert_eq!(bbr.delivery_rate(&sample, Some(20_000), true), 0);
}

#[test]
fn a_queue_in_the_first_sample_of_a_new_minimum_does_not_raise_the_probe_rtt_window() {
    let (mut bbr, mut flow, mut sample) = alone(Mode::Cruise);
    flow.now += MIN_RTT_WINDOW + 1;
    sample.rtt = 100_000;
    bbr.update(&flow, &sample);
    assert_eq!((bbr.mode, bbr.min_rtt), (Mode::ProbeRtt, 100_000));
    assert_eq!(bbr.probe_rtt_window(), 50 * MSS);
}

#[test]
fn cruising_leaves_headroom_below_the_long_term_limit() {
    for (mode, window) in [(Mode::Cruise, 85), (Mode::Down, 100)] {
        let (mut bbr, mut flow, sample) = alone(mode);
        bbr.inflight_longterm = 100 * MSS;
        flow.inflight = 200 * MSS;
        bbr.update(&flow, &sample);
        assert_eq!((bbr.mode, bbr.cwnd), (mode, window * MSS));
    }
}
