//! A real namespace needs root, so CI runs this in its virtual machines.

use std::sync::Arc;
use std::time::Duration;

use honk_config::netns::{NetworkNamespaceConfig, NetworkNamespaceType};
use honk_config::node::Node;
use honk_transport::dialer::{Dialer as _, OutboundDialer};
use honk_transport::netns;

#[tokio::test]
#[ignore = "requires root and network namespaces"]
async fn netns_sockets_live_in_the_configured_namespace() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("own.pid");
    let namespaces = netns::install(&[NetworkNamespaceConfig {
        kind: NetworkNamespaceType::Unshare,
        tag: "own".to_owned(),
        path: String::new(),
        pid_file: pid_file.to_str().unwrap().to_owned(),
    }])
    .unwrap();
    let here = std::fs::read_link("/proc/thread-self/ns/net").unwrap();
    let holder = std::fs::read_to_string(&pid_file).unwrap();
    let path = format!("/proc/{}/ns/net", holder.trim());
    assert_ne!(std::fs::read_link(&path).unwrap(), here);

    let any = "127.0.0.1:0".parse().unwrap();
    let inside = Some(Arc::from("own"));
    let (tcp, udp) = netns::scope(inside, async {
        (netns::bind_tcp(any).await, netns::bind_udp(any).await)
    })
    .await;
    let (tcp, udp) = (tcp.unwrap(), udp.unwrap());

    let dialer = |netns: Option<&str>| {
        let mut node = Node::default();
        node.dialer.netns = netns.map(str::to_owned);
        OutboundDialer::from_node(&node, Duration::from_secs(3))
    };
    let server = tcp.local_addr().unwrap();
    assert!(dialer(None).dial_tcp_addr(server).await.is_err());
    // By tag and by path.
    for netns in ["own", &path] {
        dialer(Some(netns)).dial_tcp_addr(server).await.unwrap();
    }
    assert!(dialer(Some("absent")).dial_tcp_addr(server).await.is_err());

    let server = udp.local_addr().unwrap();
    let client = dialer(Some("own")).bind_udp_to(server).unwrap();
    client.send_to(b"hello", server).await.unwrap();
    let mut buf = [0; 8];
    let received = tokio::time::timeout(Duration::from_secs(3), udp.recv_from(&mut buf)).await;
    assert_eq!(received.unwrap().unwrap().0, 5);

    assert_eq!(
        std::fs::read_link("/proc/thread-self/ns/net").unwrap(),
        here
    );
    drop(namespaces);
    assert!(!pid_file.exists());
}
