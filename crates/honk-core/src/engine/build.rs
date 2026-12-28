//! 9-step acyclic DAG construction and shared generation wiring for [`super::EngineCore`].
use super::{
    DegradationReporter, EngineCore, EngineStateHandles, PublishedEngineView,
    SharedEndpointManager, budget::ResourceBudget, flow_source::EngineFlowSource,
};
use crate::{
    connection_tracker::ConnectionTracker,
    control::probers::{
        ProxyUdpProber, QuicScoreProbeTarget, UdpDnsProbeTarget, http::ProxyHttpProber,
    },
    flow_router::{FlowRouter, ProcessLookupFn, dns::FlowDns},
    group_health::idle_groups,
    mode::ModeController,
    pool::ConnectionPool,
    stats::StatsManager,
};
use honk_config::{
    Config,
    config::{BLOCK_NODE_ID, DIRECT_NODE_ID},
    diagnostic::DiagnosticSources,
    dns::{DnsConfig, DnsRequestAction},
    node::{Group, GroupPolicy, Node},
    types::NodeProtocol,
};
use honk_dns::{
    DnsResolver, DnsService,
    cache::DnsCache,
    forwarder::{DnsForwarder, HostsSnapshot, HostsSourceSet},
    policy::PolicyId,
    routing::DnsRouter,
    runtime::{DnsRuntime, DnsRuntimeParts, DnsServiceProvider, RuntimeGeneration},
    transport::DnsSocketBudget,
    upstream_pool::UpstreamPool,
};
use honk_endpoint::EndpointManager;
use honk_group::{
    alive::{AliveDialerSet, ResolveHook, UrlProbeMember},
    group::{GroupManager, SelectionNetwork, SharedGroupManager},
};
use honk_outbound::{proxy::ProxyRegistry, runtime::OutboundRuntimeRegistry};
use honk_provider::{
    config_diagnostics::ActiveDiagnostics,
    state::startup::{
        PersistenceDegradation, PersistenceDegradationReporter, claim_state_with_reporter,
        open_state_db_with_reporter,
    },
    subscription::SubscriptionAuthorizations,
};
use honk_router::{Router, SharedMatchers};
use std::{
    collections::{HashMap, HashSet},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64},
    },
    time::Duration,
};
use tokio::sync::{Mutex, RwLock};
use tokio_util::task::TaskTracker;

pub(crate) fn servable_dns(cfg: &Config, has_ebpf_inbound: bool) -> DnsConfig {
    let mut dns = cfg.dns.clone();
    if !has_ebpf_inbound
        && !dns.has_upstreams()
        && dns.routing.request.fallback == DnsRequestAction::Upstream("default".to_owned())
    {
        dns.routing.request.fallback = DnsRequestAction::AsIs;
    }
    dns
}

#[cfg_attr(not(feature = "tailscale"), allow(unused_mut))]
pub(crate) fn with_tailnet_nodes(cfg: &Config) -> Config {
    let mut cfg = cfg.clone();
    #[cfg(feature = "tailscale")]
    cfg.extend_nodes(
        cfg.tailscales()
            .map(Config::builtin_tailscale_node)
            .filter(|ts| cfg.nodes().all(|n| n.name != ts.name))
            .collect::<Vec<_>>(),
    );
    cfg
}

