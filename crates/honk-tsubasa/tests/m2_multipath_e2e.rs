use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_tsubasa::{
    ClientConfig, DefaultUdpSocketFactory, IncomingStream, ObfsMode, ServerConfig, TsubasaClient,
    TsubasaServer,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio_util::sync::CancellationToken;

async fn run_multipath_roundtrip(obfs: ObfsMode) {
    let sock0 = Arc::new(
        UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
            .await
            .expect("bind server socket 0"),
    );
    let sock1 = Arc::new(
        UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
            .await
            .expect("bind server socket 1"),
    );
    honk_tsubasa::tune_udp_socket(&sock0);
    honk_tsubasa::tune_udp_socket(&sock1);
    let addr0 = sock0.local_addr().unwrap();
    let addr1 = sock1.local_addr().unwrap();

    let mut server_cfg = ServerConfig::new(vec![("alice".into(), "m2b-multipath-secret".into())]);
    server_cfg.advertised_ports = vec![addr0.port(), addr1.port()];

    let shutdown = CancellationToken::new();
    let server_sd = shutdown.clone();
    tokio::spawn(async move {
        let server = TsubasaServer::new(server_cfg);
        let _ = server
            .serve(
                vec![sock0, sock1],
                |incoming| async move {
                    match incoming {
                        IncomingStream::Tcp { mut stream, .. } => {
                            let mut buf = vec![0u8; 16384];
                            loop {
                                match stream.read(&mut buf).await {
                                    Ok(0) => break,
                                    Ok(n) => {
                                        if stream.write_all(&buf[..n]).await.is_err() {
                                            break;
                                        }
                                    }
                                    Err(_) => break,
                                }
                            }
                            let _ = stream.shutdown().await;
                        }
                        IncomingStream::Udp { datagram, .. } => {
                            while let Ok(pkt) = datagram.recv().await {
                                if datagram.send(&pkt).await.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                },
                server_sd,
            )
            .await;
    });

    let mut client_cfg = ClientConfig::new(addr0, "m2b-multipath-secret");
    client_cfg.obfs = obfs;
    client_cfg.paths = 4;
    client_cfg.server_ports = vec![addr0.port(), addr1.port()];

    let client = TsubasaClient::new(client_cfg, Arc::new(DefaultUdpSocketFactory));

    // 1. 256 KiB TCP stream transfer over 4-path session across 2 server UDP ports.
    let total_bytes = 256 * 1024;
    let payload: Vec<u8> = (0..total_bytes)
        .map(|i: usize| (i.wrapping_mul(37) ^ (i >> 7)) as u8)
        .collect();

    let stream = tokio::time::timeout(
        Duration::from_secs(10),
        client.open_tcp("multipath-echo.example:443"),
    )
    .await
    .expect("open_tcp timeout")
    .expect("open_tcp ok");
    let (mut reader, mut writer) = tokio::io::split(stream);

    let send_buf = payload.clone();
    let writer_task = tokio::spawn(async move {
        writer.write_all(&send_buf).await.expect("tcp write_all");
        writer.shutdown().await.expect("tcp shutdown");
    });

    let mut echoed = Vec::with_capacity(total_bytes);
    match tokio::time::timeout(Duration::from_secs(15), reader.read_to_end(&mut echoed)).await {
        Ok(res) => res.expect("tcp read_to_end ok"),
        Err(_) => panic!(
            "tcp read_to_end timeout: echoed={}/{}, snaps={:?}",
            echoed.len(),
            total_bytes,
            client.path_snapshots().await
        ),
    };
    writer_task.await.expect("writer task join");
    assert_eq!(echoed.len(), payload.len());
    assert_eq!(echoed, payload);

    // 2. UDP datagram echo across the same multipath session.
    let dgram = tokio::time::timeout(
        Duration::from_secs(5),
        client.open_udp("multipath-udp.example:5353"),
    )
    .await
    .expect("open_udp timeout")
    .expect("open_udp ok");

    for seq in 0..8usize {
        let msg = vec![(seq as u8).wrapping_mul(19).wrapping_add(3); 64 + seq * 128];
        dgram.send(&msg).await.expect("udp send");
        let reply = tokio::time::timeout(Duration::from_secs(5), dgram.recv())
            .await
            .expect("udp recv timeout")
            .expect("udp recv ok");
        assert_eq!(reply, msg);
    }

    let snaps = client.path_snapshots().await;
    assert_eq!(
        snaps.len(),
        4,
        "expected all 4 configured multipath legs: {snaps:?}"
    );

    let active_both_ways: Vec<_> = snaps
        .iter()
        .filter(|s| s.tx_packets > 0 && s.rx_packets > 0)
        .collect();
    assert!(
        active_both_ways.len() >= 2,
        "expected at least 2 paths with bidirectional traffic, got: {snaps:?}"
    );

    let total_tx: u64 = snaps.iter().map(|s| s.tx_packets).sum();
    let max_single_tx = snaps.iter().map(|s| s.tx_packets).max().unwrap_or(0);
    assert!(
        max_single_tx < total_tx,
        "expected traffic distributed across multiple paths (max={max_single_tx}, total={total_tx}): {snaps:?}"
    );

    let used_ports: std::collections::HashSet<u16> = active_both_ways
        .iter()
        .map(|s| s.remote_addr.port())
        .collect();
    assert!(
        used_ports.contains(&addr0.port()) && used_ports.contains(&addr1.port()),
        "expected both server ports ({}, {}) to carry bidirectional traffic, got {:?} in {snaps:?}",
        addr0.port(),
        addr1.port(),
        used_ports
    );

    client.close().await;
    shutdown.cancel();
}

#[tokio::test]
async fn multipath_four_paths_two_ports_tcp_and_udp_plain() {
    run_multipath_roundtrip(ObfsMode::None).await;
}

#[tokio::test]
async fn multipath_four_paths_two_ports_tcp_and_udp_tls_obfs() {
    run_multipath_roundtrip(ObfsMode::Tls).await;
}

#[tokio::test]
async fn along_sliding_fec_negotiated_and_datagram_roundtrip() {
    let sock0 = Arc::new(
        UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
            .await
            .expect("bind server socket 0"),
    );
    let sock1 = Arc::new(
        UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
            .await
            .expect("bind server socket 1"),
    );
    let addr0 = sock0.local_addr().unwrap();
    let addr1 = sock1.local_addr().unwrap();

    let mut server_cfg = ServerConfig::new(vec![("alice".into(), "m2c-along-secret".into())]);
    server_cfg.fec = true;
    server_cfg.advertised_ports = vec![addr0.port(), addr1.port()];

    let shutdown = CancellationToken::new();
    let server_sd = shutdown.clone();
    tokio::spawn(async move {
        let server = TsubasaServer::new(server_cfg);
        let _ = server
            .serve(
                vec![sock0, sock1],
                |incoming| async move {
                    if let IncomingStream::Udp { datagram, .. } = incoming {
                        while let Ok(pkt) = datagram.recv().await {
                            if datagram.send(&pkt).await.is_err() {
                                break;
                            }
                        }
                    }
                },
                server_sd,
            )
            .await;
    });

    let mut client_cfg = ClientConfig::new(addr0, "m2c-along-secret");
    client_cfg.obfs = ObfsMode::Tls;
    client_cfg.fec = true;
    client_cfg.paths = 4;
    client_cfg.server_ports = vec![addr0.port(), addr1.port()];

    let client = TsubasaClient::new(client_cfg, Arc::new(DefaultUdpSocketFactory));
    let dgram = tokio::time::timeout(
        Duration::from_secs(10),
        client.open_udp("along-fec-udp.example:5353"),
    )
    .await
    .expect("open_udp timeout")
    .expect("open_udp ok");

    assert!(
        client.supports_along().await,
        "expected CAP_ALONG (bit 17) to be negotiated between honk-tsubasa peers"
    );

    for seq in 0..24usize {
        let len = 48 + (seq * 37) % 900;
        let msg: Vec<u8> = (0..len)
            .map(|i| ((seq * 13 + i * 7) & 0xFF) as u8)
            .collect();
        dgram.send(&msg).await.expect("along udp send");
        let reply = tokio::time::timeout(Duration::from_secs(5), dgram.recv())
            .await
            .expect("along udp recv timeout")
            .expect("along udp recv ok");
        assert_eq!(reply, msg, "datagram mismatch at seq {seq}");
    }

    client.close().await;
    shutdown.cancel();
}
