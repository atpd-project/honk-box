//! Coherent [`FlowStateSource`] backed by the Unix gateway `ControlPlane`.

use std::sync::{Arc, Weak};
use std::time::Duration;

use async_trait::async_trait;
use honk_config::Config;
use honk_dns::DnsService;
use honk_endpoint::EndpointManager;
use honk_group::group::GroupManager;
use honk_inbound::BridgeVia;
use honk_outbound::runtime::OutboundRuntimeRegistry;
use honk_router::Router;
use tokio::sync::RwLock;

use super::dns::{FlowDns, SystemDnsFallback};
use super::source::{FlowSnapshot, FlowStateSource, GenerationStamp};
use crate::bridged::Bridges;
use crate::mode::SharedModeState;

type SharedRouter = Arc<RwLock<Router>>;
type SharedConfig = Arc<RwLock<Arc<Config>>>;
type SharedGroups = Arc<parking_lot::RwLock<Arc<GroupManager>>>;
type SharedRuntimes = Arc<parking_lot::RwLock<Arc<OutboundRuntimeRegistry>>>;

/// Reads routing, config, group, runtime, mode, and catalog state under the
/// same lock hierarchy as reload publication (`control/reload/transaction.rs:722-735`).
pub(crate) struct GatewayFlowSource {
    router: SharedRouter,
    config: SharedConfig,
    group_manager: SharedGroups,
    runtime_registry: SharedRuntimes,
    endpoints: Option<Arc<EndpointManager>>,
    dns_service: Option<DnsService>,
    mode: SharedModeState,
    #[cfg(feature = "native_api")]
    native: Option<Arc<crate::observe::Observation>>,
    connect_timeout: Duration,
    bridges_cache: parking_lot::Mutex<(Weak<Config>, Arc<Bridges>)>,
}

impl GatewayFlowSource {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        router: SharedRouter,
        config: SharedConfig,
        group_manager: SharedGroups,
        runtime_registry: SharedRuntimes,
        initial_config: &Arc<Config>,
        endpoints: Option<Arc<EndpointManager>>,
        dns_service: Option<DnsService>,
        mode: SharedModeState,
        #[cfg(feature = "native_api")] native: Option<Arc<crate::observe::Observation>>,
        connect_timeout: Duration,
    ) -> Self {
        let bridges = Arc::new(Bridges::of(initial_config.nodes(), initial_config.groups()));
        Self {
            router,
            config,
            group_manager,
            runtime_registry,
            endpoints,
            dns_service,
            mode,
            #[cfg(feature = "native_api")]
            native,
            connect_timeout,
            bridges_cache: parking_lot::Mutex::new((Arc::downgrade(initial_config), bridges)),
        }
    }

    fn refresh_bridges(&self, config: &Arc<Config>) -> Arc<Bridges> {
        let mut cached = self.bridges_cache.lock();
        if cached.0.strong_count() == 0 || !std::ptr::eq(cached.0.as_ptr(), Arc::as_ptr(config)) {
            let bridges = Arc::new(Bridges::of(config.nodes(), config.groups()));
            *cached = (Arc::downgrade(config), bridges);
        }
        Arc::clone(&cached.1)
    }
}

#[async_trait]
impl FlowStateSource for GatewayFlowSource {
    async fn snapshot(&self) -> FlowSnapshot {
        // Match reload publication lock order (`control/reload/transaction.rs:722-735`).
        let router_guard = self.router.read().await;
        let config_guard = self.config.read().await;
        let router = router_guard.clone();
        let config = Arc::clone(&*config_guard);
        let groups = Arc::clone(&*self.group_manager.read());
        let runtimes = Arc::clone(&*self.runtime_registry.read());
        let mode = self.mode.read().clone();
        #[cfg(feature = "native_api")]
        let native_catalog = self.native.as_ref().map(|n| n.catalog.snapshot());
        let bridges = self.refresh_bridges(&config);
        drop(config_guard);
        drop(router_guard);

        let stamp = GenerationStamp {
            policy_fingerprint: router.policy_fingerprint(),
            mode_id: mode.mode_id,
        };
        FlowSnapshot {
            stamp,
            config,
            router,
            groups,
            runtimes,
            endpoints: self.endpoints.clone(),
            bridges,
            dns: FlowDns {
                service: self.dns_service.clone(),
                reverse: self.dns_service.as_ref().map(|s| s.reverse.clone()),
                default_dns_fallback: false,
                system_fallback: SystemDnsFallback::MarkedBootstrap,
                system_resolver: FlowDns::default_system_resolver(),
            },
            mode,
            #[cfg(feature = "native_api")]
            native_catalog,
            os_resolver: None,
            outbound_override: None,
            needs_process_lookup: false,
            connect_timeout: self.connect_timeout,
        }
    }

