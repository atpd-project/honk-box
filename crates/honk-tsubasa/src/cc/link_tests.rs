//! The controller on a simulated link: one queue, loss, jitter, and a report every 20 ms.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use rand::{RngExt as _, SeedableRng as _};

use super::{CongestionController, OwdRateController, PathFeedback, SentPacket};

const PACKET: usize = 1440;
const MBIT: f64 = 1_000_000.0;

struct Link {
    /// Capacity in bits per second at a time in seconds.
    capacity: fn(f64) -> f64,
    rtt: f64,
    /// Longest queue in seconds.
    buffer: f64,
    loss: f64,
    /// Extra delay at a time in seconds, given a random number for the current 10 ms.
    extra_delay: fn(f64, f64) -> f64,
    /// Data the application offers in bits per second at a time in seconds.
    offered: fn(f64) -> f64,
    seed: u64,
}

impl Link {
    fn new(capacity: fn(f64) -> f64, rtt: f64, buffer: f64) -> Self {
        Self {
            capacity,
            rtt,
            buffer,
            loss: 0.0,
            extra_delay: |_, _| 0.0,
            offered: |_| f64::INFINITY,
            seed: 3,
        }
    }

    /// Sent and delivered Mbit/s between `from` and `to` seconds.
    fn run(&self, from: f64, to: f64) -> (f64, f64) {
        let (sent, delivered, _) = self.measure(from, to);
        (sent, delivered)
    }

    /// The same, and the mean queue that sent packets met, in seconds.
    fn measure(&self, from: f64, to: f64) -> (f64, f64, f64) {
        let mut rng = rand::rngs::StdRng::seed_from_u64(self.seed);
        let noise: Vec<f64> = (0..10_000).map(|_| rng.random()).collect();
        let origin = Instant::now();
        let at = |t: f64| origin + Duration::from_secs_f64(t);
        let mut cc = OwdRateController::default();
        let mut arriving: VecDeque<(f64, u64)> = VecDeque::new();
        let mut reports: VecDeque<(f64, PathFeedback)> = VecDeque::new();
        let (mut counter, mut received, mut offered) = (0u64, 0u64, 0.0f64);
        let (mut queue_end, mut last_report) = (0.0f64, 0.0);
        let mut newest = None;
        let (mut sent, mut delivered, mut queue) = (0u64, 0u64, 0.0);
        for step in 0..(to * 2000.0) as u64 {
            let t = step as f64 / 2000.0;
            let measured = t >= from;
            while let Some((arrival, number)) = arriving.pop_front_if(|(arrival, _)| *arrival <= t)
            {
                received += 1;
                delivered += u64::from(measured);
                newest = Some((number, arrival));
            }
            if let Some((number, arrival)) = newest
                && t - last_report >= 0.02
            {
                last_report = t;
                let feedback = PathFeedback {
                    counter: number,
                    packets_received: received,
                    bytes_received: received * PACKET as u64,
                    // Any clock offset will do.
                    peer_received_at_us: 5_000_000 + (arrival * 1e6) as u64,
                    peer_held_us: 0,
                    came: None,
                };
                reports.push_back((t + self.rtt / 2.0, feedback));
            }
            while let Some((_, feedback)) = reports.pop_front_if(|(arrival, _)| *arrival <= t) {
                cc.on_path_report(&feedback, at(t));
            }
            let data = (self.offered)(t) / 2000.0 / 8.0;
            // Bulk data that was not sent yet goes away when the source turns quiet.
            offered = if data.is_finite() && offered.is_infinite() {
                data
            } else {
                offered + data
            };
            while cc.can_send(at(t), PACKET) && offered >= PACKET as f64 {
                offered -= PACKET as f64;
                counter += 1;
                sent += u64::from(measured);
                cc.on_packet_sent(SentPacket {
                    counter,
                    bytes: PACKET,
                    sent_at: at(t),
                    app_limited: offered < PACKET as f64,
                });
                queue_end = queue_end.max(t);
                queue += if measured { queue_end - t } else { 0.0 };
                if queue_end - t > self.buffer {
                    continue;
                }
                queue_end += PACKET as f64 * 8.0 / (self.capacity)(t);
                if rng.random::<f64>() >= self.loss {
                    let extra = (self.extra_delay)(t, noise[(t * 100.0) as usize]);
                    let arrival = queue_end + self.rtt / 2.0 + extra;
                    let after = arriving.back().map_or(0.0, |(previous, _)| *previous);
                    arriving.push_back((arrival.max(after), counter));
                }
            }
        }
        let rate = |packets: u64| (packets * PACKET as u64 * 8) as f64 / (to - from) / MBIT;
        (rate(sent), rate(delivered), queue / sent.max(1) as f64)
    }
}

