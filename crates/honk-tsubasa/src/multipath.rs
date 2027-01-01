//! Multipath path management and packet scheduling policies for Tsubasa v2
//! (up to [`honk_proto_tsubasa::crypto::MAX_PATHS`] = 16 concurrent paths).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::MAX_PATHS;
use honk_proto_tsubasa::wire::{
    KeepaliveBody, OuterFrame, OuterPacket, ReportField, ShortReportField, SizesField,
};

use crate::Error;
use crate::cc::{CcStats, CongestionController, PathFeedback, SentPacket};
use crate::packet_size::{PathSize, SizeRules};

/// Validated Tsubasa path identifier (`0..MAX_PATHS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PathId(pub u8);

impl PathId {
    /// Validate that `id < MAX_PATHS` (`16`).
    pub fn new(id: u8) -> Result<Self, Error> {
        if usize::from(id) >= MAX_PATHS {
            return Err(Error::Proto(honk_proto_tsubasa::Error::InvalidPath(id)));
        }
        Ok(Self(id))
    }

    /// Return the underlying `u8` path index.
    #[inline]
    pub const fn as_u8(self) -> u8 {
        self.0
    }
}

/// Administrative role of a multipath leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathRole {
    Primary,
    Secondary,
    Spare,
}

/// Lifecycle state of a multipath leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathStatus {
    Probing,
    Active,
    Degraded,
    Failed,
    Draining,
}

/// Compact aggregate telemetry across registered paths for periodic session logs.
#[derive(Debug, Clone, Copy)]
pub struct PathTelemetry {
    pub active_paths: usize,
    pub probing_paths: usize,
    pub total_bw_mbps: f64,
    pub total_inflight_kb: u64,
    pub max_loss_pct: f64,
    pub min_srtt_ms: u64,
}

/// Immutable per-path snapshot passed to a [`PathScheduler`].
#[derive(Debug, Clone, PartialEq)]
pub struct PathSnapshot {
    pub id: PathId,
    pub role: PathRole,
    pub status: PathStatus,
    pub remote_addr: SocketAddr,
    pub stats: CcStats,
    pub can_send: bool,
    pub next_send: Option<Instant>,
    pub tx_packets: u64,
    pub rx_packets: u64,
    pub avoided_size: Option<SizesField>,
}

impl PathSnapshot {
    /// Return `true` if the path's `sizes` declaration avoids `packet_bytes`.
    #[inline]
    pub fn avoids_size(&self, packet_bytes: usize) -> bool {
        let Some(sizes) = self.avoided_size else {
            return false;
        };
        match u16::try_from(packet_bytes) {
            Ok(len) => sizes.avoids(len),
            Err(_) => sizes.largest > 0,
        }
    }

    /// Effective one-way + round-trip delay (`srtt + queue_delay`).
    #[inline]
    pub fn effective_rtt(&self) -> Duration {
        self.stats.srtt.saturating_add(self.stats.queue_delay)
    }
}

/// Mutable runtime state for a single Tsubasa path.
pub struct PathState {
    pub id: PathId,
    pub role: PathRole,
    pub status: PathStatus,
    pub local_addr: SocketAddr,
    pub remote_addr: SocketAddr,
    pub cc: Box<dyn CongestionController>,
    pub tx_packets: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub rx_bytes: u64,
    pub last_heard: Instant,
    pub sizes: Option<SizesField>,
    pub last_report: Option<ReportField>,
    size: PathSize,
}

impl PathState {
    /// Produce a [`PathSnapshot`] for `packet_bytes` at `now`.
    pub fn snapshot(&self, packet_bytes: usize, now: Instant) -> PathSnapshot {
        PathSnapshot {
            id: self.id,
            role: self.role,
            status: self.status,
            remote_addr: self.remote_addr,
            stats: self.cc.stats(),
            can_send: self.cc.can_send(now, packet_bytes),
            next_send: self.cc.next_send_time(now),
            tx_packets: self.tx_packets,
            rx_packets: self.rx_packets,
            avoided_size: self.sizes,
        }
    }
}

