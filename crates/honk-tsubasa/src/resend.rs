//! When an unacknowledged packet is sent again.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MIN_RTO: Duration = Duration::from_millis(120);
/// The shortest wait once a round trip is known.
const MIN_MEASURED_RTO: Duration = Duration::from_millis(250);
const MAX_RTO: Duration = Duration::from_secs(4);
const MAX_USUAL_RTO: Duration = Duration::from_secs(2);
const MAX_BACKOFF: u32 = 3;
/// Many more packets than an ordinary round trip holds. Beyond it, some are not timed.
const MAX_TIMED: usize = 8192;

#[derive(Default)]
pub(crate) struct ResendTimer {
    /// Packets no report covers yet, and when they were sent. They stay after a resend, or a round
    /// trip above the wait would never be measured and every packet would be resent forever.
    sent: VecDeque<(u64, Instant)>,
    /// The newest packet at the last measurement. One measurement per round trip is enough.
    measured_at: u64,
    /// The last measurement was far longer than usual and has not been used.
    unusual: bool,
    /// Smoothed round trip and its variation.
    rtt: Option<(Duration, Duration)>,
    /// How often the wait is doubled.
    backoff: u32,
    /// The highest packet the peer has reported.
    largest: u64,
    /// When a round of packets last expired or a new one was reported. The loss of a packet sent
    /// before that does not mean that nothing gets through now.
    quiet_since: Option<Instant>,
}

impl ResendTimer {
    /// Start from the path's own round trip until one is measured here.
    pub(crate) fn seed_rtt(&mut self, rtt: Duration) {
        self.rtt.get_or_insert((rtt, rtt / 2));
    }

    pub(crate) fn on_sent(&mut self, pn: u64) {
        if self.sent.len() < MAX_TIMED {
            self.sent.push_back((pn, Instant::now()));
        }
    }

    /// The peer reports `largest` as the highest packet it has received.
    pub(crate) fn on_report(&mut self, largest: u64) {
        // A peer that misses a packet repeats its report, even if nothing new reaches it.
        if largest <= self.largest {
            return;
        }
        self.largest = largest;
        self.backoff = 0;
        self.quiet_since = Some(Instant::now());

        let mut reported = None;
        while let Some(packet) = self.sent.pop_front_if(|(pn, _)| *pn <= largest) {
            reported = Some(packet);
        }
        // Packets before the one the report names may have been received much earlier.
        if let Some((pn, sent_at)) = reported
            && pn == largest
            && largest > self.measured_at
        {
            self.measure(sent_at.elapsed());
        }
    }

    fn measure(&mut self, sample: Duration) {
        if self.measured_at == 0 {
            // The seed may be a path's default, not a round trip.
            self.rtt = None;
        }
        self.measured_at = self.sent.back().map_or(self.largest, |(pn, _)| *pn);
        // After an outage the first report may be an old one. On a path that really became slow,
        // a packet sent after that report takes as long again.
        self.unusual = !self.unusual && self.rtt.is_some() && sample > self.usual_wait() * 2;
        if self.unusual {
            return;
        }
        self.rtt = Some(match self.rtt {
            None => (sample, sample / 2),
            Some((srtt, var)) => (
                (srtt * 7 + sample) / 8,
                (var * 3 + srtt.abs_diff(sample)) / 4,
            ),
        });
    }

    /// The newest packet that has waited too long was sent at `sent_at`.
    pub(crate) fn on_expired(&mut self, sent_at: Instant) {
        if self.quiet_since.is_none_or(|since| sent_at > since) {
            self.backoff = (self.backoff + 1).min(MAX_BACKOFF);
            self.quiet_since = Some(Instant::now());
        }
    }

    fn usual_wait(&self) -> Duration {
        self.rtt.map_or(MIN_RTO, |(srtt, var)| {
            (srtt + var * 4).clamp(MIN_MEASURED_RTO, MAX_USUAL_RTO)
        })
    }

    pub(crate) fn wait(&self) -> Duration {
        self.usual_wait()
            .saturating_mul(1 << self.backoff)
            .min(MAX_RTO)
    }

