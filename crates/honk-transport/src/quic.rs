//! Shared QUIC transport plumbing for QUIC-based proxy protocols.
//!
//! Used by the TUIC v5, Hysteria2, and MASQUE outbounds and server inbounds.

use std::collections::HashMap;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::anyhow;
use parking_lot::Mutex as SyncMutex;
use quinn::congestion;
use quinn::{ClientConfig, Connection, RecvStream, TransportConfig, VarInt};
use tracing::warn;

pub mod boring;
pub mod defrag;
pub mod endpoint;
pub mod flow_control;
pub mod metrics;
mod packet_transport;
pub mod path_health;
pub mod stream;

pub use stream::{QuicBiStream, StreamDropGuard};

#[cfg(target_os = "linux")]
pub use endpoint::gso_transmit_segments;
pub use endpoint::{
    MAX_QUIC_GSO_SEGMENTS, OwnedTaskRuntime, clamp_quic_payload_size, client_endpoint,
    client_endpoint_for_peer, client_endpoint_with_dialer, client_endpoint_with_mtu,
    client_endpoint_with_owner_and_tasks, endpoint_config_with_mtu, marked_udp_socket,
    quic_gso_enabled, server_endpoint, server_endpoint_with,
};
#[cfg(windows)]
pub use endpoint::{client_endpoint_with_runtime, on_quic_thread, quic_thread};
pub use metrics::{
    QuicClientConnectionMonitor, QuicConnectionMonitor, QuicStatsSnapshot, monitor_quic_connection,
    quic_stats_snapshot, record_quic_path_stall, record_quic_send_timeout,
    record_quic_session_rx_drop, spawn_quic_client_connection_monitor,
};
pub use packet_transport::{
    PacketTransportEndpoint, packet_transport_endpoint, packet_transport_endpoint_with_metrics,
};
pub use path_health::spawn_quic_path_watchdog;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BbrProfile {
    #[default]
    Standard,
    Conservative,
    Aggressive,
}

impl BbrProfile {
    pub fn parse(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            Some(v) if v.eq_ignore_ascii_case("conservative") => Self::Conservative,
            Some(v) if v.eq_ignore_ascii_case("aggressive") => Self::Aggressive,
            _ => Self::Standard,
        }
    }

    fn scale(self, value: u64) -> u64 {
        match self {
            Self::Standard => value,
            Self::Conservative => value.saturating_mul(7) / 8,
            Self::Aggressive => value.saturating_mul(5) / 4,
        }
    }
}

/// Map a congestion-control name (`cubic` / `new_reno` / `bbr`, as used by
/// sing-box and dae node configs) to a quinn controller factory.
///
/// `bbr` builds quinn's original BBR or BBRv3, chosen process-wide by
/// `HONK_QUIC_BBR`. Unknown names fall back to cubic with a warning (all
/// algorithms are provided by quinn-proto itself).
pub fn congestion_factory(
    name: Option<&str>,
) -> Arc<dyn congestion::ControllerFactory + Send + Sync> {
    congestion_factory_with_bbr_profile(name, None, BbrProfile::Standard)
}

pub fn congestion_factory_with_initial_window(
    name: Option<&str>,
    initial_window: Option<u64>,
) -> Arc<dyn congestion::ControllerFactory + Send + Sync> {
    congestion_factory_with_bbr_profile(name, initial_window, BbrProfile::Standard)
}

pub fn congestion_factory_with_bbr_profile(
    name: Option<&str>,
    initial_window: Option<u64>,
    bbr_profile: BbrProfile,
) -> Arc<dyn congestion::ControllerFactory + Send + Sync> {
    match name.unwrap_or("cubic") {
        "cubic" => {
            let mut cfg = congestion::CubicConfig::default();
            if let Some(window) = initial_window {
                cfg.initial_window(window);
            }
            Arc::new(cfg)
        }
        "new_reno" => {
            let mut cfg = congestion::NewRenoConfig::default();
            if let Some(window) = initial_window {
                cfg.initial_window(window);
            }
            Arc::new(cfg)
        }
        "bbr" => {
            let effective_iw = initial_window.map(|w| bbr_profile.scale(w));
            let base: Arc<dyn congestion::ControllerFactory + Send + Sync> = match *BBR_VARIANT {
                BbrVariant::V1 => {
                    let mut cfg = congestion::BbrConfig::default();
                    if let Some(window) = effective_iw {
                        cfg.initial_window(window);
                    }
                    Arc::new(cfg)
                }
                BbrVariant::V3 => {
                    let mut cfg = congestion::Bbr3Config::default();
                    cfg.initial_window(
                        effective_iw.unwrap_or_else(|| bbr_profile.scale(64 * 1024)),
                    );
                    Arc::new(cfg)
                }
            };
            if bbr_profile == BbrProfile::Standard {
                base
            } else {
                Arc::new(BbrProfileFactory {
                    inner: base,
                    profile: bbr_profile,
                })
            }
        }
        other => {
            warn!("unknown QUIC congestion control '{other}', falling back to cubic");
            Arc::new(congestion::CubicConfig::default())
        }
    }
}

struct BbrProfileFactory {
    inner: Arc<dyn congestion::ControllerFactory + Send + Sync>,
    profile: BbrProfile,
}

