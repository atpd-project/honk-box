//! BBRv3 (draft-ietf-ccwg-bbr-07), after daeuniverse/honk's fixed-point model. Bytes, bytes per
//! second and microseconds; gains are percentages. The connection never undoes a recovery, so the
//! draft's handling of spurious loss is left out.

use crate::bbr::{CaState, Flow, RateSample, Window};
use crate::cc::{MAX_CWND, initial_window};

const SECOND: u64 = 1_000_000;
const MIN_RTT_WINDOW: u64 = 10 * SECOND;
const PROBE_RTT_TIME: u64 = 200_000;
const EXTRA_ACKED_ROUNDS: usize = 10;
const STARTUP_FULL_LOSS_COUNT: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Startup,
    Drain,
    Down,
    Cruise,
    Refill,
    Up,
    ProbeRtt,
}

impl Mode {
    /// Pacing and window gains.
    fn gains(self) -> (u32, u32) {
        match self {
            Mode::Startup => (277, 200),
            Mode::Drain => (50, 200),
            Mode::Down => (90, 200),
            Mode::Cruise | Mode::Refill => (100, 200),
            Mode::Up => (125, 225),
            Mode::ProbeRtt => (100, 50),
        }
    }

    fn probes_bandwidth(self) -> bool {
        matches!(self, Mode::Down | Mode::Cruise | Mode::Refill | Mode::Up)
    }
}

/// A transmission declared lost, with the delivery state it was sent in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lost {
    pub len: u32,
    /// The flight right after it was sent, itself included.
    pub tx_in_flight: u32,
    /// Bytes lost since it was sent, itself included.
    pub lost: u32,
    pub app_limited: bool,
}

pub(crate) struct Bbr3 {
    mode: Mode,
    cwnd: u32,
    pacing_rate: u64,
    mss: u32,
    sack: bool,
    /// The maxima of this probe cycle and the one before it.
    max_bw: [u64; 2],
    min_rtt: u64,
    min_rtt_stamp: u64,
    next_round: u64,

    bw_shortterm: u64,
    inflight_shortterm: u32,
    inflight_longterm: u32,

    full_bw: u64,
    plateau_rounds: u8,
    filled: bool,
    drain_rounds: u8,

    extra_acked: [u32; EXTRA_ACKED_ROUNDS],
    extra_stamp: u64,
    extra_delivered: u64,

    seed: u32,
    probe_at: u64,
    rounds_since_probe: u32,
    up_rounds: u32,
    up_acked: u32,
    up_per_segment: u32,
    /// Losses still judge the probe that sent them.
    check_probe_loss: bool,
    /// The last flight of a probe is still being acknowledged.
    stopping: bool,
    too_high: bool,
    precautionary: bool,

    probe_rtt_cwnd: u32,
    probe_rtt_done: Option<u64>,
    probe_rtt_round: bool,
    idle_restart: bool,

    loss_round: u64,
    pub(crate) loss_events: u32,
    bw_latest: u64,
    inflight_latest: u32,
    recovery: CaState,
    prior_cwnd: u32,
}

fn percent(value: u32, gain: u32) -> u32 {
    clamp(u64::from(value) * u64::from(gain) / 100)
}

fn clamp(bytes: u64) -> u32 {
    u32::try_from(bytes).unwrap_or(u32::MAX)
}

/// The bytes `rate` delivers in `micros`.
fn volume(rate: u64, micros: u64) -> u64 {
    u64::try_from(u128::from(rate) * u128::from(micros) / u128::from(SECOND)).unwrap_or(u64::MAX)
}

