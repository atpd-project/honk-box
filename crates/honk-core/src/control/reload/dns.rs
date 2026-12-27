use super::*;
use honk_dns::forwarder::{HostsSnapshot, HostsSourceSet};
use honk_dns::policy::PolicyId;
use honk_dns::routing::DnsRouter;

pub(super) fn load_hosts_and_policy(config: &Config) -> Option<(HostsSourceSet, PolicyId)> {
    let hosts_sources = match HostsSourceSet::load(&config.dns) {
        Ok(sources) => sources,
        Err(error) => {
            warn!(target: "honk_core::control::reload::transaction", %error, "Failed to load DNS hosts snapshot");
            return None;
        }
    };
    let policy = match PolicyId::from_config_with_artifacts(
        &config.dns,
        &hosts_sources.fingerprint(),
    ) {
        Ok(policy) => policy,
        Err(error) => {
            warn!(target: "honk_core::control::reload::transaction", %error, "Failed to derive DNS policy identity");
            return None;
        }
    };
    Some((hosts_sources, policy))
}

pub(super) fn reuse_or_build_dns_router(
    current_config: &Config,
    new_config: &Config,
    current: Arc<DnsRouter>,
    rule_sets_unchanged: bool,
    shared: &mut honk_router::SharedMatchers,
) -> Option<Arc<DnsRouter>> {
    let reuse_dns_router =
        dns_routing_state_reusable(current_config, new_config) && rule_sets_unchanged;
    if reuse_dns_router {
        Some(current)
    } else {
        if let Err(error) = shared.load_rule_sets(&new_config.routing.rule_set) {
            warn!(target: "honk_core::control::reload::transaction", %error, "Failed to load rule_sets for DNS router");
            return None;
        }
        match DnsRouter::new_sharing(
            &new_config.dns,
            &new_config.experimental.clash_api.effective_modes(),
            shared,
        ) {
            Ok(router) => Some(Arc::new(router)),
            Err(error) => {
                warn!(target: "honk_core::control::reload::transaction", %error, "Failed to build DNS router");
                None
            }
        }
    }
}

pub(super) fn reuse_or_parse_hosts(
    hosts_sources: HostsSourceSet,
    current_hosts: HostsSnapshot,
) -> Option<HostsSnapshot> {
    let hosts_changed = hosts_sources.fingerprint() != current_hosts.fingerprint();
    if !hosts_changed {
        Some(current_hosts)
    } else {
        match hosts_sources.parse() {
            Ok(snapshot) => Some(snapshot),
            Err(error) => {
                warn!(target: "honk_core::control::reload::transaction", %error, "Failed to parse DNS hosts snapshot");
                None
            }
        }
    }
}

