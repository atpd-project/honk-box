//! When an unacknowledged packet is sent again.

use std::time::{Duration, Instant};

const MIN_RTO: Duration = Duration::from_millis(120);
const MAX_RTO: Duration = Duration::from_secs(4);
const MAX_BACKOFF: u32 = 3;

#[derive(Default)]
pub(crate) struct ResendTimer {
    /// Packet being timed until the peer reports it. It outlives a resend, or a round trip above
    /// the RTO would never be measured and every packet would be resent forever.
    probe: Option<(u64, Instant)>,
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
    pub(crate) fn on_sent(&mut self, pn: u64) {
        self.probe.get_or_insert_with(|| (pn, Instant::now()));
    }

    /// The peer reports `largest` as the highest packet it has received.
    pub(crate) fn on_report(&mut self, largest: u64) {
        if let Some((pn, sent_at)) = self.probe
            && largest >= pn
        {
            self.probe = None;
            let sample = sent_at.elapsed();
            self.rtt = Some(match self.rtt {
                None => (sample, sample / 2),
                Some((srtt, var)) => (
                    (srtt * 7 + sample) / 8,
                    (var * 3 + srtt.abs_diff(sample)) / 4,
                ),
            });
        }
        // A peer that misses a packet repeats its report, even if nothing new reaches it.
        if largest > self.largest {
            self.largest = largest;
            self.backoff = 0;
            self.quiet_since = Some(Instant::now());
        }
    }

    /// The newest packet that has waited too long was sent at `sent_at`.
    pub(crate) fn on_expired(&mut self, sent_at: Instant) {
        if self.quiet_since.is_none_or(|since| sent_at > since) {
            self.backoff = (self.backoff + 1).min(MAX_BACKOFF);
            self.quiet_since = Some(Instant::now());
        }
    }

    pub(crate) fn wait(&self) -> Duration {
        self.rtt
            .map_or(MIN_RTO, |(srtt, var)| (srtt + var * 4).max(MIN_RTO))
            .saturating_mul(1 << self.backoff)
            .min(MAX_RTO)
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
}
