//! Congestion-control framework and clean-room OWD queue-delay rate controller
//! for Tsubasa v2 multipath transports.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::wire::{ReportField, SHORT_REPORT_HELD_OVERFLOW, ShortReportField};

/// Mask for the 56-bit per-(phase, path) packet number inside a 64-bit counter.
const COUNTER_NUMBER_MASK: u64 = (1u64 << 56) - 1;

/// Packets stay in flight until a report on them is back, which takes more than the round trip.
const REPORT_SLACK: Duration = Duration::from_millis(30);

/// Reports can take this long on a slow path, so send times are kept as long.
const MAX_SEND_RECORD_AGE: Duration = Duration::from_secs(10);

/// Loss above the known path loss that is worth a check.
const LOSS_SLACK: f64 = 0.05;
/// How long a loss check lasts at least, and how many packets make it meaningful.
const LOSS_CHECK_TIME: Duration = Duration::from_millis(100);
const LOSS_CHECK_PACKETS: u64 = 60;

/// Below this rate (bits per second), growing by a few percent per window takes minutes.
const SLOW_RATE: u64 = 1_000_000;

/// A rate measured over fewer packets says more about chance than about the path.
const MIN_WINDOW_PACKETS: u64 = 10;

/// Metadata recorded when a packet is transmitted on a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SentPacket {
    /// Full 64-bit wire packet counter (including phase and path bits).
    pub counter: u64,
    /// Wire packet size in bytes.
    pub bytes: usize,
    /// Local monotonic timestamp when the packet was sent.
    pub sent_at: Instant,
    /// True if the sender had no additional queued bytes when sending.
    pub app_limited: bool,
}

/// Normalized path feedback extracted from a full (`0x01`) or compact (`0x05`)
/// Tsubasa path report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathFeedback {
    /// Highest counter acknowledged by the peer on this path.
    pub counter: u64,
    /// Cumulative packets received by the peer on this path.
    pub packets_received: u64,
    /// Cumulative bytes received by the peer on this path.
    pub bytes_received: u64,
    /// Peer monotonic receive timestamp in microseconds.
    pub peer_received_at_us: u64,
    /// Time in microseconds the peer held the report before sending.
    pub peer_held_us: u32,
    /// Optional 128-bit `came` arrival bitmap anchored at `counter`.
    pub came: Option<[u64; 2]>,
}

impl PathFeedback {
    /// Convert a full wire [`ReportField`] into [`PathFeedback`].
    #[inline]
    pub const fn from_report(r: &ReportField) -> Self {
        Self {
            counter: r.counter,
            packets_received: r.packets,
            bytes_received: r.bytes,
            peer_received_at_us: r.received_at_us,
            peer_held_us: r.held_us,
            came: r.came,
        }
    }

    /// Reconstruct a full [`ReportField`] from a compact [`ShortReportField`]
    /// and return both the normalized [`PathFeedback`] and reconstructed report.
    #[inline]
    pub fn from_short_report(
        sr: &ShortReportField,
        last_sent_counter: u64,
        prev: Option<&ReportField>,
        now_us: u64,
    ) -> (Self, ReportField) {
        let full = sr.reconstruct(last_sent_counter, prev, now_us);
        (Self::from_report(&full), full)
    }

    /// True if `peer_held_us` saturated at the 24-bit overflow sentinel.
    #[inline]
    pub const fn is_held_overflow(&self) -> bool {
        self.peer_held_us >= SHORT_REPORT_HELD_OVERFLOW
    }
}

/// Operating phase of a rate-based congestion controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CcPhase {
    /// Exponentially probing available path capacity.
    Startup,
    /// Steady-state cruising near the estimated bottleneck bandwidth.
    Cruise,
    /// Backing off to drain standing bottleneck queue delay.
    Drain,
    /// Temporarily lowering inflight bytes to refresh the minimum RTT floor.
    ProbeRtt,
}

/// Snapshot of congestion-controller metrics exposed to path schedulers and FEC.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CcStats {
    pub phase: CcPhase,
    pub srtt: Duration,
    pub min_rtt: Duration,
    pub queue_delay: Duration,
    pub bandwidth_bps: u64,
    pub pacing_rate_bps: u64,
    pub cwnd_bytes: u64,
    pub inflight_bytes: u64,
    pub loss_rate: f64,
    pub delivered_bytes: u64,
    pub lost_bytes: u64,
}

/// Pluggable per-path congestion controller interface.
pub trait CongestionController: Send {
    /// Record transmission of a packet on this path.
    fn on_packet_sent(&mut self, pkt: SentPacket);

    /// Process a peer path report received at `now`.
    fn on_path_report(&mut self, feedback: &PathFeedback, now: Instant);

    /// Process an explicit packet loss event at `now`.
    fn on_loss_event(&mut self, lost_bytes: u64, now: Instant);

    /// Return `true` if `bytes` may be sent right now under both cwnd and pacer.
    fn can_send(&self, now: Instant, bytes: usize) -> bool;

    /// How many bytes may be sent right now under both cwnd and pacer.
    fn send_allowance(&self, now: Instant) -> u64 {
        if self.can_send(now, 0) {
            self.cwnd_bytes()
                .saturating_sub(self.stats().inflight_bytes)
        } else {
            0
        }
    }

    /// Evict stale unacknowledged packets from in-flight accounting if reports were lost.
    fn expire_inflight(&mut self, now: Instant) {
        let _ = now;
    }

    /// Return the earliest instant when the pacer will next allow sending, or
    /// `None` if sending is permitted immediately.
    fn next_send_time(&self, now: Instant) -> Option<Instant>;

    /// Current pacing rate in bits per second.
    fn pacing_rate_bps(&self) -> u64;

    /// Current congestion window in bytes.
    fn cwnd_bytes(&self) -> u64;

    /// Snapshot of current controller metrics.
    fn stats(&self) -> CcStats;
}

/// Two-bucket sliding-window minimum tracker over a fixed duration.
#[derive(Debug, Clone)]
pub struct DelayMin {
    window: Duration,
    half_window: Duration,
    current: Option<(i64, Instant)>,
    previous: Option<(i64, Instant)>,
}

impl DelayMin {
    /// Create a new two-bucket minimum filter spanning `window`.
    pub fn new(window: Duration) -> Self {
        let window = window.max(Duration::from_millis(2));
        let half_window = (window / 2).max(Duration::from_millis(1));
        Self {
            window,
            half_window,
            current: None,
            previous: None,
        }
    }

