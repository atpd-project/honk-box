use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::pack_counter;
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket, ReportField, ShortReportField};
use honk_tsubasa::{
    OwdRateController, PathFeedback, PathId, PathManager, PathRole, PathStatus, SentPacket,
    SlidingFecConfig, SlidingFecReceiver, SlidingFecSender, WeightedBandwidthScheduler,
};
use tokio::net::UdpSocket;

async fn bind_loopback() -> UdpSocket {
    UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
        .await
        .expect("bind loopback UDP socket")
}

#[tokio::test]
async fn multipath_weighted_scheduling_and_failover_udp_loopback() {
    let client_sock0 = bind_loopback().await;
    let client_sock1 = bind_loopback().await;
    let server_sock0 = bind_loopback().await;
    let server_sock1 = bind_loopback().await;

    let c0_addr = client_sock0.local_addr().unwrap();
    let c1_addr = client_sock1.local_addr().unwrap();
    let s0_addr = server_sock0.local_addr().unwrap();
    let s1_addr = server_sock1.local_addr().unwrap();

    let start = Instant::now();
    let mut mgr = PathManager::new(Box::new(WeightedBandwidthScheduler::new()));
    mgr.add_path(
        PathId::new(0).unwrap(),
        PathRole::Primary,
        c0_addr,
        s0_addr,
        Box::new(OwdRateController::default()),
        start,
    )
    .unwrap();
    mgr.add_path(
        PathId::new(1).unwrap(),
        PathRole::Secondary,
        c1_addr,
        s1_addr,
        Box::new(OwdRateController::default()),
        start,
    )
    .unwrap();
    assert!(mgr.set_status(PathId(0), PathStatus::Active));
    assert!(mgr.set_status(PathId(1), PathStatus::Active));

    let mut counters = [0u64; 2];
    let mut rx_pkts = [0u64; 2];
    let mut rx_bytes = [0u64; 2];
    let mut recv_buf = [0u8; 2048];

    // Phase 1: Both paths active; weighted scheduler should use both sockets.
    for i in 0..16u32 {
        let now = Instant::now();
        let path_id = mgr
            .select_path(256, now)
            .expect("an active path should be selectable");
        let idx = usize::from(path_id.as_u8());
        counters[idx] += 1;
        let counter = pack_counter(false, path_id.as_u8(), counters[idx]).unwrap();

        let payload = vec![(i & 0xFF) as u8; 256];
        let (tx_sock, rx_sock, dst_addr) = if idx == 0 {
            (&client_sock0, &server_sock0, s0_addr)
        } else {
            (&client_sock1, &server_sock1, s1_addr)
        };

        tx_sock.send_to(&payload, dst_addr).await.unwrap();
        mgr.record_tx(
            path_id,
            SentPacket {
                counter,
                bytes: payload.len(),
                sent_at: now,
                app_limited: false,
            },
        );

        let (n, _from) =
            tokio::time::timeout(Duration::from_secs(2), rx_sock.recv_from(&mut recv_buf))
                .await
                .expect("udp recv timeout")
                .unwrap();
        assert_eq!(n, payload.len());
        rx_pkts[idx] += 1;
        rx_bytes[idx] += n as u64;

        let report_now = Instant::now();
        let peer_us = report_now.saturating_duration_since(start).as_micros() as u64 + 1_000_000;
        let full_report = ReportField {
            path: path_id.as_u8(),
            counter,
            packets: rx_pkts[idx],
            bytes: rx_bytes[idx],
            received_at_us: peer_us,
            held_us: 150,
            came: None,
        };
        mgr.record_rx(path_id, 64, report_now);
        if idx == 0 {
            let fb = PathFeedback::from_report(&full_report);
            mgr.on_path_report(path_id, &fb, report_now);
        } else {
            let short = ShortReportField::from_report(&full_report);
            mgr.on_short_report(path_id, &short, counter, peer_us + 200, report_now);
        }
    }

    assert!(rx_pkts[0] > 0, "path 0 should have carried traffic");
    assert!(rx_pkts[1] > 0, "path 1 should have carried traffic");

    // Phase 2: Degrade path 0; all subsequent packets must fail over to path 1.
    assert!(mgr.set_status(PathId(0), PathStatus::Degraded));
    let before_p0 = rx_pkts[0];
    let before_p1 = rx_pkts[1];

    for i in 0..8u32 {
        let now = Instant::now();
        let path_id = mgr
            .select_path(256, now)
            .expect("secondary active path must be chosen");
        assert_eq!(path_id, PathId(1));

        counters[1] += 1;
        let counter = pack_counter(false, 1, counters[1]).unwrap();
        let payload = vec![(0xA0 + i) as u8; 256];
        client_sock1.send_to(&payload, s1_addr).await.unwrap();
        mgr.record_tx(
            PathId(1),
            SentPacket {
                counter,
                bytes: payload.len(),
                sent_at: now,
                app_limited: false,
            },
        );

        let (n, _) = tokio::time::timeout(
            Duration::from_secs(2),
            server_sock1.recv_from(&mut recv_buf),
        )
        .await
        .expect("failover udp recv timeout")
        .unwrap();
        assert_eq!(n, payload.len());
        rx_pkts[1] += 1;
    }

    assert_eq!(rx_pkts[0], before_p0);
    assert_eq!(rx_pkts[1], before_p1 + 8);
    assert_eq!(mgr.active_path_ids(), vec![PathId(1)]);
}