impl congestion::ControllerFactory for BbrProfileFactory {
    fn build(self: Arc<Self>, now: Instant, current_mtu: u16) -> Box<dyn congestion::Controller> {
        Box::new(BbrProfileController {
            inner: Arc::clone(&self.inner).build(now, current_mtu),
            profile: self.profile,
        })
    }
}

struct BbrProfileController {
    inner: Box<dyn congestion::Controller>,
    profile: BbrProfile,
}

// Every callback with a default body is forwarded: BBR builds its model from them.
impl congestion::Controller for BbrProfileController {
    fn on_sent(&mut self, now: Instant, bytes: u64, last_packet_number: u64) {
        self.inner.on_sent(now, bytes, last_packet_number);
    }

    fn on_end_acks(
        &mut self,
        now: Instant,
        in_flight: u64,
        app_limited: bool,
        largest_packet_num_acked: Option<u64>,
    ) {
        self.inner
            .on_end_acks(now, in_flight, app_limited, largest_packet_num_acked);
    }

    fn on_packet_sent(&mut self, now: Instant, bytes: u16, pn: u64, space: quinn_proto::SpaceId) {
        self.inner.on_packet_sent(now, bytes, pn, space);
    }

    fn on_packet_acked(
        &mut self,
        now: Instant,
        sent: Instant,
        bytes: u16,
        pn: u64,
        space: quinn_proto::SpaceId,
        app_limited: bool,
        rtt: &quinn_proto::RttEstimator,
    ) {
        self.inner
            .on_packet_acked(now, sent, bytes, pn, space, app_limited, rtt);
    }

    fn on_packet_lost(&mut self, now: Instant, bytes: u16, pn: u64, space: quinn_proto::SpaceId) {
        self.inner.on_packet_lost(now, bytes, pn, space);
    }

    fn on_ecn_congestion(
        &mut self,
        now: Instant,
        sent: Instant,
        largest_pn: u64,
        space: quinn_proto::SpaceId,
    ) {
        self.inner.on_ecn_congestion(now, sent, largest_pn, space);
    }

    fn on_cwnd_limited(&mut self) {
        self.inner.on_cwnd_limited();
    }

    fn on_ack(
        &mut self,
        now: Instant,
        sent: Instant,
        bytes: u64,
        app_limited: bool,
        rtt: &quinn_proto::RttEstimator,
    ) {
        self.inner.on_ack(now, sent, bytes, app_limited, rtt);
    }

    fn on_congestion_event(
        &mut self,
        now: Instant,
        sent: Instant,
        is_persistent_congestion: bool,
        lost_bytes: u64,
    ) {
        self.inner
            .on_congestion_event(now, sent, is_persistent_congestion, lost_bytes);
    }

    fn on_mtu_update(&mut self, new_mtu: u16) {
        self.inner.on_mtu_update(new_mtu);
    }

    fn window(&self) -> u64 {
        self.profile.scale(self.inner.window()).max(4 * 1200)
    }

    fn metrics(&self) -> congestion::ControllerMetrics {
        let mut metrics = self.inner.metrics();
        metrics.congestion_window = self.profile.scale(metrics.congestion_window).max(4 * 1200);
        metrics.pacing_rate = metrics
            .pacing_rate
            .map(|r| self.profile.scale(r).max(65_536 * 8));
        metrics.pacer_rate = metrics
            .pacer_rate
            .map(|r| self.profile.scale(r).max(65_536));
        metrics
    }

    fn clone_box(&self) -> Box<dyn congestion::Controller> {
        Box::new(Self {
            inner: self.inner.clone_box(),
            profile: self.profile,
        })
    }

