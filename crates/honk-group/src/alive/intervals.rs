//! How often a full health cycle checks each node and each group's own URL.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use honk_config::node::{Group, GroupPolicy};
use uuid::Uuid;

use super::{AliveDialerSet, IpVersion, ProbeDomain, alive_index};

struct Slot {
    interval: Duration,
    last: Option<Instant>,
}

impl Slot {
    fn take_due(&mut self, tick: Duration, now: Instant) -> bool {
        // A tick rarely lands exactly on the interval, so the nearest one counts.
        let due = self.interval <= tick
            || self
                .last
                .is_none_or(|last| now.duration_since(last) + tick / 2 >= self.interval);
        if due {
            self.last = Some(now);
        }
        due
    }
}

pub(super) struct ProbeIntervals {
    /// For nodes and groups without an entry.
    default: Duration,
    shortest: Duration,
    /// How often the health loop runs a full cycle. Without a loop every cycle
    /// checks everything.
    tick: Duration,
    nodes: HashMap<Uuid, Slot>,
    groups: HashMap<String, Slot>,
}

impl Default for ProbeIntervals {
    fn default() -> Self {
        Self {
            default: Duration::ZERO,
            shortest: Duration::MAX,
            tick: Duration::MAX,
            nodes: HashMap::new(),
            groups: HashMap::new(),
        }
    }
}

/// Score sizes its evidence windows by the global interval.
fn own_interval(group: &Group) -> Option<Duration> {
    group
        .check_interval
        .filter(|seconds| *seconds > 0 && group.policy != GroupPolicy::Score)
        .map(Duration::from_secs)
}

/// The nodes of `group` and of the groups inside it.
fn nested_nodes(group: &Group, by_name: &HashMap<&str, &Group>) -> HashSet<Uuid> {
    let mut nodes = HashSet::new();
    let mut seen = HashSet::from([group.name.as_str()]);
    let mut open = vec![group];
    while let Some(group) = open.pop() {
        nodes.extend(&group.nodes);
        for name in &group.groups {
            if let Some(inner) = by_name.get(name.as_str())
                && seen.insert(inner.name.as_str())
            {
                open.push(inner);
            }
        }
    }
    nodes
}

impl AliveDialerSet {
    /// Take over the `interval` of each group; `default` is the global one. A
    /// node in several groups follows the shortest. A Selector without an
    /// `interval` asks for none, because it does not choose by health.
    pub fn sync_probe_intervals(&self, default: Duration, groups: &[Group]) {
        let mut intervals = self.probe_intervals.lock();
        let old = std::mem::take(&mut *intervals);
        let mut new = ProbeIntervals {
            default,
            shortest: default,
            tick: old.tick,
            ..ProbeIntervals::default()
        };
        let by_name = groups
            .iter()
            .map(|group| (group.name.as_str(), group))
            .collect();
        for group in groups {
            let own = own_interval(group);
            if own.is_none() && group.policy == GroupPolicy::Selector {
                continue;
            }
            let interval = own.unwrap_or(default);
            new.shortest = new.shortest.min(interval);
            new.groups.insert(
                group.name.clone(),
                Slot {
                    interval,
                    last: old.groups.get(&group.name).and_then(|slot| slot.last),
                },
            );
            for id in nested_nodes(group, &by_name) {
                let slot = new.nodes.entry(id).or_insert_with(|| Slot {
                    interval,
                    last: old.nodes.get(&id).and_then(|slot| slot.last),
                });
                slot.interval = slot.interval.min(interval);
            }
        }
        *intervals = new;
    }

    /// The period of full cycles for a loop that was given `interval`.
    pub(super) fn probe_tick(&self, interval: Duration) -> Duration {
        let mut intervals = self.probe_intervals.lock();
        intervals.tick = interval.min(intervals.shortest);
        intervals.tick
    }

    /// Everything is due in the next cycle.
    pub(super) fn reset_probe_intervals(&self) {
        let mut intervals = self.probe_intervals.lock();
        let ProbeIntervals { nodes, groups, .. } = &mut *intervals;
        for slot in nodes.values_mut().chain(groups.values_mut()) {
            slot.last = None;
        }
    }

    pub(super) fn take_node_due(&self, id: Uuid, now: Instant) -> bool {
        // Failures do not count yet, so nothing else would repeat one.
        if self.is_in_grace_period(id) {
            return true;
        }
        let mut intervals = self.probe_intervals.lock();
        let (tick, interval) = (intervals.tick, intervals.default);
        intervals
            .nodes
            .entry(id)
            .or_insert(Slot {
                interval,
                last: None,
            })
            .take_due(tick, now)
    }