pub(crate) fn prepare_nodes_and_groups(cfg: &Config) -> anyhow::Result<(Vec<Node>, Vec<Group>)> {
    let mut nodes = cfg.nodes_vec();
    let _ = honk_config::node::bind_node_collection(&mut nodes)?;
    for builtin in [Config::builtin_direct_node(), Config::builtin_block_node()] {
        if nodes.iter().all(|n| n.name != builtin.name) {
            nodes.push(builtin);
        }
    }
    let mut groups = cfg.groups_vec();
    honk_config::resolve_group_filters(&mut groups, &nodes, &cfg.subscriptions);
    Ok((nodes, groups))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn install_health_probers(
    cfg: &Config,
    cfg_handle: Arc<RwLock<Arc<Config>>>,
    proxy_registry: Arc<ProxyRegistry>,
    runtimes_handle: honk_outbound::runtime::SharedRuntimeRegistry,
    groups_handle: SharedGroupManager,
    stats: Arc<StatsManager>,
    alive: &AliveDialerSet,
    resolve: ResolveHook,
    recovery_resolve: ResolveHook,
    quic_target: Option<Arc<QuicScoreProbeTarget>>,
) {
    let rt = cfg.runtime();
    honk_transport::tls::set_tls_fragment(
        rt.tls_fragment,
        &rt.tls_fragment_length,
        &rt.tls_fragment_interval,
    );
    let check_url = rt.tcp_check_url.first().cloned().unwrap_or_default();
    let method = if rt.tcp_check_http_method.is_empty() {
        "HEAD".to_owned()
    } else {
        rt.tcp_check_http_method.clone()
    };
    let http = Arc::new(
        ProxyHttpProber::new(
            Arc::clone(&cfg_handle),
            Arc::clone(&proxy_registry),
            Arc::clone(&runtimes_handle),
            method.clone(),
            Arc::clone(&groups_handle),
        )
        .with_udp_recovery_resolver(recovery_resolve),
    );
    alive.set_route_http_probe(http.clone());
    if !check_url.is_empty() {
        alive.set_http_probe(http, check_url, method);
    }
    alive.set_udp_probe(Arc::new(ProxyUdpProber::new(
        cfg_handle,
        proxy_registry,
        runtimes_handle,
        stats,
        UdpDnsProbeTarget::new(rt.effective_udp_check_dns().to_vec(), Some(resolve)),
        quic_target,
        groups_handle,
    )));
}

pub(crate) fn dns_resolve_hook(service: &DnsService, fallback: bool) -> ResolveHook {
    let service = service.clone();
    Arc::new(move |host, port| {
        let service = service.clone();
        Box::pin(async move {
            let res = if fallback {
                service.resolve_name(&host).await?
            } else {
                service.resolve_name_without_fallback(&host).await?
            };
            Ok(res
                .into_addrs()
                .into_iter()
                .map(|ip| SocketAddr::new(ip, port))
                .collect())
        })
    })
}

pub(crate) fn install_url_member_resolver(
    alive_set: &AliveDialerSet,
    group_manager: SharedGroupManager,
    #[cfg(feature = "native_api")] native: Option<Arc<crate::observe::Observation>>,
) {
    #[cfg(feature = "native_api")]
    use honk_group::group::GroupMember as Gm;
    alive_set.set_url_member_resolver(Some(Arc::new(move |group: &str| {
        let manager = group_manager.read();
        #[cfg(feature = "native_api")]
        if let Some(native) = &native {
            let id = native.catalog.snapshot();
            let parse = |g: &str| id.groups.get(g).and_then(|s| uuid::Uuid::parse_str(s).ok());
            let gid = parse(group);
            return manager
                .delay_test_targets(group)
                .into_iter()
                .map(|(member, node)| {
                    let (tag, mid) = match member {
                        Gm::Node(m) => (m.name.clone(), Some(m.id)),
                        Gm::Group(m) => (m.name.clone(), parse(&m.name)),
                    };
                    UrlProbeMember {
                        tag,
                        leaf: node.id,
                        native: gid.zip(mid).map(|(group_id, member_id)| {
                            honk_group::alive::GroupProbeContext {
                                group_id,
                                member_id,
                            }
                        }),
                    }
                })
                .collect();
        }
        manager
            .delay_test_members(group)
            .into_iter()
            .map(|(tag, node)| UrlProbeMember {
                tag,
                leaf: node.id,
                native: None,
            })
            .collect()
    })));
}

impl EngineCore {
    pub(crate) fn wire_generation(
        &self,
        cfg: &Config,
        nodes: &[Node],
        groups_cfg: &[Group],
        groups: &Arc<GroupManager>,
        runtimes: &Arc<OutboundRuntimeRegistry>,
    ) {
        let (alive, dns_service) = (&self.alive_set, &self.state.dns_service);
        let exits: HashSet<&str> = groups_cfg
            .iter()
            .filter_map(|g| g.exit.as_deref())
            .collect();
        let targets = nodes
            .iter()
            .filter(|n| {
                ![DIRECT_NODE_ID, BLOCK_NODE_ID].contains(&n.id)
                    && n.protocol() != NodeProtocol::Tailscale
            })
            .map(|n| {
                let addr =
                    (!exits.contains(n.name.as_str()) && n.has_raw_address() && n.accepts_tcp())
                        .then_some(n.address.as_str());
                (n.id, (n.name.as_str(), addr))
            })
            .collect();
        let check_interval = Duration::from_secs(cfg.runtime().check_interval_secs.max(10));
        let urls: Vec<_> = groups_cfg
            .iter()
            .filter(|g| g.policy != GroupPolicy::Selector)
            .filter_map(|g| Some((g.name.clone(), g.check_url.clone()?)))
            .collect();
        alive.sync_registrations(targets);
        alive.sync_idle_groups(&idle_groups(groups_cfg, nodes));
        alive.sync_group_check_urls(&urls);
        alive.sync_probe_intervals(check_interval, groups_cfg);
        let fgm = Arc::clone(groups);
        alive.set_score_feedback_factory(move |id, ctx| {
            fgm.feedback_for_node(id, ctx)
                .map(|f| f.with_probe_interval(check_interval))
        });
        install_url_member_resolver(
            alive,
            Arc::new(parking_lot::RwLock::new(Arc::clone(groups))),
            #[cfg(feature = "native_api")]
            self.state.native.read().clone(),
        );
        if groups.has_interrupt_connections() {
            self.connection_tracker.enable_for_interrupts();
        }
        let group_ids: HashMap<String, String> = groups_cfg
            .iter()
            .map(|g| (g.name.clone(), g.id.to_string()))
            .collect();
        let tr = Arc::clone(&self.connection_tracker);
        groups.set_interrupt_callback(Some(Arc::new(move |name, network| {
            let net = if matches!(network, SelectionNetwork::Tcp) {
                "tcp"
            } else {
                "udp"
            };
            let key = group_ids.get(name).map_or(name, String::as_str);
            for selected in tr.snapshot_group(key, Some(net)) {
                drop(tr.start_close(selected));
            }
        })));
        groups.publish_selected_probe_nodes();
        let resolve = dns_resolve_hook(dns_service, true);
        alive.set_resolver(Arc::clone(&resolve));
        honk_group::urltest::set_urltest_resolver(resolve);
        honk_transport::bootstrap::set_node_host_resolver(Some(honk_dns::node_host::resolver(
            dns_service,
        )));
        let mut probed = cfg.clone();
        probed
            .outbounds
            .retain(|o| o.as_node().is_none_or(|n| !exits.contains(n.name.as_str())));
        install_health_probers(
            cfg,
            Arc::new(RwLock::new(Arc::new(probed))),
            Arc::clone(&self.proxy_registry),
            Arc::new(parking_lot::RwLock::new(Arc::clone(runtimes))),
            Arc::new(parking_lot::RwLock::new(Arc::clone(groups))),
            Arc::clone(&self.stats),
            alive,
            dns_resolve_hook(dns_service, true),
            dns_resolve_hook(dns_service, false),
            self.quic_score_target.clone(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_dns_stack(
    cfg: &Config,
    dns: &DnsConfig,
    nodes: Vec<Node>,
    groups_cfg: Vec<Group>,
    dns_router: Arc<DnsRouter>,
    registry: &Arc<ProxyRegistry>,
    dns_cache: Arc<Mutex<DnsCache>>,
    dns_socket_budget: &DnsSocketBudget,
    hosts_snapshot: HostsSnapshot,
    dns_policy: PolicyId,
) -> anyhow::Result<(Arc<DnsForwarder>, Arc<UpstreamPool>)> {
    let rt = cfg.runtime();
    let qto = dns
        .query_timeout()
        .unwrap_or_else(|| Duration::from_millis(rt.dns_resolve_timeout_ms));
    let cto = Duration::from_millis(rt.connect_timeout_ms);
    let pool = Arc::new(
        UpstreamPool::new_with_proxy_and_bootstrap(
            &honk_dns::node_host::upstreams(cfg),
            Arc::clone(&dns_router),
            Some(Arc::clone(registry)),
            nodes,
            groups_cfg,
            honk_transport::bootstrap::BootstrapResolver::parse(
                cfg.routing.default_domain_resolver_server(),
            ),
            dns.strategy,
        )?
        .with_socket_budget(dns_socket_budget.clone())
        .with_client_subnet(dns.effective_client_subnet()?)
        .with_timeouts(qto, cto),
    );
    let forwarder = Arc::new(
        DnsForwarder::new(
            Arc::clone(&pool) as Arc<dyn honk_dns::forwarder::DnsUpstreamPool>,
            dns_cache,
            dns_router,
        )
        .with_socket_budget(dns_socket_budget.clone())
        .with_configured_upstreams(dns)
        .with_timeouts(qto, cto)
        .with_strategy(dns.strategy)
        .with_cache_enabled(dns.cache.enabled)
        .with_cache_ttl(dns.cache.ttl.min(u64::from(u32::MAX)) as u32)
        .with_stale_reply_ttl(dns.cache.stale_reply_ttl)
        .with_policy_id(dns_policy)
        .with_hosts_snapshot(hosts_snapshot)
        .with_nodes_of(cfg),
    );
    Ok((forwarder, pool))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_upstream_pool_and_forwarder(
    cfg: &Config,
    dns: &DnsConfig,
    nodes: Vec<Node>,
    groups_cfg: Vec<Group>,
    dns_router: Arc<DnsRouter>,
    registry: &Arc<ProxyRegistry>,
    runtimes: &Arc<OutboundRuntimeRegistry>,
    traffic_router: &Arc<Router>,
    groups: &Arc<GroupManager>,
    dns_cache: Arc<Mutex<DnsCache>>,
    dns_socket_budget: &DnsSocketBudget,
    hosts_snapshot: HostsSnapshot,
    dns_policy: PolicyId,
    #[cfg(feature = "tailscale")] tailscale: Option<&Arc<crate::tailscale::TailscaleManager>>,
) -> anyhow::Result<(Arc<DnsForwarder>, Arc<UpstreamPool>)> {
    let (forwarder, pool) = build_dns_stack(
        cfg,
        dns,
        nodes,
        groups_cfg,
        dns_router,
        registry,
        dns_cache,
        dns_socket_budget,
        hosts_snapshot,
        dns_policy,
    )?;
    pool.set_group_manager_snapshot(Arc::clone(groups));
    pool.set_traffic_router_snapshot(Arc::clone(traffic_router));
    pool.set_runtime_generation(Arc::clone(runtimes))?;
    #[cfg(feature = "tailscale")]
    if let Some(manager) = tailscale {
        pool.sync_tailscale_handles(|host| manager.get(host));
    }
    Ok((forwarder, pool))
}

pub(crate) struct BuiltGeneration {
    pub(crate) cfg_nodes: Vec<Node>,
    pub(crate) cfg_groups: Vec<Group>,
    pub(crate) router: Router,
    pub(crate) groups: Arc<GroupManager>,
    pub(crate) old_runtimes: Option<Arc<OutboundRuntimeRegistry>>,
    pub(crate) runtimes: Arc<OutboundRuntimeRegistry>,
    pub(crate) reused_ids: HashSet<uuid::Uuid>,
    pub(crate) dns_runtime: Arc<DnsRuntime>,
    pub(crate) dns_pool: Arc<UpstreamPool>,
    pub(crate) generation: u64,
    #[cfg(feature = "native_api")]
    pub(crate) prepared_catalog: Option<Arc<crate::observe::catalog::CatalogIdentity>>,
}

pub(crate) struct PrevGeneration<'a> {
    pub(crate) cfg: &'a Config,
    pub(crate) router: &'a Router,
    pub(crate) groups: Arc<GroupManager>,
    pub(crate) runtimes: Arc<OutboundRuntimeRegistry>,
    pub(crate) hosts: HostsSnapshot,
    pub(crate) rule_sets_unchanged: bool,
    pub(crate) generation: u64,
    #[cfg(feature = "tailscale")]
    pub(crate) tailscale: Option<Arc<crate::tailscale::TailscaleManager>>,
    #[cfg(feature = "native_api")]
    pub(crate) native: Option<&'a Arc<crate::observe::Observation>>,
}

pub(crate) fn load_hosts_and_policy(
    config: &Config,
) -> Result<(HostsSourceSet, PolicyId), (&'static str, anyhow::Error)> {
    let hosts_sources =
        HostsSourceSet::load(&config.dns).map_err(|e| ("Failed to load DNS hosts snapshot", e))?;
    let policy = PolicyId::from_config_with_artifacts(&config.dns, &hosts_sources.fingerprint())
        .map_err(|e| ("Failed to derive DNS policy identity", e.into()))?;
    Ok((hosts_sources, policy))
}

pub(crate) fn reuse_or_parse_hosts(
    hosts_sources: HostsSourceSet,
    current_hosts: &HostsSnapshot,
) -> anyhow::Result<HostsSnapshot> {
    if hosts_sources.fingerprint() == current_hosts.fingerprint() {
        Ok(current_hosts.clone())
    } else {
        hosts_sources.parse().map_err(anyhow::Error::from)
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_generation(
    cfg: &Config,
    has_ebpf_inbound: bool,
    modes: &[String],
    budget: ResourceBudget,
    alive: &Arc<AliveDialerSet>,
    registry: &Arc<ProxyRegistry>,
    dns_cache: &Arc<Mutex<DnsCache>>,
    dns_socket_budget: &DnsSocketBudget,
    prev: Option<PrevGeneration<'_>>,
) -> anyhow::Result<BuiltGeneration> {
    let (cfg_nodes, cfg_groups) = prepare_nodes_and_groups(cfg)?;
    let mut shared = SharedMatchers::default();
    if let Some(p) = &prev {
        shared.offer(p.router.ip_matchers());
    }
    let router = match &prev {
        Some(p) if p.rule_sets_unchanged && super::reload::routing_state_reusable(p.cfg, cfg) => {
            p.router.clone()
        }
        _ => Router::from_config_sharing(&cfg.routing_for_router(), modes, &mut shared)?,
    };
    let pinned_router = Arc::new(router.clone());
    let groups = match &prev {
        Some(p) => {
            let g = Arc::new(GroupManager::with_alive_set_and_score_state(
                &cfg_groups,
                &cfg_nodes,
                Some(Arc::clone(alive)),
                p.groups.score_state(),
            ));
            g.migrate_selector_choices_from(&p.groups);
            g
        }
        None => Arc::new(GroupManager::with_alive_set(
            &cfg_groups,
            &cfg_nodes,
            Some(Arc::clone(alive)),
        )),
    };
    let old_runtimes = prev.as_ref().map(|p| Arc::clone(&p.runtimes));
    let dial_limit = budget.clamp_dials(cfg.runtime().max_concurrent_dials);
    let (runtimes, reused_ids) = OutboundRuntimeRegistry::build_reusing_with_dial_ceiling(
        &cfg_nodes,
        dial_limit,
        budget.transient_dials,
        budget.vless_carriers,
        cfg.experimental.native_api.enabled,
        old_runtimes.as_deref(),
    )?;
    let runtimes = Arc::new(runtimes);
    groups.bind_transport_quality(&runtimes);
    let (hosts_sources, dns_policy) = load_hosts_and_policy(cfg).map_err(|(_, e)| e)?;
    let hosts_snapshot = match &prev {
        Some(p) => reuse_or_parse_hosts(hosts_sources, &p.hosts)?,
        None => hosts_sources.parse()?,
    };
    if let Some(p) = &prev
        && (!p.rule_sets_unchanged || !super::reload::dns_routing_state_reusable(p.cfg, cfg))
    {
        shared.load_rule_sets(&cfg.routing.rule_set)?;
    }
    let generation = prev.as_ref().map_or(1, |p| p.generation.saturating_add(1));
    let dns = servable_dns(cfg, has_ebpf_inbound);
    let dns_router = Arc::new(DnsRouter::new_sharing(&dns, modes, &mut shared)?);
    #[cfg(feature = "tailscale")]
    let ts = prev.as_ref().and_then(|p| p.tailscale.as_ref());
    let (forwarder, dns_pool) = build_upstream_pool_and_forwarder(
        cfg,
        &dns,
        cfg_nodes.clone(),
        cfg_groups.clone(),
        dns_router,
        registry,
        &runtimes,
        &pinned_router,
        &groups,
        Arc::clone(dns_cache),
        dns_socket_budget,
        hosts_snapshot,
        dns_policy,
        #[cfg(feature = "tailscale")]
        ts,
    )?;
    let dns_runtime = DnsRuntime::new(DnsRuntimeParts {
        generation: RuntimeGeneration::new(generation),
        forwarder,
        #[cfg(unix)]
        routing_projection: Arc::new(honk_dns::runtime::RoutingProjectionSnapshot::new(
            generation,
            Arc::clone(&pinned_router),
        )),
        outbound_runtime: Some(Arc::clone(&runtimes)),
        transport: Arc::clone(&dns_pool) as Arc<dyn honk_dns::runtime::RuntimeTransport>,
    });
    #[cfg(feature = "native_api")]
    let prepared_catalog = prev.and_then(|p| p.native).map(|n| n.catalog.prepare(cfg));
    Ok(BuiltGeneration {
        cfg_nodes,
        cfg_groups,
        router,
        groups,
        old_runtimes,
        runtimes,
        reused_ids,
        dns_runtime,
        dns_pool,
        generation,
        #[cfg(feature = "native_api")]
        prepared_catalog,
    })
}

fn open_state_and_store(
    cfg: &Config,
    reporter: Option<&DegradationReporter>,
    instance_locked: bool,
) -> anyhow::Result<(
    Option<Arc<honk_provider::state::StateDb>>,
    Option<honk_provider::subscription::SubscriptionStore>,
)> {
    let dir = cfg.runtime().data_dir.trim();
    if dir.is_empty() {
        return Ok((None, None));
    }
    if !instance_locked {
        anyhow::ensure!(
            !cfg.experimental.native_api.password_auth,
            "password_auth requires the userspace instance lock on '{dir}'"
        );
        tracing::warn!(
            dir,
            "running without instance lock; skipping StateDb open/claim"
        );
        return Ok((None, None));
    }
    let dir = Path::new(dir);
    let rep = reporter.map(|r| {
        let r = Arc::clone(r);
        Arc::new(move |e: PersistenceDegradation| r(e.code, e.reason.to_owned()))
            as PersistenceDegradationReporter
    });
    match open_state_db_with_reporter(false, cfg, dir, rep.as_deref()) {
        Ok((db, reset)) => {
            let c = claim_state_with_reporter(
                db,
                reset,
                cfg,
                dir,
                Vec::<PathBuf>::new(),
                rep.as_deref(),
            );
            Ok((c.state_db, c.subscriptions))
        }
        Err(error) => {
            tracing::warn!(dir = %dir.display(), %error, "failed to open StateDb; running with in-memory state");
            Ok((None, None))
        }
    }
}

#[cfg(feature = "native_api")]
struct NoopEvents;
#[cfg(feature = "native_api")]
impl crate::observe::Events for NoopEvents {
    fn publish(&self, _: &'static str, _: serde_json::Value, _: Option<&str>) {}
    fn flow_updated(&self, _: &str, _: u64) {}
}

#[cfg(feature = "native_api")]
fn build_observation(cfg: &Config) -> Option<Arc<crate::observe::Observation>> {
    cfg.experimental.native_api.enabled.then(|| {
        let id = uuid::Uuid::new_v4().to_string();
        let events: Arc<dyn crate::observe::Events> = Arc::new(NoopEvents);
        let flows = Arc::new(crate::observe::flows::FlowStore::new(
            id.clone(),
            Arc::clone(&events),
        ));
        let dns = Arc::new(crate::observe::DnsRecorder::new(
            id.clone(),
            Arc::downgrade(&flows),
            cfg.experimental.native_api.record_dns_log,
        ));
        Arc::new(crate::observe::Observation::new(
            id,
            flows,
            Arc::new(crate::observe::catalog::Catalog::new(cfg)),
            dns,
            events,
            Arc::default(),
        ))
    })
}

impl EngineCore {
    pub fn build_with_options(
        cfg: &Config,
        outbound_override: Option<&str>,
        process_lookup: Option<ProcessLookupFn>,
        reporter: Option<DegradationReporter>,
        instance_locked: bool,
        legacy_config_dir: Option<&Path>,
    ) -> anyhow::Result<Arc<Self>> {
        Self::build_with_observation(
            cfg,
            outbound_override,
            process_lookup,
            reporter,
            instance_locked,
            legacy_config_dir,
            #[cfg(feature = "native_api")]
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_with_observation(
        cfg: &Config,
        outbound_override: Option<&str>,
        process_lookup: Option<ProcessLookupFn>,
        reporter: Option<DegradationReporter>,
        instance_locked: bool,
        legacy_config_dir: Option<&Path>,
        #[cfg(feature = "native_api")] observation: Option<Arc<crate::observe::Observation>>,
    ) -> anyhow::Result<Arc<Self>> {
        let resource_budget = ResourceBudget::for_host();
        let dns_socket_budget = DnsSocketBudget::new(resource_budget.dns_sockets);
        let (state_db, subscription_store) =
            open_state_and_store(cfg, reporter.as_ref(), instance_locked)?;
        let started_config = Arc::new(cfg.clone());
        let has_ebpf_inbound = cfg.has_ebpf_inbound();
        let active_cfg = with_tailnet_nodes(cfg);
        let authorizations = SubscriptionAuthorizations::new(&active_cfg.subscriptions)?;
        let source = DiagnosticSources::new(None).root();
        if has_ebpf_inbound {
            active_cfg.validate_s1_slot_limit(&source)?;
        }
        let mut startup_diags = ActiveDiagnostics {
            generation: 1,
            ..Default::default()
        };
        active_cfg.sync_unresolved_routing_target_warnings(
            &source,
            active_cfg.awaiting_subscription_body(),
            &mut startup_diags.buckets.static_diagnostics,
        );
        let modes = active_cfg.experimental.clash_api.effective_modes();
        let proxy_registry = Arc::new(ProxyRegistry::default_resolver()?);
        let dns_cache = Arc::new(Mutex::new(DnsCache::new(active_cfg.dns.cache.max_size)));
        let alive_set = Arc::new(AliveDialerSet::new());
        let b = build_generation(
            &active_cfg,
            has_ebpf_inbound,
            &modes,
            resource_budget,
            &alive_set,
            &proxy_registry,
            &dns_cache,
            &dns_socket_budget,
            None,
        )?;
        b.runtimes.activate_background_dial_admission();
        let dns_provider = Arc::new(DnsServiceProvider::new(b.dns_runtime));
        let dns_service = DnsService::with_provider(Arc::clone(&dns_provider));
        dns_service
            .reverse
            .set_enabled(active_cfg.dns.reverse_mapping);
        let dns_resolver = Arc::new(DnsResolver::with_service(dns_service.clone()));
        let (connection_pool, connection_tracker, stats) = (
            Arc::new(ConnectionPool::new()),
            Arc::new(ConnectionTracker::new()),
            Arc::new(StatsManager::new()),
        );
        let endpoints: SharedEndpointManager = Arc::new(parking_lot::RwLock::new(Arc::new(
            EndpointManager::from_configs(&active_cfg.endpoints)?,
        )));
        let legacy_cache = state_db.as_ref().map(|_| {
            honk_provider::state::import::LegacyCache::locate(None, None, legacy_config_dir)
        });
        let (cache_db, mode_db) = crate::control::cache::open_state_cache_sync(
            &active_cfg,
            &b.groups,
            &alive_set,
            state_db.as_ref(),
            legacy_cache.as_ref(),
            reporter.as_ref(),
        );
        #[cfg(feature = "native_api")]
        let native = observation.or_else(|| build_observation(&active_cfg));
        #[cfg(feature = "native_api")]
        if let Some(obs) = &native {
            alive_set.enable_health_history();
            dns_provider
                .current()
                .bind_flow_catalog(obs.catalog.snapshot());
            dns_provider.enable_lifecycle();
            dns_service.attach_observer(Arc::downgrade(&obs.dns));
        }
        #[cfg_attr(not(feature = "native_api"), allow(unused_mut))]
        let mut mode_controller = ModeController::new(&active_cfg, mode_db);
        #[cfg(feature = "native_api")]
        if let Some(obs) = &native {
            mode_controller = mode_controller.with_observation(Arc::clone(obs));
        }
        let mode_controller = Arc::new(mode_controller);
        let quic_score_target = crate::control::probers::quic_probe_url(&active_cfg).map(|url| {
            Arc::new(QuicScoreProbeTarget::with_reporter(
                url,
                Some(dns_resolve_hook(&dns_service, true)),
                reporter,
            ))
        });
        let cfg_arc = Arc::new(active_cfg);
        let core = assemble_core(CoreAssembleParts {
            started_config,
            router: Arc::new(RwLock::new(b.router.clone())),
            initial_router: b.router,
            config: Arc::new(RwLock::new(Arc::clone(&cfg_arc))),
            group_manager: Arc::new(parking_lot::RwLock::new(Arc::clone(&b.groups))),
            initial_groups: Arc::clone(&b.groups),
            runtime_registry: Arc::new(parking_lot::RwLock::new(Arc::clone(&b.runtimes))),
            initial_runtimes: Arc::clone(&b.runtimes),
            endpoints,
            dns_service,
            mode_controller,
            outbound_override: outbound_override.map(str::to_owned),
            process_lookup,
            #[cfg(feature = "native_api")]
            native,
            resource_budget,
            dns_socket_budget,
            state_db,
            cache_db,
            subscription_store,
            proxy_registry,
            connection_pool,
            connection_tracker,
            stats,
            alive_set,
            quic_score_target,
            dns_provider,
            dns_cache,
            dns_pool: b.dns_pool,
            dns_resolver,
            authorizations,
            diagnostics: Arc::new(parking_lot::RwLock::new(startup_diags)),
            generation: 1,
        });
        core.wire_generation(
            &cfg_arc,
            &b.cfg_nodes,
            &b.cfg_groups,
            &b.groups,
            &b.runtimes,
        );
        Ok(core)
    }
}

struct CoreAssembleParts {
    started_config: Arc<Config>,
    router: Arc<RwLock<Router>>,
    initial_router: Router,
    config: Arc<RwLock<Arc<Config>>>,
    group_manager: SharedGroupManager,
    initial_groups: Arc<GroupManager>,
    runtime_registry: honk_outbound::runtime::SharedRuntimeRegistry,
    initial_runtimes: Arc<OutboundRuntimeRegistry>,
    endpoints: SharedEndpointManager,
    dns_service: DnsService,
    mode_controller: Arc<ModeController>,
    outbound_override: Option<String>,
    process_lookup: Option<ProcessLookupFn>,
    #[cfg(feature = "native_api")]
    native: Option<Arc<crate::observe::Observation>>,
    resource_budget: ResourceBudget,
    dns_socket_budget: DnsSocketBudget,
    state_db: Option<Arc<honk_provider::state::StateDb>>,
    cache_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    subscription_store: Option<honk_provider::subscription::SubscriptionStore>,
    proxy_registry: Arc<ProxyRegistry>,
    connection_pool: Arc<ConnectionPool>,
    connection_tracker: Arc<ConnectionTracker>,
    stats: Arc<StatsManager>,
    alive_set: Arc<AliveDialerSet>,
    quic_score_target: Option<Arc<QuicScoreProbeTarget>>,
    dns_provider: Arc<DnsServiceProvider>,
    dns_cache: Arc<Mutex<DnsCache>>,
    dns_pool: Arc<UpstreamPool>,
    dns_resolver: Arc<DnsResolver>,
    authorizations: SubscriptionAuthorizations,
    diagnostics: honk_provider::config_diagnostics::SharedDiagnostics,
    generation: u64,
}

fn assemble_core(p: CoreAssembleParts) -> Arc<EngineCore> {
    let has_ebpf_inbound = p.started_config.has_ebpf_inbound();
    let dns_names = p.dns_service.reverse.clone();
    let initial_config = p.config.try_read().expect("uncontended at startup").clone();
    let published_view = Arc::new(parking_lot::RwLock::new(PublishedEngineView::build(
        initial_config,
        p.initial_router,
        p.initial_groups,
        p.initial_runtimes,
        Arc::clone(&p.endpoints.read()),
        p.generation,
    )));
    let state = Arc::new(EngineStateHandles {
        router: p.router,
        config: p.config,
        group_manager: p.group_manager,
        runtime_registry: p.runtime_registry,
        endpoints: p.endpoints,
        published_view,
        dns_service: p.dns_service,
        dns_names,
        mode_controller: p.mode_controller,
        os_resolver: Arc::new(parking_lot::RwLock::new(None)),
        outbound_override: parking_lot::RwLock::new(p.outbound_override),
        system_resolver: FlowDns::default_system_resolver(),
        #[cfg(feature = "native_api")]
        native: parking_lot::RwLock::new(p.native),
        has_ebpf_inbound,
        raw_default_dns: Arc::new(AtomicBool::new(
            !has_ebpf_inbound && p.started_config.dns == DnsConfig::default(),
        )),
    });
    let flow_router = Arc::new(
        FlowRouter::new(
            Arc::new(EngineFlowSource::new(Arc::clone(&state))),
            Arc::clone(&p.proxy_registry),
        )
        .with_tracker(Some(Arc::clone(&p.connection_tracker)))
        .with_process_lookup(p.process_lookup)
        .with_supports_dns(true),
    );
    Arc::new(EngineCore {
        state,
        resource_budget: p.resource_budget,
        dns_socket_budget: p.dns_socket_budget,
        state_db: p.state_db,
        cache_db: p.cache_db,
        subscription_store: p.subscription_store,
        state_tick: parking_lot::Mutex::new(None),
        reload_lock: Mutex::new(()),
        mutations_closed: parking_lot::Mutex::new(false),
        inflight_mutations: TaskTracker::new(),
        datapath_executor: parking_lot::RwLock::new(None),
        started_config: p.started_config,
        proxy_registry: p.proxy_registry,
        connection_pool: p.connection_pool,
        connection_tracker: p.connection_tracker,
        stats: p.stats,
        alive_set: p.alive_set,
        quic_score_target: p.quic_score_target,
        dns_provider: p.dns_provider,
        dns_cache: p.dns_cache,
        dns_pool: parking_lot::RwLock::new(p.dns_pool),
        dns_resolver: p.dns_resolver,
        authorizations: Arc::new(parking_lot::Mutex::new(p.authorizations)),
        diagnostics: p.diagnostics,
        #[cfg(feature = "tailscale")]
        tailscale: Arc::new(parking_lot::RwLock::new(None)),
        box_runtime: parking_lot::RwLock::new(None),
        supervisor_handle: parking_lot::RwLock::new(None),
        delivered_subscriptions: parking_lot::Mutex::new(HashSet::new()),
        generation: AtomicU64::new(p.generation),
        flow_router,
        #[cfg(feature = "native_api")]
        phase: tokio::sync::watch::channel(super::EnginePhase::Starting).0,
    })
}

#[cfg(all(unix, feature = "ebpf"))]
pub(crate) struct GatewayCoreParts {
    pub(crate) started_config: Arc<Config>,
    pub(crate) router: Arc<RwLock<Router>>,
    pub(crate) initial_router: Router,
    pub(crate) config: Arc<RwLock<Arc<Config>>>,
    pub(crate) group_manager: SharedGroupManager,
    pub(crate) initial_groups: Arc<GroupManager>,
    pub(crate) runtime_registry: honk_outbound::runtime::SharedRuntimeRegistry,
    pub(crate) initial_runtimes: Arc<OutboundRuntimeRegistry>,
    pub(crate) proxy_registry: Arc<ProxyRegistry>,
    pub(crate) connection_pool: Arc<ConnectionPool>,
    pub(crate) connection_tracker: Arc<ConnectionTracker>,
    pub(crate) stats: Arc<StatsManager>,
    pub(crate) alive_set: Arc<AliveDialerSet>,
    pub(crate) dns_provider: Arc<DnsServiceProvider>,
    pub(crate) dns_service: DnsService,
    pub(crate) dns_cache: Arc<Mutex<DnsCache>>,
    pub(crate) dns_pool: Arc<UpstreamPool>,
    pub(crate) dns_resolver: Arc<DnsResolver>,
    pub(crate) dns_socket_budget: DnsSocketBudget,
    pub(crate) resource_budget: ResourceBudget,
    pub(crate) diagnostics: honk_provider::config_diagnostics::SharedDiagnostics,
    pub(crate) state_db: Option<Arc<honk_provider::state::StateDb>>,
    pub(crate) subscription_store: Option<honk_provider::subscription::SubscriptionStore>,
}

impl EngineCore {
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn from_gateway_parts(p: GatewayCoreParts) -> anyhow::Result<Arc<Self>> {
        let authorizations = SubscriptionAuthorizations::new(&p.started_config.subscriptions)?;
        let endpoints: SharedEndpointManager = Arc::new(parking_lot::RwLock::new(Arc::new(
            EndpointManager::from_configs(&p.started_config.endpoints)?,
        )));
        let mode_controller = Arc::new(ModeController::new(&p.started_config, None));
        Ok(assemble_core(CoreAssembleParts {
            started_config: p.started_config,
            router: p.router,
            initial_router: p.initial_router,
            config: p.config,
            group_manager: p.group_manager,
            initial_groups: p.initial_groups,
            runtime_registry: p.runtime_registry,
            initial_runtimes: p.initial_runtimes,
            endpoints,
            dns_service: p.dns_service,
            mode_controller,
            outbound_override: None,
            process_lookup: None,
            #[cfg(feature = "native_api")]
            native: None,
            resource_budget: p.resource_budget,
            dns_socket_budget: p.dns_socket_budget,
            state_db: p.state_db,
            cache_db: None,
            subscription_store: p.subscription_store,
            proxy_registry: p.proxy_registry,
            connection_pool: p.connection_pool,
            connection_tracker: p.connection_tracker,
            stats: p.stats,
            alive_set: p.alive_set,
            quic_score_target: None,
            dns_provider: p.dns_provider,
            dns_cache: p.dns_cache,
            dns_pool: p.dns_pool,
            dns_resolver: p.dns_resolver,
            authorizations,
            diagnostics: p.diagnostics,
            generation: 0,
        }))
    }
}