    fn initial_window(&self) -> u64 {
        self.profile
            .scale(self.inner.initial_window())
            .max(4 * 1200)
    }

    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> {
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BbrVariant {
    V1,
    V3,
}

/// quinn's original BBR ignores loss, and quinn-proto ≥0.11.16 receivers abort
/// its uploads on high-BDP paths ("too many gaps in stream buffer"). On real
/// Hysteria2 paths it delivered the same upload rate as BBRv3 while losing
/// over half of what it sent, so BBRv3 is the default and `v1` stays a fallback.
const DEFAULT_BBR: BbrVariant = BbrVariant::V3;

/// `HONK_QUIC_BBR=v1|v3`, read once; any other value warns and keeps the default.
static BBR_VARIANT: LazyLock<BbrVariant> = LazyLock::new(|| match std::env::var("HONK_QUIC_BBR") {
    Ok(value) if !value.trim().is_empty() => parse_bbr_variant(&value).unwrap_or_else(|| {
        warn!(value = %value, "unrecognized HONK_QUIC_BBR, using the default BBR");
        DEFAULT_BBR
    }),
    _ => DEFAULT_BBR,
});

fn parse_bbr_variant(value: &str) -> Option<BbrVariant> {
    match value.trim() {
        value if value.eq_ignore_ascii_case("v1") => Some(BbrVariant::V1),
        value if value.eq_ignore_ascii_case("v3") => Some(BbrVariant::V3),
        _ => None,
    }
}

/// HKDF-Expand-Label (RFC 8446 §7.1) with the empty context QUIC uses
/// (RFC 9001 §5.1); `label` excludes the `tls13 ` prefix. Labels over 249
/// bytes and outputs over 65535 bytes do not fit the encoding.
pub fn hkdf_expand_label<H: hkdf::HmacImpl>(
    prk: &hkdf::GenericHkdf<H>,
    label: &[u8],
    out: &mut [u8],
) -> Result<(), hkdf::InvalidLength> {
    const PREFIX: &[u8] = b"tls13 ";
    let length = u16::try_from(out.len()).map_err(|_| hkdf::InvalidLength)?;
    let label_len = u8::try_from(PREFIX.len() + label.len()).map_err(|_| hkdf::InvalidLength)?;
    prk.expand_multi_info(
        &[&length.to_be_bytes(), &[label_len], PREFIX, label, &[0]],
        out,
    )
}

/// Fixed-rate "brutal" sender (hysteria2 parity): paces at a constant rate
/// and ignores loss entirely. The pacer releases packets at `rate`, and the
/// window of `rate × RTT` bounds the data in flight — the same shape as
/// apernet's brutal sender, whose congestion window is `SendBPS × RTT`.
#[derive(Debug)]
pub struct BrutalConfig {
    /// Target send rate in bytes per second.
    bytes_per_second: u64,
}

impl BrutalConfig {
    /// Build a factory for a target rate in bits per second (hysteria2
    /// bandwidth configs are in bps; 1 Mbps = 1e6 bps).
    pub fn from_bps(bps: u64) -> Self {
        Self {
            bytes_per_second: bps / 8,
        }
    }
}

impl congestion::ControllerFactory for BrutalConfig {
    fn build(self: Arc<Self>, now: Instant, current_mtu: u16) -> Box<dyn congestion::Controller> {
        Box::new(Brutal::new(self.bytes_per_second, current_mtu, now))
    }
}

const BRUTAL_WINDOW_SECS: usize = 5;
const BRUTAL_MIN_ACK_RATE: f64 = 0.2;
const BRUTAL_MIN_SAMPLE_BYTES: u64 = 60_000;

#[derive(Debug, Clone, Copy, Default)]
struct BrutalSlot {
    sec: u64,
    acked: u64,
    lost: u64,
}

#[derive(Debug, Clone)]
struct Brutal {
    /// Target send rate, bytes per second.
    rate: u64,
    /// Latest smoothed RTT estimate.
    rtt: Duration,
    mtu: u16,
    epoch: Instant,
    last_sec: u64,
    slots: [BrutalSlot; BRUTAL_WINDOW_SECS],
}

impl Brutal {
    fn new(rate: u64, mtu: u16, now: Instant) -> Self {
        Self {
            rate,
            // RFC 9002 initial RTT; refined by the first ACK.
            rtt: Duration::from_millis(333),
            mtu,
            epoch: now,
            last_sec: 0,
            slots: [BrutalSlot::default(); BRUTAL_WINDOW_SECS],
        }
    }

    fn record_ack_bytes(&mut self, now: Instant, bytes: u64) {
        let slot = self.slot_mut(now);
        slot.acked = slot.acked.saturating_add(bytes);
    }

    fn slot_mut(&mut self, now: Instant) -> &mut BrutalSlot {
        let sec = now.saturating_duration_since(self.epoch).as_secs();
        if sec > self.last_sec {
            self.last_sec = sec;
        }
        let idx = (sec as usize) % BRUTAL_WINDOW_SECS;
        if self.slots[idx].sec != sec {
            self.slots[idx] = BrutalSlot {
                sec,
                acked: 0,
                lost: 0,
            };
        }
        &mut self.slots[idx]
    }

    /// Compensate for packet loss over the last 5 seconds by dividing target
    /// rate by the observed ACK rate (clamped to `[0.2, 1.0]`, i.e. at most 5x),
    /// matching apernet Hysteria2 Brutal (#78 P1-7).
    fn effective_rate(&self, base_rate: u64) -> u64 {
        let mut acked = 0u64;
        let mut lost = 0u64;
        for slot in &self.slots {
            if self.last_sec.saturating_sub(slot.sec) < BRUTAL_WINDOW_SECS as u64 {
                acked = acked.saturating_add(slot.acked);
                lost = lost.saturating_add(slot.lost);
            }
        }
        let total = acked.saturating_add(lost);
        if lost == 0 || total < BRUTAL_MIN_SAMPLE_BYTES {
            return base_rate;
        }
        let ack_rate = (acked as f64 / total as f64).clamp(BRUTAL_MIN_ACK_RATE, 1.0);
        ((base_rate as f64 / ack_rate).round() as u64).max(base_rate)
    }

    #[cfg(test)]
    fn bdp(&self) -> u64 {
        self.bdp_for(self.rate)
    }

    fn bdp_for(&self, rate: u64) -> u64 {
        (u128::from(rate).saturating_mul(self.rtt.as_micros()) / 1_000_000)
            .min(u128::from(u64::MAX)) as u64
    }

    fn window_for(&self, rate: u64) -> u64 {
        let effective = self.effective_rate(rate);
        self.bdp_for(effective).max(10 * u64::from(self.mtu))
    }

    fn metrics_for(&self, rate: u64) -> congestion::ControllerMetrics {
        let effective = self.effective_rate(rate);
        // ControllerMetrics is #[non_exhaustive]: no struct literals outside
        // the crate, mutate a default value instead.
        let mut metrics = congestion::ControllerMetrics::default();
        metrics.congestion_window = self.window_for(rate);
        metrics.pacing_rate = Some(effective.saturating_mul(8));
        metrics.pacer_rate = Some(effective);
        metrics
    }
}

impl congestion::Controller for Brutal {
    fn on_ack(
        &mut self,
        now: Instant,
        _sent: Instant,
        bytes: u64,
        _app_limited: bool,
        rtt: &quinn_proto::RttEstimator,
    ) {
        self.rtt = rtt.get();
        self.record_ack_bytes(now, bytes);
    }

    /// Brutal never slows down for loss — instead it tracks lost bytes to
    /// compensate the send rate so delivered throughput tracks the target rate.
    fn on_congestion_event(
        &mut self,
        now: Instant,
        _sent: Instant,
        _is_persistent_congestion: bool,
        lost_bytes: u64,
    ) {
        let slot = self.slot_mut(now);
        slot.lost = slot.lost.saturating_add(lost_bytes);
    }

    fn on_mtu_update(&mut self, new_mtu: u16) {
        self.mtu = new_mtu;
    }

    fn window(&self) -> u64 {
        self.window_for(self.rate)
    }

    fn metrics(&self) -> congestion::ControllerMetrics {
        self.metrics_for(self.rate)
    }

    fn clone_box(&self) -> Box<dyn congestion::Controller> {
        Box::new(self.clone())
    }

    fn initial_window(&self) -> u64 {
        10 * u64::from(self.mtu)
    }

    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> {
        self
    }
}

/// Dynamic congestion factory for Hysteria2: starts in fixed-rate Brutal mode
/// and applies server `Hysteria-CC-RX` (`auto` -> BBR fallback, or `min(tx, rx)`).
pub struct Hy2CongestionConfig {
    configured_bytes_per_second: u64,
    bbr: Arc<dyn congestion::ControllerFactory + Send + Sync>,
    latest_rate: SyncMutex<Option<Arc<AtomicU64>>>,
}

impl std::fmt::Debug for Hy2CongestionConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hy2CongestionConfig")
            .field(
                "configured_bytes_per_second",
                &self.configured_bytes_per_second,
            )
            .finish_non_exhaustive()
    }
}