/// Policy that chooses which path carries the next outgoing packet.
pub trait PathScheduler: Send {
    /// Select a path for a packet of `packet_bytes` at `now`, or `None` if no
    /// eligible path can currently send.
    fn select_path(
        &mut self,
        paths: &[PathSnapshot],
        packet_bytes: usize,
        now: Instant,
    ) -> Option<PathId>;
}

fn compare_rtt_then_loss(a: &&PathSnapshot, b: &&PathSnapshot) -> Ordering {
    a.effective_rtt()
        .cmp(&b.effective_rtt())
        .then_with(|| a.stats.loss_rate.total_cmp(&b.stats.loss_rate))
        .then_with(|| a.id.cmp(&b.id))
}

/// Selects the sendable path with the lowest `srtt + queue_delay`, breaking
/// ties by lower loss rate.
#[derive(Debug, Default, Clone, Copy)]
pub struct LowestRttScheduler;

impl LowestRttScheduler {
    pub const fn new() -> Self {
        Self
    }
}

impl PathScheduler for LowestRttScheduler {
    fn select_path(
        &mut self,
        paths: &[PathSnapshot],
        packet_bytes: usize,
        _now: Instant,
    ) -> Option<PathId> {
        let best_active = paths
            .iter()
            .filter(|p| {
                p.status == PathStatus::Active && p.can_send && !p.avoids_size(packet_bytes)
            })
            .min_by(compare_rtt_then_loss);
        if let Some(p) = best_active {
            return Some(p.id);
        }

        paths
            .iter()
            .filter(|p| {
                p.status == PathStatus::Degraded && p.can_send && !p.avoids_size(packet_bytes)
            })
            .min_by(compare_rtt_then_loss)
            .map(|p| p.id)
    }
}

/// Deficit round-robin scheduler weighted by effective goodput
/// `pacing_rate_bps * (1.0 - loss_rate)`.
#[derive(Debug, Default, Clone)]
pub struct WeightedBandwidthScheduler {
    deficits: BTreeMap<PathId, f64>,
}

impl WeightedBandwidthScheduler {
    pub const fn new() -> Self {
        Self {
            deficits: BTreeMap::new(),
        }
    }
}

impl PathScheduler for WeightedBandwidthScheduler {
    fn select_path(
        &mut self,
        paths: &[PathSnapshot],
        packet_bytes: usize,
        _now: Instant,
    ) -> Option<PathId> {
        // Prune deficits for removed paths.
        self.deficits
            .retain(|id, _| paths.iter().any(|p| p.id == *id));

        let mut candidates: Vec<&PathSnapshot> = paths
            .iter()
            .filter(|p| {
                p.status == PathStatus::Active && p.can_send && !p.avoids_size(packet_bytes)
            })
            .collect();
        if candidates.is_empty() {
            candidates = paths
                .iter()
                .filter(|p| {
                    p.status == PathStatus::Degraded && p.can_send && !p.avoids_size(packet_bytes)
                })
                .collect();
        }
        if candidates.is_empty() {
            return None;
        }

        let weights: Vec<f64> = candidates
            .iter()
            .map(|p| {
                let goodput =
                    (p.stats.pacing_rate_bps as f64) * (1.0 - p.stats.loss_rate).clamp(0.05, 1.0);
                goodput.max(1.0)
            })
            .collect();
        let total_weight: f64 = weights.iter().sum();
        let cost = packet_bytes.max(1) as f64;
        let round_quantum = cost;
        let cap = cost * 4.0;

        let mut chosen: Option<(PathId, f64)> = None;
        for (p, &w) in candidates.iter().zip(&weights) {
            let credit = self.deficits.entry(p.id).or_insert(0.0);
            // Smooth Weighted Round-Robin: total added credit equals `cost`,
            // conserving the sum of deficits when `cost` is deducted below.
            *credit = (*credit + round_quantum * (w / total_weight)).clamp(-cap, cap);
            let better = match chosen {
                None => true,
                Some((best_id, best_credit)) => {
                    *credit > best_credit
                        || ((*credit - best_credit).abs() <= f64::EPSILON && p.id < best_id)
                }
            };
            if better {
                chosen = Some((p.id, *credit));
            }
        }

        if let Some((selected_id, _)) = chosen {
            if let Some(credit) = self.deficits.get_mut(&selected_id) {
                *credit = (*credit - cost).clamp(-cap, cap);
            }
            Some(selected_id)
        } else {
            None
        }
    }
}