impl ControlPlane {
    /// Build a DNS forwarder from an explicit config (used by the reload
    /// pipeline's build phase — must not read live state, so the caller can
    /// abort before commit without having mutated anything).
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn build_dns_forwarder(
        &self,
        config: &Config,
        router: Arc<Router>,
        group_manager: Arc<GroupManager>,
        runtime_generation: Arc<honk_outbound::runtime::OutboundRuntimeRegistry>,
        dns_policy: honk_dns::policy::PolicyId,
        dns_router: Arc<honk_dns::routing::DnsRouter>,
        hosts_snapshot: honk_dns::forwarder::HostsSnapshot,
    ) -> anyhow::Result<(
        Arc<honk_dns::forwarder::DnsForwarder>,
        Arc<honk_dns::upstream_pool::UpstreamPool>,
    )> {
        #[cfg(feature = "tailscale")]
        let tailscale = self.tailscale_manager();
        crate::engine::build::build_upstream_pool_and_forwarder(
            config,
            &config.dns,
            config.nodes_vec(),
            config.groups_vec(),
            dns_router,
            &self.proxy_registry,
            &runtime_generation,
            &router,
            &group_manager,
            self.dns_controller.cache().await,
            &self.dns_socket_budget,
            hosts_snapshot,
            dns_policy,
            #[cfg(feature = "tailscale")]
            tailscale.as_ref(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn build_dns_forwarder_propagates_missing_external_ech_config() {
        use honk_config::node::{Node, OutboundConfig};
        use honk_config::types::NodeProtocol;

        let temp = tempfile::tempdir().unwrap();
        let ech_path = temp.path().join("ech-config");
        std::fs::write(&ech_path, crate::test_support::VALID_ECH_CONFIG_B64).unwrap();

        let mut node = Node {
            name: "ech-node".into(),
            address: "127.0.0.1".into(),
            port: 443,
            outbound: OutboundConfig::from_protocol(NodeProtocol::AnyTLS),
            ..Default::default()
        };
        let anytls = node.anytls_mut().unwrap();
        anytls.password = Some("password".into());
        anytls.tls.enabled = true;
        anytls.tls.ech_config_path = Some(ech_path.to_string_lossy().into_owned());
        node.id = node.derive_id();

        let mut config = Config::default();
        config.push_node(node);

        let dns_router =
            Arc::new(honk_dns::routing::DnsRouter::new_from_dns_config(&config.dns).unwrap());
        let initial_pool = Arc::new(
            honk_dns::upstream_pool::UpstreamPool::new(
                &config.dns.upstreams(),
                Arc::clone(&dns_router),
            )
            .unwrap(),
        );
        let initial_forwarder = Arc::new(honk_dns::forwarder::DnsForwarder::new(
            initial_pool,
            Arc::new(tokio::sync::Mutex::new(honk_dns::cache::DnsCache::new(100))),
            Arc::clone(&dns_router),
        ));
        let traffic_router =
            Router::new(&config.routing.rules, &config.routing.default_outbound).unwrap();
        let control_plane = crate::control::ControlPlane::new(
            config.clone(),
            Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
            traffic_router.clone(),
            Arc::new(honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap()),
            honk_dns::DnsResolver::new(&config.dns).unwrap(),
            initial_forwarder,
        )
        .unwrap();

        let config_nodes = config.nodes_vec();
        let source_registry = Arc::new(
            honk_outbound::runtime::OutboundRuntimeRegistry::build(&config_nodes).unwrap(),
        );
        let group_manager = Arc::new(GroupManager::new(&config.groups_vec(), &config_nodes));
        let hosts_snapshot = honk_dns::forwarder::HostsSourceSet::load(&config.dns)
            .unwrap()
            .parse()
            .unwrap();
        let dns_policy = honk_dns::policy::PolicyId::from_config_with_artifacts(
            &config.dns,
            &hosts_snapshot.fingerprint(),
        )
        .unwrap();

        std::fs::remove_file(&ech_path).unwrap();
        let result = control_plane
            .build_dns_forwarder(
                &config,
                Arc::new(traffic_router),
                group_manager,
                source_registry,
                dns_policy,
                dns_router,
                hosts_snapshot,
            )
            .await;

        let error = result
            .err()
            .expect("missing ECH file must reject preparation");
        let source = error
            .chain()
            .find_map(|cause| cause.downcast_ref::<std::io::Error>())
            .expect("preparation must preserve the file I/O error");
        assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
    }

    #[tokio::test]
    async fn rebuilt_dns_generation_keeps_the_startup_socket_partition() {
        use honk_dns::forwarder::{DnsForwarder, DnsUpstreamPool, build_dns_query};
        use honk_dns::transport::DnsSocketBudget;
        use honk_dns::upstream_pool::UpstreamPool;
        use std::time::Duration;

        let server = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        let responder = tokio::spawn(async move {
            let mut wire = [0; 512];
            loop {
                let (length, peer) = server.recv_from(&mut wire).await.unwrap();
                wire[2..4].copy_from_slice(&0x8180_u16.to_be_bytes());
                server.send_to(&wire[..length], peer).await.unwrap();
            }
        });
        let mut config = Config::default();
        config
            .dns
            .set_upstreams(vec![honk_config::dns::DnsUpstream {
                name: "default".into(),
                address: address.to_string(),
                protocol: honk_config::types::DnsProtocol::Udp,
                tls_server_name: None,
                outbound: None,
                ..Default::default()
            }]);
        let dns_router =
            Arc::new(honk_dns::routing::DnsRouter::new_from_dns_config(&config.dns).unwrap());
        let budget = DnsSocketBudget::new(1);
        let initial_pool = Arc::new(
            UpstreamPool::new(&config.dns.upstreams(), Arc::clone(&dns_router))
                .unwrap()
                .with_socket_budget(budget.clone()),
        );
        let forwarder = Arc::new(
            DnsForwarder::new(
                initial_pool.clone(),
                Arc::new(tokio::sync::Mutex::new(honk_dns::cache::DnsCache::new(16))),
                Arc::clone(&dns_router),
            )
            .with_socket_budget(budget.clone()),
        );
        let router = Router::new(&config.routing.rules, &config.routing.default_outbound).unwrap();
        let control = ControlPlane::new_with_upstream_pool(
            config.clone(),
            Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
            router.clone(),
            Arc::new(honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap()),
            forwarder,
            Arc::clone(&initial_pool),
        )
        .unwrap();
        let query = build_dns_query("reload-budget.test", 1);
        initial_pool.query("default", &query).await.unwrap();
        assert_eq!(budget.available_sockets(), 0);
        let hosts = HostsSourceSet::load(&config.dns).unwrap().parse().unwrap();
        let policy =
            PolicyId::from_config_with_artifacts(&config.dns, &hosts.fingerprint()).unwrap();
        let (_forwarder, rebuilt) = control
            .build_dns_forwarder(
                &config,
                Arc::new(router),
                Arc::new(GroupManager::new(&config.groups_vec(), &config.nodes_vec())),
                Arc::new(
                    honk_outbound::runtime::OutboundRuntimeRegistry::build(&config.nodes_vec())
                        .unwrap(),
                ),
                policy,
                dns_router,
                hosts,
            )
            .await
            .unwrap();
        let mut blocked = Box::pin(rebuilt.query("default", &query));
        assert!(futures::poll!(blocked.as_mut()).is_pending());
        drop(blocked);
        assert_eq!(budget.available_sockets(), 0);
        initial_pool.close().await;
        tokio::time::timeout(Duration::from_secs(1), rebuilt.query("default", &query))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(budget.available_sockets(), 0);
        rebuilt.close().await;
        assert_eq!(budget.available_sockets(), 1);
        responder.abort();
        let _ = responder.await;
    }
}