#[test]
fn a_clean_link_is_filled() {
    for (capacity, want) in [
        ((|_| 25.0 * MBIT) as fn(f64) -> f64, 25.0),
        (|_| 300.0 * MBIT, 300.0),
    ] {
        let (sent, delivered) = Link::new(capacity, 0.12, 0.1).run(2.0, 9.0);
        assert!(delivered > want * 0.96, "{delivered} of {want}");
        assert!(sent < want * 1.03, "{sent} for {want}");
    }
}

#[test]
fn random_loss_does_not_slow_the_sender() {
    for loss in [0.05, 0.1, 0.2, 0.3] {
        let mut link = Link::new(|_| 25.0 * MBIT, 0.12, 0.1);
        link.loss = loss;
        let (_, delivered) = link.run(2.0, 20.0);
        let want = 25.0 * (1.0 - loss) * 0.95;
        assert!(delivered > want, "loss {loss}: {delivered} of {want}");
    }
}

#[test]
fn a_quiet_time_on_a_lossy_path_does_not_slow_the_sender() {
    let quiet_then_busy: [fn(f64) -> f64; 3] = [
        |t| if t < 6.0 { 6.0 * MBIT } else { f64::INFINITY },
        |t| if t < 6.0 { 2.0 * MBIT } else { f64::INFINITY },
        |t| if t < 6.0 { 8.0 * MBIT } else { f64::INFINITY },
    ];
    for loss in [0.1, 0.2, 0.3] {
        for offered in quiet_then_busy {
            let mut link = Link::new(|_| 25.0 * MBIT, 0.12, 0.1);
            link.loss = loss;
            link.offered = offered;
            let (_, delivered) = link.run(7.0, 10.0);
            let want = 25.0 * (1.0 - loss) * 0.9;
            assert!(delivered > want, "loss {loss}: {delivered} of {want}");
        }
    }
}

#[test]
fn chance_does_not_leave_the_sender_slow() {
    let quiet_then_busy: [fn(f64) -> f64; 2] = [
        |t| if t < 6.0 { 8.0 * MBIT } else { f64::INFINITY },
        |t| if t < 6.0 { 12.0 * MBIT } else { f64::INFINITY },
    ];
    let mut slow = Vec::new();
    for seed in 1..=40 {
        for offered in quiet_then_busy {
            let mut link = Link::new(|_| 25.0 * MBIT, 0.12, 0.1);
            (link.loss, link.offered, link.seed) = (0.3, offered, seed);
            let (_, delivered) = link.run(7.0, 10.0);
            if delivered < 25.0 * 0.7 * 0.85 {
                slow.push((seed, delivered));
            }
        }
    }
    assert!(slow.len() <= 1, "{slow:?}");
}

#[test]
fn a_burst_after_a_quiet_time_is_not_held_back() {
    type Offered = fn(f64) -> f64;
    let bursts: [(f64, Offered); 4] = [
        (8.25, |t| bulk_except(t, 4.0, 8.25)),
        (9.25, |t| bulk_except(t, 4.0, 9.25)),
        (10.5, |t| bulk_except(t, 4.0, 10.5)),
        (12.0, |t| bulk_except(t, 4.0, 12.0)),
    ];
    for loss in [0.1, 0.2] {
        for (start, offered) in bursts {
            let mut link = Link::new(|_| 25.0 * MBIT, 0.12, 0.1);
            link.loss = loss;
            link.offered = offered;
            let (_, delivered) = link.run(start, start + 1.0);
            assert!(delivered > 13.0, "loss {loss}, at {start}: {delivered}");
        }
    }
}

/// 20 kbit/s between `from` and `to`, otherwise as much as the link takes.
fn bulk_except(t: f64, from: f64, to: f64) -> f64 {
    if (from..to).contains(&t) {
        20_000.0
    } else {
        f64::INFINITY
    }
}

#[test]
fn a_longer_route_does_not_slow_the_sender() {
    let mut link = Link::new(|_| 100.0 * MBIT, 0.04, 0.1);
    link.extra_delay = |t, _| if t > 4.0 { 0.03 } else { 0.0 };
    let (_, delivered) = link.run(4.0, 12.0);
    assert!(delivered > 80.0, "{delivered}");
}