/// Prefers `Primary` paths while `Active` and sendable, spilling over to
/// `Secondary` (then `Spare`) when primary legs are `Degraded`, `Failed`,
/// size-blocked, or paced out.
#[derive(Debug, Default, Clone, Copy)]
pub struct PrimaryFailoverScheduler;

impl PrimaryFailoverScheduler {
    pub const fn new() -> Self {
        Self
    }
}

impl PathScheduler for PrimaryFailoverScheduler {
    fn select_path(
        &mut self,
        paths: &[PathSnapshot],
        packet_bytes: usize,
        _now: Instant,
    ) -> Option<PathId> {
        let tiers = [
            (PathStatus::Active, PathRole::Primary),
            (PathStatus::Active, PathRole::Secondary),
            (PathStatus::Active, PathRole::Spare),
            (PathStatus::Degraded, PathRole::Primary),
            (PathStatus::Degraded, PathRole::Secondary),
            (PathStatus::Degraded, PathRole::Spare),
        ];

        for (status, role) in tiers {
            if let Some(best) = paths
                .iter()
                .filter(|p| {
                    p.status == status
                        && p.role == role
                        && p.can_send
                        && !p.avoids_size(packet_bytes)
                })
                .min_by(compare_rtt_then_loss)
            {
                return Some(best.id);
            }
        }
        None
    }
}

/// Manages up to [`MAX_PATHS`] concurrent paths, their congestion controllers,
/// size-avoidance declarations, and scheduling policy.
pub struct PathManager {
    scheduler: Box<dyn PathScheduler>,
    paths: Vec<PathState>,
    size_rules: Option<SizeRules>,
}

impl PathManager {
    /// Create a new [`PathManager`] backed by `scheduler`.
    pub fn new(scheduler: Box<dyn PathScheduler>) -> Self {
        Self {
            scheduler,
            paths: Vec::new(),
            size_rules: None,
        }
    }

    /// Register a new path. Fails if `id >= MAX_PATHS`, capacity is full, or
    /// `id` is already registered.
    pub fn add_path(
        &mut self,
        id: PathId,
        role: PathRole,
        local_addr: SocketAddr,
        remote_addr: SocketAddr,
        cc: Box<dyn CongestionController>,
        now: Instant,
    ) -> Result<(), Error> {
        if usize::from(id.0) >= MAX_PATHS {
            return Err(Error::Proto(honk_proto_tsubasa::Error::InvalidPath(id.0)));
        }
        if self.paths.len() >= MAX_PATHS {
            return Err(Error::Config("maximum number of multipath legs reached"));
        }
        if self.paths.iter().any(|p| p.id == id) {
            return Err(Error::Config("duplicate multipath id"));
        }

        self.paths.push(PathState {
            id,
            role,
            status: PathStatus::Probing,
            local_addr,
            remote_addr,
            cc,
            tx_packets: 0,
            tx_bytes: 0,
            rx_packets: 0,
            rx_bytes: 0,
            last_heard: now,
            sizes: None,
            last_report: None,
            size: PathSize::default(),
        });
        self.paths.sort_by_key(|p| p.id);
        Ok(())
    }

    /// Remove and return the path with `id`, if present.
    pub fn remove_path(&mut self, id: PathId) -> Option<PathState> {
        let pos = self.paths.iter().position(|p| p.id == id)?;
        Some(self.paths.remove(pos))
    }

    /// Borrow a registered path by ID.
    pub fn get_path(&self, id: PathId) -> Option<&PathState> {
        self.paths.iter().find(|p| p.id == id)
    }

    /// Mutably borrow a registered path by ID.
    pub fn get_path_mut(&mut self, id: PathId) -> Option<&mut PathState> {
        self.paths.iter_mut().find(|p| p.id == id)
    }

    /// Number of registered paths.
    #[inline]
    pub fn len(&self) -> usize {
        self.paths.len()
    }

