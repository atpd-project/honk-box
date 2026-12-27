//! Publishing a new configuration and ending the flows it no longer covers.

use super::*;
use crate::reload_policy::{groups_changed, normalize_reload_metadata};

impl Sources {
    pub(super) fn with_config(&self, cfg: &Config) -> Self {
        let mut config = with_tailnet_nodes(cfg);
        // Parsing a file again gives its subscriptions new ids.
        for subscription in &mut config.subscriptions {
            let known = &self.config.subscriptions;
            if let Some(known) = known.iter().find(|known| known.name == subscription.name) {
                subscription.id = known.id;
            }
        }
        Self {
            config,
            subscribed: self.subscribed.clone(),
        }
    }

    /// The configuration plus the nodes of its enabled subscriptions; a name
    /// already taken wins over a fetched node.
    pub(super) fn merged(&self) -> (Config, usize) {
        let mut merged = self.config.clone();
        let mut names: std::collections::HashSet<String> =
            merged.nodes().map(|node| node.name.clone()).collect();
        let mut added = 0;
        let fetched = self
            .config
            .subscriptions
            .iter()
            .filter(|subscription| subscription.enabled)
            .filter_map(|subscription| {
                Some((subscription, self.subscribed.get(&subscription.name)?))
            });
        for (subscription, nodes) in fetched {
            for node in nodes {
                let mut node = node.clone();
                // Groups find the nodes of their `providers` by it.
                node.subscription_id = Some(subscription.id);
                if let Some(dialer) = &subscription.override_dialer
                    && !dialer.apply_to_node(&mut node)
                {
                    tracing::warn!(node = %node.name, "subscription node cannot be dialed through a detour; ignored");
                    continue;
                }
                if names.insert(node.name.clone()) {
                    merged.push_node(node);
                    added += 1;
                }
            }
        }
        (merged, added)
    }
}