#[test]
fn a_longer_route_in_a_quiet_time_does_not_stop_the_sender() {
    for loss in [0.1, 0.2] {
        let mut link = Link::new(|_| 25.0 * MBIT, 0.12, 0.1);
        link.loss = loss;
        link.extra_delay = |t, _| if t > 3.0 { 0.03 } else { 0.0 };
        link.offered = |t| if t < 6.0 { 2.0 * MBIT } else { f64::INFINITY };
        let (_, delivered) = link.run(7.0, 10.0);
        assert!(delivered > 8.0, "loss {loss}: {delivered}");
    }
}

#[test]
fn a_quiet_start_on_a_lossy_path_does_not_slow_the_sender() {
    let delivered = (1..=8).map(|seed| {
        let mut link = Link::new(|_| 25.0 * MBIT, 0.12, 0.1);
        (link.loss, link.seed) = (0.2, seed);
        link.offered = |t| if t < 1.0 { 8.0 * MBIT } else { f64::INFINITY };
        link.run(1.0, 4.0).1
    });
    let mean = delivered.sum::<f64>() / 8.0;
    assert!(mean > 18.0, "{mean}");
}

#[test]
fn a_slow_link_is_not_overrun_at_the_start() {
    // Capacity, round trip, buffer, and the most that may be sent.
    type Capacity = fn(f64) -> f64;
    let links: [(Capacity, f64, f64, f64); 3] = [
        (|_| 5.0 * MBIT, 0.1, 0.04, 6.2),
        (|_| 5.0 * MBIT, 0.2, 0.1, 6.2),
        (|_| 10.0 * MBIT, 0.1, 0.04, 12.0),
    ];
    for (capacity, rtt, buffer, most) in links {
        let (sent, delivered) = Link::new(capacity, rtt, buffer).run(1.0, 4.0);
        assert!(
            sent < most && delivered > most * 0.75,
            "{rtt} {buffer} {most}: {sent} {delivered}"
        );
    }
    // The first windows already count.
    let (sent, _) = Link::new(|_| 2.0 * MBIT, 0.1, 0.04).run(0.5, 1.0);
    assert!(sent < 11.0, "{sent}");
}

#[test]
fn a_path_that_was_very_slow_is_filled_again() {
    let dip = |t| {
        if (5.0..20.0).contains(&t) {
            0.5 * MBIT
        } else {
            20.0 * MBIT
        }
    };
    let (_, delivered) = Link::new(dip, 0.06, 0.1).run(36.0, 40.0);
    assert!(delivered > 17.0, "{delivered}");
}

#[test]
fn the_queue_stays_short() {
    let (_, _, queue) = Link::new(|_| 25.0 * MBIT, 0.12, 0.1).measure(3.0, 9.0);
    assert!(queue < 0.015, "{queue}");
}

#[test]
fn jitter_does_not_slow_the_sender() {
    let mut link = Link::new(|_| 100.0 * MBIT, 0.04, 0.1);
    link.extra_delay = |_, random| random * 0.02;
    let (_, delivered) = link.run(2.0, 10.0);
    assert!(delivered > 85.0, "{delivered}");
}

#[test]
fn strong_jitter_does_not_stop_the_sender() {
    let mut link = Link::new(|_| 100.0 * MBIT, 0.04, 0.1);
    link.extra_delay = |_, random| random * 0.04;
    let (_, delivered) = link.run(6.0, 14.0);
    assert!(delivered > 15.0, "{delivered}");
}

#[test]
fn loss_from_a_short_buffer_is_not_taken_for_random_loss() {
    let (sent, delivered) = Link::new(|_| 20.0 * MBIT, 0.06, 0.002).run(4.0, 12.0);
    assert!(sent < 23.0, "{sent}");
    assert!(delivered > 18.0, "{delivered}");
}

#[test]
fn random_loss_on_a_short_buffer_is_told_from_overload() {
    let mut link = Link::new(|_| 100.0 * MBIT, 0.12, 0.002);
    link.loss = 0.1;
    let (sent, delivered) = link.run(4.0, 12.0);
    assert!(sent < 115.0, "{sent}");
    assert!(delivered > 80.0, "{delivered}");
}

#[test]
fn a_slow_link_is_not_flooded() {
    let (sent, delivered) = Link::new(|_| MBIT, 0.06, 0.05).run(8.0, 24.0);
    assert!(sent < 1.25, "{sent}");
    assert!(delivered > 0.8, "{delivered}");
}