impl Hy2CongestionConfig {
    pub fn from_bps_with_bbr_profile(bps: u64, bbr_profile: BbrProfile) -> Self {
        Self {
            configured_bytes_per_second: bps / 8,
            bbr: congestion_factory_with_bbr_profile(Some("bbr"), Some(256 * 1024), bbr_profile),
            latest_rate: SyncMutex::new(None),
        }
    }

    pub fn take_connection_rate(&self) -> Option<Arc<AtomicU64>> {
        self.latest_rate.lock().take()
    }
}

impl congestion::ControllerFactory for Hy2CongestionConfig {
    fn build(self: Arc<Self>, now: Instant, current_mtu: u16) -> Box<dyn congestion::Controller> {
        let rate = Arc::new(AtomicU64::new(self.configured_bytes_per_second));
        *self.latest_rate.lock() = Some(Arc::clone(&rate));
        Box::new(Hy2Controller {
            rate,
            brutal: Brutal::new(self.configured_bytes_per_second, current_mtu, now),
            bbr: Arc::clone(&self.bbr).build(now, current_mtu),
        })
    }
}

struct Hy2Controller {
    /// Target Brutal bytes/s; `0` delegates congestion control to BBR.
    rate: Arc<AtomicU64>,
    brutal: Brutal,
    bbr: Box<dyn congestion::Controller>,
}

impl congestion::Controller for Hy2Controller {
    fn on_sent(&mut self, now: Instant, bytes: u64, last_packet_number: u64) {
        self.bbr.on_sent(now, bytes, last_packet_number);
    }

    fn on_ack(
        &mut self,
        now: Instant,
        sent: Instant,
        bytes: u64,
        app_limited: bool,
        rtt: &quinn_proto::RttEstimator,
    ) {
        self.brutal.on_ack(now, sent, bytes, app_limited, rtt);
        self.bbr.on_ack(now, sent, bytes, app_limited, rtt);
    }

    fn on_end_acks(
        &mut self,
        now: Instant,
        in_flight: u64,
        app_limited: bool,
        largest_packet_num_acked: Option<u64>,
    ) {
        self.bbr
            .on_end_acks(now, in_flight, app_limited, largest_packet_num_acked);
    }

    fn on_packet_sent(&mut self, now: Instant, bytes: u16, pn: u64, space: quinn_proto::SpaceId) {
        self.bbr.on_packet_sent(now, bytes, pn, space);
    }

    fn on_packet_acked(
        &mut self,
        now: Instant,
        sent: Instant,
        bytes: u16,
        pn: u64,
        space: quinn_proto::SpaceId,
        app_limited: bool,
        rtt: &quinn_proto::RttEstimator,
    ) {
        self.bbr
            .on_packet_acked(now, sent, bytes, pn, space, app_limited, rtt);
    }

    fn on_packet_lost(&mut self, now: Instant, bytes: u16, pn: u64, space: quinn_proto::SpaceId) {
        self.bbr.on_packet_lost(now, bytes, pn, space);
    }

    fn on_ecn_congestion(
        &mut self,
        now: Instant,
        sent: Instant,
        largest_pn: u64,
        space: quinn_proto::SpaceId,
    ) {
        self.bbr.on_ecn_congestion(now, sent, largest_pn, space);
    }

    fn on_cwnd_limited(&mut self) {
        self.bbr.on_cwnd_limited();
    }