#[tokio::test]
async fn sliding_fec_udp_loopback_recovers_20_percent_loss() {
    let tx_sock = bind_loopback().await;
    let rx_sock = bind_loopback().await;
    let rx_addr = rx_sock.local_addr().unwrap();

    let mut sender = SlidingFecSender::new(SlidingFecConfig {
        max_window: 128,
        max_reach: 64,
        max_reads: 16.0,
        min_repair_ratio: 0.25,
        max_repair_ratio: 0.5,
        loss_overhead_factor: 1.5,
    });
    sender.update_loss_rate(0.20);

    let mut receiver = SlidingFecReceiver::new(128);
    let total_sources: usize = 50;
    let mut expected: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
    let mut received: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
    let mut dropped_sources = 0usize;
    let mut buf = [0u8; 2048];

    // Transmit 50 sources + proactive repairs over real loopback UDP, dropping
    // exactly 20% of source datagrams (every 5th source) in transit.
    for i in 0..total_sources {
        let payload: Vec<u8> = (0..(64 + (i % 32)))
            .map(|b| ((i * 31 + b * 7) & 0xFF) as u8)
            .collect();
        let (seq, src_frame) = sender.push_source(payload.clone());
        expected.insert(seq, payload);

        let src_bytes = OuterPacket::new(src_frame).encode(0).unwrap();
        tx_sock.send_to(&src_bytes, rx_addr).await.unwrap();
        let (n, _) = tokio::time::timeout(Duration::from_secs(2), rx_sock.recv_from(&mut buf))
            .await
            .expect("source recv timeout")
            .unwrap();

        if i % 5 == 2 {
            // Simulate 20% transit drop.
            dropped_sources += 1;
        } else {
            let pkt = OuterPacket::decode(&buf[..n]).unwrap();
            if let OuterFrame::Source { n_lo, inner } = pkt.frame {
                let (rseq, recovered) = receiver.on_source(n_lo, inner.clone());
                received.insert(rseq, inner);
                for (rec_seq, rec_data) in recovered {
                    received.insert(rec_seq, rec_data);
                }
            } else {
                panic!("expected Source frame");
            }
        }

        for repair_frame in sender.poll_repairs() {
            let rep_bytes = OuterPacket::new(repair_frame).encode(0).unwrap();
            tx_sock.send_to(&rep_bytes, rx_addr).await.unwrap();
            let (rn, _) = tokio::time::timeout(Duration::from_secs(2), rx_sock.recv_from(&mut buf))
                .await
                .expect("repair recv timeout")
                .unwrap();
            let pkt = OuterPacket::decode(&buf[..rn]).unwrap();
            if let OuterFrame::Repair {
                last_lo,
                how,
                coded,
            } = pkt.frame
            {
                for (rec_seq, rec_data) in receiver.on_repair(last_lo, how, coded).unwrap() {
                    received.insert(rec_seq, rec_data);
                }
            } else {
                panic!("expected Repair frame");
            }
        }
    }

    assert_eq!(dropped_sources, 10);

    // Feed back the receiver's 128-bit `came` bitmap so any remaining gaps are
    // closed by on-demand repairs over UDP.
    for _round in 0..4 {
        if received.len() == total_sources {
            break;
        }
        let (highest, came) = receiver.build_came_bitmap().expect("came bitmap present");
        let missing = sender.on_came_feedback(highest, came);
        if missing == 0 {
            break;
        }
        for repair_frame in sender.poll_repairs() {
            let rep_bytes = OuterPacket::new(repair_frame).encode(0).unwrap();
            tx_sock.send_to(&rep_bytes, rx_addr).await.unwrap();
            let (rn, _) = tokio::time::timeout(Duration::from_secs(2), rx_sock.recv_from(&mut buf))
                .await
                .expect("on-demand repair recv timeout")
                .unwrap();
            let pkt = OuterPacket::decode(&buf[..rn]).unwrap();
            if let OuterFrame::Repair {
                last_lo,
                how,
                coded,
            } = pkt.frame
            {
                for (rec_seq, rec_data) in receiver.on_repair(last_lo, how, coded).unwrap() {
                    received.insert(rec_seq, rec_data);
                }
            }
        }
    }

    assert_eq!(
        received.len(),
        total_sources,
        "all 50 sources must be recovered"
    );
    for (seq, orig) in &expected {
        assert_eq!(
            received.get(seq),
            Some(orig),
            "payload mismatch at seq {seq}"
        );
    }
}