    /// Observe a new signed sample at `now` and return the current window minimum.
    pub fn observe(&mut self, sample: i64, now: Instant) -> i64 {
        match self.current {
            None => {
                self.current = Some((sample, now));
                self.previous = None;
            }
            Some((cur_val, cur_start)) => {
                let elapsed = now.saturating_duration_since(cur_start);
                if elapsed >= self.window {
                    self.previous = None;
                    self.current = Some((sample, now));
                } else if elapsed >= self.half_window {
                    self.previous = Some((cur_val, cur_start));
                    self.current = Some((sample, now));
                } else {
                    self.current = Some((cur_val.min(sample), cur_start));
                }
            }
        }
        self.min().unwrap_or(sample)
    }

    /// Current minimum across the active buckets.
    pub fn min(&self) -> Option<i64> {
        match (self.current, self.previous) {
            (Some((a, _)), Some((b, _))) => Some(a.min(b)),
            (Some((a, _)), None) | (None, Some((a, _))) => Some(a),
            (None, None) => None,
        }
    }

    /// Reset both buckets.
    pub fn reset(&mut self) {
        self.current = None;
        self.previous = None;
    }
}

/// Tracks RTT statistics, relative one-way delay (OWD), standing queue delay,
/// and EWMA loss rate for a single path.
#[derive(Debug, Clone)]
pub struct OwdEstimator {
    min_rtt_window: DelayMin,
    base_owd_window: DelayMin,
    /// Jitter delays single packets, a queue delays all of them.
    queue_window: DelayMin,
    srtt: Duration,
    rttvar: Duration,
    min_rtt: Duration,
    queue_delay: Duration,
    loss_rate: f64,
    /// Packets behind `loss_rate`, up to the number it averages over.
    loss_packets: u64,
    has_rtt_sample: bool,
    clock_origin: Option<Instant>,
}

impl OwdEstimator {
    /// Create a new estimator with the given baseline sliding window.
    pub fn new(window: Duration) -> Self {
        Self {
            min_rtt_window: DelayMin::new(window),
            base_owd_window: DelayMin::new(window),
            queue_window: DelayMin::new(Duration::from_millis(100)),
            srtt: Duration::from_millis(50),
            rttvar: Duration::from_millis(25),
            min_rtt: Duration::from_millis(50),
            queue_delay: Duration::ZERO,
            loss_rate: 0.0,
            loss_packets: 0,
            has_rtt_sample: false,
            clock_origin: None,
        }
    }

    /// Update RTT and relative OWD from a matched packet send/report pair.
    ///
    /// Returns `true` if `min_rtt` decreased or was initialized on this sample.
    pub fn on_sample(
        &mut self,
        sent_at: Instant,
        received_at: Instant,
        peer_received_at_us: u64,
        peer_held_us: u32,
    ) -> bool {
        let raw_rtt = received_at.saturating_duration_since(sent_at);
        let rtt = if peer_held_us < SHORT_REPORT_HELD_OVERFLOW {
            raw_rtt.saturating_sub(Duration::from_micros(u64::from(peer_held_us)))
        } else {
            raw_rtt
        }
        .max(Duration::from_micros(1));

        let prev_min_rtt = self.min_rtt;
        let first_sample = !self.has_rtt_sample;
        if first_sample {
            self.srtt = rtt;
            self.rttvar = rtt / 2;
            self.has_rtt_sample = true;
        } else {
            let diff = self.srtt.abs_diff(rtt);
            self.rttvar = self.rttvar.mul_f64(0.75) + diff.mul_f64(0.25);
            self.srtt = self.srtt.mul_f64(0.875) + rtt.mul_f64(0.125);
        }

        let rtt_us = rtt.as_micros().min(i64::MAX as u128) as i64;
        let min_rtt_us = self.min_rtt_window.observe(rtt_us, received_at).max(1) as u64;
        self.min_rtt = Duration::from_micros(min_rtt_us);

        let origin = *self.clock_origin.get_or_insert(sent_at);
        let local_sent_us = sent_at
            .saturating_duration_since(origin)
            .as_micros()
            .min(i64::MAX as u128) as i64;
        let rel_owd = (peer_received_at_us as i64).wrapping_sub(local_sent_us);
        let base_owd = self.base_owd_window.observe(rel_owd, received_at);
        let q_us = rel_owd.saturating_sub(base_owd).max(0);
        let q_us = self.queue_window.observe(q_us, received_at);
        self.queue_delay = Duration::from_micros(q_us as u64);

        first_sample || self.min_rtt < prev_min_rtt
    }

    /// Update the EWMA packet/byte loss rate from a `(lost, total)` observation.
    pub fn on_loss_sample(&mut self, lost: u64, total: u64) {
        if total == 0 {
            return;
        }
        let sample = (lost as f64 / total as f64).clamp(0.0, 1.0);
        // A report on a few packets says little about the path, but the first ones are all there is.
        self.loss_packets = (self.loss_packets + total).min(256);
        let weight = (total as f64 / self.loss_packets.max(32) as f64).min(0.5);
        self.loss_rate += weight * (sample - self.loss_rate);
    }

    #[inline]
    pub const fn srtt(&self) -> Duration {
        self.srtt
    }

    #[inline]
    pub const fn rttvar(&self) -> Duration {
        self.rttvar
    }

    #[inline]
    pub const fn min_rtt(&self) -> Duration {
        self.min_rtt
    }

    #[inline]
    pub const fn queue_delay(&self) -> Duration {
        self.queue_delay
    }

    #[inline]
    pub const fn loss_rate(&self) -> f64 {
        self.loss_rate
    }

    #[inline]
    pub const fn has_rtt_sample(&self) -> bool {
        self.has_rtt_sample
    }
}

/// Deadline/token pacer with configurable burst allowance in bytes.
#[derive(Debug, Clone)]
pub struct Pacer {
    burst_bytes: usize,
    budget_bytes: f64,
    last_update: Option<Instant>,
    next_deadline: Option<Instant>,
}

impl Pacer {
    /// Create a new pacer allowing up to `burst_bytes` (floored at 1,200 bytes)
    /// to be sent back-to-back before pacing deadlines apply.
    pub fn new(burst_bytes: usize) -> Self {
        let burst_bytes = burst_bytes.max(1_200);
        Self {
            burst_bytes,
            budget_bytes: burst_bytes as f64,
            last_update: None,
            next_deadline: None,
        }
    }

    /// Configured burst allowance in bytes.
    #[inline]
    pub const fn burst_bytes(&self) -> usize {
        self.burst_bytes
    }

