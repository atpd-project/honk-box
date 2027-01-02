use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const WAIT: Duration = Duration::from_secs(5);

struct Relay {
    client: TcpStream,
    upstream: TcpStream,
    serve: tokio::task::JoinHandle<anyhow::Result<()>>,
}

impl Relay {
    /// Relays a client of `ingress` through the SOCKS5 server on `proxy`.
    async fn open(
        handle: &crate::control::connection::ControlPlaneHandle,
        ingress: &TcpListener,
        proxy: &TcpListener,
    ) -> anyhow::Result<Self> {
        let destination = ingress.local_addr()?;
        let client = TcpStream::connect(destination).await?;
        let (accepted, peer) = ingress.accept().await?;
        store_active_tcp_flow(handle, destination, peer).await?;
        let handle = handle.clone();
        let serve = tokio::spawn(async move { handle.serve_connection(accepted, peer).await });
        let (mut upstream, _) = proxy.accept().await?;
        upstream.read_exact(&mut [0; 3]).await?;
        upstream.write_all(&[5, 0]).await?;
        upstream.read_exact(&mut [0; 10]).await?;
        upstream.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
        let mut relay = Self {
            client,
            upstream,
            serve,
        };
        // A reload discards a dial still in progress, so return only once it relays.
        relay.assert_open().await?;
        Ok(relay)
    }

    async fn assert_open(&mut self) -> anyhow::Result<()> {
        tokio::time::timeout(WAIT, async {
            self.client.write_u8(b'q').await?;
            assert_eq!(self.upstream.read_u8().await?, b'q');
            self.upstream.write_u8(b'r').await?;
            assert_eq!(self.client.read_u8().await?, b'r');
            Ok(())
        })
        .await?
    }

    async fn assert_closed(mut self) -> anyhow::Result<()> {
        tokio::time::timeout(WAIT, async {
            // Either side may see an orderly end or a reset.
            assert_eq!(self.client.read(&mut [0; 1]).await.unwrap_or(0), 0);
            assert_eq!(self.upstream.read(&mut [0; 1]).await.unwrap_or(0), 0);
            self.serve.await?
        })
        .await?
    }
}

#[tokio::test]
async fn reload_closes_only_the_tcp_relays_the_new_configuration_drops() -> anyhow::Result<()> {
    let kept_proxy = TcpListener::bind("127.0.0.1:0").await?;
    let removed_proxy = TcpListener::bind("127.0.0.1:0").await?;
    let kept_ingress = TcpListener::bind("127.0.0.1:0").await?;
    let removed_ingress = TcpListener::bind("127.0.0.1:0").await?;
    let kept =
        support::canonical_socks5("kept", "127.0.0.1", kept_proxy.local_addr()?.port(), None);
    let removed = support::canonical_socks5(
        "removed",
        "127.0.0.1",
        removed_proxy.local_addr()?.port(),
        None,
    );

    let mut config = Config::default();
    config.set_nodes(vec![kept.clone(), removed.clone()]);
    config.set_groups(
        [("main", kept.id), ("other", removed.id)]
            .map(|(name, node)| Group {
                name: name.into(),
                nodes: vec![node],
                final_outbound: Some("block".into()),
                ..Default::default()
            })
            .into(),
    );
    config.ensure_builtin_nodes();
    config.ebpf_inbound_mut().nfqueue_enable = false;
    config.ebpf_inbound_mut().dial_mode = "ip".into();
    config.routing.default_outbound = "main".into();
    config
        .routing
        .rules
        .push(honk_config::routing::RoutingRule {
            name: "other".into(),
            condition: honk_config::routing::RoutingCondition {
                port: vec![removed_ingress.local_addr()?.port().to_string()],
                ..Default::default()
            },
            outbound: honk_config::routing::RoutingOutbound::Simple("other".into()),
            priority: 0,
            must: false,
            mark: 0,
        });
    let plane = ControlPlane::new(
        config.clone(),
        Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
        Router::from_config(&config.routing)?,
        Arc::new(ProxyRegistry::default_resolver()?),
        DnsResolver::new(&honk_config::dns::DnsConfig::default())?,
        support::test_dns_forwarder(),
    )?;
    let handle = plane.spawn_handle();
    let retirement = support::TestRetirement::start(&handle);
    // As without an API or an interrupting group; `spawn_handle` turns it on in tests.
    handle.connection_tracker.disable_api();
    assert!(!handle.connection_tracker.is_enabled());
    let mut on_kept = Relay::open(&handle, &kept_ingress, &kept_proxy).await?;
    let mut on_removed = Relay::open(&handle, &removed_ingress, &removed_proxy).await?;

    // Nothing changed, then only a setting that routes nothing.
    assert!(
        plane
            .reload_runtime_config(config.clone(), Default::default())
            .await
    );
    config.runtime_mut().check_tolerance_ms += 1;
    assert!(
        plane
            .reload_runtime_config(config.clone(), Default::default())
            .await
    );
    // A group gains a member, as in a subscription refresh.
    let added = support::canonical_socks5("added", "127.0.0.1", 9, None);
    config.push_node(added.clone());
    config.groups_mut().next().unwrap().nodes.push(added.id);
    assert!(
        plane
            .reload_runtime_config(config.clone(), Default::default())
            .await
    );
    // A rejected reload, although it would block everything.
    let mut rejected = config.clone();
    rejected.dns.bind = "127.0.0.1:5399".into();
    rejected.routing.rules.clear();
    rejected.routing.default_outbound = "block".into();
    assert!(
        !plane
            .reload_runtime_config(rejected, Default::default())
            .await
    );
    on_kept.assert_open().await?;
    on_removed.assert_open().await?;

    config.retain_nodes(|node| node.id != removed.id);
    config.groups_mut().nth(1).unwrap().nodes.clear();
    assert!(
        plane
            .reload_runtime_config(config.clone(), Default::default())
            .await
    );
    on_removed.assert_closed().await?;
    on_kept.assert_open().await?;

    config.routing.rules.clear();
    config.routing.default_outbound = "block".into();
    config.set_groups(Vec::new());
    assert!(
        plane
            .reload_runtime_config(config, Default::default())
            .await
    );
    on_kept.assert_closed().await?;
    // Stats are pruned before flows close, so the removed group keeps the closing flow's bytes.
    let stats = plane.core.stats.snapshot();
    let main = stats.get("main").expect("main had an open flow");
    assert!(main.tx_bytes > 0 && main.rx_bytes > 0);
    retirement.join(&handle).await
}