    fn on_congestion_event(
        &mut self,
        now: Instant,
        sent: Instant,
        is_persistent_congestion: bool,
        lost_bytes: u64,
    ) {
        self.brutal
            .on_congestion_event(now, sent, is_persistent_congestion, lost_bytes);
        self.bbr
            .on_congestion_event(now, sent, is_persistent_congestion, lost_bytes);
    }

    fn on_mtu_update(&mut self, new_mtu: u16) {
        self.brutal.on_mtu_update(new_mtu);
        self.bbr.on_mtu_update(new_mtu);
    }

    fn window(&self) -> u64 {
        let rate = self.rate.load(Ordering::Relaxed);
        if rate > 0 {
            self.brutal.window_for(rate)
        } else {
            self.bbr.window()
        }
    }

    fn metrics(&self) -> congestion::ControllerMetrics {
        let rate = self.rate.load(Ordering::Relaxed);
        if rate > 0 {
            self.brutal.metrics_for(rate)
        } else {
            self.bbr.metrics()
        }
    }

    fn clone_box(&self) -> Box<dyn congestion::Controller> {
        Box::new(Self {
            rate: Arc::clone(&self.rate),
            brutal: self.brutal.clone(),
            bbr: self.bbr.clone_box(),
        })
    }

    fn initial_window(&self) -> u64 {
        let rate = self.rate.load(Ordering::Relaxed);
        if rate > 0 {
            self.brutal.initial_window()
        } else {
            self.bbr.initial_window()
        }
    }

    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> {
        self
    }
}

pub const QUIC_SAMPLE_INTERVAL: Duration = Duration::from_secs(1);
/// Connection-wide QUIC delivery progress. Quinn statistics are sampled at
/// most once per second, shared by packet sends, completions and the
/// watchdog's tick.
#[derive(Debug)]
pub struct QuicPathHealth {
    ack_state: AtomicU64,
    last_acked_packets: AtomicU64,
    sampled_acked_packets: AtomicU64,
    sampled_sent_ack_eliciting_packets: AtomicU64,
    waiting_sent_baseline: AtomicU64,
    waiting_acked_baseline: AtomicU64,
    unacked_since_ms: AtomicU64,
    last_sample_ms: AtomicU64,
    send_timeout_ms: AtomicU64,
    path_stall_timeout_ms: AtomicU64,
    path_stalled: AtomicBool,
    telemetry_enabled: AtomicBool,
}

#[derive(Debug, Default)]
pub struct AdaptiveFlowProfile {
    pub connection_receive_floor: u64,
    pub stream_receive_floor: u64,
    pub send_floor: u64,
    pub last_connection_receive_adjust_ms: Option<u64>,
    pub last_stream_receive_adjust_ms: Option<u64>,
    pub last_send_adjust_ms: Option<u64>,
}

#[derive(Debug, Default)]
pub struct AdaptiveFlowProfiles(SyncMutex<[AdaptiveFlowProfile; 2]>);

#[derive(Debug, Default)]
struct QuicMetricTotals {
    sent_packets: AtomicU64,
    ack_frames: AtomicU64,
    lost_packets: AtomicU64,
    sent_plpmtud_probes: AtomicU64,
    lost_plpmtud_probes: AtomicU64,
    black_holes: AtomicU64,
    congestion_events: AtomicU64,
    flow_received_bytes: AtomicU64,
    flow_sent_bytes: AtomicU64,
    tx_bytes: AtomicU64,
    rx_bytes: AtomicU64,
    tx_datagrams: AtomicU64,
    rx_datagrams: AtomicU64,
    tx_ios: AtomicU64,
    rx_ios: AtomicU64,
    transport_tx_would_block: AtomicU64,
    transport_rx_drops: AtomicU64,
    transport_tx_drops: AtomicU64,
    session_rx_drops: AtomicU64,
    send_timeouts: AtomicU64,
    path_stalls: AtomicU64,
}

#[derive(Debug)]
struct QuicMetricEntry {
    stats: quinn::ConnectionStats,
}

#[derive(Debug, Default)]
struct QuicMetrics {
    entries: SyncMutex<HashMap<u64, QuicMetricEntry>>,
    next_id: AtomicU64,
    totals: QuicMetricTotals,
}

#[derive(Debug, Default)]
struct QuicMetricTracker {
    id: Option<u64>,
    closed_received_bytes: Option<u64>,
    finished: bool,
}

/// Caller-tunable options for [`client_config`]. Everything defaults to the
/// quinn/cubic behavior; protocol handlers override only what they need.
#[derive(Clone, Default)]
pub struct QuicClientOptions {
    /// Congestion controller; `None` = cubic. Use [`congestion_factory`] for
    /// named algorithms or [`BrutalConfig`] for hysteria2's fixed-rate sender.
    pub congestion: Option<Arc<dyn congestion::ControllerFactory + Send + Sync>>,
    /// QUIC keep-alive interval.
    pub keep_alive: Option<Duration>,
    /// Initial per-stream receive window, bytes.
    pub stream_receive_window: Option<u64>,
    /// Initial connection-level receive window, bytes.
    pub conn_receive_window: Option<u64>,
    /// Disable QUIC path MTU discovery.
    pub disable_mtu_discovery: bool,
    /// UDP payload size (NOT link MTU): applied as the send-side
    /// `initial_mtu` and the PMTUD upper bound; the endpoint's
    /// `max_udp_payload_size` (receive advertisement) is set separately by
    /// the protocol handler from the same node field.
    pub max_udp_payload_size: Option<u16>,
    /// Optional initial RTT estimate before the first ACK arrives.
    pub initial_rtt: Option<Duration>,
    /// Optional SubjectPublicKeyInfo (SPKI) SHA-256 pin (Cloudflare WARP MASQUE).
    pub pin_spki_sha256: Option<[u8; 32]>,
    /// Optional mTLS client certificate PEM.
    pub client_cert_pem: Option<Vec<u8>>,
    /// Optional mTLS client private key PEM.
    pub client_key_pem: Option<Vec<u8>>,
}