    /// Charge `bytes` sent at `now` under `rate_bps` (bits per second).
    pub fn on_send(&mut self, bytes: usize, rate_bps: u64, now: Instant) {
        if rate_bps == 0 || bytes == 0 {
            return;
        }
        let bytes_per_sec = (rate_bps as f64) / 8.0;
        if let Some(prev) = self.last_update {
            let elapsed = now.saturating_duration_since(prev).as_secs_f64();
            self.budget_bytes =
                (self.budget_bytes + elapsed * bytes_per_sec).min(self.burst_at(bytes_per_sec));
        }
        self.last_update = Some(now);
        self.budget_bytes -= bytes as f64;

        if self.budget_bytes < 0.0 {
            let wait_secs = (-self.budget_bytes) / bytes_per_sec;
            self.next_deadline = Some(now + Duration::from_secs_f64(wait_secs));
        } else {
            self.next_deadline = None;
        }
    }

    /// Timers fire about once a millisecond, so a fast path needs more than the fixed burst.
    fn burst_at(&self, bytes_per_sec: f64) -> f64 {
        (self.burst_bytes as f64).max(bytes_per_sec * 0.002)
    }

    /// Bytes that may be sent back-to-back at `now` under `rate_bps`.
    pub fn allowance(&self, rate_bps: u64, now: Instant) -> u64 {
        let bytes_per_sec = (rate_bps as f64) / 8.0;
        let elapsed = self.last_update.map_or(0.0, |prev| {
            now.saturating_duration_since(prev).as_secs_f64()
        });
        (self.budget_bytes + elapsed * bytes_per_sec).clamp(0.0, self.burst_at(bytes_per_sec))
            as u64
    }

    /// Give up the saved burst, so that a slower rate shows at once.
    fn drop_burst(&mut self, now: Instant) {
        self.budget_bytes = self.budget_bytes.min(0.0);
        self.last_update = Some(now);
    }

    /// Return `true` if a packet of `bytes` may be sent at `now`.
    #[inline]
    pub fn can_send(&self, _bytes: usize, now: Instant) -> bool {
        match self.next_deadline {
            Some(deadline) => now >= deadline,
            None => true,
        }
    }

    /// Return the next pacing deadline if it lies strictly after `now`.
    #[inline]
    pub fn next_send_time(&self, now: Instant) -> Option<Instant> {
        self.next_deadline.filter(|&deadline| deadline > now)
    }
}

/// Configuration parameters for [`OwdRateController`].
#[derive(Debug, Clone, Copy)]
pub struct OwdRateConfig {
    pub initial_rate_bps: u64,
    pub min_rate_bps: u64,
    pub max_rate_bps: u64,
    pub min_cwnd_bytes: u64,
    pub initial_cwnd_bytes: u64,
    pub max_cwnd_bytes: u64,
    pub queue_delay_target: Duration,
    pub queue_delay_drain_threshold: Duration,
    pub delay_window: Duration,
    pub probe_rtt_interval: Duration,
    pub probe_rtt_duration: Duration,
    pub burst_bytes: usize,
    pub send_history_limit: usize,
}

impl Default for OwdRateConfig {
    fn default() -> Self {
        Self {
            initial_rate_bps: 22_000_000,
            min_rate_bps: 128_000,
            max_rate_bps: 2_000_000_000,
            min_cwnd_bytes: 16 * 1024,
            initial_cwnd_bytes: 350 * 1024,
            max_cwnd_bytes: 16 * 1024 * 1024,
            queue_delay_target: Duration::from_millis(10),
            queue_delay_drain_threshold: Duration::from_millis(30),
            delay_window: Duration::from_secs(10),
            probe_rtt_interval: Duration::from_secs(10),
            probe_rtt_duration: Duration::from_millis(200),
            burst_bytes: 16 * 1024,
            send_history_limit: 16 * 1024,
        }
    }
}

/// A short, slower stretch of sending. Loss that stays is the path's own; loss that goes away
/// came from sending too fast.
#[derive(Debug, Clone, Copy)]
struct LossCheck {
    started: Instant,
    rate_bps: u64,
    /// Loss rate before the check.
    loss: f64,
    /// Packet number of the last packet before the check.
    before: u64,
    /// Packet number of its last packet, once it is over.
    last: Option<u64>,
    /// Packet number and packets received of the first report on the check.
    first_report: Option<(u64, u64)>,
    /// The same of the latest report that covers only packets of the check.
    latest_report: Option<(u64, u64)>,
}

/// Clean-room OWD queue-delay and delivery-rate congestion controller.
#[derive(Debug, Clone)]
pub struct OwdRateController {
    config: OwdRateConfig,
    phase: CcPhase,
    owd: OwdEstimator,
    pacer: Pacer,
    bandwidth_bps: u64,
    pacing_rate_bps: u64,
    cwnd_bytes: u64,
    inflight_bytes: u64,
    delivered_bytes: u64,
    lost_bytes: u64,
    last_feedback_packets: Option<u64>,
    last_feedback_bytes: Option<u64>,
    last_feedback_counter: Option<u64>,
    last_feedback_time: Option<Instant>,
    last_feedback_peer_rx_us: Option<u64>,
    last_min_rtt_update: Option<Instant>,
    probe_rtt_start: Option<Instant>,
    /// The sender ran out of data in the current rate window.
    window_app_limited: bool,
    /// Startup: the path has delivered the rate we send at.
    rate_confirmed: bool,
    /// Startup: windows in a row that delivered no more than before.
    flat_windows: u32,
    /// Loss that sending slower does not avoid.
    path_loss: f64,
    path_loss_checked: bool,
    loss_check: Option<LossCheck>,
    last_loss_check: Option<Instant>,
    sent_ring: VecDeque<SentPacket>,
    /// How many packets at the front of `sent_ring` no longer count as in flight.
    expired_records: usize,
    last_sent: u64,
    /// Bytes of the packets reported on in the current rate window.
    window_sent_bytes: u64,
    window_sent_packets: u64,
    /// When the last packet of the previous rate window was sent.
    window_sent_from: Option<Instant>,
    sent_bps: Option<u64>,
    /// Delivery rate by sending rate of the last windows; 1 means the path took everything.
    delivered_shares: [f64; 3],
}