impl Bbr3 {
    pub fn new(cwnd: u32, mss: u32, seed: u32, now: u64) -> Bbr3 {
        let mut bbr = Bbr3 {
            mode: Mode::Startup,
            cwnd,
            pacing_rate: 0,
            mss,
            sack: false,
            max_bw: [0; 2],
            min_rtt: u64::MAX,
            min_rtt_stamp: now,
            next_round: 0,
            bw_shortterm: u64::MAX,
            inflight_shortterm: u32::MAX,
            inflight_longterm: u32::MAX,
            full_bw: 0,
            plateau_rounds: 0,
            filled: false,
            drain_rounds: 0,
            extra_acked: [0; EXTRA_ACKED_ROUNDS],
            extra_stamp: now,
            extra_delivered: 0,
            seed: seed | 1,
            probe_at: 0,
            rounds_since_probe: 0,
            up_rounds: 0,
            up_acked: 0,
            up_per_segment: mss.max(1),
            check_probe_loss: false,
            stopping: false,
            too_high: false,
            precautionary: false,
            probe_rtt_cwnd: u32::MAX,
            probe_rtt_done: None,
            probe_rtt_round: false,
            idle_restart: false,
            loss_round: 0,
            loss_events: 0,
            bw_latest: 0,
            inflight_latest: 0,
            recovery: CaState::Open,
            prior_cwnd: 0,
        };
        bbr.init_pacing_rate();
        bbr
    }

    pub fn pacing_rate(&self) -> u64 {
        self.pacing_rate
    }

    /// Runs one event on the connection's window, which others may have changed since the last.
    fn on<R>(&mut self, window: &mut Window, run: impl FnOnce(&mut Self) -> R) -> R {
        self.cwnd = window.cwnd;
        let result = run(self);
        window.cwnd = self.cwnd;
        // The controller caps the window, and one below `ssthresh` reads as slow start.
        window.ssthresh = if self.filled {
            self.cwnd.min(MAX_CWND)
        } else {
            u32::MAX
        };
        result
    }

    fn initial(&self) -> u32 {
        initial_window(self.mss).max(self.min_pipe())
    }

    fn min_pipe(&self) -> u32 {
        4 * self.mss
    }

    fn init_pacing_rate(&mut self) {
        let rtt = if self.min_rtt == u64::MAX {
            1_000
        } else {
            self.min_rtt
        };
        let (gain, _) = Mode::Startup.gains();
        self.pacing_rate =
            (u64::from(self.initial()) * u64::from(gain) * (SECOND / 100) / rtt).max(1);
    }

    fn max_bw(&self) -> u64 {
        self.max_bw[0].max(self.max_bw[1])
    }

    fn bw(&self) -> u64 {
        self.max_bw().min(self.bw_shortterm)
    }

    fn bdp_at(&self, bw: u64, gain: u32) -> u32 {
        if self.min_rtt == u64::MAX {
            return self.initial();
        }
        clamp(volume(bw, self.min_rtt).saturating_mul(u64::from(gain)) / 100)
    }

    fn bdp(&self, gain: u32) -> u32 {
        self.bdp_at(self.bw(), gain)
    }

    fn target_inflight(&self) -> u32 {
        self.cwnd.min(self.bdp(100))
    }

    /// The bandwidth times `gain`, less the draft's 1 % margin.
    fn rate(&self, gain: u32) -> u64 {
        let rate = u128::from(self.bw()) * u128::from(gain) * 99 / 10_000;
        u64::try_from(rate).unwrap_or(u64::MAX).max(1)
    }

    fn quantize(&self, bytes: u32) -> u32 {
        let quantum = clamp((self.pacing_rate / 1000).min(64 * 1024)).max(2 * self.mss);
        let bytes = bytes.max(3 * quantum).max(self.min_pipe());
        if self.mode == Mode::Up {
            bytes.saturating_add(2 * self.mss)
        } else {
            bytes
        }
    }

    fn headroom(&self) -> u32 {
        let limit = self.inflight_longterm;
        if limit == u32::MAX {
            return limit;
        }
        limit
            .saturating_sub(percent(limit, 15).max(self.mss))
            .max(self.min_pipe())
    }

    fn probe_rtt_window(&self) -> u32 {
        self.bdp(50).min(self.probe_rtt_cwnd).max(self.min_pipe())
    }

    fn reset_short_term(&mut self) {
        self.bw_shortterm = u64::MAX;
        self.inflight_shortterm = u32::MAX;
    }

    fn reset_plateau(&mut self, rate: u64) {
        self.full_bw = rate;
        self.plateau_rounds = 0;
    }