impl UserspaceRouter {
    pub(super) fn apply(&self, cfg: &Config) -> anyhow::Result<()> {
        // The mode list is fixed for the process; its ids must match `self.mode`.
        let modes = self.mode.read().modes().to_vec();
        let old_state = self.state();
        let mut cfg = cfg.clone();
        normalize_reload_metadata(&old_state.config, &mut cfg);
        let new_state = UserspaceState::build(&cfg, &self.alive, &self.registry, &modes)?;
        self.warn_unusable_references(&new_state);
        for group in &old_state.group_names {
            if let Some(choice) = old_state
                .groups
                .get_selector_choice(group, SelectionNetwork::Tcp)
            {
                let _ = new_state
                    .groups
                    .set_selector_choice(group, &choice, SelectorNetworks::Tcp);
            }
            if let Some(choice) = old_state
                .groups
                .get_selector_choice(group, SelectionNetwork::Udp)
            {
                let _ = new_state
                    .groups
                    .set_selector_choice(group, &choice, SelectorNetworks::Udp);
            }
        }
        self.interrupt_flows_on_change(&new_state.groups, &new_state.group_configs);
        install_node_host_resolver(&new_state);
        health::install_probers(&new_state, &self.alive, &self.registry, &self.stats);
        #[cfg(feature = "tailscale")]
        if let Some(tailnets) = self.tailnets.get() {
            tailnets.serve_dns(&new_state);
        }
        let new_state = Arc::new(new_state);
        *self.state.write() = Arc::clone(&new_state);
        self.dns_names.set_enabled(cfg.dns.reverse_mapping);
        self.generation.fetch_add(1, Ordering::Relaxed);
        #[cfg(feature = "tailscale")]
        if let Some(tailnets) = self.tailnets.get() {
            tailnets.publish(&self.state);
        }
        honk_transport::bootstrap::clear_bootstrap_cache();

        let survives = |id: &uuid::Uuid| new_state.runtimes.dials_like(&old_state.runtimes, id);
        let policy_changed = old_state.router.rule_set_fingerprint()
            != new_state.router.rule_set_fingerprint()
            || old_state.config.routing != new_state.config.routing
            || groups_changed(&old_state.group_configs, &new_state.group_configs, survives);
        let closed = self
            .tracker
            .close_after_reload(policy_changed, |dial| dial.hops().iter().all(survives));
        if closed != 0 {
            tracing::info!(
                policy_changed,
                closed,
                "Closing connections the new configuration no longer covers"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection_tracker::FlowPath;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const WAIT: Duration = Duration::from_secs(5);

    fn meta() -> InboundMeta {
        InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "mixed",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        }
    }

    /// A TCP flow and the far end of it.
    struct Flow {
        client: Box<dyn AsyncReadWrite>,
        remote: tokio::net::TcpStream,
    }

    impl Flow {
        /// `server` is the SOCKS5 proxy the flow uses, or its target if it goes direct.
        async fn open(
            router: &UserspaceRouter,
            target: SocketAddr,
            server: &TcpListener,
            socks: bool,
        ) -> Self {
            let accept = async {
                let (mut remote, _) = server.accept().await.unwrap();
                if socks {
                    remote.read_exact(&mut [0; 3]).await.unwrap();
                    remote.write_all(&[5, 0]).await.unwrap();
                    remote.read_exact(&mut [0; 10]).await.unwrap();
                    let reply = [5, 0, 0, 1, 0, 0, 0, 0, 0, 0];
                    remote.write_all(&reply).await.unwrap();
                }
                remote
            };
            let target = TargetAddr::Ip(target);
            let meta = meta();
            let both = async { tokio::join!(router.open_tcp(&meta, &target), accept) };
            let (client, remote) = tokio::time::timeout(WAIT, both).await.unwrap();
            let client = client.unwrap();
            Self { client, remote }
        }

        async fn is_open(&mut self) -> bool {
            tokio::time::timeout(WAIT, async {
                if self.client.write_all(b"q").await.is_err() {
                    return false;
                }
                assert_eq!(self.remote.read_u8().await.unwrap(), b'q');
                self.remote.write_all(b"r").await.unwrap();
                self.client.read_u8().await.is_ok()
            })
            .await
            .unwrap()
        }
    }

    /// #290
    #[tokio::test]
    async fn a_reload_ends_only_the_flows_it_no_longer_covers() {
        let [kept, changed, direct] = [
            TcpListener::bind("127.0.0.1:0").await.unwrap(),
            TcpListener::bind("127.0.0.1:0").await.unwrap(),
            TcpListener::bind("127.0.0.1:0").await.unwrap(),
        ];
        let port = |listener: &TcpListener| listener.local_addr().unwrap().port();
        let config = |changed_port: u16, last: &str| {
            let node = |tag: &str, port: u16| {
                serde_json::json!({
                    "tag": tag, "type": "socks", "server": "127.0.0.1", "server_port": port
                })
            };
            let config = serde_json::json!({
                "outbounds": [
                    node("kept", port(&kept)),
                    node("changed", changed_port),
                    { "tag": "one", "type": "selector", "outbounds": ["kept"] },
                    { "tag": "two", "type": "selector", "outbounds": ["changed", "kept"] }
                ],
                "route": {
                    "rules": [
                        { "port": [1001], "outbound": "one" },
                        { "port": [1002], "outbound": "two" }
                    ],
                    "final": last
                }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let first = config(port(&changed), "direct");
        let router = UserspaceRouter::from_config(&first, None, None).unwrap();
        router.connection_tracker().enable();
        let direct_addr = direct.local_addr().unwrap();
        let mut on_kept = Flow::open(&router, "192.0.2.1:1001".parse().unwrap(), &kept, true).await;
        let mut on_changed =
            Flow::open(&router, "192.0.2.1:1002".parse().unwrap(), &changed, true).await;
        let mut on_direct = Flow::open(&router, direct_addr, &direct, false).await;
        let session = router
            .open_udp(&meta(), &TargetAddr::Ip(direct_addr))
            .await
            .unwrap();
        let mut buf = [0; 8];

        // Parsing again gives the groups new ids, which must not count as a change.
        router.reload(&config(port(&changed), "direct")).unwrap();
        router.reload(&config(port(&changed), "typo")).unwrap_err();
        for flow in [&mut on_kept, &mut on_changed, &mut on_direct] {
            assert!(flow.is_open().await);
        }

        // The node moved to another port.
        router.reload(&config(1, "direct")).unwrap();
        assert!(!on_changed.is_open().await);
        assert!(on_kept.is_open().await);
        assert!(on_direct.is_open().await);
        let receive = session.recv_packet(&mut buf);
        let receive = tokio::time::timeout(Duration::from_millis(100), receive).await;
        assert!(receive.is_err(), "the UDP session stays open");

        router.reload(&config(1, "block")).unwrap();
        assert!(!on_direct.is_open().await);
        let receive = tokio::time::timeout(WAIT, session.recv_packet(&mut buf)).await;
        assert!(receive.unwrap().is_err());
        assert!(
            !on_kept.is_open().await,
            "routed by rules that were replaced"
        );
    }

    /// #302
    #[tokio::test]
    async fn new_and_deleted_group_members_leave_the_other_flows_open() {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = server.local_addr().unwrap().port();
        let config = |nodes: &[&str], members: &[&str], inner: &[&str]| {
            let mut outbounds: Vec<_> = nodes
                .iter()
                .enumerate()
                .map(|(i, tag)| {
                    // Every node but the used one has a port of its own, so ids differ.
                    let port = if *tag == "used" { port } else { 1 + i as u16 };
                    serde_json::json!({
                        "tag": tag, "type": "socks", "server": "127.0.0.1", "server_port": port
                    })
                })
                .collect();
            outbounds.extend([
                serde_json::json!({ "tag": "edited", "type": "selector", "outbounds": members }),
                serde_json::json!({ "tag": "outer", "type": "selector", "outbounds": inner }),
                serde_json::json!({ "tag": "inner", "type": "selector", "outbounds": ["used"] }),
                serde_json::json!({ "tag": "other", "type": "selector", "outbounds": ["used"] }),
            ]);
            let config = serde_json::json!({
                "outbounds": outbounds, "route": { "final": "other" }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let first = config(&["used", "a"], &["used", "a"], &["used"]);
        let router = UserspaceRouter::from_config(&first, None, None).unwrap();
        router.connection_tracker().enable();
        let target = "192.0.2.1:80".parse().unwrap();
        let mut flow = Flow::open(&router, target, &server, true).await;

        for (step, next) in [
            (
                "new node",
                config(&["used", "a", "b"], &["used", "a", "b"], &["used"]),
            ),
            (
                "new order",
                config(&["used", "a", "b"], &["b", "a", "used"], &["used"]),
            ),
            (
                "deleted node",
                config(&["used", "a"], &["a", "used"], &["used"]),
            ),
            (
                "new subgroup",
                config(&["used", "a"], &["a", "used"], &["used", "inner"]),
            ),
        ] {
            router.reload(&next).unwrap();
            assert!(flow.is_open().await, "{step}");
        }

        // The subgroup still exists but left its group.
        let next = config(&["used", "a"], &["a", "used"], &["used"]);
        router.reload(&next).unwrap();
        assert!(!flow.is_open().await);
        let mut flow = Flow::open(&router, target, &server, true).await;
        // So does the node.
        let next = config(&["used", "a"], &["used"], &["used"]);
        router.reload(&next).unwrap();
        assert!(!flow.is_open().await);
    }

    /// Parsing the file again gives its subscriptions new ids, which must not empty the groups
    /// that take their nodes.
    #[tokio::test]
    async fn an_unchanged_reload_keeps_provider_members_and_their_flows() {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = server.local_addr().unwrap().port();
        let parse = || {
            let config = serde_json::json!({
                "providers": [
                    { "tag": "sub", "type": "remote", "url": "https://sub.example/nodes" }
                ],
                "outbounds": [
                    { "tag": "picked", "type": "selector", "providers": ["sub"] }
                ],
                "route": { "final": "picked" }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let node = serde_json::json!({ "outbounds": [
            { "tag": "fetched", "type": "socks", "server": "127.0.0.1", "server_port": port }
        ]});
        let node = Config::from_json_str(&node.to_string()).unwrap();
        let fetched: Vec<_> = node.nodes().cloned().collect();

        let router = UserspaceRouter::from_config(&parse(), None, None).unwrap();
        router.connection_tracker().enable();
        router
            .set_subscription_nodes(HashMap::from([("sub".to_owned(), fetched)]))
            .unwrap();
        let target = "192.0.2.1:80".parse().unwrap();
        let mut flow = Flow::open(&router, target, &server, true).await;

        router.reload(&parse()).unwrap();
        assert!(flow.is_open().await);
        Flow::open(&router, target, &server, true).await;
    }

    /// A flow still being dialed when the reload commits is not listed yet.
    #[tokio::test]
    async fn a_flow_routed_before_the_reload_ends_when_it_is_listed_after() {
        let tracker = Arc::new(ConnectionTracker::new());
        tracker.enable();
        let path = || FlowPath {
            dial: None,
            reloads: 0,
        };
        let track = |path: FlowPath| {
            let (client, remote) = tokio::io::duplex(8);
            let source = "127.0.0.1:50000".parse().unwrap();
            let client = tracker.track_stream(
                Box::new(client),
                source,
                "192.0.2.1:1".into(),
                None,
                "direct".into(),
                "Fallback".into(),
                None,
                Vec::new(),
                path,
            );
            (client, remote)
        };
        let (mut before, _remote) = track(path());
        assert_eq!(tracker.close_after_reload(false, |_| false), 0);
        before.write_u8(1).await.unwrap();

        let (mut late, _remote) = track(path());
        late.write_u8(1).await.unwrap_err();
    }
}
