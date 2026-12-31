//! Process memory and proxied traffic, as the control APIs report them.

use honk_core::connection_tracker::ConnectionTracker;
use honk_core::stats::StatsManager;

pub fn traffic_totals(tracker: &ConnectionTracker, stats: Option<&StatsManager>) -> (u64, u64) {
    let Some(stats) = stats else {
        return tracker
            .snapshot()
            .iter()
            .fold(tracker.closed_totals(), |(up, down), entry| {
                (up + entry.upload, down + entry.download)
            });
    };
    stats.snapshot().values().fold((0, 0), |(up, down), value| {
        (up + value.tx_bytes, down + value.rx_bytes)
    })
}

pub fn rss_bytes() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status.lines().find_map(|line| {
                line.strip_prefix("VmRSS:")?
                    .trim()
                    .strip_suffix(" kB")?
                    .parse::<u64>()
                    .ok()
            })
        })
        .unwrap_or(0)
        * 1024
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_core::connection_tracker::ConnectionEntry;

    #[test]
    fn traffic_without_gateway_counters_is_what_the_tracker_saw() {
        let tracker = ConnectionTracker::new();
        tracker.enable();
        let open = tracker.register(ConnectionEntry::default());
        let closed = tracker.register(ConnectionEntry::default());
        tracker.update_bytes(&open, 1, 20);
        tracker.update_bytes(&closed, 300, 4_000);
        tracker.remove(&closed);
        assert_eq!(traffic_totals(&tracker, None), (301, 4_020));
    }
}