impl OwdRateController {
    /// Create a controller with explicit [`OwdRateConfig`].
    pub fn new(config: OwdRateConfig) -> Self {
        let initial_rate = config
            .initial_rate_bps
            .clamp(config.min_rate_bps, config.max_rate_bps);
        let initial_cwnd = config
            .initial_cwnd_bytes
            .clamp(config.min_cwnd_bytes, config.max_cwnd_bytes);
        Self {
            owd: OwdEstimator::new(config.delay_window),
            pacer: Pacer::new(config.burst_bytes),
            bandwidth_bps: initial_rate,
            pacing_rate_bps: initial_rate,
            cwnd_bytes: initial_cwnd,
            inflight_bytes: 0,
            delivered_bytes: 0,
            lost_bytes: 0,
            last_feedback_packets: None,
            last_feedback_bytes: None,
            last_feedback_counter: None,
            last_feedback_time: None,
            last_feedback_peer_rx_us: None,
            last_min_rtt_update: None,
            probe_rtt_start: None,
            window_app_limited: false,
            rate_confirmed: false,
            flat_windows: 0,
            path_loss: 0.0,
            path_loss_checked: false,
            loss_check: None,
            last_loss_check: None,
            expired_records: 0,
            last_sent: 0,
            window_sent_bytes: 0,
            window_sent_packets: 0,
            window_sent_from: None,
            sent_bps: None,
            delivered_shares: [0.0; 3],
            sent_ring: VecDeque::with_capacity(config.send_history_limit.min(256)),
            phase: CcPhase::Startup,
            config,
        }
    }

    /// Pacing gain that settles with a short queue, so that the bottleneck never runs dry.
    fn queue_gain(&self) -> f64 {
        let queue = self.owd.queue_delay().as_secs_f64();
        let target = self.config.queue_delay_target.as_secs_f64();
        if queue <= target && self.bandwidth_bps < SLOW_RATE {
            1.25
        } else if queue <= target {
            1.0 + 0.06 * (1.0 - queue / target)
        } else {
            1.0 - (3.0 * (queue - target)).min(0.20)
        }
    }

    fn update_rates(&mut self) {
        let (pacing_gain, cwnd_gain) = match self.phase {
            // Do not overshoot before the first rate has been confirmed.
            CcPhase::Startup if !self.rate_confirmed => (1.15, 2.0),
            CcPhase::Startup => (1.5, 2.5),
            CcPhase::Cruise => (self.queue_gain(), 1.5),
            CcPhase::Drain => (self.queue_gain().min(0.9), 1.5),
            CcPhase::ProbeRtt => (0.75, 0.50),
        };

        let mut raw_pacing = ((self.bandwidth_bps as f64) * pacing_gain).round() as u64;
        if let Some(check) = self.loss_check.filter(|check| check.last.is_none()) {
            raw_pacing = raw_pacing.min(check.rate_bps);
        }
        self.pacing_rate_bps = raw_pacing.clamp(self.config.min_rate_bps, self.config.max_rate_bps);

        let min_rtt_s = self.owd.min_rtt().as_secs_f64().max(0.001);
        let target_cwnd = (((self.bandwidth_bps as f64) / 8.0)
            * (min_rtt_s * cwnd_gain + REPORT_SLACK.as_secs_f64()))
        .round() as u64;
        self.cwnd_bytes = target_cwnd.clamp(self.config.min_cwnd_bytes, self.config.max_cwnd_bytes);
    }

    /// Whether the sender uses enough of the estimated rate to tell anything about the path.
    fn sends_enough(&self) -> bool {
        self.sent_bps
            .is_some_and(|sent| sent.saturating_mul(4) >= self.bandwidth_bps)
    }

    /// Learn how much of the loss is the path's own. Without this, a path that drops what it
    /// cannot carry looks like a path with random loss, which needs a faster sender.
    fn check_path_loss(&mut self, acked: u64, received: u64, now: Instant) {
        let loss = self.owd.loss_rate();
        let cruising = matches!(self.phase, CcPhase::Cruise | CcPhase::Drain);
        if self.loss_check.is_none() && (cruising || self.window_app_limited) && self.sends_enough()
        {
            let suspicious = loss > self.path_loss + LOSS_SLACK
                || (!self.path_loss_checked && loss > LOSS_SLACK);
            let queue = self.owd.queue_delay();
            // A short queue shows that the path takes what is sent.
            let steady = queue >= self.config.queue_delay_target / 2
                && queue < self.config.queue_delay_drain_threshold;
            let pause = if suspicious {
                Duration::from_secs(1)
            } else {
                Duration::from_secs(2)
            };
            if (suspicious || (self.path_loss > LOSS_SLACK && !steady))
                && self.last_loss_check.is_none_or(|last| {
                    now.saturating_duration_since(last) >= pause.max(self.owd.srtt() * 4)
                })
            {
                let rate = self.sent_bps.unwrap_or(u64::MAX).min(self.bandwidth_bps);
                self.loss_check = Some(LossCheck {
                    started: now,
                    rate_bps: rate / 4 * 3,
                    loss,
                    before: self.last_sent,
                    last: None,
                    first_report: None,
                    latest_report: None,
                });
                self.pacer.drop_burst(now);
            }
        }
        let Some(check) = &mut self.loss_check else {
            return;
        };
        let age = now.saturating_duration_since(check.started);
        if check.last.is_none()
            && age >= LOSS_CHECK_TIME
            && (self.last_sent.saturating_sub(check.before) >= LOSS_CHECK_PACKETS
                || age >= Duration::from_secs(1))
        {
            check.last = Some(self.last_sent);
        }
        if check.first_report.is_none() {
            if acked > check.before {
                check.first_report = Some((acked, received));
                check.loss = loss; // Only now it covers everything sent before the check.
            }
        } else if check.last.is_none_or(|last| acked <= last) {
            check.latest_report = Some((acked, received));
        }
        if check.last.is_some_and(|last| acked >= last) {
            let (acked, received) = check.latest_report.unwrap_or((acked, received));
            if let Some((first, before)) = check.first_report
                && acked > first
            {
                let arrived = received.saturating_sub(before) as f64 / (acked - first) as f64;
                let mut found = (1.0 - arrived).clamp(0.0, 1.0);
                if self.owd.queue_delay() >= self.config.queue_delay_drain_threshold
                    && 1.0 - found > (1.0 - check.loss) * 1.1
                {
                    // Sending slower helped, but even the check was too fast.
                    found = found.min(self.path_loss);
                }
                self.path_loss = found;
                self.path_loss_checked = true;
            }
            self.loss_check = None;
            self.last_loss_check = Some(now);
        }
    }

    /// Remove the oldest send record.
    fn pop_record(&mut self) -> Option<SentPacket> {
        let pkt = self.sent_ring.pop_front()?;
        if self.expired_records > 0 {
            self.expired_records -= 1;
        } else {
            self.inflight_bytes = self.inflight_bytes.saturating_sub(pkt.bytes as u64);
        }
        Some(pkt)
    }