    /// True if no paths are registered.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    /// Update the lifecycle status of `id`. Returns `false` if unknown.
    pub fn set_status(&mut self, id: PathId, status: PathStatus) -> bool {
        if let Some(path) = self.get_path_mut(id) {
            path.status = status;
            true
        } else {
            false
        }
    }

    /// Record a peer `sizes` (`0x11`) blackhole/MTU avoidance declaration on `id`.
    pub fn set_sizes_avoidance(&mut self, id: PathId, sizes: SizesField) -> bool {
        if let Some(path) = self.get_path_mut(id) {
            path.sizes = Some(sizes);
            true
        } else {
            false
        }
    }

    /// Select a path for a packet of `packet_bytes` at `now`.
    pub fn select_path(&mut self, packet_bytes: usize, now: Instant) -> Option<PathId> {
        let snaps = self.snapshots(packet_bytes, now);
        self.scheduler.select_path(&snaps, packet_bytes, now)
    }

    /// A path for a packet that goes out even if every path is at its limit: the one that is
    /// free first, so that the excess is spread and paid back.
    pub fn path_for_now(&mut self, packet_bytes: usize, now: Instant) -> PathId {
        if let Some(id) = self.select_path(packet_bytes, now) {
            return id;
        }
        let snaps = self.snapshots(packet_bytes, now);
        [PathStatus::Active, PathStatus::Degraded]
            .into_iter()
            .find_map(|status| {
                snaps
                    .iter()
                    .filter(|p| p.status == status && !p.avoids_size(packet_bytes))
                    .min_by_key(|p| {
                        let filled =
                            p.stats.inflight_bytes.saturating_mul(1000) / p.stats.cwnd_bytes.max(1);
                        (p.next_send.unwrap_or(now), filled)
                    })
            })
            .map_or(PathId(0), |p| p.id)
    }

    /// Record a transmitted packet on `id` and update its congestion controller.
    pub fn record_tx(&mut self, id: PathId, pkt: SentPacket) {
        let rules = self.size_rules;
        if let Some(path) = self.get_path_mut(id) {
            path.tx_packets = path.tx_packets.saturating_add(1);
            path.tx_bytes = path.tx_bytes.saturating_add(pkt.bytes as u64);
            if rules.is_some() {
                path.size.on_sent(pkt.counter, pkt.bytes, pkt.sent_at);
            }
            path.cc.on_packet_sent(pkt);
        }
    }

    /// Find out on every path how long packets may be (§5.4).
    pub(crate) fn watch_sizes(&mut self, rules: SizeRules) {
        self.size_rules = Some(rules);
    }

    /// The longest packet that all paths are known to take, if one takes less than the session
    /// wants to send.
    pub(crate) fn packet_limit(&self) -> Option<usize> {
        self.paths.iter().filter_map(|p| p.size.limit()).min()
    }

    /// Packets to send now, in this order, to find out what a path takes.
    pub(crate) fn size_packets(&mut self, now: Instant) -> Vec<(PathId, OuterPacket)> {
        let mut packets = Vec::new();
        let Some(rules) = &self.size_rules else {
            return packets;
        };
        for p in &mut self.paths {
            let rtt = || p.cc.stats().srtt;
            let mut sizes = p.size.poll_probes(now, rtt, rules).into_iter().peekable();
            while let Some(size) = sizes.next() {
                let probe = OuterPacket::mtu_probe_packet(size as u16, sizes.peek().is_none());
                packets.push((p.id, probe));
            }
            if p.size.should_ask(now, rtt) {
                let mut question = OuterPacket::new(OuterFrame::Keepalive(KeepaliveBody::Empty));
                question.report_requested = true;
                packets.push((p.id, question));
            }
        }
        packets
    }

    /// Record a received packet on `id`.
    pub fn record_rx(&mut self, id: PathId, bytes: usize, now: Instant) {
        if let Some(path) = self.get_path_mut(id) {
            path.rx_packets = path.rx_packets.saturating_add(1);
            path.rx_bytes = path.rx_bytes.saturating_add(bytes as u64);
            path.last_heard = now;
        }
    }

