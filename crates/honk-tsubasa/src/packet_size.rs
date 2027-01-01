//! Finds the longest packet a path takes (`PROTOCOL.md` §5.4).
//!
//! A path that drops long packets does not say so. When reports tell that none of the longest
//! packets arrived although others did, probes of several lengths show what does arrive.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::wire::ReportField;

/// Every path is expected to take this much.
pub(crate) const FLOOR: usize = 508;
/// The limit towards a peer that does not tell which probes arrived.
const FALLBACK: usize = 1220;
const STEPS: usize = 8;
/// Stop searching once the limit is known to this many bytes.
const RESOLUTION: usize = 16;
const TRIES: u32 = 3;
/// Each step once, and both ends twice.
const PROBES: usize = STEPS + 3;
/// Packets this close to the longest one count as the longest.
const SAME_SIZE: usize = 16;
/// Fewer losses are more likely chance.
const ENOUGH_LOST: usize = 4;
const ENOUGH_LOST_UNPROBED: usize = 8;
const MAX_RECORDS: usize = 16384;
/// Time between a search and the next one that new losses start.
const QUIET: Duration = Duration::from_secs(5);
const MAX_REST: Duration = Duration::from_secs(600);
const MIN_ANSWER_WAIT: Duration = Duration::from_millis(500);

/// What is the same on all paths of a session. Lengths are those of UDP payloads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SizeRules {
    /// The longest packet the session may send.
    pub max: usize,
    /// Bytes of each packet that the peer's byte counts leave out.
    pub uncounted: usize,
    /// The peer tells which probes arrived.
    pub probed: bool,
}

#[derive(Debug, Clone, Copy)]
struct Probe {
    counter: u64,
    size: usize,
    arrived: bool,
}

#[derive(Debug)]
struct Search {
    /// The lengths between which the limit lies.
    low: usize,
    high: usize,
    /// Probes to be sent, and those that were.
    unsent: VecDeque<usize>,
    probes: Vec<Probe>,
    sent_at: Option<Instant>,
    tries: u32,
}

impl Search {
    fn new(low: usize, high: usize) -> Self {
        Self {
            low,
            high,
            unsent: VecDeque::new(),
            probes: Vec::new(),
            sent_at: None,
            tries: 0,
        }
    }

    /// The ends go twice: they decide the most, and the last packet brings the report.
    fn start_round(&mut self, now: Instant) -> Vec<usize> {
        let step = |i| self.low + (self.high - self.low) * i / STEPS;
        let sizes: Vec<usize> = [self.low, self.high]
            .into_iter()
            .chain((1..STEPS).rev().map(step))
            .chain([self.high, self.low])
            .collect();
        self.unsent = sizes.iter().copied().collect();
        self.sent_at = Some(now);
        self.tries += 1;
        sizes
    }

    /// Whether every probe up to `passed` arrived in the last round. A hole means chance, or a
    /// report that does not reach back to the first probe.
    fn is_clear(&self, passed: usize) -> bool {
        self.probes[self.probes.len().saturating_sub(PROBES)..]
            .iter()
            .all(|p| p.arrived || p.size > passed)
    }

    fn mark_arrived(&mut self, report: &ReportField) {
        let Some(came) = report.came else {
            return;
        };
        for probe in &mut self.probes {
            if let Some(age) = report.counter.checked_sub(probe.counter)
                && age < 128
            {
                probe.arrived |= (came[(age / 64) as usize] >> (age % 64)) & 1 == 1;
            }
        }
    }
}

/// What one path is known to take.
#[derive(Debug, Default)]
pub(crate) struct PathSize {
    limit: Option<usize>,
    /// Number and length of the packets no report covers yet.
    records: VecDeque<(u64, usize)>,
    /// Counter, packets and bytes of the last report.
    reported: Option<(u64, u64, u64)>,
    /// How many of the longest packets went missing in a row, and in how many reports.
    missing: usize,
    missing_reports: u32,
    search: Option<Search>,
    searched_at: Option<Instant>,
    /// How long a limit holds before it is tested again.
    rest: Duration,
    unreported_since: Option<Instant>,
    asked: u32,
}