    /// Take the delivery rate of one window, as sent on the wire, into the estimate.
    fn on_rate_sample(&mut self, wire_bps: u64) {
        let rate = self.bandwidth_bps as f64;
        let sample = wire_bps as f64;
        // One window says little when packets arrive in bursts.
        let all_arrived = self.delivered_shares.iter().any(|&share| share >= 0.9);
        // Chance and one short check can differ by more than 10%, so an overload below 15% stays.
        let overloaded = !all_arrived
            && self.sends_enough()
            && (self.owd.queue_delay() >= self.config.queue_delay_drain_threshold
                || (self.path_loss_checked
                    && self.owd.loss_rate() > self.path_loss + 3.0 * LOSS_SLACK));
        if self.window_app_limited && !overloaded {
            // The path can do at least this; how much more is not known.
            self.bandwidth_bps = self.bandwidth_bps.max(wire_bps);
            return;
        }
        if self.phase == CcPhase::Startup {
            self.rate_confirmed = sample >= rate * 0.85;
            self.flat_windows = if sample < rate * 1.15 {
                self.flat_windows + 1
            } else {
                0
            };
            if self.rate_confirmed {
                self.bandwidth_bps = self.bandwidth_bps.max(wire_bps);
                return;
            }
        }
        if sample < rate && all_arrived {
            // The path delivered what was sent; that it was little is the sender's choice.
            return;
        }
        let weight = if sample >= rate { 0.5 } else { 0.25 };
        self.bandwidth_bps = (rate + weight * (sample - rate)).round() as u64;
    }
}

impl Default for OwdRateController {
    fn default() -> Self {
        Self::new(OwdRateConfig::default())
    }
}

impl CongestionController for OwdRateController {
    fn expire_inflight(&mut self, now: Instant) {
        let max_age = self
            .owd
            .srtt()
            .saturating_mul(3)
            .max(Duration::from_millis(350));
        while let Some(pkt) = self.sent_ring.get(self.expired_records)
            && now.saturating_duration_since(pkt.sent_at) >= max_age
        {
            self.inflight_bytes = self.inflight_bytes.saturating_sub(pkt.bytes as u64);
            self.expired_records += 1;
        }
        while self.sent_ring.front().is_some_and(|pkt| {
            now.saturating_duration_since(pkt.sent_at) >= MAX_SEND_RECORD_AGE.max(max_age)
        }) {
            self.pop_record();
        }
    }

    fn on_packet_sent(&mut self, mut pkt: SentPacket) {
        self.expire_inflight(pkt.sent_at);
        // The window that covers this packet also covers the pause before it.
        pkt.app_limited |= self.inflight_bytes == 0;
        let limit = self.config.send_history_limit.max(1);
        if self.sent_ring.len() >= limit {
            self.pop_record();
        }
        self.last_sent = pkt.counter & COUNTER_NUMBER_MASK;
        self.inflight_bytes = self.inflight_bytes.saturating_add(pkt.bytes as u64);
        self.sent_ring.push_back(pkt);
        self.pacer
            .on_send(pkt.bytes, self.pacing_rate_bps, pkt.sent_at);
    }

    fn on_path_report(&mut self, feedback: &PathFeedback, now: Instant) {
        self.expire_inflight(now);
        let ack_num = feedback.counter & COUNTER_NUMBER_MASK;
        if ack_num > self.last_sent {
            return; // A report on a packet that was never sent.
        }
        let mut matched_pkt: Option<SentPacket> = None;

        while let Some(front) = self.sent_ring.front()
            && front.counter & COUNTER_NUMBER_MASK <= ack_num
            && let Some(pkt) = self.pop_record()
        {
            self.window_app_limited |= pkt.app_limited;
            self.window_sent_bytes += pkt.bytes as u64;
            self.window_sent_packets += 1;
            if pkt.counter & COUNTER_NUMBER_MASK == ack_num {
                matched_pkt = Some(pkt);
            }
        }

        if let Some(pkt) = matched_pkt {
            let min_updated = self.owd.on_sample(
                pkt.sent_at,
                now,
                feedback.peer_received_at_us,
                feedback.peer_held_us,
            );
            if min_updated {
                self.last_min_rtt_update = Some(now);
            }
        }

        if let (Some(prev_counter), Some(prev_pkts)) =
            (self.last_feedback_counter, self.last_feedback_packets)
        {
            let prev_num = prev_counter & COUNTER_NUMBER_MASK;
            let delta_sent = ack_num.saturating_sub(prev_num);
            let delta_rx = feedback.packets_received.saturating_sub(prev_pkts);
            if delta_sent > 0 {
                let lost_pkts = delta_sent.saturating_sub(delta_rx);
                self.owd.on_loss_sample(lost_pkts, delta_sent);
            }
        }

        let q_delay = self.owd.queue_delay();
        self.check_path_loss(ack_num, feedback.packets_received, now);

        if let (Some(prev_bytes), Some(prev_time), Some(prev_peer_us)) = (
            self.last_feedback_bytes,
            self.last_feedback_time,
            self.last_feedback_peer_rx_us,
        ) {
            let local_dt = now.saturating_duration_since(prev_time);
            let peer_dt =
                Duration::from_micros(feedback.peer_received_at_us.saturating_sub(prev_peer_us));
            let effective_dt = local_dt.max(peer_dt);
            let rate_window = self
                .owd
                .srtt()
                .clamp(Duration::from_millis(50), Duration::from_millis(150));
            if effective_dt >= rate_window
                && (self.window_sent_packets >= MIN_WINDOW_PACKETS
                    || effective_dt >= Duration::from_secs(1))
            {
                let delta_bytes = feedback.bytes_received.saturating_sub(prev_bytes);
                let sent_at = matched_pkt.map(|pkt| pkt.sent_at);
                let sent_bps = (self.window_sent_from.zip(sent_at))
                    .and_then(|(from, to)| to.checked_duration_since(from))
                    .filter(|span| !span.is_zero())
                    .map(|span| (self.window_sent_bytes as f64 * 8.0 / span.as_secs_f64()) as u64);
                // Without a sending rate to compare with, a report could claim any speed.
                if let Some(sent_bps) = sent_bps
                    && delta_bytes > 0
                {
                    self.delivered_bytes = self.delivered_bytes.saturating_add(delta_bytes);
                    let sample_bps =
                        ((delta_bytes as f64) * 8.0 / effective_dt.as_secs_f64()).round() as u64;
                    // Startup is too short for a check, and cruising starts with one.
                    self.path_loss = if self.phase == CcPhase::Startup && !self.window_app_limited {
                        self.owd.loss_rate()
                    } else {
                        // Chance alone moves the measured loss by a few percent.
                        self.path_loss.min(self.owd.loss_rate() + LOSS_SLACK)
                    };
                    // Random loss needs a faster sender, loss from a full queue does not.
                    let loss = self.path_loss.min(self.owd.loss_rate()).clamp(0.0, 0.35);
                    // Nothing arrives faster than it was sent, except after a delay.
                    let wire_bps =
                        (((sample_bps as f64) / (1.0 - loss)).round() as u64).min(sent_bps);
                    self.delivered_shares.rotate_left(1);
                    self.delivered_shares[2] = wire_bps as f64 / sent_bps.max(1) as f64;
                    self.sent_bps = Some(sent_bps);
                    self.on_rate_sample(
                        wire_bps.clamp(self.config.min_rate_bps, self.config.max_rate_bps),
                    );
                }
                self.window_app_limited = false;
                if sent_at.is_some() {
                    self.window_sent_bytes = 0;
                    self.window_sent_packets = 0;
                    self.window_sent_from = sent_at;
                }
                self.last_feedback_bytes = Some(feedback.bytes_received);
                self.last_feedback_time = Some(now);
                self.last_feedback_peer_rx_us = Some(feedback.peer_received_at_us);
            }
        } else {
            if feedback.bytes_received > 0 {
                self.delivered_bytes = self.delivered_bytes.saturating_add(feedback.bytes_received);
            }
            self.window_sent_bytes = 0;
            self.window_sent_packets = 0;
            self.window_sent_from = matched_pkt.map(|pkt| pkt.sent_at);
            self.last_feedback_bytes = Some(feedback.bytes_received);
            self.last_feedback_time = Some(now);
            self.last_feedback_peer_rx_us = Some(feedback.peer_received_at_us);
        }

        self.last_feedback_packets = Some(feedback.packets_received);
        self.last_feedback_counter = Some(feedback.counter);
        match self.phase {
            CcPhase::ProbeRtt => {
                if let Some(start) = self.probe_rtt_start
                    && now.saturating_duration_since(start) >= self.config.probe_rtt_duration
                {
                    self.probe_rtt_start = None;
                    self.last_min_rtt_update = Some(now);
                    self.phase = CcPhase::Cruise;
                }
            }
            CcPhase::Startup => {
                if q_delay >= self.config.queue_delay_drain_threshold {
                    self.phase = CcPhase::Drain;
                } else if self.flat_windows >= 3
                    || (q_delay > self.config.queue_delay_target && !self.window_app_limited)
                {
                    self.phase = CcPhase::Cruise;
                }
            }
            CcPhase::Cruise => {
                if q_delay >= self.config.queue_delay_drain_threshold {
                    self.phase = CcPhase::Drain;
                } else if let Some(last_min) = self.last_min_rtt_update
                    && now.saturating_duration_since(last_min) >= self.config.probe_rtt_interval
                {
                    self.phase = CcPhase::ProbeRtt;
                    self.probe_rtt_start = Some(now);
                }
            }
            CcPhase::Drain => {
                if q_delay <= self.config.queue_delay_target {
                    self.phase = CcPhase::Cruise;
                }
            }
        }

        self.update_rates();
    }