    /// Feed a normalized [`PathFeedback`] into `id`'s congestion controller.
    pub fn on_path_report(&mut self, id: PathId, feedback: &PathFeedback, now: Instant) {
        let rules = self.size_rules;
        if let Some(path) = self.get_path_mut(id) {
            path.last_heard = now;
            let report = ReportField {
                path: id.0,
                counter: feedback.counter,
                packets: feedback.packets_received,
                bytes: feedback.bytes_received,
                received_at_us: feedback.peer_received_at_us,
                held_us: feedback.peer_held_us,
                came: feedback.came,
            };
            path.last_report = Some(report);
            path.cc.on_path_report(feedback, now);
            if let Some(rules) = &rules {
                path.size.on_report(&report, rules, now);
            }
        }
    }

    /// Reconstruct a compact [`ShortReportField`] against `id`'s previous report
    /// and feed the result into `id`'s congestion controller.
    pub fn on_short_report(
        &mut self,
        id: PathId,
        sr: &ShortReportField,
        last_sent_counter: u64,
        now_us: u64,
        now: Instant,
    ) {
        let rules = self.size_rules;
        if let Some(path) = self.get_path_mut(id) {
            let (fb, full) = PathFeedback::from_short_report(
                sr,
                last_sent_counter,
                path.last_report.as_ref(),
                now_us,
            );
            path.last_heard = now;
            path.last_report = Some(full);
            path.cc.on_path_report(&fb, now);
            if let Some(rules) = &rules {
                path.size.on_report(&full, rules, now);
            }
        }
    }

    /// Earliest future pacing deadline across all `Active`/`Degraded` paths.
    pub fn next_pacing_deadline(&self, now: Instant) -> Option<Instant> {
        self.paths
            .iter()
            .filter(|p| matches!(p.status, PathStatus::Active | PathStatus::Degraded))
            .filter_map(|p| p.cc.next_send_time(now))
            .min()
    }

    /// Evict stale unacknowledged packets across all paths so lost reports cannot stall cwnd.
    pub fn expire_stale_inflight(&mut self, now: Instant) {
        for p in &mut self.paths {
            p.cc.expire_inflight(now);
        }
    }

    /// Estimate how many `packet_bytes` data packets may be sent immediately across
    /// active (or degraded fallback) paths under CC cwnd and pacer limits.
    pub fn sendable_packet_budget(
        &self,
        packet_bytes: usize,
        now: Instant,
        max_packets: usize,
    ) -> usize {
        if packet_bytes == 0 || max_packets == 0 {
            return 0;
        }
        let has_active = self.paths.iter().any(|p| p.status == PathStatus::Active);
        let mut total = 0usize;
        for p in &self.paths {
            let eligible = if has_active {
                p.status == PathStatus::Active
            } else {
                p.status == PathStatus::Degraded
            };
            if !eligible || !p.cc.can_send(now, packet_bytes) {
                continue;
            }
            let avail = usize::try_from(p.cc.send_allowance(now)).unwrap_or(usize::MAX);
            total = total.saturating_add((avail / packet_bytes).max(1));
            if total >= max_packets {
                return max_packets;
            }
        }
        total.min(max_packets)
    }

    /// Return IDs of all paths currently in [`PathStatus::Active`].
    pub fn active_path_ids(&self) -> Vec<PathId> {
        self.paths
            .iter()
            .filter(|p| p.status == PathStatus::Active)
            .map(|p| p.id)
            .collect()
    }

    /// Snapshot all registered paths for `packet_bytes` at `now`.
    pub fn snapshots(&self, packet_bytes: usize, now: Instant) -> Vec<PathSnapshot> {
        self.paths
            .iter()
            .map(|p| p.snapshot(packet_bytes, now))
            .collect()
    }

    /// Aggregate `(min_srtt, mean_loss_rate)` across active paths for mux RTO and adaptive FEC.
    pub fn aggregate_rtt_and_loss(&self) -> (Option<Duration>, f64) {
        let mut min_srtt: Option<Duration> = None;
        // A stripe is spread over all paths by their rates, so its loss is their mean.
        let (mut lost, mut sent) = (0.0f64, 0.0f64);
        for p in &self.paths {
            if !matches!(p.status, PathStatus::Active | PathStatus::Degraded) {
                continue;
            }
            let stats = p.cc.stats();
            if !stats.srtt.is_zero() {
                min_srtt = Some(min_srtt.map_or(stats.srtt, |cur| cur.min(stats.srtt)));
            }
            if stats.loss_rate.is_finite() {
                let rate = stats.pacing_rate_bps.max(1) as f64;
                lost += rate * stats.loss_rate;
                sent += rate;
            }
        }
        (min_srtt, if sent > 0.0 { lost / sent } else { 0.0 })
    }

