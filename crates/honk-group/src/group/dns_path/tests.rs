use honk_config::group::{Group, GroupPolicy};
use honk_config::node::Node;
use honk_outbound::proxy::{ChainHopFailure, NodeFailure, TargetFailure, test_prefix_refusal};

use super::*;
use crate::alive::AliveDialerSet;

const TARGET: &str = "192.0.2.53:53";

fn select(query: &Arc<dyn DnsPathQuery>, group: &str, protocol: DnsProtocol) -> DnsPath {
    Arc::clone(query)
        .select(group, protocol, "192.0.2.53", TARGET.parse().unwrap())
        .path
        .expect("selected path")
}

fn admit(path: &DnsPath, carrier: DnsCarrier) -> Result<Box<dyn DnsAttempt>, PacketRejection> {
    path.evidence.clone().expect("evidence").admit(carrier)
}

/// A group whose member leaves through an exit, so its path is a two-hop route.
fn exit_manager() -> Arc<GroupManager> {
    manager_through("land").0
}

fn manager_through(exit: &str) -> (Arc<GroupManager>, Arc<AliveDialerSet>, [Node; 2]) {
    let nodes = ["leaf", "land"]
        .map(|name| Node::from_share_link(&format!("socks5://{name}.test:1080#{name}")).unwrap());
    let group = Group {
        name: "exited".into(),
        policy: GroupPolicy::Selector,
        nodes: vec![nodes[0].id],
        exit: Some(exit.into()),
        ..Default::default()
    };
    let alive = Arc::new(AliveDialerSet::new());
    let manager = Arc::new(GroupManager::with_alive_set(
        &[group],
        &nodes,
        Some(Arc::clone(&alive)),
    ));
    manager.publish_route_health();
    (manager, alive, nodes)
}

fn available(manager: &GroupManager, path: &DnsPath) -> bool {
    manager.route_prefix_available(path.route.as_ref().unwrap(), IpVersion::V4)
}

/// The strikes that take a prefix down.
const STRIKES: usize = 10;

#[test]
fn only_a_located_failure_of_the_last_or_first_exchange_strikes_the_route() {
    let refusal = test_prefix_refusal(1);
    let other = anyhow::anyhow!("no locator");
    let local = anyhow::Error::new(PacketRejection::Capacity);
    let failed = DnsExchange::Failed;
    for (name, result, first, strikes) in [
        ("located", failed(&refusal), None, true),
        (
            "located after another",
            failed(&refusal),
            Some(&other),
            true,
        ),
        (
            "unlocated after located",
            failed(&other),
            Some(&refusal),
            true,
        ),
        (
            "invalid after located",
            DnsExchange::Invalid,
            Some(&refusal),
            true,
        ),
        (
            "own refusal after located",
            failed(&local),
            Some(&refusal),
            false,
        ),
        ("unlocated", failed(&other), None, false),
        ("invalid", DnsExchange::Invalid, None, false),
        (
            "answered after located",
            DnsExchange::Answered,
            Some(&refusal),
            false,
        ),
    ] {
        let manager = exit_manager();
        let path = select(
            &(Arc::clone(&manager) as Arc<dyn DnsPaths>).query(),
            "exited",
            DnsProtocol::Tcp,
        );
        for _ in 0..STRIKES {
            let query = (Arc::clone(&manager) as Arc<dyn DnsPaths>).query();
            let path = select(&query, "exited", DnsProtocol::Tcp);
            let mut attempt = admit(&path, DnsCarrier::Selected).unwrap();
            assert!(attempt.begin().is_none(), "only Score records progress");
            if first.is_some() {
                attempt.begin();
            }
            attempt.settle(result, first);
        }
        assert_eq!(available(&manager, &path), !strikes, "{name}");
    }
}