impl PathSize {
    pub(crate) fn limit(&self) -> Option<usize> {
        self.limit
    }

    pub(crate) fn on_sent(&mut self, counter: u64, size: usize, now: Instant) {
        if self.records.len() >= MAX_RECORDS {
            self.records.pop_front();
        }
        self.records.push_back((counter, size));
        self.unreported_since.get_or_insert(now);
        if let Some(search) = &mut self.search
            && search.unsent.front() == Some(&size)
        {
            search.unsent.pop_front();
            search.probes.push(Probe {
                counter,
                size,
                arrived: false,
            });
        }
    }

    pub(crate) fn on_report(&mut self, report: &ReportField, rules: &SizeRules, now: Instant) {
        let counter = report.counter;
        if self.reported.is_some_and(|(last, ..)| counter < last) {
            return;
        }
        let covered = self.records.partition_point(|&(sent, _)| sent <= counter);
        let sent: Vec<usize> = self.records.drain(..covered).map(|(_, n)| n).collect();
        self.unreported_since = (!self.records.is_empty()).then_some(now);
        self.asked = 0;
        let before = self
            .reported
            .replace((counter, report.packets, report.bytes));
        if self.search.is_some() {
            self.on_probe_report(report, rules, now);
            return;
        }
        let Some((first, packets, bytes)) = before else {
            return;
        };
        if counter - first != sent.len() as u64 {
            return; // Some packets were not recorded.
        }
        let counted: usize = sent.iter().map(|n| n.saturating_sub(rules.uncounted)).sum();
        let arrived = report.packets.saturating_sub(packets) as usize;
        let arrived_bytes = report.bytes.saturating_sub(bytes) as usize;
        let (Some(lost), Some(lost_bytes)) = (
            sent.len().checked_sub(arrived),
            counted.checked_sub(arrived_bytes),
        ) else {
            return;
        };
        let longest = sent.iter().copied().max().unwrap_or(0);
        if longest <= FLOOR || arrived == 0 {
            return;
        }
        let lost_bytes = lost_bytes + lost * rules.uncounted;
        match longest_arrived(&sent, longest, lost, lost_bytes) {
            Some(true) => (self.missing, self.missing_reports) = (0, 0),
            Some(false) => {
                self.missing += sent.iter().filter(|&&n| n + SAME_SIZE > longest).count();
                self.missing_reports += 1;
                self.on_missing(longest, rules, now);
            }
            None => {}
        }
    }

    fn on_missing(&mut self, longest: usize, rules: &SizeRules, now: Instant) {
        if !rules.probed {
            if self.missing_reports >= 3
                && self.missing >= ENOUGH_LOST_UNPROBED
                && longest > FALLBACK
            {
                self.set_limit(Some(FALLBACK));
            }
        } else if self.missing >= ENOUGH_LOST && self.searched_at.is_none_or(|at| now >= at + QUIET)
        {
            self.search = Some(Search::new(FLOOR.max(longest / 2), longest));
        }
    }

    fn on_probe_report(&mut self, report: &ReportField, rules: &SizeRules, now: Instant) {
        let Some(search) = &mut self.search else {
            return;
        };
        search.mark_arrived(report);
        let Some(last) = search.probes.last() else {
            return;
        };
        if !search.unsent.is_empty() || report.counter < last.counter {
            return;
        }
        let passed = search.probes.iter().filter(|p| p.arrived).map(|p| p.size);
        let passed = passed.max();
        if passed.is_none_or(|passed| passed < search.high && !search.is_clear(passed))
            && search.tries < TRIES
        {
            search.sent_at = None; // Send the round again.
            return;
        }
        let Some(passed) = passed else {
            if search.low > FLOOR {
                *search = Search::new(FLOOR.max(search.low / 2), search.low);
            } else {
                self.finish(now);
            }
            return;
        };
        if passed >= search.high {
            let limit = self.limit.map(|limit| limit.max(passed));
            self.set_limit(limit.filter(|&limit| limit < rules.max));
            self.finish(now);
            return;
        }
        let high = (search.probes.iter().map(|p| p.size))
            .filter(|&size| size > passed)
            .min()
            .unwrap_or(search.high);
        if self.limit == Some(passed) || high - passed <= RESOLUTION {
            self.set_limit(Some(passed));
            self.finish(now);
        } else {
            *search = Search::new(passed, high);
            self.set_limit(Some(passed));
        }
    }