    /// Summarize active/probing path counts, aggregate bandwidth, inflight, loss, and RTT.
    pub fn telemetry_summary(&self) -> PathTelemetry {
        let mut active_paths = 0usize;
        let mut probing_paths = 0usize;
        let mut total_bw_bps = 0u64;
        let mut total_inflight_bytes = 0u64;
        let mut max_loss = 0.0f64;
        let mut min_srtt: Option<Duration> = None;
        for p in &self.paths {
            match p.status {
                PathStatus::Active => active_paths += 1,
                PathStatus::Probing => probing_paths += 1,
                _ => {}
            }
            if matches!(p.status, PathStatus::Active | PathStatus::Degraded) {
                let st = p.cc.stats();
                total_bw_bps = total_bw_bps.saturating_add(st.bandwidth_bps);
                total_inflight_bytes = total_inflight_bytes.saturating_add(st.inflight_bytes);
                if st.loss_rate.is_finite() {
                    max_loss = max_loss.max(st.loss_rate);
                }
                if !st.srtt.is_zero() {
                    min_srtt = Some(min_srtt.map_or(st.srtt, |cur| cur.min(st.srtt)));
                }
            }
        }
        PathTelemetry {
            active_paths,
            probing_paths,
            total_bw_mbps: (total_bw_bps as f64) / 1_000_000.0,
            total_inflight_kb: total_inflight_bytes / 1024,
            max_loss_pct: max_loss * 100.0,
            min_srtt_ms: min_srtt.map_or(0, |d| d.as_millis() as u64),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cc::{CcPhase, OwdRateConfig, OwdRateController};
    use std::net::{IpAddr, Ipv4Addr};

    fn addr(port: u16) -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port)
    }

    struct StubCc {
        stats: CcStats,
        can_send: bool,
        next_send: Option<Instant>,
    }

    impl StubCc {
        fn new(srtt_ms: u64, queue_ms: u64, pacing_bps: u64, loss_rate: f64) -> Self {
            Self {
                stats: CcStats {
                    phase: CcPhase::Cruise,
                    srtt: Duration::from_millis(srtt_ms),
                    min_rtt: Duration::from_millis(srtt_ms),
                    queue_delay: Duration::from_millis(queue_ms),
                    bandwidth_bps: pacing_bps,
                    pacing_rate_bps: pacing_bps,
                    cwnd_bytes: 64 * 1024,
                    inflight_bytes: 0,
                    loss_rate,
                    delivered_bytes: 0,
                    lost_bytes: 0,
                },
                can_send: true,
                next_send: None,
            }
        }
    }

    impl CongestionController for StubCc {
        fn on_packet_sent(&mut self, _pkt: SentPacket) {}
        fn on_path_report(&mut self, _feedback: &PathFeedback, _now: Instant) {}
        fn on_loss_event(&mut self, _lost_bytes: u64, _now: Instant) {}
        fn can_send(&self, _now: Instant, _bytes: usize) -> bool {
            self.can_send
        }
        fn next_send_time(&self, _now: Instant) -> Option<Instant> {
            self.next_send
        }
        fn pacing_rate_bps(&self) -> u64 {
            self.stats.pacing_rate_bps
        }
        fn cwnd_bytes(&self) -> u64 {
            self.stats.cwnd_bytes
        }
        fn stats(&self) -> CcStats {
            self.stats
        }
    }