    /// The model update on an ACK. Returns the delivered count that marks the flight
    /// application-limited while ProbeRTT holds the window down.
    pub fn on_ack(&mut self, flow: &Flow, window: &mut Window, rs: &RateSample) -> Option<u64> {
        self.on(window, |bbr| bbr.update(flow, rs))
    }

    fn update(&mut self, flow: &Flow, rs: &RateSample) -> Option<u64> {
        self.mss = flow.mss.max(1);
        self.sack = flow.sack;
        let was_recovery = self.recovery == CaState::Recovery;
        if flow.state == CaState::Open && self.recovery != CaState::Open {
            self.recovery = CaState::Open;
            self.cwnd = self.cwnd.max(self.prior_cwnd);
            self.bound_cwnd();
        }
        if rs.acked_sacked == 0 {
            return None;
        }
        let bw_before = self.bw();
        let expired = flow.now.saturating_sub(self.min_rtt_stamp) > MIN_RTT_WINDOW;
        let rtt = u64::try_from(rs.rtt)
            .ok()
            .or(flow.min_rtt.filter(|_| self.min_rtt == u64::MAX))
            .map(|rtt| rtt.max(1));
        let rate = self.delivery_rate(rs, rtt, expired);
        let delivered = u64::try_from(rs.delivered).unwrap_or(0);

        let round = rs.prior_delivered >= self.next_round;
        if round {
            self.next_round = flow.delivered;
            self.rounds_since_probe = self.rounds_since_probe.saturating_add(1);
        }
        if rate >= self.max_bw() || !rs.app_limited {
            self.max_bw[0] = self.max_bw[0].max(rate);
        }
        let loss_round = self.congestion_signals(flow, rs, rate, delivered);
        self.ack_aggregation(flow.now, rs.acked_sacked, round, bw_before);
        self.update_phase(flow, rs, rate, round, loss_round && was_recovery);
        let probing_rtt = self.update_min_rtt(flow, round, rtt, expired);
        self.idle_restart = false;
        if loss_round {
            self.bw_latest = rate;
            self.inflight_latest = clamp(delivered);
            self.loss_events = 0;
        }
        let rate = self.rate(self.mode.gains().0);
        if self.bw() != 0 && (self.filled || rate > self.pacing_rate) {
            self.pacing_rate = rate;
        }
        self.set_cwnd(flow, rs.acked_sacked);
        probing_rtt.then(|| (flow.delivered + u64::from(flow.inflight)).max(1))
    }

    /// Bytes per second; 0 for a sample shorter than the path's round trip, which measures ACK
    /// compression.
    fn delivery_rate(&self, rs: &RateSample, rtt: Option<u64>, expired: bool) -> u64 {
        let floor = match rtt {
            Some(rtt) if expired => rtt,
            Some(rtt) => rtt.min(self.min_rtt),
            None if self.min_rtt == u64::MAX => 0,
            None => self.min_rtt,
        };
        match (u64::try_from(rs.delivered), u64::try_from(rs.interval)) {
            (Ok(delivered), Ok(interval)) if interval > 0 && interval >= floor => {
                let rate = u128::from(delivered) * u128::from(SECOND) / u128::from(interval);
                u64::try_from(rate).unwrap_or(u64::MAX)
            }
            _ => 0,
        }
    }

    /// Lowers the short-term bounds once per round with losses. True when a loss round ended.
    fn congestion_signals(
        &mut self,
        flow: &Flow,
        rs: &RateSample,
        rate: u64,
        delivered: u64,
    ) -> bool {
        self.bw_latest = self.bw_latest.max(rate);
        self.inflight_latest = self.inflight_latest.max(clamp(delivered));
        if rs.prior_delivered < self.loss_round {
            return false;
        }
        self.loss_round = flow.delivered;
        let probing = matches!(self.mode, Mode::Startup | Mode::Refill | Mode::Up);
        if self.loss_events != 0 && !probing {
            let bw = if self.bw_shortterm == u64::MAX {
                self.max_bw()
            } else {
                self.bw_shortterm
            };
            let inflight = if self.inflight_shortterm == u32::MAX {
                self.cwnd
            } else {
                self.inflight_shortterm
            };
            self.bw_shortterm = self
                .bw_latest
                .max(u64::try_from(u128::from(bw) * 7 / 10).unwrap_or(u64::MAX));
            self.inflight_shortterm = self.inflight_latest.max(percent(inflight, 70));
        }
        true
    }