#[test]
fn a_long_path_is_filled() {
    let (_, delivered) = Link::new(|_| 20.0 * MBIT, 0.6, 0.2).run(4.0, 16.0);
    assert!(delivered > 17.0, "{delivered}");
}

#[test]
fn the_sender_follows_the_capacity() {
    let slower = |t| if t < 4.0 { 50.0 * MBIT } else { 10.0 * MBIT };
    let (sent, delivered) = Link::new(slower, 0.06, 0.1).run(8.0, 14.0);
    assert!(sent < 12.5 && delivered > 9.0, "{sent} {delivered}");

    let faster = |t| if t < 4.0 { 10.0 * MBIT } else { 50.0 * MBIT };
    let (_, delivered) = Link::new(faster, 0.06, 0.1).run(12.0, 16.0);
    assert!(delivered > 45.0, "{delivered}");
}

#[test]
fn a_steady_source_slows_down_for_a_path_that_became_too_slow() {
    let slower = |t| if t < 4.0 { 20.0 * MBIT } else { 5.0 * MBIT };
    let mut link = Link::new(slower, 0.05, 0.002);
    link.offered = |_| 10.0 * MBIT;
    let (sent, delivered) = link.run(12.0, 18.0);
    assert!(sent < 7.0 && delivered > 4.5, "{sent} {delivered}");

    // A check at three quarters of 10 Mbit/s is hardly too fast here.
    link.capacity = |t| if t < 4.0 { 20.0 * MBIT } else { 7.0 * MBIT };
    let (sent, delivered) = link.run(12.0, 18.0);
    assert!(sent < 8.5 && delivered > 6.3, "{sent} {delivered}");
}

#[test]
fn a_report_on_a_packet_never_sent_is_ignored() {
    let mut cc = OwdRateController::default();
    let now = Instant::now();
    cc.on_packet_sent(SentPacket {
        counter: 1,
        bytes: PACKET,
        sent_at: now,
        app_limited: false,
    });
    let feedback = PathFeedback {
        counter: 1_000,
        packets_received: 1_000,
        bytes_received: 1_000_000_000,
        peer_received_at_us: 1,
        peer_held_us: 0,
        came: None,
    };
    cc.on_path_report(&feedback, now + Duration::from_millis(100));
    assert_eq!(cc.stats().inflight_bytes, PACKET as u64);
    assert_eq!(cc.stats().delivered_bytes, 0);
}

#[test]
fn a_repeated_report_cannot_raise_the_rate() {
    let mut cc = OwdRateController::default();
    let start = Instant::now();
    for counter in 1..=20 {
        cc.on_packet_sent(SentPacket {
            counter,
            bytes: PACKET,
            sent_at: start,
            app_limited: false,
        });
    }
    let before = cc.stats().bandwidth_bps;
    for round in 0..20u64 {
        let feedback = PathFeedback {
            counter: 20,
            packets_received: 20,
            bytes_received: (round + 1) * 1_000_000_000,
            peer_received_at_us: 1 + round * 1_100_000,
            peer_held_us: 0,
            came: None,
        };
        let now = start + Duration::from_millis(100 + round * 1_100);
        cc.on_path_report(&feedback, now);
    }
    assert_eq!(cc.stats().bandwidth_bps, before);
}

#[test]
fn a_report_cannot_claim_more_than_was_sent() {
    let mut cc = OwdRateController::default();
    let start = Instant::now();
    let sent_bps = 20 * PACKET as u64 * 8 * 10;
    let before = cc.stats().bandwidth_bps;
    for round in 0..20u64 {
        let sent_at = start + Duration::from_millis(round * 100);
        for n in 1..=20 {
            cc.on_packet_sent(SentPacket {
                counter: round * 20 + n,
                bytes: PACKET,
                sent_at,
                app_limited: false,
            });
        }
        let feedback = PathFeedback {
            counter: round * 20 + 20,
            packets_received: round * 20 + 20,
            bytes_received: (round + 1) * 1_000_000_000,
            peer_received_at_us: 1 + round * 100_000,
            peer_held_us: 0,
            came: None,
        };
        cc.on_path_report(&feedback, sent_at + Duration::from_millis(50));
    }
    let after = cc.stats().bandwidth_bps;
    assert!(after <= before.max(sent_bps), "{after}");
}