    #[test]
    fn add_remove_and_capacity_limits() {
        let now = Instant::now();
        assert!(PathId::new(MAX_PATHS as u8).is_err());

        let mut mgr = PathManager::new(Box::new(LowestRttScheduler::new()));
        for i in 0..MAX_PATHS as u8 {
            mgr.add_path(
                PathId::new(i).unwrap(),
                PathRole::Secondary,
                addr(10_000 + u16::from(i)),
                addr(20_000 + u16::from(i)),
                Box::new(OwdRateController::default()),
                now,
            )
            .unwrap();
        }
        assert_eq!(mgr.len(), MAX_PATHS);

        // Duplicate ID fails.
        assert!(
            mgr.add_path(
                PathId(0),
                PathRole::Primary,
                addr(10_000),
                addr(20_000),
                Box::new(OwdRateController::default()),
                now,
            )
            .is_err()
        );

        let removed = mgr.remove_path(PathId(5)).unwrap();
        assert_eq!(removed.id, PathId(5));
        assert_eq!(mgr.len(), MAX_PATHS - 1);
    }

    #[test]
    fn packets_beyond_every_limit_are_spread_over_the_paths() {
        let now = Instant::now();
        let mut mgr = PathManager::new(Box::new(WeightedBandwidthScheduler::new()));
        for i in 0..4u8 {
            let id = PathId::new(i).unwrap();
            mgr.add_path(
                id,
                PathRole::Secondary,
                addr(10_000 + u16::from(i)),
                addr(20_000 + u16::from(i)),
                Box::new(OwdRateController::default()),
                now,
            )
            .unwrap();
            mgr.set_status(id, PathStatus::Active);
        }
        let mut sent = [0u64; 4];
        for counter in 0..400 {
            let id = mgr.path_for_now(1440, now);
            mgr.record_tx(
                id,
                SentPacket {
                    counter,
                    bytes: 1440,
                    sent_at: now,
                    app_limited: false,
                },
            );
            sent[usize::from(id.0)] += 1;
        }
        assert_eq!(mgr.sendable_packet_budget(1440, now, 32), 0);
        assert!(sent.iter().all(|&n| n.abs_diff(100) <= 2), "{sent:?}");
    }

    #[test]
    fn sendable_budget_keeps_to_the_pacer() {
        let now = Instant::now();
        let mut mgr = PathManager::new(Box::new(LowestRttScheduler::new()));
        mgr.add_path(
            PathId(0),
            PathRole::Primary,
            addr(10_000),
            addr(20_000),
            Box::new(OwdRateController::default()),
            now,
        )
        .unwrap();
        mgr.set_status(PathId(0), PathStatus::Active);
        // The window holds hundreds of packets, one burst holds eleven.
        assert_eq!(
            mgr.sendable_packet_budget(1440, now, 1000),
            16 * 1024 / 1440
        );
    }

    #[test]
    fn sizes_field_avoids_blackholed_path() {
        let now = Instant::now();
        let mut mgr = PathManager::new(Box::new(LowestRttScheduler::new()));
        mgr.add_path(
            PathId(0),
            PathRole::Primary,
            addr(1000),
            addr(2000),
            Box::new(StubCc::new(10, 0, 10_000_000, 0.0)),
            now,
        )
        .unwrap();
        mgr.add_path(
            PathId(1),
            PathRole::Secondary,
            addr(1001),
            addr(2001),
            Box::new(StubCc::new(40, 0, 10_000_000, 0.0)),
            now,
        )
        .unwrap();
        mgr.set_status(PathId(0), PathStatus::Active);
        mgr.set_status(PathId(1), PathStatus::Active);

        // Path 0 avoids [600..=800] and >1200.
        let sizes = SizesField::new(1, 600, 800, 1200).unwrap();
        assert!(mgr.set_sizes_avoidance(PathId(0), sizes));

        // 500 bytes -> Path 0 (lower RTT).
        assert_eq!(mgr.select_path(500, now), Some(PathId(0)));
        // 700 bytes -> Path 1 (Path 0 avoids [600..=800]).
        assert_eq!(mgr.select_path(700, now), Some(PathId(1)));
        // 1300 bytes -> Path 1 (Path 0 avoids >1200).
        assert_eq!(mgr.select_path(1300, now), Some(PathId(1)));
    }