#[test]
fn one_query_strikes_a_path_once() {
    let refusal = test_prefix_refusal(1);
    let manager = exit_manager();
    let query = (Arc::clone(&manager) as Arc<dyn DnsPaths>).query();
    let path = select(&query, "exited", DnsProtocol::Tcp);
    for _ in 0..STRIKES {
        let path = select(&query, "exited", DnsProtocol::Tcp);
        let mut attempt = admit(&path, DnsCarrier::Selected).unwrap();
        attempt.begin();
        attempt.settle(DnsExchange::Failed(&refusal), None);
    }
    assert!(available(&manager, &path));
}

#[test]
fn an_answer_outdates_the_first_exchange_but_not_the_retry() {
    let refusal = test_prefix_refusal(1);
    let other = anyhow::anyhow!("no locator");
    for (result, first, strikes) in [
        (DnsExchange::Failed(&refusal), &other, true),
        (DnsExchange::Failed(&other), &refusal, false),
    ] {
        let manager = exit_manager();
        let mut attempts: Vec<_> = (0..=STRIKES)
            .map(|_| {
                let query = (Arc::clone(&manager) as Arc<dyn DnsPaths>).query();
                let path = select(&query, "exited", DnsProtocol::Tcp);
                let mut attempt = admit(&path, DnsCarrier::Selected).unwrap();
                attempt.begin();
                (path, attempt)
            })
            .collect();
        let (path, mut answered) = attempts.pop().unwrap();
        answered.begin();
        answered.settle(DnsExchange::Answered, None);
        for (_, mut attempt) in attempts {
            attempt.begin();
            attempt.settle(result, Some(first));
        }
        assert_eq!(available(&manager, &path), !strikes);
    }
}

fn score_group(name: &str, nodes: &[&Node], groups: &[&str]) -> Group {
    Group {
        name: name.into(),
        policy: GroupPolicy::Score,
        nodes: nodes.iter().map(|node| node.id).collect(),
        groups: groups.iter().map(|name| (*name).to_owned()).collect(),
        ..Default::default()
    }
}

#[test]
fn a_tcp_fallback_follows_an_admitted_exchange_of_the_same_groups() {
    let node = Node::from_share_link("socks5://leaf.test:1080#leaf").unwrap();
    let manager = Arc::new(GroupManager::new(
        &[
            score_group("parent", &[], &["child"]),
            score_group("child", &[&node], &[]),
            score_group("unrelated", &[&node], &[]),
        ],
        std::slice::from_ref(&node),
    ));
    let starts = |group| {
        [SelectionNetwork::Tcp, SelectionNetwork::Udp].map(|network| {
            manager
                .score_budget_counters(group, network)
                .business_starts
        })
    };
    let query = (Arc::clone(&manager) as Arc<dyn DnsPaths>).query();
    let path = select(&query, "parent", DnsProtocol::Udp);
    assert_eq!(path.chain, ["parent", "child", "leaf"]);
    assert_eq!(
        admit(&path, DnsCarrier::TcpFallback).err(),
        Some(PacketRejection::Cancelled)
    );
    // One DNS query is one business, however many exchanges it takes.
    for carrier in [DnsCarrier::Selected, DnsCarrier::TcpFallback] {
        let mut attempt = admit(&path, carrier).unwrap();
        assert!(attempt.begin().is_some());
        attempt.settle(DnsExchange::Answered, None);
        assert_eq!(starts("parent"), [1, 0]);
        assert_eq!(starts("child"), [1, 0]);
    }
    assert_eq!(starts("unrelated"), [0, 0]);

    // Neither is a later selection of the same query, on any carrier.
    let path = select(&query, "child", DnsProtocol::Quic);
    admit(&path, DnsCarrier::Selected).unwrap().begin();
    assert_eq!(starts("child"), [1, 0]);
    assert_eq!(manager.score_state().root_business_starts(), 1);
}

#[test]
fn a_member_that_is_its_own_exit_is_blamed_without_a_locator() {
    let (manager, alive, [leaf, _]) = manager_through("leaf");
    let failure = anyhow::Error::new(NodeFailure(anyhow::anyhow!("refused")));
    for _ in 0..STRIKES {
        let query = (Arc::clone(&manager) as Arc<dyn DnsPaths>).query();
        let path = select(&query, "exited", DnsProtocol::Tcp);
        assert_eq!((path.route, path.collapse), (None, ExitCollapse::Member));
        let mut attempt = admit(&path, DnsCarrier::Selected).unwrap();
        attempt.begin();
        attempt.settle(DnsExchange::Failed(&failure), None);
    }
    assert!(!alive.is_alive_for(leaf.id, ProbeDomain::Tcp, IpVersion::V4));
}