impl QuicClientOptions {
    /// Options with a named congestion controller (`cubic`/`new_reno`/`bbr`).
    pub fn with_congestion(name: Option<&str>) -> Self {
        Self {
            congestion: Some(congestion_factory(name)),
            ..Default::default()
        }
    }
}

/// Names the session tickets a connection may resume. A resumed session skips certificate checks,
/// so everything that decides whom the client trusts is part of the name.
fn ticket_key(node: &honk_config::node::Node, alpn_wire: &[u8], trust: &[&[u8]]) -> String {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    for part in std::iter::once(&alpn_wire).chain(trust) {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part);
    }
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!(
        "{}|{}|{}|{digest}",
        node.host(),
        node.port,
        node.tls_server_name()
    )
}

/// Assemble a quinn [`ClientConfig`] for a proxy protocol.
///
/// - `alpn`: ALPN protocol list required by the protocol (TUIC: `tuic`,
///   Hysteria2: `h3`).
/// - `options`: transport tuning, see [`QuicClientOptions`].
///
/// TLS is the BoringSSL backend in [`crate::quic::boring`] (Chrome fingerprint
/// when `tls_implementation = "utls"`, ECH when the node carries one —
/// static config, or DNS HTTPS-RR discovery when only `ech_enabled` is set,
/// pinSHA256 when `tls_pin_sha256` is set).
pub async fn client_config(
    node: &honk_config::node::Node,
    alpn: &[&[u8]],
    options: QuicClientOptions,
) -> anyhow::Result<ClientConfig> {
    let tls = node.tls().ok_or_else(|| {
        anyhow!(
            "node '{}' protocol '{}' has no QUIC TLS configuration",
            node.name,
            node.protocol().as_str()
        )
    })?;
    let is_generic_quic = node
        .transport()
        .is_some_and(|transport| transport.transport == "quic");
    if !tls.alpn.is_empty()
        && !is_generic_quic
        && node.masque().is_none()
        && !(node.is_xhttp() && tls.alpn.len() == 1 && tls.alpn[0] == "h3")
    {
        return Err(honk_config::ConfigError::Validation(
            "TCP TLS ALPN is unsupported for QUIC; use protocol-specific ALPN".into(),
        )
        .into());
    }
    let alpn_wire = alpn
        .iter()
        .flat_map(|p| std::iter::once(p.len() as u8).chain(p.iter().copied()))
        .collect::<Vec<u8>>();
    let ech = match crate::tls::load_ech_config_list(node)? {
        Some(list) => Some(Arc::new(list)),
        None if tls.uses_ech_discovery() => {
            let name = node.tls_server_name();
            let ech = crate::tls::discover_ech_config(&name)
                .await
                .ok_or_else(|| {
                    anyhow!(
                        "ECH enabled for '{name}' but DNS HTTPS-RR discovery failed or returned no ECHConfigList; refusing plaintext SNI fallback"
                    )
                })?;
            Some(Arc::new(ech))
        }
        None => None,
    };
    let pin_sha256 = tls
        .pin_sha256
        .as_deref()
        .map(|pin| {
            crate::tls::parse_pin_sha256(pin).ok_or_else(|| {
                anyhow!(
                    "node '{}': invalid tls_pin_sha256 (expected 64 hex chars)",
                    node.name
                )
            })
        })
        .transpose()?;
    let utls_profile = crate::tls::effective_utls_profile(tls.utls_fingerprint.as_deref())?;
    let ca_pem = crate::tls::load_pem_bundle(
        &node.name,
        &tls.certificate,
        tls.certificate_path.as_deref(),
        "certificate",
    )?;
    let (client_cert_pem, client_key_pem) = match (options.client_cert_pem, options.client_key_pem)
    {
        (Some(cert), Some(key)) => (Some(cert), Some(key)),
        _ => {
            let cert = crate::tls::load_pem_bundle(
                &node.name,
                &tls.client_certificate,
                tls.client_certificate_path.as_deref(),
                "client_certificate",
            )?;
            let key = crate::tls::load_pem_bundle(
                &node.name,
                &tls.client_key,
                tls.client_key_path.as_deref(),
                "client_key",
            )?;
            if cert.is_some() != key.is_some() {
                anyhow::bail!(
                    "node '{}': TLS mTLS requires both client_certificate and client_key",
                    node.name
                );
            }
            (cert, key)
        }
    };
    let ticket_key = ticket_key(
        node,
        &alpn_wire,
        &[
            &[
                u8::from(tls.skip_cert_verify),
                u8::from(tls.disable_sni),
                u8::from(utls_profile.is_enabled()),
            ],
            pin_sha256.as_ref().map_or(&[][..], |pin| pin.as_slice()),
            options
                .pin_spki_sha256
                .as_ref()
                .map_or(&[][..], |pin| pin.as_slice()),
            ca_pem.as_deref().unwrap_or_default(),
            client_cert_pem.as_deref().unwrap_or_default(),
            client_key_pem.as_deref().unwrap_or_default(),
            ech.as_ref().map_or(&[][..], |ech| ech.as_slice()),
        ],
    );
    let crypto =
        crate::quic::boring::BoringQuicClientConfig::new(crate::quic::boring::BoringQuicOptions {
            alpn_wire,
            skip_cert_verify: tls.skip_cert_verify,
            disable_sni: tls.disable_sni,
            chrome: utls_profile.is_enabled(),
            utls_profile: Some(utls_profile),
            ech_config_list: ech,
            pin_sha256,
            pin_spki_sha256: options.pin_spki_sha256,
            ca_pem,
            client_cert_pem,
            client_key_pem,
            key_exchange_groups: tls.key_exchange_groups.clone(),
            ticket_key: Some(ticket_key),
        })?;
    let mut cfg = ClientConfig::new(Arc::new(crypto));
    let mut transport = TransportConfig::default();
    transport
        .congestion_controller_factory(
            options
                .congestion
                .unwrap_or_else(|| congestion_factory(None)),
        )
        .initial_rtt(
            options
                .initial_rtt
                .unwrap_or_else(|| Duration::from_millis(50)),
        )
        // Match concord's peer-bounded send / quic-go: let the peer's flow-control
        // credit bound in-flight bytes instead of a fixed local send_window cap.
        .send_window(u64::MAX)
        // Pin QUIC transport defaults explicitly instead of inheriting quinn's
        // 100 bidi stream cap / implicit idle timeout / datagram buffer.
        .max_concurrent_bidi_streams(VarInt::from_u32(4096))
        .max_concurrent_uni_streams(VarInt::from_u32(4096))
        .max_idle_timeout(Some(Duration::from_secs(30).try_into()?))
        .datagram_receive_buffer_size(Some(2 * 1024 * 1024));
    if let Some(w) = options.stream_receive_window {
        transport.stream_receive_window(VarInt::from_u64(w)?);
    }
    if let Some(w) = options.conn_receive_window {
        transport.receive_window(VarInt::from_u64(w)?);
        transport.receive_window_autotune(Some(VarInt::from_u64(
            w.max(flow_control::FLOW_CONTROL_MAX_WINDOW),
        )?));
    }
    if let Some(mtu) = options.max_udp_payload_size {
        let mtu = clamp_quic_payload_size(mtu);
        transport.initial_mtu(mtu);
        if !options.disable_mtu_discovery {
            let mut mtud = quinn::MtuDiscoveryConfig::default();
            mtud.upper_bound(mtu);
            transport.mtu_discovery_config(Some(mtud));
        }
    } else {
        // Match quic-go / endpoint.rs PPPoE-safe default instead of Quinn's 1200 B.
        transport.initial_mtu(1252);
    }
    if options.disable_mtu_discovery {
        transport.mtu_discovery_config(None);
    }
    if let Some(ka) = options.keep_alive {
        transport.keep_alive_interval(Some(ka));
    }
    cfg.transport_config(Arc::new(transport));
    Ok(cfg)
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub async fn recv_read_exact(recv: &mut RecvStream, buf: &mut [u8]) -> io::Result<()> {
    recv.read_exact(buf)
        .await
        .map_err(|e| io::Error::new(io::ErrorKind::UnexpectedEof, e))
}

pub async fn survives_auth_close_window(conn: &Connection) -> bool {
    let wait = (2 * conn.rtt()).max(Duration::from_millis(2));
    tokio::select! {
        _ = conn.closed() => false,
        _ = tokio::time::sleep(wait) => conn.close_reason().is_none(),
    }
}

#[cfg(test)]
mod path_health_tests;

#[cfg(any(test, feature = "test_util"))]
pub mod testutil;

#[cfg(test)]
mod brutal_tests;

#[cfg(test)]
mod label_tests {
    use hkdf::Hkdf;
    use sha2::Sha256;

    #[test]
    fn hkdf_expand_label_rejects_labels_beyond_the_encoding() {
        let prk = Hkdf::<Sha256>::from_prk(&[7; 32]).unwrap();
        let mut out = [0; 16];
        assert!(super::hkdf_expand_label(&prk, &[b'a'; 249], &mut out).is_ok());
        assert!(super::hkdf_expand_label(&prk, &[b'a'; 250], &mut out).is_err());
    }

    #[test]
    fn bbr_wrappers_forward_all_callbacks() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
        use std::time::Instant;

        #[derive(Clone, Default)]
        struct RecordingController {
            sent: Arc<AtomicUsize>,
            end_acks: Arc<AtomicUsize>,
            packet_sent: Arc<AtomicUsize>,
            packet_lost: Arc<AtomicUsize>,
            ecn: Arc<AtomicUsize>,
            cwnd_limited: Arc<AtomicUsize>,
            congestion_events: Arc<AtomicUsize>,
            mtu_updates: Arc<AtomicUsize>,
        }

        impl quinn::congestion::Controller for RecordingController {
            fn on_sent(&mut self, _now: Instant, _bytes: u64, _last_pn: u64) {
                self.sent.fetch_add(1, Ordering::Relaxed);
            }

            fn on_end_acks(
                &mut self,
                _now: Instant,
                _in_flight: u64,
                _app_limited: bool,
                _largest_pn: Option<u64>,
            ) {
                self.end_acks.fetch_add(1, Ordering::Relaxed);
            }

            fn on_packet_sent(
                &mut self,
                _now: Instant,
                _bytes: u16,
                _pn: u64,
                _space: quinn_proto::SpaceId,
            ) {
                self.packet_sent.fetch_add(1, Ordering::Relaxed);
            }

            fn on_packet_lost(
                &mut self,
                _now: Instant,
                _bytes: u16,
                _pn: u64,
                _space: quinn_proto::SpaceId,
            ) {
                self.packet_lost.fetch_add(1, Ordering::Relaxed);
            }

            fn on_ecn_congestion(
                &mut self,
                _now: Instant,
                _sent: Instant,
                _largest_pn: u64,
                _space: quinn_proto::SpaceId,
            ) {
                self.ecn.fetch_add(1, Ordering::Relaxed);
            }

            fn on_cwnd_limited(&mut self) {
                self.cwnd_limited.fetch_add(1, Ordering::Relaxed);
            }

            fn on_congestion_event(
                &mut self,
                _now: Instant,
                _sent: Instant,
                _is_persistent_congestion: bool,
                _lost_bytes: u64,
            ) {
                self.congestion_events.fetch_add(1, Ordering::Relaxed);
            }

            fn on_mtu_update(&mut self, _new_mtu: u16) {
                self.mtu_updates.fetch_add(1, Ordering::Relaxed);
            }

            fn window(&self) -> u64 {
                99_999
            }

            fn clone_box(&self) -> Box<dyn quinn::congestion::Controller> {
                Box::new(self.clone())
            }

            fn initial_window(&self) -> u64 {
                12_000
            }

            fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> {
                self
            }
        }

        let now = Instant::now();
        type Wrap = fn(RecordingController, Instant) -> Box<dyn quinn::congestion::Controller>;
        let hy2: Wrap = |bbr, now| {
            Box::new(super::Hy2Controller {
                rate: Arc::new(AtomicU64::new(0)),
                brutal: super::Brutal::new(0, 1200, now),
                bbr: Box::new(bbr),
            })
        };
        let profile: Wrap = |bbr, _| {
            Box::new(super::BbrProfileController {
                inner: Box::new(bbr),
                profile: super::BbrProfile::Standard,
            })
        };
        for wrap in [hy2, profile] {
            let rec = RecordingController::default();
            let mut controller = wrap(rec.clone(), now);

            controller.on_sent(now, 1200, 1);
            controller.on_packet_sent(now, 1200, 1, quinn_proto::SpaceId::Data);
            controller.on_end_acks(now, 1200, false, Some(1));
            controller.on_packet_lost(now, 1200, 1, quinn_proto::SpaceId::Data);
            controller.on_ecn_congestion(now, now, 1, quinn_proto::SpaceId::Data);
            controller.on_cwnd_limited();
            controller.on_congestion_event(now, now, false, 1200);
            controller.on_mtu_update(1452);

            assert_eq!(rec.sent.load(Ordering::Relaxed), 1);
            assert_eq!(rec.packet_sent.load(Ordering::Relaxed), 1);
            assert_eq!(rec.end_acks.load(Ordering::Relaxed), 1);
            assert_eq!(rec.packet_lost.load(Ordering::Relaxed), 1);
            assert_eq!(rec.ecn.load(Ordering::Relaxed), 1);
            assert_eq!(rec.cwnd_limited.load(Ordering::Relaxed), 1);
            assert_eq!(rec.congestion_events.load(Ordering::Relaxed), 1);
            assert_eq!(rec.mtu_updates.load(Ordering::Relaxed), 1);
            assert_eq!(controller.window(), 99_999);
        }
    }

    #[test]
    fn a_ticket_is_never_shared_between_different_trust_settings() {
        let node = honk_config::node::Node::default();
        let key = |verify: &[u8], pin: &[u8]| super::ticket_key(&node, b"\x02h3", &[verify, pin]);
        let checked = key(&[0], &[]);
        assert_eq!(checked, key(&[0], &[]));
        assert_ne!(checked, key(&[1], &[]));
        assert_ne!(checked, key(&[0], &[7; 32]));
        // The parts are delimited, so moving a byte between them changes the name.
        assert_ne!(key(&[0, 1], &[2]), key(&[0], &[1, 2]));
    }

    #[test]
    fn hy2_congestion_config_bbr_fallback_uses_256k_initial_window() {
        use std::sync::Arc;
        use std::time::Instant;

        use quinn::congestion::ControllerFactory;

        let now = Instant::now();
        let build = |profile| {
            Arc::new(super::Hy2CongestionConfig::from_bps_with_bbr_profile(
                0, profile,
            ))
            .build(now, 1252)
        };
        let std_cc = build(super::BbrProfile::Standard);
        assert_eq!(std_cc.initial_window(), 256 * 1024);
        assert_eq!(std_cc.window(), 256 * 1024);

        let cons_cc = build(super::BbrProfile::Conservative);
        assert!(cons_cc.initial_window() < 256 * 1024);
        let agg_cc = build(super::BbrProfile::Aggressive);
        assert!(agg_cc.initial_window() > 256 * 1024);
    }
}
