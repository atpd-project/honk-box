//! What the pool reports through the DNS path contract, and when.

use std::net::SocketAddr;
use std::time::Duration;

use honk_adapter::{
    DnsAttempt, DnsCarrier, DnsExchange, DnsPath, DnsPathEvidence, DnsPathQuery, DnsPaths,
    DnsProgress, DnsSelection, PacketRejection,
};
use honk_config::dns::DnsStrategy;
use honk_router::Router;
use parking_lot::Mutex;

use super::*;
use crate::forwarder::DnsUpstreamPool as _;
use crate::transport::{read_length_prefixed_into, write_length_prefixed};

/// Selects one node for the group `proxy` and writes down every call.
struct Recorder {
    node: Node,
    calls: Mutex<Vec<String>>,
}

struct Recorded(Arc<Recorder>);

impl Recorder {
    fn new(server: SocketAddr) -> Arc<Self> {
        Arc::new(Self {
            node: Node::from_share_link(&format!("socks5://{server}#leaf")).unwrap(),
            calls: Mutex::default(),
        })
    }

    fn note(&self, call: impl Into<String>) {
        self.calls.lock().push(call.into());
    }
}

impl DnsPaths for Recorder {
    fn has_group(&self, name: &str) -> bool {
        name == "proxy"
    }

    fn query(self: Arc<Self>) -> Arc<dyn DnsPathQuery> {
        self.note("query");
        Arc::new(Recorded(self))
    }
}

impl DnsPathQuery for Recorded {
    fn select(
        self: Arc<Self>,
        _group: &str,
        _protocol: DnsProtocol,
        _host: &str,
        target: SocketAddr,
    ) -> DnsSelection {
        self.0.note(format!("select {}", target.ip()));
        DnsSelection {
            observation: None,
            path: Some(DnsPath {
                evidence: Some(Arc::new(Recorded(Arc::clone(&self.0)))),
                ..DnsPath::node(self.0.node.clone())
            }),
        }
    }
}

impl DnsPathEvidence for Recorded {
    fn admit(self: Arc<Self>, carrier: DnsCarrier) -> Result<Box<dyn DnsAttempt>, PacketRejection> {
        self.0.note(format!("admit {carrier:?}"));
        Ok(Box::new(Recorded(Arc::clone(&self.0))))
    }
}

impl DnsAttempt for Recorded {
    fn begin(&mut self) -> Option<Arc<dyn DnsProgress>> {
        self.0.note("begin");
        None
    }

    fn setup_failed(self: Box<Self>, _error: &anyhow::Error) {
        self.0.note("setup failed");
    }

    fn settle(self: Box<Self>, result: DnsExchange<'_>, first_error: Option<&anyhow::Error>) {
        let result = match result {
            DnsExchange::Answered => "answered",
            DnsExchange::Invalid => "invalid",
            DnsExchange::Failed(_) => "failed",
        };
        self.0
            .note(format!("{result}, retried: {}", first_error.is_some()));
    }
}

fn pool(
    recorder: &Arc<Recorder>,
    address: &str,
    protocol: DnsProtocol,
    bootstrap: SocketAddr,
) -> UpstreamPool {
    UpstreamPool::new_with_proxy_and_bootstrap(
        &[DnsUpstream {
            outbound: Some("proxy".into()),
            ..make_upstream("private", address, protocol)
        }],
        make_router(),
        vec![recorder.node.clone()],
        Vec::new(),
        honk_transport::bootstrap::BootstrapResolver::parse(&format!("udp://{bootstrap}")),
        DnsStrategy::PreferIpv4,
    )
    .unwrap()
    .with_group_manager_snapshot(Arc::clone(recorder))
    .with_traffic_router_snapshot(Arc::new(Router::new(&[], "direct").unwrap()))
    .with_timeouts(Duration::from_secs(2), Duration::from_secs(2))
}

const UNUSED: &str = "127.0.0.1:9";

#[tokio::test]
async fn a_truncated_answer_admits_a_second_exchange_as_tcp_fallback() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        for truncated in [0x02, 0] {
            let mut query = Vec::new();
            read_length_prefixed_into(&mut stream, &mut query, None)
                .await
                .unwrap();
            let mut answer = mock_dns_response(0);
            answer[..2].copy_from_slice(&query[..2]);
            answer[2] |= truncated;
            write_length_prefixed(&mut stream, &answer).await.unwrap();
        }
        stream
    });
    let relay = crate::test_support::socks5_relay().await;
    let recorder = Recorder::new(relay.addr);
    let pool = pool(
        &recorder,
        &address,
        DnsProtocol::Udp,
        UNUSED.parse().unwrap(),
    );
    let generation = honk_outbound::runtime::OutboundRuntimeRegistry::build(std::slice::from_ref(
        &recorder.node,
    ))
    .unwrap();
    pool.set_dialer(crate::test_support::dialer(&generation))
        .unwrap();

    let answer = pool.query("private", &mock_dns_query(7)).await.unwrap();
    assert_eq!(answer, mock_dns_response(7));
    assert_eq!(
        *recorder.calls.lock(),
        [
            "query",
            "select 127.0.0.1",
            "admit Selected",
            "begin",
            // The stream framing of a proxied exchange leaves no reason to truncate.
            "invalid, retried: false",
            "admit TcpFallback",
            "begin",
            "answered, retried: false",
        ]
    );
    pool.close().await;
    server.await.unwrap();
}

#[tokio::test]
async fn a_failed_retry_settles_with_the_error_of_the_first_exchange() {
    let closed = tokio::net::TcpSocket::new_v4().unwrap();
    closed.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let recorder = Recorder::new(closed.local_addr().unwrap());
    let pool = pool(
        &recorder,
        "192.0.2.53:53",
        DnsProtocol::Tcp,
        UNUSED.parse().unwrap(),
    );
    let generation = honk_outbound::runtime::OutboundRuntimeRegistry::build(std::slice::from_ref(
        &recorder.node,
    ))
    .unwrap();
    pool.set_dialer(crate::test_support::dialer(&generation))
        .unwrap();

    pool.query("private", &mock_dns_query(7)).await.unwrap_err();
    assert_eq!(
        *recorder.calls.lock(),
        [
            "query",
            "select 192.0.2.53",
            "admit Selected",
            "begin",
            "begin",
            "failed, retried: true",
        ]
    );
    pool.close().await;
}

/// Without a dialer no transport can be built.
#[tokio::test]
async fn every_address_of_a_query_reports_its_failed_setup_to_one_query() {
    let (bootstrap, task) = super::query::spawn_dual_stack_bootstrap(2).await;
    let recorder = Recorder::new(UNUSED.parse().unwrap());
    let pool = pool(
        &recorder,
        "two-addresses.test:53",
        DnsProtocol::Tcp,
        bootstrap,
    );

    pool.query("private", &mock_dns_query(7)).await.unwrap_err();
    assert_eq!(
        *recorder.calls.lock(),
        [
            "query",
            "select 127.0.0.1",
            "admit Selected",
            "setup failed",
            "select ::1",
            "admit Selected",
            "setup failed",
        ]
    );
    pool.close().await;
    task.await.unwrap();
}