    fn on_loss_event(&mut self, lost_bytes: u64, _now: Instant) {
        self.lost_bytes = self.lost_bytes.saturating_add(lost_bytes);
        self.inflight_bytes = self.inflight_bytes.saturating_sub(lost_bytes);
        let denom = lost_bytes
            .saturating_add(self.inflight_bytes)
            .max(lost_bytes)
            .max(1);
        self.owd.on_loss_sample(lost_bytes, denom);

        self.cwnd_bytes = (((self.cwnd_bytes as f64) * 0.7).round() as u64)
            .clamp(self.config.min_cwnd_bytes, self.config.max_cwnd_bytes);
        self.bandwidth_bps = (((self.bandwidth_bps as f64) * 0.8).round() as u64)
            .clamp(self.config.min_rate_bps, self.config.max_rate_bps);
        self.pacing_rate_bps = (((self.pacing_rate_bps as f64) * 0.8).round() as u64)
            .clamp(self.config.min_rate_bps, self.config.max_rate_bps);
        if self.phase == CcPhase::Startup {
            self.phase = CcPhase::Drain;
        }
    }

    fn can_send(&self, now: Instant, bytes: usize) -> bool {
        self.inflight_bytes.saturating_add(bytes as u64) <= self.cwnd_bytes
            && self.pacer.can_send(bytes, now)
    }

    fn send_allowance(&self, now: Instant) -> u64 {
        if !self.pacer.can_send(0, now) {
            return 0;
        }
        self.cwnd_bytes
            .saturating_sub(self.inflight_bytes)
            .min(self.pacer.allowance(self.pacing_rate_bps, now))
    }

    fn next_send_time(&self, now: Instant) -> Option<Instant> {
        self.pacer.next_send_time(now)
    }

    fn pacing_rate_bps(&self) -> u64 {
        self.pacing_rate_bps
    }

    fn cwnd_bytes(&self) -> u64 {
        self.cwnd_bytes
    }

    fn stats(&self) -> CcStats {
        CcStats {
            phase: self.phase,
            srtt: self.owd.srtt(),
            min_rtt: self.owd.min_rtt(),
            queue_delay: self.owd.queue_delay(),
            bandwidth_bps: self.bandwidth_bps,
            pacing_rate_bps: self.pacing_rate_bps,
            cwnd_bytes: self.cwnd_bytes,
            inflight_bytes: self.inflight_bytes,
            loss_rate: self.owd.loss_rate(),
            delivered_bytes: self.delivered_bytes,
            lost_bytes: self.lost_bytes,
        }
    }
}