    fn ack_aggregation(&mut self, now: u64, acked: u32, round: bool, bw: u64) {
        let mut expected = volume(bw, now.saturating_sub(self.extra_stamp));
        if self.extra_delivered <= expected {
            self.extra_stamp = now;
            self.extra_delivered = 0;
            expected = 0;
        }
        self.extra_delivered = self.extra_delivered.saturating_add(u64::from(acked));
        let extra = clamp((self.extra_delivered - expected).min(u64::from(self.cwnd)));
        if round {
            if self.filled {
                self.extra_acked.rotate_right(1);
            } else {
                self.extra_acked[1] = self.extra_acked[0];
            }
            self.extra_acked[0] = 0;
        }
        self.extra_acked[0] = self.extra_acked[0].max(extra);
    }

    fn inflight_too_high(&self, lost: u32, tx_in_flight: u32) -> bool {
        lost > tx_in_flight / 50 || (lost != 0 && !self.sack)
    }

    fn update_phase(
        &mut self,
        flow: &Flow,
        rs: &RateSample,
        rate: u64,
        round: bool,
        recovery_round: bool,
    ) {
        if matches!(self.mode, Mode::Startup | Mode::Up) && round && !rs.app_limited && rate > 0 {
            if u128::from(rate) * 4 >= u128::from(self.full_bw) * 5 {
                self.reset_plateau(rate);
            } else {
                self.plateau_rounds = self.plateau_rounds.saturating_add(1);
            }
        }
        let safe = !self.inflight_too_high(rs.lost, rs.tx_in_flight);
        let full_loss_count = if self.sack {
            STARTUP_FULL_LOSS_COUNT
        } else {
            1
        };
        match self.mode {
            Mode::Startup => {
                if self.plateau_rounds >= 3 {
                    self.filled = true;
                } else if recovery_round && !safe && self.loss_events >= full_loss_count {
                    self.filled = true;
                    self.inflight_longterm = self.bdp(100).max(self.inflight_latest);
                }
                if self.filled {
                    self.mode = Mode::Drain;
                    self.drain_rounds = 0;
                }
            }
            Mode::Drain if round => self.drain_rounds += 1,
            _ => {}
        }
        if self.mode == Mode::Drain
            && (flow.inflight <= self.quantize(self.bdp(100)) || self.drain_rounds > 3)
        {
            self.start_down(flow.now, flow.delivered);
            return;
        }
        if !self.filled {
            return;
        }
        if self.stopping && round {
            let precautionary = self.precautionary;
            self.precautionary = false;
            self.stopping = false;
            self.check_probe_loss = false;
            if self.mode.probes_bandwidth() {
                if !rs.app_limited && self.max_bw[0] != 0 {
                    self.max_bw = [0, self.max_bw[0]];
                }
                if precautionary && !self.too_high {
                    self.start_refill(flow.delivered);
                    return;
                }
            }
        }
        if safe && !self.too_high && !self.precautionary {
            self.inflight_longterm = self.inflight_longterm.max(rs.tx_in_flight);
        }
        self.advance_probe(flow, rs, rate, round, safe);
    }

    fn advance_probe(&mut self, flow: &Flow, rs: &RateSample, rate: u64, round: bool, safe: bool) {
        match self.mode {
            // The feedback of a precautionary stop decides whether to probe again.
            Mode::Down if self.stopping && self.precautionary && !self.too_high => {}
            Mode::Down | Mode::Cruise => {
                // As often as a Reno flow of this window would lose a packet, at most 63 rounds.
                let reno_rounds = self.target_inflight().div_ceil(self.mss).clamp(1, 63);
                if flow.now > self.probe_at || self.rounds_since_probe >= reno_rounds {
                    self.start_refill(flow.delivered);
                } else if self.mode == Mode::Down
                    && flow.inflight <= self.headroom()
                    && flow.inflight <= self.quantize(self.bdp_at(self.max_bw(), 100))
                {
                    self.mode = Mode::Cruise;
                }
            }
            Mode::Refill if round => {
                self.mode = Mode::Up;
                self.next_round = flow.delivered;
                self.check_probe_loss = true;
                self.reset_plateau(rate);
                self.raise_slope();
            }
            Mode::Up => {
                let limited = flow.cwnd_limited
                    && self.inflight_longterm != u32::MAX
                    && self.cwnd >= self.inflight_longterm;
                if self.too_high && rs.prior_inflight >= self.inflight_longterm {
                    self.precautionary = true;
                } else if !self.too_high && limited {
                    if safe {
                        self.raise_inflight(rs.acked_sacked, round);
                    }
                    self.reset_plateau(rate);
                    return;
                } else if self.plateau_rounds < 3 {
                    return;
                }
                self.too_high = false;
                self.start_down(flow.now, flow.delivered);
            }
            _ => {}
        }
    }