#[test]
fn the_carrier_decides_the_health_gate_and_the_score_bucket() {
    let v4: SocketAddr = TARGET.parse().unwrap();
    let v6: SocketAddr = "[2001:db8::53]:853".parse().unwrap();
    for (protocol, network, domain) in [
        (DnsProtocol::Udp, SelectionNetwork::Tcp, ProbeDomain::Tcp),
        (DnsProtocol::Https, SelectionNetwork::Tcp, ProbeDomain::Tcp),
        (
            DnsProtocol::Quic,
            SelectionNetwork::Udp,
            ProbeDomain::DataUdp,
        ),
        (DnsProtocol::H3, SelectionNetwork::Udp, ProbeDomain::DataUdp),
    ] {
        let context = selection_context(protocol, "192.0.2.53", v4);
        assert_eq!((context.network, context.probe_domain), (network, domain));
        assert_eq!(context.target, Some(ScoreTarget::from(v4)));
        assert_eq!(context.health_family, IpVersion::V4);
    }
    let context = selection_context(DnsProtocol::Tls, "dns.test", v6);
    assert_eq!(context.target, Some(ScoreTarget::domain("dns.test", 853)));
    assert_eq!(context.target_family, Some(IpVersion::V6));
    assert_eq!(context.health_family, IpVersion::V6);
}

fn evidence(target: OwnedTarget, packet: bool) -> Evidence {
    Evidence {
        query: Arc::new(Query {
            manager: Arc::new(GroupManager::new(&[], &[])),
            state: Mutex::default(),
        }),
        target,
        packet,
        feedback: None,
        health: None,
    }
}

#[test]
fn a_packet_chain_is_debited_only_for_a_hop_it_contains() {
    let front = Node::from_share_link("socks5://127.0.0.1:1080#front").unwrap();
    let exit = Node::from_share_link("trojan://secret@127.0.0.1:443#land").unwrap();
    let chain = OwnedTarget::node(Node::chain_from_nodes("via", &[&front, &exit]).unwrap());
    let misplaced = ChainHopFailure {
        hop: 2,
        node: exit.id,
        error: NodeFailure(anyhow::anyhow!("missing admitted hop")).into(),
    };
    let chain = evidence(chain, true);
    for (error, expected) in [
        (anyhow::Error::new(misplaced), ScoreOutcome::RouteFailure),
        (
            TargetFailure(anyhow::anyhow!("requested target refused")).into(),
            ScoreOutcome::TargetFailure,
        ),
        (PacketRejection::Capacity.into(), ScoreOutcome::Rejected),
        (PacketRejection::Cancelled.into(), ScoreOutcome::Cancelled),
    ] {
        assert_eq!(chain.outcome(DnsExchange::Failed(&error)), expected);
    }
    assert_eq!(
        chain.outcome(DnsExchange::Invalid),
        ScoreOutcome::RouteFailure
    );

    let plain = evidence(OwnedTarget::node(front.clone()), false);
    assert_eq!(plain.outcome(DnsExchange::Invalid), ScoreOutcome::Other);
    assert_eq!(plain.outcome(DnsExchange::Answered), ScoreOutcome::Success);

    let mut collapsed = OwnedTarget::node(front);
    let error = anyhow::anyhow!("no locator");
    let unmapped = ScoreOutcome::from_error(&error);
    assert_eq!(plain.setup_outcome(&error), unmapped);
    assert_eq!(chain.setup_outcome(&error), unmapped);
    collapsed.collapse = ExitCollapse::Direct;
    assert_eq!(
        evidence(collapsed, false).setup_outcome(&error),
        ScoreOutcome::RouteFailure
    );
    assert_ne!(unmapped, ScoreOutcome::RouteFailure);
}