    fn bridges_hint(&self) -> Option<Arc<[BridgeVia]>> {
        if let Ok(config) = self.config.try_read() {
            return self.refresh_bridges(&config).vias.clone();
        }
        self.bridges_cache.lock().1.vias.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_config::group::{Group, GroupPolicy};
    use honk_config::node::{Node, bind_node_collection};
    use honk_router::ConnectionInfo;

    struct TestGen {
        tag: String,
        mode_name: String,
        mode_id: u8,
        router: Router,
        config: Arc<Config>,
        groups: Arc<GroupManager>,
        runtimes: Arc<OutboundRuntimeRegistry>,
        node_id: uuid::Uuid,
    }

    fn build_gen(idx: usize, mode_names: &Arc<[String]>) -> TestGen {
        let tag = format!("g{idx}");
        let port = 10_000 + u16::try_from(idx % 40_000).unwrap();
        let node = Node::from_share_link(&format!("socks5://127.0.0.1:{port}#{tag}")).unwrap();
        let mut nodes = vec![node];
        bind_node_collection(&mut nodes).unwrap();
        let node_id = nodes[0].id;
        let mut config = Config::default();
        config.push_group(Group {
            name: tag.clone(),
            policy: GroupPolicy::Selector,
            nodes: vec![node_id],
            ..Default::default()
        });
        config.extend_nodes(nodes.clone());
        let router = Router::new(&[], &tag).unwrap();
        let groups = Arc::new(GroupManager::new(&config.groups_vec(), &nodes));
        let runtimes = Arc::new(OutboundRuntimeRegistry::build(&nodes).unwrap());
        let mode_name = mode_names[idx % mode_names.len()].clone();
        let mode_id =
            crate::mode::ModeState::with_modes(Arc::clone(mode_names), &mode_name, "").mode_id;
        TestGen {
            tag,
            mode_name,
            mode_id,
            router,
            config: Arc::new(config),
            groups,
            runtimes,
            node_id,
        }
    }

    #[tokio::test]
    async fn concurrent_reload_never_yields_torn_flow_snapshot() {
        let mode_names: Arc<[String]> = ["Rule", "Global", "Direct"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let gens: Arc<Vec<TestGen>> =
            Arc::new((0..16).map(|i| build_gen(i, &mode_names)).collect());
        let init = &gens[0];
        let router = Arc::new(RwLock::new(init.router.clone()));
        let config = Arc::new(RwLock::new(Arc::clone(&init.config)));
        let group_manager = Arc::new(parking_lot::RwLock::new(Arc::clone(&init.groups)));
        let runtime_registry = Arc::new(parking_lot::RwLock::new(Arc::clone(&init.runtimes)));
        let mode = Arc::new(parking_lot::RwLock::new(
            crate::mode::ModeState::with_modes(Arc::clone(&mode_names), &init.mode_name, ""),
        ));
        let source = Arc::new(GatewayFlowSource::new(
            Arc::clone(&router),
            Arc::clone(&config),
            Arc::clone(&group_manager),
            Arc::clone(&runtime_registry),
            &init.config,
            None,
            None,
            Arc::clone(&mode),
            #[cfg(feature = "native_api")]
            None,
            Duration::from_secs(10),
        ));

        let test_body = async {
            let mut writers = Vec::new();
            for w in 0..2 {
                let (gens, router, config, group_manager, runtime_registry, mode, mode_names) = (
                    Arc::clone(&gens),
                    Arc::clone(&router),
                    Arc::clone(&config),
                    Arc::clone(&group_manager),
                    Arc::clone(&runtime_registry),
                    Arc::clone(&mode),
                    Arc::clone(&mode_names),
                );
                writers.push(tokio::spawn(async move {
                    for step in 0..200 {
                        let next = &gens[(w * 7 + step) % gens.len()];
                        {
                            // Match reload publication lock order (`control/reload/transaction.rs:722-735`).
                            let mut router_guard = router.write().await;
                            let mut config_guard = config.write().await;
                            let mut group_guard = group_manager.write();
                            let mut runtime_guard = runtime_registry.write();
                            let mut mode_guard = mode.write();
                            *router_guard = next.router.clone();
                            *config_guard = Arc::clone(&next.config);
                            *group_guard = Arc::clone(&next.groups);
                            *runtime_guard = Arc::clone(&next.runtimes);
                            *mode_guard = crate::mode::ModeState::with_modes(
                                Arc::clone(&mode_names),
                                &next.mode_name,
                                "",
                            );
                        }
                        tokio::task::yield_now().await;
                    }
                }));
            }

            let mut readers = Vec::new();
            for _ in 0..4 {
                let (source, gens) = (Arc::clone(&source), Arc::clone(&gens));
                readers.push(tokio::spawn(async move {
                    let info = ConnectionInfo::default();
                    for _ in 0..400 {
                        let snap = source.snapshot().await;
                        let tag = snap.router.route_action(&info).0.outbound.clone();
                        let expected = gens
                            .iter()
                            .find(|g| g.tag == tag)
                            .expect("router tag belongs to a published generation");
                        assert_eq!(snap.config.groups().next().unwrap().name, tag);
                        assert!(snap.groups.get_group_policy(&tag).is_some());
                        assert!(
                            snap.runtimes
                                .get_ref(&expected.node_id)
                                .is_some_and(|rt| rt.node.name == tag)
                        );
                        assert_eq!(snap.mode.mode_id, expected.mode_id);
                        assert_eq!(snap.stamp.mode_id, expected.mode_id);
                        assert_eq!(
                            snap.stamp.policy_fingerprint,
                            snap.router.policy_fingerprint()
                        );
                    }
                }));
            }

            for handle in writers.into_iter().chain(readers) {
                handle.await.unwrap();
            }
        };

        tokio::time::timeout(Duration::from_secs(10), test_body)
            .await
            .expect("concurrent reload and snapshot reads completed without deadlock");
    }
}