    fn start_down(&mut self, now: u64, delivered: u64) {
        self.mode = Mode::Down;
        self.loss_events = 0;
        self.inflight_latest = 0;
        self.bw_latest = 0;
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        // The next probe comes 2 to 3 seconds away, or up to a round early on the round clock.
        self.rounds_since_probe = x & 1;
        self.probe_at = now + 2 * SECOND + ((u64::from(x >> 1) * SECOND) >> 31);
        self.stopping = true;
        self.next_round = delivered;
    }

    fn start_refill(&mut self, delivered: u64) {
        self.mode = Mode::Refill;
        self.reset_short_term();
        self.up_rounds = 0;
        self.up_acked = 0;
        self.precautionary = false;
        self.stopping = false;
        self.check_probe_loss = false;
        self.next_round = delivered;
    }

    fn raise_slope(&mut self) {
        self.up_per_segment = (self.cwnd >> self.up_rounds).max(self.mss);
        self.up_rounds = (self.up_rounds + 1).min(30);
    }

    fn raise_inflight(&mut self, acked: u32, round: bool) {
        self.up_acked = self.up_acked.saturating_add(acked);
        let segments = self.up_acked / self.up_per_segment;
        self.up_acked %= self.up_per_segment;
        self.inflight_longterm = self
            .inflight_longterm
            .saturating_add(segments.saturating_mul(self.mss));
        if round {
            self.raise_slope();
        }
    }

    /// Whether ProbeRTT is holding the window down after this ACK.
    fn update_min_rtt(
        &mut self,
        flow: &Flow,
        round: bool,
        rtt: Option<u64>,
        expired: bool,
    ) -> bool {
        if expired && self.mode != Mode::ProbeRtt {
            // A queue in the first sample of the new window must not raise the drain target.
            self.probe_rtt_cwnd = self.bdp(50);
        }
        if let Some(rtt) = rtt
            && (expired || rtt < self.min_rtt)
        {
            let first = self.min_rtt == u64::MAX;
            self.min_rtt = rtt;
            self.min_rtt_stamp = flow.now;
            if first && !self.filled {
                self.init_pacing_rate();
            }
        }
        if expired && !self.idle_restart && self.mode != Mode::ProbeRtt {
            self.save_cwnd();
            self.mode = Mode::ProbeRtt;
            self.precautionary = false;
            self.probe_rtt_done = None;
            self.stopping = self.filled;
            self.next_round = flow.delivered;
        }
        if self.mode != Mode::ProbeRtt {
            return false;
        }
        match self.probe_rtt_done {
            None if flow.inflight <= self.probe_rtt_window() => {
                self.probe_rtt_done = Some(flow.now + PROBE_RTT_TIME);
                self.probe_rtt_round = false;
                self.next_round = flow.delivered;
            }
            None => {}
            Some(done) => {
                self.probe_rtt_round |= round;
                if self.probe_rtt_round && flow.now > done {
                    self.exit_probe_rtt(flow);
                }
            }
        }
        true
    }

    fn exit_probe_rtt(&mut self, flow: &Flow) {
        self.min_rtt_stamp = flow.now;
        self.precautionary = false;
        self.check_probe_loss = false;
        self.cwnd = self.cwnd.max(self.prior_cwnd);
        self.reset_short_term();
        if self.filled {
            self.start_down(flow.now, flow.delivered);
            self.mode = Mode::Cruise;
        } else {
            self.stopping = false;
            self.mode = Mode::Startup;
        }
        self.bound_cwnd();
    }

