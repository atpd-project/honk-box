use super::*;
use congestion::ControllerFactory;

fn controller(rate_bps: u64) -> Box<dyn congestion::Controller> {
    Arc::new(BrutalConfig::from_bps(rate_bps)).build(Instant::now(), 1200)
}

#[test]
fn window_is_rate_times_rtt() {
    let cc = controller(100_000_000);
    // Initial RTT guess 333ms: BDP = 12.5e6 × 0.333 ≈ 4.16 MB.
    let w = cc.window();
    assert!((4_000_000..4_400_000).contains(&w), "window {w}");
}

#[test]
fn bdp_divides_before_u64_clamp() {
    let mut brutal = Brutal::new(1_000_000_000_000_000, 1200, Instant::now());
    brutal.rtt = Duration::from_secs(1);
    assert_eq!(brutal.bdp(), 1_000_000_000_000_000);
}

#[test]
fn brutal_compensates_send_rate_for_packet_loss_with_floor() {
    use congestion::Controller;

    let start = Instant::now();
    let mut brutal = Brutal::new(1_000_000, 1200, start);

    // 20% packet loss (80 KB acked, 20 KB lost) => ack_rate = 0.8 => 1.25x send rate.
    brutal.record_ack_bytes(start, 80_000);
    brutal.on_congestion_event(start, start, false, 20_000);
    assert_eq!(brutal.metrics().pacer_rate, Some(1_250_000));

    // 90% loss in a later window => clamped to 0.2 ack_rate => capped at 5x send rate.
    let later = start + Duration::from_secs(6);
    brutal.record_ack_bytes(later, 10_000);
    brutal.on_congestion_event(later, later, false, 90_000);
    assert_eq!(brutal.metrics().pacer_rate, Some(5_000_000));
}

#[test]
fn loss_never_shrinks_window() {
    let mut cc = controller(50_000_000);
    let before = cc.window();
    cc.on_congestion_event(Instant::now(), Instant::now(), true, 12000);
    cc.on_congestion_event(Instant::now(), Instant::now(), false, 0);
    assert_eq!(cc.window(), before);
}

#[test]
fn pacer_runs_at_configured_rate_in_bytes() {
    let metrics = controller(20_000_000).metrics();
    assert_eq!(metrics.pacer_rate, Some(2_500_000));
    assert_eq!(metrics.pacing_rate, Some(20_000_000));
}

#[test]
fn bbr_variant_accepts_only_v1_and_v3() {
    for (value, expected) in [
        ("v1", Some(BbrVariant::V1)),
        ("V3", Some(BbrVariant::V3)),
        (" v3 ", Some(BbrVariant::V3)),
        ("v2", None),
        ("bbr3", None),
        ("", None),
    ] {
        assert_eq!(parse_bbr_variant(value), expected, "{value:?}");
    }
}