    pub(super) fn take_group_due(&self, group: &str, now: Instant) -> bool {
        let mut intervals = self.probe_intervals.lock();
        let (tick, interval) = (intervals.tick, intervals.default);
        intervals
            .groups
            .entry(group.to_owned())
            .or_insert(Slot {
                interval,
                last: None,
            })
            .take_due(tick, now)
    }

    /// A failure is checked again at the next cycle, not after the interval. A
    /// dead state is left to the recovery cycle.
    pub(super) fn has_failing_probe(&self, id: Uuid, domain: ProbeDomain) -> bool {
        [IpVersion::V4, IpVersion::V6].into_iter().any(|ipver| {
            let state = self.read_state(id, alive_index(domain, ipver));
            state.alive && state.consecutive_failures > 0
        })
    }

    /// Whether the member has no result for `url` yet, or a failed last one.
    pub(super) fn lacks_url_success(&self, tag: &str, url: &str) -> bool {
        self.url_states
            .read()
            .get(&(tag.to_owned(), url.to_owned()))
            .is_none_or(|state| !state.alive || state.consecutive_failures > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(name: &str, policy: GroupPolicy, interval: Option<u64>, nodes: &[u128]) -> Group {
        Group {
            name: name.into(),
            policy,
            check_interval: interval,
            nodes: nodes.iter().map(|id| Uuid::from_u128(*id)).collect(),
            ..Group::default()
        }
    }

    /// The seconds at which each node was due, over 100 seconds of cycles.
    fn due(groups: &[Group], ids: &[u128]) -> Vec<Vec<u64>> {
        let set = AliveDialerSet::new();
        let global = Duration::from_secs(20);
        set.sync_probe_intervals(global, groups);
        let tick = set.probe_tick(global).as_secs();
        let start = Instant::now();
        ids.iter()
            .map(|id| {
                (0..=100)
                    .step_by(tick as usize)
                    .filter(|at| {
                        // Cycles start a little early or late.
                        let now = start + Duration::from_millis(at * 1000 + at % 3 * 100);
                        set.take_node_due(Uuid::from_u128(*id), now)
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_node_follows_the_shortest_interval_of_its_groups() {
        let every_20: Vec<u64> = (0..=100).step_by(20).collect();
        let slow = group("slow", GroupPolicy::URLTest, Some(60), &[1, 2, 4]);
        let plain = group("plain", GroupPolicy::URLTest, None, &[2]);
        let manual = group("manual", GroupPolicy::Selector, None, &[1, 3]);
        let score = group("score", GroupPolicy::Score, Some(60), &[4]);
        assert_eq!(
            due(&[slow, plain, manual, score], &[1, 2, 3, 4]),
            [
                vec![0, 60],
                every_20.clone(),
                every_20.clone(),
                every_20.clone()
            ]
        );

        let fast = group("fast", GroupPolicy::Fallback, Some(10), &[1]);
        assert_eq!(
            due(&[fast], &[1, 2]),
            [(0..=100).step_by(10).collect(), every_20]
        );
    }

    #[test]
    fn an_interval_reaches_the_nodes_of_inner_groups() {
        let mut outer = group("outer", GroupPolicy::URLTest, Some(10), &[]);
        outer.groups = vec!["inner".into()];
        let mut inner = group("inner", GroupPolicy::Selector, None, &[1]);
        inner.groups = vec!["outer".into()];
        let all: Vec<u64> = (0..=100).step_by(10).collect();
        assert_eq!(due(&[outer, inner], &[1]), [all]);
    }

    #[test]
    fn a_reload_keeps_the_last_check() {
        let set = AliveDialerSet::new();
        let global = Duration::from_secs(20);
        let slow = [group("slow", GroupPolicy::URLTest, Some(60), &[1])];
        let start = Instant::now();
        for (at, due) in [(0, true), (20, false), (40, false), (60, true)] {
            set.sync_probe_intervals(global, &slow);
            set.probe_tick(global);
            let now = start + Duration::from_secs(at);
            assert_eq!(set.take_node_due(Uuid::from_u128(1), now), due, "{at}");
            assert_eq!(set.take_group_due("slow", now), due, "{at}");
        }
        set.notify_network_change();
        let now = start + Duration::from_secs(80);
        assert!(set.take_node_due(Uuid::from_u128(1), now));
        assert!(set.take_group_due("slow", now));
    }
}