    fn set_limit(&mut self, limit: Option<usize>) {
        if self.limit != limit {
            tracing::info!(from = ?self.limit, to = ?limit, "tsubasa path packet size limit");
            self.limit = limit;
            self.rest = Duration::ZERO;
        }
    }

    fn finish(&mut self, now: Instant) {
        self.search = None;
        self.searched_at = Some(now);
        (self.missing, self.missing_reports) = (0, 0);
        self.rest = if self.limit.is_some() {
            (self.rest * 2).clamp(QUIET, MAX_REST)
        } else {
            Duration::ZERO
        };
    }

    /// The lengths of the probes to send now, if any. The last one must ask for a report.
    pub(crate) fn poll_probes(
        &mut self,
        now: Instant,
        rtt: impl Fn() -> Duration,
        rules: &SizeRules,
    ) -> Vec<usize> {
        if self.search.is_none()
            && let Some(limit) = self.limit
            && limit < rules.max
            && self.searched_at.is_some_and(|at| now >= at + self.rest)
        {
            self.search = Some(Search::new(limit, rules.max));
        }
        let Some(search) = &mut self.search else {
            return Vec::new();
        };
        if (search.sent_at).is_some_and(|at| now < at + MIN_ANSWER_WAIT.max(rtt() * 4)) {
            return Vec::new();
        }
        if search.tries >= TRIES {
            self.finish(now);
            return Vec::new();
        }
        search.start_round(now)
    }

    /// Whether to ask the peer for a report. If every packet is too long, none brings one.
    pub(crate) fn should_ask(&mut self, now: Instant, rtt: impl Fn() -> Duration) -> bool {
        let Some(since) = self.unreported_since else {
            return false;
        };
        if now < since + MIN_ANSWER_WAIT
            || now < since + MIN_ANSWER_WAIT.max(rtt() * 4) * (1 << self.asked.min(4))
            || !self.records.iter().any(|&(_, size)| size > FLOOR)
        {
            return false;
        }
        self.unreported_since = Some(now);
        self.asked += 1;
        true
    }
}