#[cfg(test)]
mod link_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use honk_proto_tsubasa::crypto::pack_counter;

    #[test]
    fn startup_ramps_up_on_clean_delivery_feedback() {
        let mut cc = OwdRateController::default();
        let t0 = Instant::now();
        let initial_bw = cc.stats().bandwidth_bps;

        // 60 packets in 15 ms, all delivered without a queue: 40 Mbit/s and more.
        for round in 0..6u64 {
            let sent_at = t0 + Duration::from_millis(round * 15);
            for n in 1..=60 {
                cc.on_packet_sent(SentPacket {
                    counter: round * 60 + n,
                    bytes: 1200,
                    sent_at,
                    app_limited: false,
                });
            }
            cc.on_path_report(
                &PathFeedback {
                    counter: round * 60 + 60,
                    packets_received: round * 60 + 60,
                    bytes_received: (round * 60 + 60) * 1200,
                    peer_received_at_us: 100_000 + round * 15_000,
                    peer_held_us: 500,
                    came: None,
                },
                sent_at + Duration::from_millis(20),
            );
        }

        let stats = cc.stats();
        assert_eq!(stats.phase, CcPhase::Startup);
        assert!(stats.bandwidth_bps > initial_bw);
        assert!(stats.pacing_rate_bps > stats.bandwidth_bps);
        assert_eq!(stats.inflight_bytes, 0);
    }

    /// A sender on a path that delivers at most `link_bps`, fed for `rounds` of 100 ms.
    fn run_path(cc: &mut OwdRateController, link_bps: u64, rounds: u64, app_limited: bool) {
        let t0 = Instant::now();
        let (mut counter, mut received) = (cc.last_feedback_counter.unwrap_or(0), 0u64);
        let mut bytes = cc.last_feedback_bytes.unwrap_or(0);
        for round in 0..rounds {
            let sent_at = t0 + Duration::from_millis(round * 100);
            let offered = if app_limited {
                1_000_000
            } else {
                cc.pacing_rate_bps
            };
            for _ in 0..offered / 10 / 8 / 1000 {
                counter += 1;
                cc.on_packet_sent(SentPacket {
                    counter,
                    bytes: 1000,
                    sent_at,
                    app_limited,
                });
            }
            received += offered / 10 / 8 / 1000;
            bytes += offered.min(link_bps) / 10 / 8;
            cc.on_path_report(
                &PathFeedback {
                    counter: counter - 1,
                    packets_received: received,
                    bytes_received: bytes,
                    peer_received_at_us: 1_000_000 + round * 100_000,
                    peer_held_us: 0,
                    came: None,
                },
                sent_at + Duration::from_millis(100),
            );
        }
    }

    #[test]
    fn small_requests_do_not_lower_the_rate() {
        let mut cc = OwdRateController::default();
        let before = cc.stats().bandwidth_bps;
        run_path(&mut cc, 100_000_000, 20, true);
        assert_eq!(cc.stats().bandwidth_bps, before);
    }

    #[test]
    fn a_path_slower_than_the_start_rate_lowers_it() {
        let mut cc = OwdRateController::default();
        run_path(&mut cc, 8_000_000, 20, false);
        let rate = cc.stats().bandwidth_bps;
        assert!((7_000_000..11_000_000).contains(&rate), "{rate}");
    }

    #[test]
    fn a_fast_path_is_found_within_a_few_round_trips() {
        let mut cc = OwdRateController::default();
        run_path(&mut cc, 200_000_000, 10, false);
        assert!(cc.stats().bandwidth_bps > 150_000_000);
    }

    #[test]
    fn queue_delay_spike_triggers_drain_backoff() {
        let mut cc = OwdRateController::default();
        let t0 = Instant::now();

        // Baseline sample establishes base relative OWD.
        cc.on_packet_sent(SentPacket {
            counter: 1,
            bytes: 1200,
            sent_at: t0,
            app_limited: false,
        });
        cc.on_path_report(
            &PathFeedback {
                counter: 1,
                packets_received: 1,
                bytes_received: 1200,
                peer_received_at_us: 1_000_000,
                peer_held_us: 200,
                came: None,
            },
            t0 + Duration::from_millis(20),
        );

        // Next sample arrives 80 ms late in peer OWD -> queue delay >= 50 ms -> Drain.
        let t1 = t0 + Duration::from_millis(30);
        cc.on_packet_sent(SentPacket {
            counter: 2,
            bytes: 1200,
            sent_at: t1,
            app_limited: false,
        });
        cc.on_path_report(
            &PathFeedback {
                counter: 2,
                packets_received: 2,
                bytes_received: 2400,
                peer_received_at_us: 1_110_000, // +110ms peer vs +30ms local => +80ms queue delay
                peer_held_us: 200,
                came: None,
            },
            t1 + Duration::from_millis(100),
        );

        let stats = cc.stats();
        assert_eq!(stats.phase, CcPhase::Drain);
        assert!(stats.queue_delay >= Duration::from_millis(50));
        assert!(stats.pacing_rate_bps < stats.bandwidth_bps);
    }

    #[test]
    fn loss_event_updates_ewma_and_reduces_cwnd() {
        let mut cc = OwdRateController::default();
        let t0 = Instant::now();
        cc.on_packet_sent(SentPacket {
            counter: 1,
            bytes: 4800,
            sent_at: t0,
            app_limited: false,
        });
        let before_cwnd = cc.cwnd_bytes();
        let before_rate = cc.pacing_rate_bps();

        cc.on_loss_event(2400, t0 + Duration::from_millis(10));

        let stats = cc.stats();
        assert!(stats.loss_rate > 0.0);
        assert!(stats.cwnd_bytes < before_cwnd);
        assert!(stats.pacing_rate_bps < before_rate);
        assert_eq!(stats.lost_bytes, 2400);
        assert_eq!(stats.phase, CcPhase::Drain);
    }

    #[test]
    fn the_loss_rate_is_known_early_and_then_steady() {
        let mut owd = OwdEstimator::new(Duration::from_secs(10));
        for _ in 0..10 {
            owd.on_loss_sample(2, 10);
        }
        assert!(
            (0.17..0.21).contains(&owd.loss_rate()),
            "{}",
            owd.loss_rate()
        );
        for _ in 0..50 {
            owd.on_loss_sample(2, 10);
        }
        owd.on_loss_sample(0, 10);
        assert!(owd.loss_rate() > 0.18, "{}", owd.loss_rate());
    }

    #[test]
    fn pacer_enforces_deadline_spacing_after_burst() {
        let mut pacer = Pacer::new(2400);
        let t0 = Instant::now();
        // 8 Mbps = 1,000,000 bytes/sec = 1 byte/us.
        let rate_bps = 8_000_000;

        assert!(pacer.can_send(1200, t0));
        pacer.on_send(2400, rate_bps, t0);
        assert!(pacer.can_send(1200, t0));
        assert!(pacer.next_send_time(t0).is_none());

        // Sending another 1200 bytes exceeds burst -> 1200 us deadline.
        pacer.on_send(1200, rate_bps, t0);
        assert!(!pacer.can_send(1200, t0));
        let deadline = pacer.next_send_time(t0).expect("deadline must be set");
        assert!(deadline >= t0 + Duration::from_micros(1100));
        assert!(pacer.can_send(1200, deadline));
        assert!(pacer.next_send_time(deadline).is_none());
    }

    #[test]
    fn pacer_allowance_is_what_may_go_out_back_to_back() {
        let mut pacer = Pacer::new(2400);
        let t0 = Instant::now();
        let rate_bps = 8_000_000; // 1 byte/us
        assert_eq!(pacer.allowance(rate_bps, t0), 2400);
        pacer.on_send(2400, rate_bps, t0);
        assert_eq!(pacer.allowance(rate_bps, t0), 0);
        assert_eq!(
            pacer.allowance(rate_bps, t0 + Duration::from_micros(1200)),
            1200
        );
        assert_eq!(
            pacer.allowance(rate_bps, t0 + Duration::from_secs(1)),
            2400,
            "idle time does not add up"
        );
    }

    #[test]
    fn short_report_feedback_conversion_reconstructs_full_fields() {
        let c1 = pack_counter(false, 2, 100).unwrap();
        let prev = ReportField {
            path: 2,
            counter: c1,
            packets: 98,
            bytes: 120_000,
            received_at_us: 5_000_000,
            held_us: 400,
            came: None,
        };
        let c2 = pack_counter(false, 2, 150).unwrap();
        let expected = ReportField {
            path: 2,
            counter: c2,
            packets: 147,
            bytes: 180_000,
            received_at_us: 5_025_000,
            held_us: 300,
            came: Some([0xFFFF, 0x00FF]),
        };
        let short = ShortReportField::from_report(&expected);
        let (fb, reconstructed) = PathFeedback::from_short_report(
            &short,
            pack_counter(false, 2, 160).unwrap(),
            Some(&prev),
            5_030_000,
        );
        assert_eq!(reconstructed, expected);
        assert_eq!(fb.counter, expected.counter);
        assert_eq!(fb.packets_received, expected.packets);
        assert_eq!(fb.bytes_received, expected.bytes);
        assert_eq!(fb.peer_received_at_us, expected.received_at_us);
        assert_eq!(fb.peer_held_us, expected.held_us);
        assert_eq!(fb.came, expected.came);
        assert!(!fb.is_held_overflow());
    }

    #[test]
    fn random_loss_with_flat_owd_does_not_decay_bandwidth() {
        let mut cc = OwdRateController::default();
        let t0 = Instant::now();
        cc.phase = CcPhase::Cruise;

        // Baseline sample establishes zero queue delay at 50 Mbps wire rate.
        cc.on_packet_sent(SentPacket {
            counter: 1,
            bytes: 1200,
            sent_at: t0,
            app_limited: false,
        });
        cc.on_path_report(
            &PathFeedback {
                counter: 1,
                packets_received: 1,
                bytes_received: 1200,
                peer_received_at_us: 1_000_000,
                peer_held_us: 200,
                came: None,
            },
            t0 + Duration::from_millis(60),
        );

        let mut sent_pkts = 1u64;
        let mut rx_pkts = 1u64;
        let mut rx_bytes = 1200u64;
        for step in 1..=15u64 {
            let now = t0 + Duration::from_millis(60 + step * 50);
            // Send 100 packets (120 KB) per 50ms -> 19.2 Mbps wire, 30% random loss (70 delivered).
            for _ in 0..100 {
                sent_pkts += 1;
                cc.on_packet_sent(SentPacket {
                    counter: sent_pkts,
                    bytes: 1200,
                    sent_at: now - Duration::from_millis(60),
                    app_limited: false,
                });
            }
            rx_pkts += 70;
            rx_bytes += 70 * 1200;
            cc.on_path_report(
                &PathFeedback {
                    counter: sent_pkts - 10,
                    packets_received: rx_pkts,
                    bytes_received: rx_bytes,
                    peer_received_at_us: 1_000_000 + step * 50_000,
                    peer_held_us: 200,
                    came: None,
                },
                now,
            );
        }

        let stats = cc.stats();
        assert_eq!(stats.phase, CcPhase::Cruise);
        assert!(
            stats.bandwidth_bps >= 12_000_000,
            "delivered bandwidth decayed under random loss with flat OWD: {}",
            stats.bandwidth_bps
        );
        assert!(
            stats.pacing_rate_bps >= 16_000_000 && stats.pacing_rate_bps > stats.bandwidth_bps,
            "expected compensated Cruise pacing above delivered rate: pacing={} bw={}",
            stats.pacing_rate_bps,
            stats.bandwidth_bps
        );
    }

    #[test]
    fn expire_inflight_unblocks_can_send_when_report_lost() {
        let mut cc = OwdRateController::default();
        let t0 = Instant::now();
        let cwnd = cc.cwnd_bytes();
        let mut counter = 0u64;
        while cc.stats().inflight_bytes < cwnd {
            counter += 1;
            cc.on_packet_sent(SentPacket {
                counter,
                bytes: 1200,
                sent_at: t0,
                app_limited: false,
            });
        }
        assert!(!cc.can_send(t0 + Duration::from_millis(100), 1200));

        // After >= 350ms without a report, expire_inflight drains stale entries and unblocks TX.
        let t_later = t0 + Duration::from_millis(400);
        cc.expire_inflight(t_later);
        assert_eq!(cc.stats().inflight_bytes, 0);
        assert!(cc.can_send(t_later, 1200));
    }

    #[test]
    fn back_to_back_microsecond_reports_do_not_spike_bandwidth() {
        let mut cc = OwdRateController::default();
        let t0 = Instant::now();
        let initial_bw = cc.stats().bandwidth_bps;

        cc.on_packet_sent(SentPacket {
            counter: 1,
            bytes: 1200,
            sent_at: t0,
            app_limited: false,
        });
        cc.on_path_report(
            &PathFeedback {
                counter: 1,
                packets_received: 1,
                bytes_received: 1200,
                peer_received_at_us: 1_000_000,
                peer_held_us: 100,
                came: None,
            },
            t0 + Duration::from_millis(60),
        );
        let bw_after_first = cc.stats().bandwidth_bps;

        for counter in 2..=20 {
            cc.on_packet_sent(SentPacket {
                counter,
                bytes: 1200,
                sent_at: t0,
                app_limited: false,
            });
        }
        // Second report arrives 10 microseconds later with +24 KB: must NOT divide by 10us.
        cc.on_path_report(
            &PathFeedback {
                counter: 20,
                packets_received: 20,
                bytes_received: 25_200,
                peer_received_at_us: 1_000_010,
                peer_held_us: 100,
                came: None,
            },
            t0 + Duration::from_millis(60) + Duration::from_micros(10),
        );
        assert_eq!(
            cc.stats().bandwidth_bps,
            bw_after_first,
            "microsecond-spaced reports must not spike bandwidth (initial={initial_bw})"
        );
    }
}