    fn set_cwnd(&mut self, flow: &Flow, acked: u32) {
        let extra = self.extra_acked.iter().copied().max().unwrap_or(0);
        let max_inflight = self.quantize(self.bdp(self.mode.gains().1).saturating_add(extra));
        if self.filled {
            self.cwnd = self.cwnd.saturating_add(acked).min(max_inflight);
        } else if self.cwnd < max_inflight || flow.delivered < u64::from(self.initial()) {
            self.cwnd = self.cwnd.saturating_add(acked);
        }
        self.bound_cwnd();
    }

    fn bound_cwnd(&mut self) {
        let cap = match self.mode {
            Mode::Startup => u32::MAX,
            Mode::Cruise => self.headroom(),
            Mode::ProbeRtt => self.headroom().min(self.probe_rtt_window()),
            _ => self.inflight_longterm,
        };
        self.cwnd = self
            .cwnd
            .min(cap)
            .min(self.inflight_shortterm)
            .max(self.min_pipe());
    }

    fn save_cwnd(&mut self) {
        self.prior_cwnd = if self.recovery == CaState::Open && self.mode != Mode::ProbeRtt {
            self.cwnd
        } else {
            self.prior_cwnd.max(self.cwnd)
        };
    }

    /// The first send after the flight emptied.
    pub fn on_tx_start(&mut self, flow: &Flow, window: &mut Window) {
        if !flow.app_limited {
            return;
        }
        self.on(window, |bbr| {
            bbr.idle_restart = true;
            bbr.extra_stamp = flow.now;
            bbr.extra_delivered = 0;
            if bbr.mode.probes_bandwidth() && bbr.bw() != 0 {
                bbr.pacing_rate = bbr.rate(100);
            } else if bbr.mode == Mode::ProbeRtt
                && bbr.probe_rtt_done.is_some_and(|done| flow.now > done)
            {
                bbr.exit_probe_rtt(flow);
            }
        });
    }

    fn note_loss(&mut self, delivered: u64, segments: u32) {
        if self.loss_events == 0 {
            self.loss_round = delivered;
        }
        self.loss_events = self.loss_events.saturating_add(segments);
    }

    /// One transmission was declared lost, on an ACK or by a timer.
    pub fn on_segment_lost(&mut self, now: u64, delivered: u64, window: &mut Window, loss: &Lost) {
        self.on(window, |bbr| bbr.judge_loss(now, delivered, loss));
    }

    fn judge_loss(&mut self, now: u64, delivered: u64, loss: &Lost) {
        self.note_loss(delivered, loss.len.div_ceil(self.mss));
        if !self.check_probe_loss || !self.inflight_too_high(loss.lost, loss.tx_in_flight) {
            return;
        }
        self.too_high = true;
        self.check_probe_loss = false;
        if !loss.app_limited {
            // The flight at which losses crossed 2 %, inside this segment:
            // (lost_before + prefix) / (inflight_before + prefix) = 1 / 50.
            let inflight = loss.tx_in_flight.saturating_sub(loss.len);
            let lost = loss.lost.saturating_sub(loss.len);
            let prefix = inflight.saturating_sub(lost.saturating_mul(50)) / 49;
            self.inflight_longterm =
                (inflight + prefix.min(loss.len)).max(percent(self.target_inflight(), 70));
        }
        if self.mode == Mode::Up {
            self.start_down(now, delivered);
        }
    }

    /// Recovery begins, or a timeout starts the loss episode.
    pub fn on_loss(&mut self, window: &mut Window) {
        self.on(window, |bbr| {
            bbr.save_cwnd();
            bbr.recovery = CaState::Recovery;
        });
    }

    /// A tail-loss probe repaired a loss no segment was marked for.
    pub fn on_probe_loss(&mut self, delivered: u64) {
        self.note_loss(delivered, 1);
    }

    pub fn on_rto(&mut self) {
        self.recovery = CaState::Loss;
    }
}

#[cfg(test)]
#[path = "bbr3_tests.rs"]
mod tests;