/// Whether any of the longest packets arrived, or `None` if the counts do not tell.
fn longest_arrived(sent: &[usize], longest: usize, lost: usize, lost_bytes: usize) -> Option<bool> {
    let range = |sizes: &mut dyn Iterator<Item = usize>| {
        sizes.fold((0, usize::MAX, 0), |(n, low, high), size| {
            (n + 1, low.min(size), high.max(size))
        })
    };
    let is_long = |size: &usize| size + SAME_SIZE > longest;
    let (long, long_min, long_max) = range(&mut sent.iter().copied().filter(is_long));
    let (short, short_min, short_max) =
        range(&mut sent.iter().copied().filter(|size| !is_long(size)));
    let possible = |lost_long: usize| {
        let lost_short = lost.checked_sub(lost_long).filter(|&n| n <= short);
        lost_short.is_some_and(|lost_short| {
            let (least, most) = match lost_short {
                0 => (0, 0),
                _ => (lost_short * short_min, lost_short * short_max),
            };
            lost_long * long_min + least <= lost_bytes && lost_bytes <= lost_long * long_max + most
        })
    };
    match (possible(long), (0..long).any(possible)) {
        (true, false) => Some(false),
        (false, true) => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: SizeRules = SizeRules {
        max: 1440,
        uncounted: 5,
        probed: true,
    };
    const RTT: Duration = Duration::from_millis(40);

    /// A path that drops packets longer than `takes`, and the peer's counts behind it.
    struct Path {
        size: PathSize,
        rules: SizeRules,
        takes: usize,
        /// Of 100 packets, this many are lost by chance.
        loss: u64,
        random: u64,
        now: Instant,
        next: u64,
        peer: ReportField,
        arrived: u128,
        longest_sent: usize,
    }

    impl Path {
        fn new(takes: usize, loss: u64, rules: SizeRules) -> Self {
            let mut path = Self {
                size: PathSize::default(),
                rules,
                takes,
                loss,
                random: 7,
                now: Instant::now(),
                next: 0,
                peer: ReportField {
                    path: 0,
                    counter: 0,
                    packets: 0,
                    bytes: 0,
                    received_at_us: 0,
                    held_us: 0,
                    came: None,
                },
                arrived: 0,
                longest_sent: 0,
            };
            path.send(60);
            path.report();
            path
        }

        fn send(&mut self, size: usize) -> bool {
            self.size.on_sent(self.next, size, self.now);
            self.longest_sent = self.longest_sent.max(size);
            self.random =
                (self.random.wrapping_mul(6364136223846793005)).wrapping_add(1442695040888963407);
            let arrives = size <= self.takes && (self.random >> 33) % 100 >= self.loss;
            if arrives {
                let ahead = self.next - self.peer.counter;
                self.arrived = self.arrived.checked_shl(ahead as u32).unwrap_or(0) | 1;
                self.peer.counter = self.next;
                self.peer.packets += 1;
                self.peer.bytes += (size - self.rules.uncounted) as u64;
            }
            self.next += 1;
            arrives
        }

        fn report(&mut self) {
            self.peer.came = self
                .rules
                .probed
                .then_some([self.arrived as u64, (self.arrived >> 64) as u64]);
            self.size.on_report(&self.peer, &self.rules, self.now);
        }

        /// One round trip: some long packets, a few short ones, and the probes that are due.
        fn round(&mut self) {
            self.now += RTT;
            let probes = self.size.poll_probes(self.now, || RTT, &self.rules);
            let mut reported = false;
            for size in probes {
                reported = self.send(size);
            }
            if reported {
                self.report();
            }
            self.longest_sent = 0;
            let long = self.size.limit().unwrap_or(self.rules.max);
            for size in [long, 90, long, 120, long, 60] {
                reported = self.send(size);
            }
            if reported {
                self.report();
            }
        }

        fn run(&mut self, time: Duration) {
            let end = self.now + time;
            while self.now < end {
                self.round();
            }
        }
    }

    #[test]
    fn the_longest_packet_a_path_takes_is_found() {
        for takes in [1437, 1400, 1300, 1000, 720, 600] {
            let mut path = Path::new(takes, 0, RULES);
            path.run(Duration::from_millis(800));
            let limit = path.size.limit().unwrap_or(RULES.max);
            assert!(
                (takes - RESOLUTION..=takes).contains(&limit),
                "{takes}: {limit}"
            );
            assert!(path.longest_sent <= takes);
        }
    }

    #[test]
    fn a_limit_is_found_under_loss_too() {
        let mut path = Path::new(1300, 20, RULES);
        path.run(Duration::from_secs(60));
        let limit = path.size.limit().unwrap();
        assert!((1150..=1300).contains(&limit), "{limit}");
    }

    #[test]
    fn a_path_that_takes_everything_has_no_limit() {
        for loss in [0, 1, 10, 30] {
            let mut path = Path::new(usize::MAX, loss, RULES);
            let limited = (0..7500).filter(|_| {
                path.round();
                path.size.limit().is_some()
            });
            let limited = limited.count();
            assert!(limited <= 75, "{loss}% loss: {limited} of 7500 rounds");
        }
    }

    #[test]
    fn long_packets_that_get_through_now_and_then_start_no_search() {
        let mut path = Path::new(usize::MAX, 0, RULES);
        for round in 0..40 {
            path.now += RTT;
            path.send(90);
            path.takes = if round % 2 == 0 { 100 } else { usize::MAX };
            path.send(1440);
            path.send(60);
            path.report();
            let probes = path.size.poll_probes(path.now, || RTT, &RULES);
            assert!(probes.is_empty(), "round {round}");
        }
    }

    /// The flight of 240 Mbit/s with a round trip of 120 ms.
    #[test]
    fn a_limit_is_found_in_a_large_flight() {
        let mut path = Path::new(1300, 0, RULES);
        for _ in 0..2 {
            let reported = path.peer.counter;
            for i in 0..3000 {
                path.send(if i % 10 == 0 { 90 } else { 1440 });
            }
            path.send(60);
            assert!(path.next - reported > 3000);
            path.report();
        }
        path.now += RTT;
        assert!(!path.size.poll_probes(path.now, || RTT, &RULES).is_empty());
    }

    /// A round with holes, or one the report does not tell about, is no evidence.
    #[test]
    fn a_round_that_proves_nothing_is_sent_again() {
        // Both of the longest are lost: with one in between, or so that the report is not clear.
        for (lost, later) in [(&[1, 4, 9][..], 0), (&[1, 9][..], 130)] {
            let mut path = Path::new(usize::MAX, 0, RULES);
            path.size.search = Some(Search::new(720, 1440));
            let probes = path.size.poll_probes(path.now, || RTT, &RULES);
            for (at, size) in probes.into_iter().enumerate() {
                path.takes = if lost.contains(&at) { 0 } else { usize::MAX };
                path.send(size);
            }
            for _ in 0..later {
                path.send(60);
            }
            path.report();
            assert_eq!(path.size.limit(), None);
            let again = path.size.poll_probes(path.now, || RTT, &RULES);
            assert_eq!(again.len(), PROBES);
            for size in again {
                path.send(size);
            }
            path.report();
            assert_eq!(path.size.limit(), None);
            assert!(path.size.search.is_none());
        }
    }

    #[test]
    fn a_limit_goes_away_with_its_cause_and_comes_back() {
        let mut path = Path::new(1200, 0, RULES);
        path.run(Duration::from_secs(1));
        assert!(path.size.limit().is_some());
        path.takes = usize::MAX;
        path.run(Duration::from_secs(12));
        assert_eq!(path.size.limit(), None);
        path.takes = 900;
        path.run(Duration::from_secs(7));
        let limit = path.size.limit().unwrap();
        assert!((884..=900).contains(&limit), "{limit}");
    }

    #[test]
    fn a_peer_that_does_not_answer_probes_gets_1220_after_three_reports() {
        let rules = SizeRules {
            probed: false,
            ..RULES
        };
        let mut path = Path::new(1300, 0, rules);
        path.run(RTT * 2);
        assert_eq!(path.size.limit(), None);
        path.run(RTT * 2);
        assert_eq!(path.size.limit(), Some(FALLBACK));
        path.run(Duration::from_secs(60));
        assert_eq!(path.size.limit(), Some(FALLBACK));
    }

    #[test]
    fn probes_without_an_answer_are_sent_again_but_not_forever() {
        let mut path = Path::new(1300, 0, RULES);
        path.round();
        path.round();
        let mut rounds = 0;
        for _ in 0..200 {
            path.now += RTT;
            let probes = path.size.poll_probes(path.now, || RTT, &RULES);
            rounds += u32::from(!probes.is_empty());
            for size in probes {
                path.send(size);
            }
        }
        assert_eq!(rounds, TRIES);
        assert_eq!(path.size.limit(), None);
    }

    #[test]
    fn a_path_without_reports_is_asked_less_and_less() {
        let mut path = Path::new(1300, 0, RULES);
        let asked = |path: &mut Path| {
            (0..250)
                .filter(|_| {
                    path.now += RTT;
                    path.size.should_ask(path.now, || RTT)
                })
                .count()
        };
        path.send(90);
        assert_eq!(asked(&mut path), 0, "short packets are not the question");
        path.send(1440);
        // Ten seconds, with the wait doubling from half a second.
        assert_eq!(asked(&mut path), 4);
        path.send(60);
        path.report();
        assert_eq!(asked(&mut path), 0, "everything is reported");
    }

    #[test]
    fn counts_tell_whether_a_long_packet_arrived() {
        let sent = [1400, 60, 1400, 90, 1400];
        assert_eq!(longest_arrived(&sent, 1400, 3, 4200), Some(false));
        assert_eq!(longest_arrived(&sent, 1400, 4, 4260), Some(false));
        assert_eq!(longest_arrived(&sent, 1400, 2, 2800), Some(true));
        assert_eq!(longest_arrived(&sent, 1400, 2, 1460), Some(true));
        assert_eq!(longest_arrived(&[1400; 5], 1400, 3, 4200), Some(true));
        assert_eq!(longest_arrived(&[1400, 1300, 100], 1400, 2, 1500), None);
    }
}