    /// The wait for a packet that parity can still recover. The backoff is not doubled again.
    pub(crate) fn covered_wait(&self) -> Duration {
        self.wait().max(self.usual_wait() * 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A send time later than everything the timer has seen so far.
    fn sent_now() -> Instant {
        std::thread::sleep(Duration::from_millis(1));
        Instant::now()
    }

    #[test]
    fn the_wait_doubles_once_per_lost_round() {
        let mut timer = ResendTimer::default();
        assert_eq!(timer.wait(), MIN_RTO);
        for doubled in [2, 4, 8, 8] {
            // Sent together, but they expire one after the other.
            let round = [sent_now(), sent_now(), sent_now()];
            sent_now();
            for sent_at in round {
                timer.on_expired(sent_at);
            }
            assert_eq!(timer.wait(), MIN_RTO * doubled);
        }
    }

    #[test]
    fn a_loss_while_the_peer_answers_does_not_lengthen_the_wait() {
        let mut timer = ResendTimer::default();
        let lost = sent_now();
        sent_now();
        timer.on_report(1);
        timer.on_expired(lost);
        assert_eq!(timer.wait(), MIN_RTO);
    }

    #[test]
    fn only_a_new_report_ends_the_backoff() {
        let mut timer = ResendTimer::default();
        timer.on_report(1);
        timer.on_expired(sent_now());
        timer.on_report(1);
        assert_eq!(timer.wait(), MIN_RTO * 2);
        timer.on_report(2);
        assert_eq!(timer.wait(), MIN_RTO);
    }

    /// Far longer than usual on a fast path.
    const LONG: Duration = Duration::from_millis(600);

    /// A timer that has measured a fast path with packet 1.
    fn fast_path() -> ResendTimer {
        let mut timer = ResendTimer::default();
        timer.on_sent(1);
        timer.on_report(1);
        assert_eq!(timer.wait(), MIN_MEASURED_RTO);
        timer
    }

    #[test]
    fn an_outage_is_not_a_round_trip() {
        let mut timer = fast_path();
        timer.on_sent(2);
        std::thread::sleep(LONG);
        timer.on_sent(3);
        timer.on_report(3);
        assert_eq!(timer.wait(), MIN_MEASURED_RTO);
    }

    #[test]
    fn a_report_delayed_by_an_outage_is_not_a_round_trip() {
        let mut timer = fast_path();
        timer.on_sent(2);
        std::thread::sleep(LONG);
        timer.on_report(2);
        timer.on_sent(3);
        timer.on_report(3);
        assert_eq!(timer.wait(), MIN_MEASURED_RTO);
    }

    #[test]
    fn packets_held_up_together_are_not_a_slow_path() {
        let mut timer = fast_path();
        timer.on_sent(2);
        timer.on_sent(3);
        std::thread::sleep(LONG);
        timer.on_report(2);
        timer.on_report(3);
        assert_eq!(timer.wait(), MIN_MEASURED_RTO);
    }

    #[test]
    fn a_path_that_became_slow_is_measured() {
        let mut timer = fast_path();
        for pn in [2, 3] {
            timer.on_sent(pn);
            std::thread::sleep(LONG);
            timer.on_report(pn);
        }
        assert!(timer.wait() > LONG);
    }

    #[test]
    fn the_first_round_trip_is_used_at_once() {
        let mut timer = ResendTimer::default();
        timer.on_sent(1);
        std::thread::sleep(LONG);
        timer.on_report(1);
        assert!(timer.wait() > LONG);
    }

    #[test]
    fn the_first_round_trip_replaces_the_seed() {
        let mut timer = ResendTimer::default();
        timer.seed_rtt(Duration::from_millis(50));
        assert_eq!(timer.wait(), MIN_MEASURED_RTO);
        timer.on_sent(1);
        std::thread::sleep(LONG);
        timer.on_report(1);
        assert!(timer.wait() > LONG);
    }

    #[test]
    fn parity_does_not_double_the_backoff() {
        let mut timer = fast_path();
        for times in [2, 2, 4, 8] {
            assert_eq!(timer.covered_wait(), MIN_MEASURED_RTO * times);
            timer.on_expired(sent_now());
            sent_now();
        }
    }

    #[test]
    fn an_ordinary_delay_is_used_at_once() {
        let mut timer = fast_path();
        timer.on_sent(2);
        std::thread::sleep(LONG / 2);
        timer.on_report(2);
        assert!(timer.wait() > MIN_MEASURED_RTO);
    }

    #[test]
    fn one_round_trip_is_measured_once() {
        let mut timer = ResendTimer::default();
        timer.on_sent(1);
        timer.on_sent(2);
        timer.on_report(1);
        let measured = timer.rtt;
        sent_now();
        timer.on_report(2);
        assert_eq!(timer.rtt, measured);
    }

    #[test]
    fn a_full_list_measures_again_once_reported() {
        let mut timer = ResendTimer::default();
        let last = MAX_TIMED as u64;
        for pn in 1..=last + 1 {
            timer.on_sent(pn);
        }
        timer.on_report(last + 1);
        assert!(timer.rtt.is_none(), "this one was not timed");
        timer.on_sent(last + 2);
        timer.on_report(last + 2);
        assert!(timer.rtt.is_some());
    }
}