#[tokio::test]
async fn reload_that_blocks_a_destination_closes_its_udp_session() -> anyhow::Result<()> {
    let mut config = Config::default();
    config.ensure_builtin_nodes();
    config.ebpf_inbound_mut().nfqueue_enable = false;
    config.ebpf_inbound_mut().dial_mode = "ip".into();
    config.routing.default_outbound = "direct".into();
    let mut plane = control_plane(config.clone());
    plane.flows.udp_pool = Arc::new(UdpEndpointPool::with_reply_socket_factory(
        8,
        Arc::new(support::UdpTestReplySocketFactory),
    ));
    let handle = plane.spawn_handle();
    let server = UdpSocket::bind("127.0.0.1:0").await?;
    let target = server.local_addr()?;
    let client = addr("10.0.0.2:53000");
    serve_test_udp_to(&handle, client, target, b"first").await?;
    assert!(plane.flows.udp_pool.get(client, target).is_some());

    config.routing.default_outbound = "block".into();
    assert!(
        plane
            .reload_runtime_config(config, Default::default())
            .await
    );
    assert!(plane.flows.udp_pool.get(client, target).is_none());
    assert!(plane.flows.udp_pool.shutdown().await.joined);
    Ok(())
}

#[test]
fn a_group_lost_member_counts_only_while_it_survives() {
    use crate::control::reload::routing_policy_changed;

    let member = uuid::Uuid::from_u128(1);
    let mut current = Config::default();
    current.push_group(Group {
        name: "main".into(),
        nodes: vec![member],
        ..Default::default()
    });
    let mut candidate = current.clone();
    assert!(!routing_policy_changed(&current, &candidate, |_| true));
    let mut reordered = current.clone();
    reordered.push_group(Group {
        name: "other".into(),
        ..Default::default()
    });
    let mut swapped = reordered.clone();
    let mut groups = swapped.groups_vec();
    groups.swap(0, 1);
    swapped.set_groups(groups);
    assert!(!routing_policy_changed(&reordered, &swapped, |_| true));
    assert!(routing_policy_changed(&current, &reordered, |_| true));
    candidate.groups_mut().next().unwrap().nodes = vec![uuid::Uuid::from_u128(2)];
    assert!(!routing_policy_changed(&current, &candidate, |_| false));
    assert!(routing_policy_changed(&current, &candidate, |id| *id == member));
    candidate = current.clone();
    candidate.groups_mut().next().unwrap().policy = GroupPolicy::Fallback;
    assert_ne!(
        current.groups().next().unwrap().policy,
        GroupPolicy::Fallback
    );
    assert!(routing_policy_changed(&current, &candidate, |_| true));
}
