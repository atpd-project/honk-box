use super::*;
use crate::forwarder::DnsUpstreamPool;

/// Answer every query with `rcode`; the A record stays only on success.
async fn spawn_rcode_server(rcode: u8) -> (String, tokio::task::JoinHandle<()>) {
    let server = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let address = server.local_addr().unwrap().to_string();
    let handle = tokio::spawn(async move {
        let mut buffer = [0_u8; 512];
        loop {
            let (_, source) = server.recv_from(&mut buffer).await.unwrap();
            let mut response = mock_dns_response(u16::from_be_bytes([buffer[0], buffer[1]]));
            if rcode != 0 {
                response[3] = 0x80 | rcode;
                response[7] = 0;
                response.truncate(29);
            }
            server.send_to(&response, source).await.unwrap();
        }
    });
    (address, handle)
}

/// Query a group `queries` times and return the rcode of each answer.
async fn group_rcodes(strategy: &str, members: &[u8], queries: u16) -> Vec<u8> {
    let mut upstreams = Vec::new();
    let mut servers = Vec::new();
    let mut names = Vec::new();
    for (index, &rcode) in members.iter().enumerate() {
        let (address, handle) = spawn_rcode_server(rcode).await;
        let name = format!("member-{index}");
        upstreams.push(make_upstream(&name, &address, DnsProtocol::Udp));
        servers.push(handle);
        names.push(name);
    }
    let spec = format!("{strategy}:{}", names.join(","));
    upstreams.push(make_upstream("group", &spec, DnsProtocol::Group));
    let pool = UpstreamPool::new(&upstreams, make_router()).unwrap();
    let mut rcodes = Vec::new();
    for id in 0..queries {
        let response = pool.query("group", &mock_dns_query(id)).await.unwrap();
        rcodes.push(response[3] & 0x0f);
    }
    for server in servers {
        server.abort();
    }
    rcodes
}

#[tokio::test]
async fn group_asks_the_next_member_after_a_failure_rcode() {
    for strategy in ["fallback", "round_robin", "parallel"] {
        for failure in [2, 5] {
            assert_eq!(
                group_rcodes(strategy, &[failure, 0], 4).await,
                [0; 4],
                "{strategy} must not settle on rcode {failure}"
            );
        }
    }
}

#[tokio::test]
async fn group_keeps_nxdomain_and_reports_a_failure_all_members_share() {
    assert_eq!(group_rcodes("fallback", &[3, 0], 1).await, [3]);
    for strategy in ["fallback", "round_robin", "parallel"] {
        assert_eq!(group_rcodes(strategy, &[2, 2], 1).await, [2]);
    }
}
