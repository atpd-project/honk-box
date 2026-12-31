#![cfg(feature = "tsubasa")]

use std::sync::Arc;
use std::time::Duration;

use honk_config::node::{Node, OutboundConfig, TsubasaConfig};
use honk_config::types::NodeProtocol;
use honk_outbound::ProxyRegistry;
use honk_tsubasa::{IncomingStream, ServerConfig, TsubasaServer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn tsubasa_registry_tcp_and_udp_roundtrip() {
    let server_sock = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let server_addr = server_sock.local_addr().unwrap();

    let shutdown = CancellationToken::new();
    let server_shutdown = shutdown.clone();
    let server = TsubasaServer::new(ServerConfig::new(vec![(
        "alice".to_owned(),
        "integration-secret".to_owned(),
    )]));

    let server_task = tokio::spawn(async move {
        let _ = server
            .serve(
                vec![server_sock],
                |incoming| async move {
                    match incoming {
                        IncomingStream::Tcp { mut stream, .. } => {
                            let mut buf = [0u8; 4096];
                            while let Ok(n) = stream.read(&mut buf).await {
                                if n == 0 || stream.write_all(&buf[..n]).await.is_err() {
                                    break;
                                }
                            }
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
                server_shutdown,
            )
            .await;
    });

    let registry = ProxyRegistry::default_resolver().expect("default_resolver");
    assert!(
        registry.find(NodeProtocol::Tsubasa).is_some(),
        "Tsubasa must be registered when feature 'tsubasa' is enabled"
    );

    let node = Node {
        name: "tsubasa-e2e".to_owned(),
        address: server_addr.ip().to_string(),
        port: server_addr.port(),
        outbound: OutboundConfig::Tsubasa(TsubasaConfig {
            password: "integration-secret".to_owned(),
            ..Default::default()
        }),
        ..Default::default()
    };

    // TCP echo round-trip via ProxyRegistry::dial
    let target = "198.51.100.10:443".parse().unwrap();
    let mut proxy_stream = registry
        .dial(&node, target, Some("example.com"), Duration::from_secs(5))
        .await
        .expect("registry TCP dial");
    let tcp_msg = b"tsubasa-registry-tcp-echo";
    proxy_stream.stream.write_all(tcp_msg).await.unwrap();
    let mut tcp_reply = vec![0u8; tcp_msg.len()];
    proxy_stream
        .stream
        .read_exact(&mut tcp_reply)
        .await
        .unwrap();
    assert_eq!(&tcp_reply, tcp_msg);

    // UDP echo round-trip via ProxyRegistry::dial_udp_transport
    let udp_target = "198.51.100.10:53".parse().unwrap();
    let udp = registry
        .dial_udp_transport(&node, udp_target, None, Duration::from_secs(5))
        .await
        .expect("registry UDP dial");
    let udp_msg = b"tsubasa-registry-udp-echo";
    udp.send_packet(udp_msg).await.unwrap();
    let mut ubuf = [0u8; 128];
    let (n, src) = tokio::time::timeout(Duration::from_secs(5), udp.recv_packet(&mut ubuf))
        .await
        .expect("udp recv timeout")
        .expect("udp recv ok");
    assert_eq!(&ubuf[..n], udp_msg);
    assert_eq!(src, udp_target);

    shutdown.cancel();
    let _ = tokio::time::timeout(Duration::from_secs(2), server_task).await;
}