    #[test]
    fn lowest_rtt_scheduler_prefers_lower_rtt_and_tiebreaks_loss() {
        let now = Instant::now();
        let mut mgr = PathManager::new(Box::new(LowestRttScheduler::new()));
        mgr.add_path(
            PathId(0),
            PathRole::Primary,
            addr(1000),
            addr(2000),
            Box::new(StubCc::new(20, 10, 10_000_000, 0.05)), // effective 30ms, 5% loss
            now,
        )
        .unwrap();
        mgr.add_path(
            PathId(1),
            PathRole::Secondary,
            addr(1001),
            addr(2001),
            Box::new(StubCc::new(25, 5, 10_000_000, 0.01)), // effective 30ms, 1% loss
            now,
        )
        .unwrap();
        mgr.set_status(PathId(0), PathStatus::Active);
        mgr.set_status(PathId(1), PathStatus::Active);

        assert_eq!(mgr.select_path(1000, now), Some(PathId(1)));
    }

    #[test]
    fn weighted_bandwidth_scheduler_distributes_proportionally() {
        let now = Instant::now();
        let mut mgr = PathManager::new(Box::new(WeightedBandwidthScheduler::new()));
        mgr.add_path(
            PathId(0),
            PathRole::Primary,
            addr(1000),
            addr(2000),
            Box::new(StubCc::new(20, 0, 30_000_000, 0.0)), // 3x weight
            now,
        )
        .unwrap();
        mgr.add_path(
            PathId(1),
            PathRole::Secondary,
            addr(1001),
            addr(2001),
            Box::new(StubCc::new(20, 0, 10_000_000, 0.0)), // 1x weight
            now,
        )
        .unwrap();
        mgr.set_status(PathId(0), PathStatus::Active);
        mgr.set_status(PathId(1), PathStatus::Active);

        let mut p0_count = 0usize;
        let mut p1_count = 0usize;
        for _ in 0..40 {
            match mgr.select_path(1200, now) {
                Some(PathId(0)) => p0_count += 1,
                Some(PathId(1)) => p1_count += 1,
                other => panic!("unexpected selection {other:?}"),
            }
        }
        assert!(
            (25..=34).contains(&p0_count),
            "p0={p0_count}, p1={p1_count}"
        );
        assert!((6..=15).contains(&p1_count), "p0={p0_count}, p1={p1_count}");
    }

    #[test]
    fn primary_failover_scheduler_spills_on_degraded_failed_or_paced() {
        let now = Instant::now();
        let mut mgr = PathManager::new(Box::new(PrimaryFailoverScheduler::new()));
        let cc0 = OwdRateController::new(OwdRateConfig {
            initial_rate_bps: 1_000_000,
            burst_bytes: 1200,
            ..OwdRateConfig::default()
        });
        mgr.add_path(
            PathId(0),
            PathRole::Primary,
            addr(1000),
            addr(2000),
            Box::new(cc0),
            now,
        )
        .unwrap();
        mgr.add_path(
            PathId(1),
            PathRole::Secondary,
            addr(1001),
            addr(2001),
            Box::new(StubCc::new(50, 0, 5_000_000, 0.0)),
            now,
        )
        .unwrap();
        mgr.set_status(PathId(0), PathStatus::Active);
        mgr.set_status(PathId(1), PathStatus::Active);

        // Primary chosen while active & sendable.
        assert_eq!(mgr.select_path(1200, now), Some(PathId(0)));

        // Exhaust primary pacer -> spills to Secondary.
        mgr.record_tx(
            PathId(0),
            SentPacket {
                counter: 1,
                bytes: 2400,
                sent_at: now,
                app_limited: false,
            },
        );
        assert_eq!(mgr.select_path(1200, now), Some(PathId(1)));
        assert!(mgr.next_pacing_deadline(now).is_some());

        // Later when primary is Degraded or Failed -> Secondary chosen even after pacing clears.
        let later = now + Duration::from_secs(1);
        mgr.set_status(PathId(0), PathStatus::Degraded);
        assert_eq!(mgr.select_path(1200, later), Some(PathId(1)));

        mgr.set_status(PathId(0), PathStatus::Failed);
        assert_eq!(mgr.select_path(1200, later), Some(PathId(1)));
        assert_eq!(mgr.active_path_ids(), vec![PathId(1)]);
    }
}
