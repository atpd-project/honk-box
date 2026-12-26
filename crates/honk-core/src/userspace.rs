//! Unified cross-platform userspace [`InboundRouter`] backed by
//! `honk_router::Router`, `honk_group::group::GroupManager`, and
//! `honk_outbound::runtime::OutboundRuntimeRegistry`.
//!
//! Shared identically by Windows Wintun (`honk-box.exe`) and Linux/Unix
//! userspace servers — eliminating the legacy `StandaloneRouter` /
//! `StandaloneRuleEngine` dual-track.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use honk_config::Config;
use honk_config::config::{BLOCK_NODE_ID, DIRECT_NODE_ID};
use honk_config::dns::{DnsRequestAction, DnsServer};
use honk_config::node::Node;
use honk_config::types::{DnsProtocol, NodeProtocol};
use honk_endpoint::{Endpoint, EndpointManager};
use honk_group::alive::{AliveDialerSet, IpVersion, ProbeDomain};
use honk_group::group::{
    GroupManager, OwnedTarget, ScoreSelectionContext, SelectionNetwork, SelectorNetworks, Target,
};
use honk_inbound::{InboundMeta, InboundRouter, InboundStatus, TargetAddr};
use honk_outbound::proxy::{
    AsyncReadWrite, DialFailureScope, DialRef, PacketTransport, ProxyRegistry, ProxyStream,
    UdpSocketTransport, dial_failure_scope,
};
use honk_outbound::runtime::OutboundRuntimeRegistry;
use honk_router::{
    CompiledPredicate, ConnectionInfo, ResolvedName, Router, SharedMatchers, SniffPlan, Sniffed,
    dial_addrs,
};
#[cfg(not(target_os = "windows"))]
use tokio::net::TcpStream;
use tokio::net::UdpSocket;

use crate::connection_tracker::{ConnectionTracker, FlowPath};
use crate::flow_sniff::{FlowSniffer, or_dns_name};
use crate::mode::{ModeState, SharedModeState};
use crate::stats::StatsManager;
use honk_dns::DnsResolver;
use honk_dns::routing::DnsRouter;
use honk_dns::upstream_pool::UpstreamPool;
use honk_provider::state::StateDb;

mod failover;
mod inspect;
mod reload;
mod reload_check;
mod resolve;
#[cfg(feature = "tailscale")]
mod tailscale;
use resolve::dial_target;

/// Update the global WAN egress interface used by bypass-marked outbound sockets.
pub use honk_transport::util::set_wan_device;

/// Optional platform hook resolving a client socket's owning process name.
pub type ProcessLookupFn = Arc<dyn Fn(SocketAddr, bool) -> Option<String> + Send + Sync>;

/// Resolved outbound decision from [`UserspaceRouter::decide`].
#[derive(Clone)]
pub enum RouteDecision {
    Direct,
    Block,
    Node(Box<OwnedTarget>),
    Endpoint(Arc<dyn Endpoint>),
}

/// The groups among the names a selection went through.
fn groups_on_path(groups: &GroupManager, chain: &[String]) -> Vec<String> {
    chain
        .iter()
        .filter(|name| groups.get_group_policy(name).is_some())
        .cloned()
        .collect()
}

/// Keeps the kind of the I/O error that caused a failed dial.
fn dial_io_error(error: anyhow::Error) -> io::Error {
    let kind = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<io::Error>())
        .map_or(io::ErrorKind::Other, io::Error::kind);
    io::Error::new(kind, error)
}

/// Tries every address in turn, each with an equal share of the time that is left.
#[cfg(not(target_os = "windows"))]
async fn connect_direct_any(addrs: &[SocketAddr], timeout: Duration) -> io::Result<TcpStream> {
    let timed_out = || io::Error::new(io::ErrorKind::TimedOut, "direct TCP connect timed out");
    if let [addr] = addrs {
        return tokio::time::timeout(timeout, honk_transport::util::connect_direct(*addr))
            .await
            .map_err(|_| timed_out())?;
    }
    let deadline = std::time::Instant::now() + timeout;
    let mut last = io::Error::new(io::ErrorKind::AddrNotAvailable, "DNS lookup empty");
    for (index, addr) in addrs.iter().enumerate() {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let share = left / u32::try_from(addrs.len() - index).unwrap_or(u32::MAX);
        match tokio::time::timeout(share, honk_transport::util::connect_direct(*addr)).await {
            Ok(Ok(stream)) => return Ok(stream),
            Ok(Err(error)) => last = error,
            Err(_) => last = timed_out(),
        }
    }
    Err(last)
}

impl std::fmt::Debug for RouteDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Direct => f.write_str("Direct"),
            Self::Block => f.write_str("Block"),
            Self::Node(n) => f.debug_tuple("Node").field(&n.node.name).finish(),
            Self::Endpoint(ep) => f.debug_tuple("Endpoint").field(&ep.tag()).finish(),
        }
    }
}

fn lists_nameserver(resolv_conf: &str, ip: IpAddr) -> bool {
    resolv_conf.lines().any(|line| {
        let mut fields = line.split_ascii_whitespace();
        fields.next() == Some("nameserver")
            && fields.next().and_then(|server| server.parse().ok()) == Some(ip)
    })
}

/// Atomically reloadable snapshot of routing, group, outbound runtime, and DNS state.
struct UserspaceState {
    config: Arc<Config>,
    router: Router,
    groups: Arc<GroupManager>,
    /// The configured groups with their members resolved.
    group_configs: Vec<honk_config::node::Group>,
    group_names: Vec<String>,
    rule_summaries: Vec<(String, String, String)>,
    nodes: Arc<HashMap<String, Node>>,
    needs_process_lookup: bool,
    runtimes: Arc<OutboundRuntimeRegistry>,
    dns_resolver: Arc<DnsResolver>,
    #[cfg(feature = "tailscale")]
    dns_pool: Arc<UpstreamPool>,
    /// Set while the configuration leaves DNS at its defaults.
    os_dns_fallback: bool,
    connect_timeout: Duration,
    check_interval: Duration,
    check_timeout: Duration,
}

impl UserspaceState {
    /// Every fallible step runs before `alive` changes, so a rejected reload
    /// leaves the active state untouched.
    fn build(
        cfg: &Config,
        alive: &Arc<AliveDialerSet>,
        registry: &Arc<ProxyRegistry>,
        modes: &[String],
    ) -> anyhow::Result<Self> {
        let mut cfg_nodes = cfg.nodes_vec();
        let _ = honk_config::node::bind_node_collection(&mut cfg_nodes)?;
        let mut nodes_map = HashMap::with_capacity(cfg_nodes.len());
        for node in &cfg_nodes {
            nodes_map.insert(node.name.clone(), node.clone());
        }
        // Groups may list the built-ins; `nodes` holds only configured servers.
        for builtin in [Config::builtin_direct_node(), Config::builtin_block_node()] {
            if !nodes_map.contains_key(&builtin.name) {
                cfg_nodes.push(builtin);
            }
        }
        let nodes = Arc::new(nodes_map);
        let mut cfg_groups = cfg.groups_vec();
        honk_config::resolve_group_filters(&mut cfg_groups, &cfg_nodes, &cfg.subscriptions);
        let mut shared = SharedMatchers::default();
        let router = Router::from_config_sharing(&cfg.routing, modes, &mut shared)?;
        let runtimes = Arc::new(OutboundRuntimeRegistry::build(&cfg_nodes)?);
        let (dns_resolver, dns_pool) =
            build_dns(cfg, &cfg_nodes, registry, &runtimes, modes, &mut shared)?;

        let health_targets: HashMap<uuid::Uuid, (&str, Option<&str>)> = cfg_nodes
            .iter()
            // A built-in has no server to probe, and a tailnet's address is its control server.
            .filter(|n| {
                ![DIRECT_NODE_ID, BLOCK_NODE_ID].contains(&n.id)
                    && n.protocol() != NodeProtocol::Tailscale
            })
            .map(|n| {
                // An exit may be reachable only through its front, so a failed
                // direct connect says nothing about it.
                let is_exit = cfg_groups
                    .iter()
                    .any(|g| g.exit.as_deref() == Some(n.name.as_str()));
                let address = (!is_exit && n.has_raw_address() && n.accepts_tcp())
                    .then_some(n.address.as_str());
                (n.id, (n.name.as_str(), address))
            })
            .collect();
        alive.sync_registrations(health_targets);

        let group_urls: Vec<(String, String)> = cfg_groups
            .iter()
            .filter_map(|g| g.check_url.as_ref().map(|u| (g.name.clone(), u.clone())))
            .collect();
        alive.sync_group_check_urls(&group_urls);
        let check_interval = Duration::from_secs(cfg.runtime().check_interval_secs.max(10));
        alive.sync_probe_intervals(check_interval, &cfg_groups);

        let groups = Arc::new(GroupManager::with_alive_set(
            &cfg_groups,
            &cfg_nodes,
            Some(Arc::clone(alive)),
        ));
        groups.publish_selected_probe_nodes();

        let check_timeout =
            Duration::from_millis(cfg.runtime().connect_timeout_ms.clamp(1000, 10000));
        {
            let gm = Arc::clone(&groups);
            alive.set_score_feedback_factory(move |node_id, context| {
                gm.feedback_for_node(node_id, context)
                    .map(|feedback| feedback.with_probe_interval(check_interval))
            });
        }

        let group_names: Vec<String> = cfg_groups.iter().map(|g| g.name.clone()).collect();
        let rule_summaries: Vec<(String, String, String)> = cfg
            .routing
            .rules
            .iter()
            .map(|r| {
                let kind = if !r.condition.domain_suffix.is_empty() {
                    "DOMAIN-SUFFIX"
                } else if !r.condition.domain.is_empty() {
                    "DOMAIN"
                } else if !r.condition.ip.is_empty() {
                    "IP-CIDR"
                } else if !r.condition.rule_set.is_empty() {
                    "RULE-SET"
                } else if !r.condition.process_name.is_empty() {
                    "PROCESS-NAME"
                } else {
                    "RULE"
                };
                let payload = r
                    .condition
                    .domain_suffix
                    .first()
                    .or_else(|| r.condition.domain.first())
                    .or_else(|| r.condition.ip.first())
                    .or_else(|| r.condition.rule_set.first())
                    .or_else(|| r.condition.process_name.first())
                    .cloned()
                    .unwrap_or_default();
                (kind.to_owned(), payload, r.outbound.as_str().to_owned())
            })
            .collect();
        // The compiled routes hold the rule-set contents this state matches
        // against, so every reload recomputes this from the same contents.
        fn predicate_uses_ruleset_process_name(predicate: &CompiledPredicate) -> bool {
            match predicate {
                CompiledPredicate::RuleSet { sets, .. } => {
                    sets.iter().any(|(_, set)| set.uses_process_name())
                }
                CompiledPredicate::Logical { children, .. } => children.iter().any(|child| {
                    child
                        .conditions
                        .iter()
                        .any(|cond| predicate_uses_ruleset_process_name(&cond.predicate))
                }),
                _ => false,
            }
        }
        let needs_process_lookup = cfg.routing.find_process
            || router.uses_process_name()
            || router
                .compiled_routes()
                .iter()
                .flat_map(|route| &route.conditions)
                .any(|condition| predicate_uses_ruleset_process_name(&condition.predicate));
        groups.bind_transport_quality(&runtimes);
        dns_pool.set_group_manager_snapshot(Arc::clone(&groups));

        Ok(Self {
            config: Arc::new(cfg.clone()),
            router,
            groups,
            group_configs: cfg_groups,
            group_names,
            rule_summaries,
            nodes,
            needs_process_lookup,
            runtimes,
            dns_resolver: Arc::new(dns_resolver),
            #[cfg(feature = "tailscale")]
            dns_pool,
            os_dns_fallback: cfg.dns == honk_config::dns::DnsConfig::default(),
            connect_timeout: Duration::from_millis(cfg.runtime().connect_timeout_ms.max(1000)),
            check_interval,
            check_timeout,
        })
    }
}

/// With no server to ask, rules still apply and other names go to the OS.
fn servable_dns(cfg: &Config) -> honk_config::dns::DnsConfig {
    let mut dns = cfg.dns.clone();
    if !dns.has_upstreams()
        && dns.routing.request.fallback == DnsRequestAction::Upstream("default".to_owned())
    {
        dns.routing.request.fallback = DnsRequestAction::AsIs;
    }
    dns
}

fn build_dns(
    cfg: &Config,
    nodes: &[Node],
    registry: &Arc<ProxyRegistry>,
    runtimes: &Arc<OutboundRuntimeRegistry>,
    modes: &[String],
    shared: &mut SharedMatchers,
) -> anyhow::Result<(DnsResolver, Arc<UpstreamPool>)> {
    let dns = servable_dns(cfg);
    let upstreams = honk_dns::node_host::upstreams(cfg);
    let router = Arc::new(DnsRouter::new_sharing(&dns, modes, shared)?);
    let pool = Arc::new(
        UpstreamPool::new_with_proxy(
            &upstreams,
            Arc::clone(&router),
            Some(Arc::clone(registry)),
            nodes.to_vec(),
            Vec::new(),
        )?
        .with_client_subnet(dns.effective_client_subnet()?),
    );
    pool.set_runtime_generation(Arc::clone(runtimes))?;
    let resolver =
        DnsResolver::with_upstream_pool(&dns, router, Arc::clone(&pool))?.with_nodes_of(cfg);
    Ok((resolver, pool))
}

/// Sends the lookup of proxy server names to the DNS servers `state` picks for them.
fn install_node_host_resolver(state: &UserspaceState) {
    honk_transport::bootstrap::set_node_host_resolver(Some(honk_dns::node_host::resolver(
        state.dns_resolver.service(),
    )));
}

/// What the active state is built from.
#[derive(Clone)]
struct Sources {
    config: Config,
    /// Nodes fetched last, by subscription name, without `override_dialer`.
    subscribed: HashMap<String, Vec<Node>>,
}

/// `cfg` with every Tailscale endpoint also listed as a node, so rules, groups and DNS
/// servers use a tailnet like any other outbound.
#[cfg_attr(not(feature = "tailscale"), allow(unused_mut))]
fn with_tailnet_nodes(cfg: &Config) -> Config {
    let mut cfg = cfg.clone();
    #[cfg(feature = "tailscale")]
    {
        let tailnets: Vec<Node> = cfg
            .tailscales()
            .map(Config::builtin_tailscale_node)
            // The APIs reload from the active configuration, which lists them already.
            .filter(|tailnet| cfg.nodes().all(|node| node.name != tailnet.name))
            .collect();
        cfg.extend_nodes(tailnets);
    }
    cfg
}

/// Unified cross-platform userspace router (`honk-router` + `GroupManager` +
/// `OutboundRuntimeRegistry` + `EndpointManager` + `DnsResolver` +
/// `AliveDialerSet` + `SharedModeState`).
pub struct UserspaceRouter {
    state: Arc<parking_lot::RwLock<Arc<UserspaceState>>>,
    #[cfg(feature = "tailscale")]
    tailnets: std::sync::OnceLock<tailscale::Tailnets>,
    /// Held while a new state is built, so reloads and refreshes apply in turn.
    sources: parking_lot::Mutex<Sources>,
    started: Config,
    alive: Arc<AliveDialerSet>,
    endpoints: Arc<EndpointManager>,
    outbound_override: Option<String>,
    os_resolver: Option<IpAddr>,
    process_lookup: Option<ProcessLookupFn>,
    registry: Arc<ProxyRegistry>,
    state_db: Option<Arc<StateDb>>,
    mode: SharedModeState,
    tracker: Arc<ConnectionTracker>,
    stats: Arc<StatsManager>,
    sniffer: FlowSniffer,
    dns_names: honk_dns::ReverseMapping,
    /// The inbounds that started, one entry per tag.
    inbounds: parking_lot::Mutex<Vec<Arc<InboundStatus>>>,
    /// Counts the states applied so far.
    generation: AtomicU64,
}

impl UserspaceRouter {
    pub fn from_config(
        cfg: &Config,
        outbound_override: Option<&str>,
        process_lookup: Option<ProcessLookupFn>,
    ) -> anyhow::Result<Self> {
        let endpoints = Arc::new(EndpointManager::from_configs(&cfg.endpoints)?);
        let alive = Arc::new(AliveDialerSet::new());
        let registry = Arc::new(ProxyRegistry::default_resolver()?);
        let state_db = (!cfg.runtime().data_dir.trim().is_empty()).then_some(cfg.runtime().data_dir.as_str()).and_then(|dir| {
            match StateDb::open(std::path::Path::new(dir)) {
                Ok(db) => Some(Arc::new(db)),
                Err(err) => {
                    tracing::warn!(dir, error = %err, "failed to open cross-platform StateDb; running with in-memory state");
                    None
                }
            }
        });
        let modes = cfg.experimental.clash_api.effective_modes();
        let config = with_tailnet_nodes(cfg);
        let initial_state = Arc::new(UserspaceState::build(&config, &alive, &registry, &modes)?);
        let default_mode = cfg.experimental.clash_api.default_mode.as_str();
        let default_global = cfg.routing.default_outbound.as_str();
        let mode = Arc::new(parking_lot::RwLock::new(ModeState::with_modes(
            modes.into(),
            default_mode,
            default_global,
        )));
        let router = Self {
            state: Arc::new(parking_lot::RwLock::new(initial_state)),
            #[cfg(feature = "tailscale")]
            tailnets: std::sync::OnceLock::new(),
            sources: parking_lot::Mutex::new(Sources {
                config,
                subscribed: HashMap::new(),
            }),
            started: cfg.clone(),
            alive,
            endpoints,
            outbound_override: outbound_override.map(str::to_owned),
            os_resolver: None,
            process_lookup,
            registry,
            state_db,
            mode,
            tracker: Arc::new(ConnectionTracker::new()),
            stats: Arc::new(StatsManager::new()),
            sniffer: FlowSniffer::default(),
            dns_names: honk_dns::ReverseMapping::new(cfg.dns.reverse_mapping),
            inbounds: parking_lot::Mutex::default(),
            generation: AtomicU64::new(1),
        };
        router.warn_unusable_references(&router.state());
        router.interrupt_flows_on_change(&router.groups());
        install_node_host_resolver(&router.state());
        Ok(router)
    }

    fn warn_unusable_references(&self, state: &UserspaceState) {
        let routing = &state.config.routing;
        let names: std::collections::BTreeSet<&str> = routing
            .rules
            .iter()
            .map(|rule| rule.outbound.as_str())
            .chain([routing.default_outbound.as_str()])
            .chain(self.outbound_override.as_deref())
            .map(str::trim)
            .filter(|name| !self.is_outbound(state, name))
            .collect();
        for outbound in names {
            tracing::warn!(
                outbound,
                "routing names an undefined outbound; its traffic is blocked"
            );
        }
        for upstream in state.config.dns.upstreams() {
            let detour = upstream.outbound.as_deref().unwrap_or("direct");
            let usable = state.nodes.contains_key(detour)
                || self.is_outbound(state, detour) && self.endpoints.get(detour).is_none();
            let unserved =
                !cfg!(feature = "tailscale") && upstream.protocol == DnsProtocol::Tailscale;
            if !usable || unserved {
                tracing::warn!(
                    server = upstream.name,
                    detour,
                    "the userspace router cannot reach this DNS server; its lookups fail"
                );
            }
        }
    }

    fn is_outbound(&self, state: &UserspaceState, name: &str) -> bool {
        ["direct", "must_direct", "block"]
            .iter()
            .any(|builtin| name.eq_ignore_ascii_case(builtin))
            || state.nodes.contains_key(name)
            || self.endpoints.get(name).is_some()
            || state.groups.get_group_policy(name).is_some()
    }

    fn state(&self) -> Arc<UserspaceState> {
        Arc::clone(&self.state.read())
    }

    /// Names the DNS server this process gives the operating system, such as the TUN adapter's.
    pub fn with_os_resolver(mut self, server: Option<IpAddr>) -> Self {
        self.os_resolver = server;
        self
    }

    /// Whether the operating system or honk itself may be asking `ip` for the proxies' addresses.
    fn is_known_resolver(&self, config: &Config, ip: IpAddr) -> bool {
        let ip = ip.to_canonical();
        if honk_config::experimental::is_non_public_ip(ip)
            || self.os_resolver == Some(ip)
            || honk_transport::bootstrap::global_server()
                .is_some_and(|server| server.ip().to_canonical() == ip)
        {
            return true;
        }
        let configured = config.dns.servers.iter().any(|server| match server {
            DnsServer::Udp(plain) | DnsServer::Tcp(plain) => plain.server.parse().ok() == Some(ip),
            _ => false,
        });
        // The first file lists what systemd-resolved asks behind its local stub.
        configured
            || ["/run/systemd/resolve/resolv.conf", "/etc/resolv.conf"]
                .iter()
                .filter_map(|path| std::fs::read_to_string(path).ok())
                .any(|text| lists_nameserver(&text, ip))
    }

    /// Lets a selection change end the flows a group with `interrupt_connections` carries.
    fn interrupt_flows_on_change(&self, groups: &GroupManager) {
        if groups.has_interrupt_connections() {
            self.tracker.enable_for_interrupts();
        }
        let tracker = Arc::clone(&self.tracker);
        groups.set_interrupt_callback(Some(Arc::new(move |name, network| {
            let network = match network {
                SelectionNetwork::Tcp => "tcp",
                SelectionNetwork::Udp => "udp",
            };
            for selected in tracker.snapshot_group(name, Some(network)) {
                // Each stream's relay finishes its own close.
                drop(tracker.start_close(selected));
            }
        })));
    }

    /// Atomically reload routing rules, groups, nodes, runtimes, and DNS resolver.
    ///
    /// Fail-closed: if `cfg` fails the checks of `honk-box check` or building the new
    /// state fails, the active configuration remains intact and the error is returned
    /// to the caller. Nodes fetched for a subscription that `cfg` keeps stay in use.
    pub fn reload(&self, cfg: &Config) -> anyhow::Result<()> {
        let mut sources = self.sources.lock();
        let next = sources.with_config(cfg);
        let merged = next.merged().0;
        reload_check::check(cfg, &merged, &sources)?;
        self.apply(&merged)?;
        *sources = next;
        drop(sources);
        let restart = self.restart_sections(cfg);
        if !restart.is_empty() {
            tracing::warn!(
                sections = restart.join(", "),
                "configuration reloaded, except for sections that only a restart applies"
            );
        }
        Ok(())
    }

    /// Enabled subscriptions of the configuration loaded last.
    pub fn subscriptions(&self) -> Vec<honk_config::subscription::Subscription> {
        let sources = self.sources.lock();
        let all = sources.config.subscriptions.iter();
        all.filter(|subscription| subscription.enabled)
            .cloned()
            .collect()
    }

    /// Whether the subscription has delivered nodes since startup.
    pub fn has_subscription_nodes(&self, name: &str) -> bool {
        self.sources.lock().subscribed.contains_key(name)
    }

    /// Replaces the nodes of the subscriptions in `fetched`; the others keep
    /// theirs. Returns how many fetched nodes are in use.
    pub fn set_subscription_nodes(
        &self,
        fetched: HashMap<String, Vec<Node>>,
    ) -> anyhow::Result<usize> {
        let mut sources = self.sources.lock();
        if fetched.is_empty() {
            return Ok(sources.merged().1);
        }
        let mut next = sources.clone();
        next.subscribed.extend(fetched);
        let (merged, added) = next.merged();
        self.apply(&merged)?;
        *sources = next;
        Ok(added)
    }

    pub fn config(&self) -> Arc<Config> {
        Arc::clone(&self.state().config)
    }

    pub fn endpoints(&self) -> &Arc<EndpointManager> {
        &self.endpoints
    }

    pub fn alive_set(&self) -> &Arc<AliveDialerSet> {
        &self.alive
    }

    pub fn dns_resolver(&self) -> Arc<DnsResolver> {
        Arc::clone(&self.state().dns_resolver)
    }

    /// Forget what `dns.reverse_mapping` recorded.
    pub fn clear_dns_names(&self) {
        self.dns_names.clear();
    }

    pub fn check_schedule(&self) -> (Duration, Duration) {
        let s = self.state();
        (s.check_interval, s.check_timeout)
    }

    pub fn connection_tracker(&self) -> &Arc<ConnectionTracker> {
        &self.tracker
    }

    pub fn stats(&self) -> &Arc<StatsManager> {
        &self.stats
    }

    pub fn state_db(&self) -> Option<Arc<StateDb>> {
        self.state_db.clone()
    }

    pub fn mode_state(&self) -> &SharedModeState {
        &self.mode
    }

    /// Switches the Clash mode; false when the configuration declares no such mode.
    pub fn set_mode(&self, mode: &str) -> bool {
        let known = self.mode.write().set_mode_str(mode);
        self.publish_mode();
        known
    }

    /// Tells DNS rules and Tailscale's inbound forwarding, which do not see this router, the mode.
    pub fn publish_mode(&self) {
        honk_adapter::publish_mode_id(self.mode.read().mode_id);
    }

    pub fn groups(&self) -> Arc<GroupManager> {
        Arc::clone(&self.state().groups)
    }

    /// Configuration, groups and runtimes of one state.
    pub fn outbound_view(&self) -> (Arc<Config>, Arc<GroupManager>, Arc<OutboundRuntimeRegistry>) {
        let state = self.state();
        (
            Arc::clone(&state.config),
            Arc::clone(&state.groups),
            Arc::clone(&state.runtimes),
        )
    }

    pub fn proxy_registry(&self) -> &Arc<ProxyRegistry> {
        &self.registry
    }

    pub fn group_names(&self) -> Vec<String> {
        self.state().group_names.clone()
    }

    pub fn nodes(&self) -> Arc<HashMap<String, Node>> {
        Arc::clone(&self.state().nodes)
    }

    pub fn rule_summaries(&self) -> Vec<(String, String, String)> {
        self.state().rule_summaries.clone()
    }

    /// The lookup copies the whole OS connection table, so it runs off the async workers.
    async fn process_name(&self, src: SocketAddr, is_udp: bool) -> io::Result<Option<String>> {
        let Some(lookup) = self.process_lookup.clone() else {
            return Ok(None);
        };
        if !self.state().needs_process_lookup {
            return Ok(None);
        }
        tokio::task::spawn_blocking(move || lookup(src, is_udp))
            .await
            .map_err(io::Error::other)
    }

    pub fn decide(
        &self,
        domain: Option<&str>,
        dst_ip: Option<IpAddr>,
        dst_port: u16,
        src_addr: SocketAddr,
        protocol: &'static str,
        process_name: Option<&str>,
    ) -> RouteDecision {
        self.decide_with_meta(
            &self.state(),
            domain,
            dst_ip,
            dst_port,
            src_addr,
            protocol,
            process_name,
            None,
            &Sniffed::default(),
            &[],
        )
        .0
    }

    #[allow(clippy::too_many_arguments)]
    fn build_conn_info(
        domain: Option<&str>,
        dst_ip: Option<IpAddr>,
        dst_port: u16,
        src_addr: SocketAddr,
        protocol: &'static str,
        process_name: Option<&str>,
        meta: Option<&InboundMeta>,
        mode_id: u8,
        sniff: &Sniffed,
    ) -> ConnectionInfo {
        let (inbound, inbound_type, auth_user) = match meta {
            Some(m) => (
                Some(m.inbound_name.clone()),
                Some(m.inbound_type.to_owned()),
                m.auth_user.clone(),
            ),
            None => (None, None, None),
        };
        ConnectionInfo {
            domain: domain.map(str::to_owned).or_else(|| sniff.domain.clone()),
            dst_ip: dst_ip.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
            dst_port,
            src_ip: src_addr.ip(),
            src_port: src_addr.port(),
            protocol,
            sniffed_protocol: sniff.protocol,
            sniffed_by_rule: sniff.by_rule,
            dns_name: sniff.dns_name.clone(),
            domain_is_ech: sniff.is_ech,
            process_name: process_name.map(|name| name.trim().to_owned()),
            clash_mode: mode_id,
            inbound,
            inbound_type,
            auth_user,
            ..Default::default()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn decide_with_meta(
        &self,
        state: &UserspaceState,
        domain: Option<&str>,
        dst_ip: Option<IpAddr>,
        dst_port: u16,
        src_addr: SocketAddr,
        protocol: &'static str,
        process_name: Option<&str>,
        meta: Option<&InboundMeta>,
        sniff: &Sniffed,
        resolved: &[ResolvedName],
    ) -> (RouteDecision, String, Vec<String>) {
        let mode_snapshot = self.mode.read().clone();
        let mut info = Self::build_conn_info(
            domain,
            dst_ip,
            dst_port,
            src_addr,
            protocol,
            process_name,
            meta,
            mode_snapshot.mode_id,
            sniff,
        );
        info.resolved = resolved.to_vec();
        if !resolved.is_empty() {
            // Rules above the `resolve` rule must not see an address.
            info.dst_ip = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
        }
        let dst_ip = dst_ip.or_else(|| dial_addrs(resolved)?.first().copied());
        let (action, matched) = state.router.route_action(&info);
        let rule_desc = matched
            .as_ref()
            .map(|m| format!("{}:{}", m.rule_type, m.rule_payload))
            .unwrap_or_else(|| "Fallback".to_owned());
        let target = self.override_target(state, &mode_snapshot, action, matched.is_some());
        let probe_domain = if protocol.eq_ignore_ascii_case("udp") {
            ProbeDomain::DataUdp
        } else {
            ProbeDomain::Tcp
        };
        let ipver = match dst_ip {
            Some(IpAddr::V6(_)) => IpVersion::V6,
            _ => IpVersion::V4,
        };
        let (decision, groups) =
            self.resolve_outbound_name(state, &target, (dst_ip, dst_port), probe_domain, ipver);
        (decision, rule_desc, groups)
    }

    /// The outbound to use for `action` after `--outbound` and the Clash mode had their say.
    fn override_target(
        &self,
        state: &UserspaceState,
        mode: &ModeState,
        action: &honk_router::RouteAction,
        matched: bool,
    ) -> String {
        let base_target = match &self.outbound_override {
            Some(over) if !matched => over.as_str(),
            _ => action.outbound.as_str(),
        };
        let global_sel = mode.global_selection();
        let selection_resolvable = !global_sel.is_empty()
            && (global_sel.eq_ignore_ascii_case("direct")
                || global_sel.eq_ignore_ascii_case("block")
                || state.nodes.contains_key(global_sel)
                || self.endpoints.get(global_sel).is_some()
                || state.groups.get_group_policy(global_sel).is_some());
        mode.override_outbound(base_target, action.must, selection_resolvable)
    }

    #[allow(clippy::too_many_arguments)]
    fn track_tcp(
        &self,
        stream: Box<dyn AsyncReadWrite>,
        meta: &InboundMeta,
        effective_target: &TargetAddr,
        proxy: &str,
        rule: String,
        process: Option<String>,
        groups: Vec<String>,
        path: FlowPath,
    ) -> Box<dyn AsyncReadWrite> {
        if !self.tracker.is_enabled() {
            return stream;
        }
        let (destination, domain) = match effective_target {
            TargetAddr::Ip(addr) => (addr.to_string(), None),
            TargetAddr::Domain(host, port) => (format!("{host}:{port}"), Some(host.clone())),
        };
        self.tracker.track_stream(
            stream,
            meta.src_addr,
            destination,
            domain,
            proxy.to_owned(),
            rule,
            process,
            groups,
            path,
        )
    }

    fn resolve_outbound_name(
        &self,
        state: &UserspaceState,
        name: &str,
        (dst_ip, dst_port): (Option<IpAddr>, u16),
        domain: ProbeDomain,
        ipver: IpVersion,
    ) -> (RouteDecision, Vec<String>) {
        let trimmed = name.trim();
        if trimmed.eq_ignore_ascii_case("direct") || trimmed.eq_ignore_ascii_case("must_direct") {
            return (RouteDecision::Direct, Vec::new());
        }
        if trimmed.eq_ignore_ascii_case("block") {
            return (RouteDecision::Block, Vec::new());
        }
        if let Some(node) = state.nodes.get(trimmed) {
            return (
                RouteDecision::Node(Box::new(OwnedTarget::node(node.clone()))),
                Vec::new(),
            );
        }
        if let Some(ep) = self.endpoints.get(trimmed) {
            return (RouteDecision::Endpoint(ep), Vec::new());
        }
        let groups = &state.groups;
        let entry = groups.get_group_policy(trimmed).and_then(|_| {
            let network = SelectionNetwork::from_probe_domain(domain);
            let context = ScoreSelectionContext::aggregate(network, domain, ipver);
            let (plan, _) = groups.dial_plan_for_target(trimmed, &context, None);
            plan.entries.into_iter().next()
        });
        let selected_groups = entry
            .as_ref()
            .map(|entry| groups_on_path(groups, &entry.selection_chain))
            .unwrap_or_default();
        let decision = match entry {
            // Direct traffic dials here, not through the registry.
            Some(entry) if entry.node.id == DIRECT_NODE_ID && entry.route.is_none() => {
                RouteDecision::Direct
            }
            Some(entry) if entry.node.id == BLOCK_NODE_ID => RouteDecision::Block,
            Some(entry) => RouteDecision::Node(Box::new(groups.own_target(Target {
                node: entry.node,
                route: entry.route,
            }))),
            // In TUN mode the OS resolves proxy hostnames through this router, so
            // refusing DNS could keep the group down for good.
            None if dst_port == 53
                && dst_ip.is_some_and(|ip| self.is_known_resolver(&state.config, ip)) =>
            {
                RouteDecision::Direct
            }
            // Going direct would silently bypass the proxy the rules chose.
            None => {
                tracing::debug!(
                    outbound = trimmed,
                    ?domain,
                    "outbound is undefined or has no usable member"
                );
                RouteDecision::Block
            }
        };
        (decision, selected_groups)
    }
}

impl UserspaceRouter {
    /// Dials one selected node and lets the result count for its health.
    async fn dial_node(
        &self,
        state: &UserspaceState,
        target: &OwnedTarget,
        effective_target: &TargetAddr,
        src_addr: SocketAddr,
        family: IpVersion,
    ) -> anyhow::Result<ProxyStream> {
        let node = &target.node;
        let (dial_addrs, dial_domain): (Vec<SocketAddr>, Option<&str>) = match effective_target {
            TargetAddr::Ip(sock) => (vec![*sock], None),
            TargetAddr::Domain(host, port) => {
                let addrs = if matches!(
                    node.protocol(),
                    NodeProtocol::Socks5
                        | NodeProtocol::Http
                        | NodeProtocol::VLess
                        | NodeProtocol::VMess
                        | NodeProtocol::Trojan
                        | NodeProtocol::SS
                        | NodeProtocol::Hysteria2
                        | NodeProtocol::Tuic
                        | NodeProtocol::AnyTLS
                        | NodeProtocol::Snell
                        | NodeProtocol::Naive
                        | NodeProtocol::TrustTunnel
                ) {
                    vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), *port)]
                } else {
                    let mut addrs =
                        Self::resolve_domain_addrs(state, host, *port, src_addr).await?;
                    // Only a bridge connects to the target itself, so only it can try the next.
                    if !node.protocol().dials_target() {
                        addrs.truncate(1);
                    }
                    anyhow::ensure!(!addrs.is_empty(), "DNS lookup empty");
                    addrs
                };
                (addrs, Some(host.as_str()))
            }
        };
        // A handshake can outlast the TCP connect that `connect_timeout` bounds.
        let limit = state.connect_timeout * 2;
        let dial = async {
            let mut last = anyhow::anyhow!("no address to dial");
            for dial_addr in dial_addrs {
                let dialed = self.registry.dial_ref(
                    Arc::clone(&state.runtimes),
                    target.dial_ref(),
                    dial_addr,
                    dial_domain,
                    state.connect_timeout,
                );
                match dialed.await {
                    Ok(stream) => return Ok(stream),
                    Err(error) => last = error,
                }
            }
            Err(last)
        };
        let result = tokio::time::timeout(limit, dial).await.unwrap_or_else(|_| {
            Err(io::Error::new(io::ErrorKind::TimedOut, "proxy dial timed out").into())
        });
        match &result {
            Ok(_) if !target.uses_route_evidence() => {
                self.alive_set()
                    .report_available_traffic(node.id, ProbeDomain::Tcp, family);
            }
            Ok(_) => {}
            Err(error) => {
                self.report_dial_failure(state, target, error, ProbeDomain::Tcp, family);
            }
        }
        result
    }

    /// Counts a failed dial against the node that caused it, as the gateway does.
    fn report_dial_failure(
        &self,
        state: &UserspaceState,
        target: &OwnedTarget,
        error: &anyhow::Error,
        domain: ProbeDomain,
        family: IpVersion,
    ) {
        let scope = dial_failure_scope(error.as_ref());
        if state.runtimes.is_shutdown()
            || matches!(
                scope,
                DialFailureScope::Target | DialFailureScope::LocalRejection
            )
        {
            return;
        }
        if let Some(owner) = target.failure_owner(error) {
            // One offline peer, or a login still pending, says nothing about the tailnet.
            let is_tailnet =
                |node: &Node| node.id == owner && node.protocol() == NodeProtocol::Tailscale;
            if state.nodes.values().any(is_tailnet) {
                return;
            }
            self.alive_set()
                .report_unavailable_traffic(owner, domain, family);
            self.alive_set().record_dial_failure(owner, domain, family);
            self.alive_set().notify_check_tcp(owner);
        }
    }

    async fn connect_tcp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        pname: Option<String>,
        sniff: &Sniffed,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        let reloads = self.tracker.reloads();
        let state = self.state();
        let effective_target = target;
        let (domain, dst_ip) = match effective_target {
            TargetAddr::Domain(d, _) => (Some(d.as_str()), None),
            TargetAddr::Ip(sock) => (None, Some(sock.ip())),
        };
        let resolved = self
            .run_resolve_rules(&state, meta, target, "tcp", pname.as_deref())
            .await?;
        let dial_target = dial_target(target, &resolved);
        let (decision, rule_desc, groups) = self.decide_with_meta(
            &state,
            domain,
            dst_ip,
            effective_target.port(),
            meta.src_addr,
            "tcp",
            pname.as_deref(),
            Some(meta),
            sniff,
            &resolved,
        );
        let target = match decision {
            RouteDecision::Direct => {
                #[cfg(not(target_os = "windows"))]
                let stream = {
                    let stream = if let TargetAddr::Ip(addr) = target
                        && resolved.is_empty()
                    {
                        connect_direct_any(std::slice::from_ref(addr), state.connect_timeout)
                            .await?
                    } else {
                        let addrs =
                            Self::target_addrs(&state, target, &resolved, meta.src_addr).await?;
                        connect_direct_any(&addrs, state.connect_timeout).await?
                    };
                    let _ = stream.set_nodelay(true);
                    stream
                };
                #[cfg(target_os = "windows")]
                let stream = match effective_target {
                    TargetAddr::Ip(addr) => {
                        honk_transport::util::connect_marked_addr(
                            *addr,
                            None,
                            state.connect_timeout,
                        )
                        .await?
                    }
                    TargetAddr::Domain(..) => {
                        let addrs =
                            Self::target_addrs(&state, target, &resolved, meta.src_addr).await?;
                        honk_transport::util::connect_marked_resolved(
                            &addrs,
                            None,
                            state.connect_timeout,
                        )
                        .await?
                    }
                };
                return Ok(self.track_tcp(
                    Box::new(stream),
                    meta,
                    effective_target,
                    "direct",
                    rule_desc,
                    pname,
                    groups,
                    FlowPath {
                        dial: None,
                        reloads,
                    },
                ));
            }
            RouteDecision::Block => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "blocked by outbound policy",
                ));
            }
            RouteDecision::Endpoint(ep) => {
                let target_addr =
                    Self::first_target_addr(&state, target, &resolved, meta.src_addr).await?;
                let ps = ep
                    .dial_tcp(target_addr, state.connect_timeout)
                    .await
                    .map_err(io::Error::other)?;
                return Ok(self.track_tcp(
                    ps.stream,
                    meta,
                    effective_target,
                    ep.tag(),
                    rule_desc,
                    pname,
                    groups,
                    FlowPath {
                        dial: None,
                        reloads,
                    },
                ));
            }
            RouteDecision::Node(n) => *n,
        };
        let family = match &dial_target {
            TargetAddr::Ip(addr) if addr.is_ipv6() => IpVersion::V6,
            _ => IpVersion::V4,
        };
        let mut result = self
            .dial_node(&state, &target, &dial_target, meta.src_addr, family)
            .await;
        let (mut target, mut groups) = (target, groups);
        if let Err(error) = &result
            && !matches!(
                dial_failure_scope(error.as_ref()),
                DialFailureScope::Target | DialFailureScope::LocalRejection
            )
            && let Some(other) = self
                .dial_other_member(
                    &state,
                    &target,
                    &groups,
                    &dial_target,
                    meta.src_addr,
                    family,
                )
                .await
        {
            result = Ok(other.stream);
            (target, groups) = (other.target, other.groups);
        }
        let proxy_stream = result.map_err(dial_io_error)?;
        let path = FlowPath {
            dial: Some(target.key()),
            reloads,
        };
        Ok(self.track_tcp(
            proxy_stream.stream,
            meta,
            effective_target,
            &target.node.name,
            rule_desc,
            pname,
            groups,
            path,
        ))
    }
}

impl UserspaceRouter {
    async fn within_setup_limit<T>(
        &self,
        connect: impl Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        // The gateway's budget for one connection, here also covering lookups.
        let limit = (self.state().connect_timeout * 4).max(Duration::from_secs(10));
        tokio::time::timeout(limit, connect)
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "connection setup timed out"))?
    }

    fn sniff_plan(
        &self,
        meta: &InboundMeta,
        dst: SocketAddr,
        protocol: &'static str,
        process_name: Option<&str>,
    ) -> Option<SniffPlan> {
        let state = self.state();
        if !state.router.may_sniff_userspace() {
            return None;
        }
        let info = Self::build_conn_info(
            None,
            Some(dst.ip()),
            dst.port(),
            meta.src_addr,
            protocol,
            process_name,
            Some(meta),
            self.mode.read().mode_id,
            &or_dns_name(Sniffed::default(), &self.dns_names, &TargetAddr::Ip(dst)),
        );
        state.router.userspace_sniff_plan(&info)
    }

    async fn open_udp_internal(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        held: &mut Vec<Vec<u8>>,
        more: Option<&mut tokio::sync::mpsc::Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        let effective_target = target;
        let domain = match target {
            TargetAddr::Ip(_) => None,
            TargetAddr::Domain(host, _) => Some(host.as_str()),
        };
        let pname = self.process_name(meta.src_addr, true).await?;
        let sniff = match target {
            TargetAddr::Ip(dst) => {
                let plan = self.sniff_plan(meta, *dst, "udp", pname.as_deref());
                self.sniffer
                    .udp(plan, meta.src_addr, *dst, held, more)
                    .await
            }
            TargetAddr::Domain(..) => Sniffed::default(),
        };
        let sniff = or_dns_name(sniff, &self.dns_names, target);
        let reloads = self.tracker.reloads();
        let state = self.state();
        let found = self
            .run_resolve_rules(&state, meta, target, "udp", pname.as_deref())
            .await?;
        let resolved = Self::first_target_addr(&state, target, &found, meta.src_addr).await?;
        // A reload may have finished during the awaits above, but what was found
        // belongs to the rules of `state`.
        let state = if found.is_empty() {
            self.state()
        } else {
            state
        };
        let domain_opt = domain.filter(|_| dial_addrs(&found).is_none());
        let (decision, rule, groups) = self.decide_with_meta(
            &state,
            domain,
            Some(resolved.ip()),
            resolved.port(),
            meta.src_addr,
            "udp",
            pname.as_deref(),
            Some(meta),
            &sniff,
            &found,
        );
        let target = match decision {
            RouteDecision::Direct => {
                let bind_addr = honk_transport::util::udp_bind_addr(resolved)?;
                let sock = UdpSocket::bind(bind_addr).await?;
                honk_transport::util::mark_direct_udp(&sock)?;
                sock.connect(resolved).await?;
                return Ok(self.tracker.track_packets(
                    Arc::new(UdpSocketTransport::new(Arc::new(sock), resolved)),
                    meta.src_addr,
                    effective_target,
                    "direct".to_owned(),
                    rule,
                    pname,
                    groups,
                    FlowPath {
                        dial: None,
                        reloads,
                    },
                ));
            }
            RouteDecision::Block => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "blocked by outbound policy",
                ));
            }
            RouteDecision::Endpoint(ep) => {
                let transport = ep.dial_udp(resolved).await.map_err(io::Error::other)?;
                return Ok(self.tracker.track_packets(
                    transport,
                    meta.src_addr,
                    effective_target,
                    ep.tag().to_owned(),
                    rule,
                    pname,
                    groups,
                    FlowPath {
                        dial: None,
                        reloads,
                    },
                ));
            }
            RouteDecision::Node(n) => *n,
        };
        let generation = Arc::clone(&state.runtimes);
        let timeout = state.connect_timeout;
        let family = if resolved.is_ipv6() {
            IpVersion::V6
        } else {
            IpVersion::V4
        };
        let transport = match target.dial_ref() {
            DialRef::Node(id) => {
                self.registry
                    .dial_udp_transport_runtime(generation, id, resolved, domain_opt, timeout)
                    .await
            }
            DialRef::Route(route) => {
                self.registry
                    .dial_udp_route(generation, route, resolved, domain_opt, timeout)
                    .await
            }
        }
        .map_err(|error| {
            self.report_dial_failure(&state, &target, &error, ProbeDomain::DataUdp, family);
            dial_io_error(error)
        })?;
        let path = FlowPath {
            dial: Some(target.key()),
            reloads,
        };
        Ok(self.tracker.track_packets(
            transport,
            meta.src_addr,
            effective_target,
            target.node.name,
            rule,
            pname,
            groups,
            path,
        ))
    }
}

#[async_trait]
impl InboundRouter for UserspaceRouter {
    async fn open_tcp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        self.within_setup_limit(async {
            let pname = self.process_name(meta.src_addr, false).await?;
            let known = or_dns_name(Sniffed::default(), &self.dns_names, target);
            self.connect_tcp(meta, target, pname, &known).await
        })
        .await
    }

    async fn open_tcp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        stream: &mut (dyn tokio::io::AsyncRead + Unpin + Send),
    ) -> io::Result<(Box<dyn AsyncReadWrite>, Vec<u8>)> {
        let state = self.state();
        let pname = if self.process_lookup.is_some() && state.needs_process_lookup {
            self.within_setup_limit(self.process_name(meta.src_addr, false))
                .await?
        } else {
            None
        };
        // Sniffing has its own timeout, so a silent client does not use up the dial's.
        let (sniff, buffered) = match target {
            TargetAddr::Ip(dst) if state.router.may_sniff_userspace() => {
                let plan = self.sniff_plan(meta, *dst, "tcp", pname.as_deref());
                self.sniffer.tcp(plan, meta, *dst, stream).await
            }
            _ => Default::default(),
        };
        let sniff = or_dns_name(sniff, &self.dns_names, target);
        let upstream = self
            .within_setup_limit(self.connect_tcp(meta, target, pname, &sniff))
            .await?;
        Ok((upstream, buffered))
    }

    async fn open_udp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.open_udp_internal(meta, target, &mut Vec::new(), None)
            .await
    }

    async fn open_udp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        held: &mut Vec<Vec<u8>>,
        more: Option<&mut tokio::sync::mpsc::Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.open_udp_internal(meta, target, held, more).await
    }

    fn inbound_started(&self, status: InboundStatus) {
        let mut inbounds = self.inbounds.lock();
        inbounds.retain(|known| {
            (known.kind, &known.tag, known.listen) != (status.kind, &status.tag, status.listen)
        });
        inbounds.push(Arc::new(status));
    }

    fn supports_dns(&self) -> bool {
        true
    }

    async fn handle_dns(
        &self,
        query: &[u8],
        src_addr: SocketAddr,
        stream: bool,
    ) -> Option<Vec<u8>> {
        let resolver = Arc::clone(&self.state().dns_resolver);
        resolver
            .answer_client(query, src_addr, stream)
            .await
            .inspect(|answer| self.dns_names.record(answer))
            .inspect_err(|error| tracing::debug!(%error, "intercepted DNS query failed"))
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow_sniff::test_packets::{ECH, quic_hello, tls_hello};

    #[test]
    fn raw_health_has_no_address_for_a_detoured_node() {
        let config = Config::from_json_str(
            r#"{
            "outbounds": [
                { "tag": "front", "type": "socks", "server": "127.0.0.1", "server_port": 1080 },
                { "tag": "land", "type": "socks", "server": "127.0.0.1", "server_port": 1081, "detour": "front" },
                { "tag": "elsewhere", "type": "socks", "server": "127.0.0.1", "server_port": 1082, "netns": "lab" }
            ]
        }"#,
        )
        .unwrap();
        let alive = Arc::new(AliveDialerSet::new());
        let registry = Arc::new(ProxyRegistry::default_resolver().unwrap());
        UserspaceState::build(&config, &alive, &registry, &[]).unwrap();
        let raw: std::collections::HashMap<_, _> = alive
            .registered_nodes()
            .into_values()
            .map(|node| (node.name, node.raw_probe_address.is_some()))
            .collect();
        assert_eq!(raw.get("front"), Some(&true));
        assert_eq!(raw.get("land"), Some(&false));
        assert_eq!(raw.get("elsewhere"), Some(&false));
    }

    #[test]
    fn raw_health_never_connects_to_an_exit() {
        let router = exit_router(
            "127.0.0.1:1080".parse().unwrap(),
            serde_json::json!({ "tag": "land", "type": "socks", "server": "127.0.0.1", "server_port": 1081 }),
            None,
        );
        for node in router.alive_set().registered_nodes().into_values() {
            assert_eq!(node.raw_probe_address.is_some(), node.name == "front");
        }
    }

    fn hysteria2_pair(last: Option<&str>) -> UserspaceRouter {
        let server = |tag: &str, host: &str| {
            serde_json::json!({
                "tag": tag, "type": "hysteria2", "server": host, "server_port": 443,
                "password": "secret", "tls": { "enabled": true, "server_name": "example.com" }
            })
        };
        let mut config = serde_json::json!({
            "outbounds": [
                server("a", "192.0.2.10"),
                server("b", "192.0.2.11"),
                { "tag": "proxy", "type": "fallback", "outbounds": ["a", "b"] }
            ],
            "route": { "final": "proxy" }
        });
        if let Some(last) = last {
            config["outbounds"][2]["final"] = last.into();
        }
        let config = Config::from_json_str(&config.to_string()).unwrap();
        UserspaceRouter::from_config(&config, None, None).unwrap()
    }

    fn kill_all(router: &UserspaceRouter) {
        for node in router.nodes().values() {
            for domain in [ProbeDomain::Tcp, ProbeDomain::DataUdp, ProbeDomain::DnsUdp] {
                for family in [IpVersion::V4, IpVersion::V6] {
                    router
                        .alive_set()
                        .report_unavailable_forced(node.id, domain, family);
                }
            }
        }
    }

    #[test]
    fn raw_health_never_connects_to_a_udp_only_server() {
        let nodes = hysteria2_pair(None).alive_set().registered_nodes();
        assert_eq!(nodes.len(), 2);
        assert!(nodes.values().all(|node| node.raw_probe_address.is_none()));
    }

    #[test]
    fn a_group_with_no_usable_member_goes_direct_only_by_final() {
        let src = "127.0.0.1:50000".parse().unwrap();
        let ip = Some("192.0.2.1".parse().unwrap());
        for (last, direct) in [
            (None, false),
            (Some("block"), false),
            (Some("direct"), true),
        ] {
            let router = hysteria2_pair(last);
            let decide = |port, protocol| router.decide(None, ip, port, src, protocol, None);
            assert!(matches!(decide(443, "tcp"), RouteDecision::Node(_)));
            kill_all(&router);
            for protocol in ["tcp", "udp"] {
                let decision = decide(443, protocol);
                let expected = if direct {
                    matches!(decision, RouteDecision::Direct)
                } else {
                    matches!(decision, RouteDecision::Block)
                };
                assert!(expected, "final {last:?}, {protocol}: {decision:?}");
            }
        }
    }

    #[test]
    fn dns_passes_a_dead_group_only_to_known_resolvers() {
        assert!(super::lists_nameserver(
            "# nameserver 192.0.2.1\nnameserver 192.0.2.2\n",
            "192.0.2.2".parse().unwrap()
        ));
        let router = hysteria2_pair(None).with_os_resolver(Some("192.0.2.54".parse().unwrap()));
        let mut config = (*router.state().config).clone();
        config.dns.servers = serde_json::from_value(serde_json::json!([
            { "type": "udp", "tag": "plain", "server": "192.0.2.53" }
        ]))
        .unwrap();
        config.dns.routing.request.fallback = DnsRequestAction::Upstream("plain".to_owned());
        router.reload(&config).unwrap();
        kill_all(&router);
        for (ip, port, direct) in [
            (Some("192.0.2.53"), 53, true),
            (Some("192.0.2.54"), 53, true),
            (Some("192.168.1.1"), 53, true),
            (Some("192.168.1.1"), 443, false),
            (Some("192.0.2.1"), 53, false),
            (Some("2001:db8::1"), 53, false),
            (None, 53, false),
        ] {
            let ip: Option<IpAddr> = ip.map(|ip| ip.parse().unwrap());
            for protocol in ["tcp", "udp"] {
                let decision = router.decide(None, ip, port, local_src(), protocol, None);
                let expected = if direct {
                    matches!(decision, RouteDecision::Direct)
                } else {
                    matches!(decision, RouteDecision::Block)
                };
                assert!(expected, "{ip:?}:{port}/{protocol}: {decision:?}");
            }
        }
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn proxy_hostnames_resolve_without_a_configured_resolver() {
        let ips = honk_transport::bootstrap::resolve("localhost")
            .await
            .unwrap();
        assert!(ips.iter().all(IpAddr::is_loopback), "{ips:?}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_provider_override_picks_the_dns_server_of_its_nodes() {
        if crate::test_support::run_exact_in_child(
            "HONK_NODE_RESOLVER_TEST_CHILD",
            "userspace::tests::a_provider_override_picks_the_dns_server_of_its_nodes",
        ) {
            return;
        }
        let server = crate::test_support::name_server([127, 0, 0, 1].into()).await;
        let proxy = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = proxy.local_addr().unwrap().port();
        let config = |resolver: serde_json::Value| {
            let config = serde_json::json!({
                "dns": { "servers": [{
                    "tag": "plain", "type": "udp",
                    "server": server.ip().to_string(), "server_port": server.port()
                }] },
                "providers": [{
                    "type": "remote", "tag": "P", "url": "https://sub.invalid/",
                    "override_dialer": { "domain_resolver": resolver }
                }]
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let router = UserspaceRouter::from_config(&config("plain".into()), None, None).unwrap();
        let node = Node::from_share_link(&format!("socks5://node.invalid:{port}#node")).unwrap();
        router
            .set_subscription_nodes(HashMap::from([("P".to_owned(), vec![node])]))
            .unwrap();
        let connect = async |router: &UserspaceRouter| {
            let node = router.nodes()["node"].clone();
            honk_transport::dialer::OutboundDialer::from_node(&node, Duration::from_secs(5))
                .connect_proxy_tcp(&format!("{}:{}", node.host(), node.port))
                .await
        };
        connect(&router).await.unwrap();

        // The new strategy asks only for AAAA, which the server does not have.
        let ipv6 = serde_json::json!({ "server": "plain", "strategy": "ipv6_only" });
        router.reload(&config(ipv6)).unwrap();
        let error = connect(&router).await.unwrap_err().to_string();
        assert!(error.contains("no A/AAAA records"), "{error}");
    }

    fn exit_router(
        front: SocketAddr,
        land: serde_json::Value,
        last: Option<&str>,
    ) -> UserspaceRouter {
        let mut config = serde_json::json!({
            "outbounds": [
                { "tag": "front", "type": "socks", "server": front.ip(), "server_port": front.port() },
                land,
                { "tag": "inner", "type": "selector", "outbounds": ["front"], "exit": "land" },
                { "tag": "proxy", "type": "selector", "outbounds": ["inner"] },
                { "tag": "all", "type": "selector", "outbounds": ["front", "land"] }
            ],
            "route": { "final": "proxy" }
        });
        if let Some(last) = last {
            config["outbounds"][3]["final"] = last.into();
        }
        let mut config = Config::from_json_str(&config.to_string()).unwrap();
        // The loader always enables Trojan TLS; the wire peers speak plaintext.
        for tls in config.nodes_mut().filter_map(Node::tls_mut) {
            tls.enabled = false;
        }
        UserspaceRouter::from_config(&config, None, None).unwrap()
    }

    #[test]
    fn a_group_without_a_usable_exit_path_never_goes_direct() {
        let router = exit_router(
            "127.0.0.1:1080".parse().unwrap(),
            // SOCKS5 frames no UDP over another hop's stream.
            serde_json::json!({ "tag": "land", "type": "socks", "server": "127.0.0.1", "server_port": 1081 }),
            None,
        );
        let src = "127.0.0.1:50000".parse().unwrap();
        let ip: IpAddr = "192.0.2.1".parse().unwrap();
        let decide = |port, protocol| router.decide(None, Some(ip), port, src, protocol, None);
        assert!(matches!(decide(443, "tcp"), RouteDecision::Node(_)));
        assert!(matches!(decide(443, "udp"), RouteDecision::Block));
        assert!(matches!(decide(53, "udp"), RouteDecision::Block));
    }

    #[test]
    fn an_ipv6_target_crosses_an_exit_reached_over_ipv4() {
        let router = exit_router(
            "127.0.0.1:1080".parse().unwrap(),
            serde_json::json!({
                "tag": "land", "type": "trojan", "server": "127.0.0.1", "server_port": 1081,
                "password": "secret"
            }),
            // The IPv4 path comes before the group's `final`.
            Some("block"),
        );
        for node in router.nodes().values() {
            for domain in [ProbeDomain::Tcp, ProbeDomain::DataUdp] {
                router
                    .alive_set()
                    .report_unavailable_forced(node.id, domain, IpVersion::V6);
            }
        }
        let src = "127.0.0.1:50000".parse().unwrap();
        let target = Some("2001:db8::1".parse().unwrap());
        // UDP has no sole-leaf last resort, so only the IPv4 retry selects the route.
        assert!(matches!(
            router.decide(None, target, 443, src, "udp", None),
            RouteDecision::Node(n) if n.route().is_some()
        ));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn tcp_and_udp_cross_the_exit_of_their_group() {
        use crate::test_support::routed_udp::{PASSWORD, Peer, dns_reply, front, trojan_peer};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        for protocol in ["tcp", "udp"] {
            let dns = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let target = if protocol == "tcp" {
                echo.local_addr().unwrap()
            } else {
                dns.local_addr().unwrap()
            };
            let server = tokio::spawn(async move {
                if protocol == "tcp" {
                    let (mut stream, _) = echo.accept().await.unwrap();
                    let mut ping = [0; 4];
                    stream.read_exact(&mut ping).await.unwrap();
                    stream.write_all(&ping).await.unwrap();
                } else {
                    let mut query = [0; 512];
                    let (len, peer) = dns.recv_from(&mut query).await.unwrap();
                    dns.send_to(&dns_reply(&query[..len]), peer).await.unwrap();
                }
            });
            let exit = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let exit_addr = exit.local_addr().unwrap();
            let exit = Peer::start(exit, move |stream, _| async move {
                if protocol == "tcp" {
                    front(stream, target, false).await;
                } else {
                    trojan_peer(stream, &[target], target).await;
                }
            });
            let entry = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let entry_addr = entry.local_addr().unwrap();
            let entry = Peer::start(entry, move |stream, _| front(stream, exit_addr, false));

            let mut land = serde_json::json!({
                "tag": "land", "server": exit_addr.ip(), "server_port": exit_addr.port()
            });
            if protocol == "tcp" {
                land["type"] = "socks".into();
            } else {
                land["type"] = "trojan".into();
                land["password"] = PASSWORD.into();
            }
            let router = exit_router(entry_addr, land, None);
            let meta = InboundMeta {
                inbound_name: "tun".into(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: "127.0.0.1:50000".parse().unwrap(),
            };
            let target = TargetAddr::Ip(target);
            let exchange = async {
                if protocol == "tcp" {
                    let mut stream = router.open_tcp(&meta, &target).await.unwrap();
                    stream.write_all(b"ping").await.unwrap();
                    let mut pong = [0; 4];
                    stream.read_exact(&mut pong).await.unwrap();
                    assert_eq!(&pong, b"ping");
                } else {
                    let transport = router.open_udp(&meta, &target).await.unwrap();
                    honk_dns::forwarder::udp_dns_probe(&*transport)
                        .await
                        .unwrap();
                }
            };
            tokio::time::timeout(Duration::from_secs(5), exchange)
                .await
                .unwrap_or_else(|_| panic!("{protocol}: no answer"));
            entry.finish(1).await;
            exit.finish(1).await;
            server.await.unwrap();
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_member_is_replaced_and_loses_rank() {
        use crate::test_support::routed_udp::{Peer, front};
        use tokio::net::TcpListener;

        let closed = {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            listener.local_addr().unwrap()
        };
        let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let destination = echo.local_addr().unwrap();
        let live = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let live_addr = live.local_addr().unwrap();
        let _live = Peer::start(live, move |stream, _| front(stream, destination, false));
        let node = |tag: &str, addr: SocketAddr| {
            serde_json::json!({
                "tag": tag, "type": "socks", "server": addr.ip(), "server_port": addr.port()
            })
        };
        for (policy, last, replaced) in [
            ("urltest", "proxy", true),
            ("fallback", "proxy", true),
            ("fallback", "outer", true),
            ("selector", "proxy", false),
        ] {
            let router = json_router(serde_json::json!({
                "outbounds": [
                    node("dead", closed),
                    node("live", live_addr),
                    { "tag": "proxy", "type": policy, "outbounds": ["dead", "live"] },
                    { "tag": "outer", "type": "selector", "outbounds": ["proxy"] }
                ],
                "route": { "final": last }
            }))
            .unwrap();
            let (dead, live) = (router.nodes()["dead"].id, router.nodes()["live"].id);
            // The dead member measures best, so it is the one selected.
            for (id, millis) in [(dead, 1), (live, 900)] {
                router.alive_set().report_dial_latency(
                    id,
                    ProbeDomain::Tcp,
                    IpVersion::V4,
                    Duration::from_millis(millis),
                );
            }
            let meta = InboundMeta {
                inbound_name: "tun".into(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: local_src(),
            };
            let target = TargetAddr::Ip(destination);
            for _ in 0..10 {
                let opened = router.open_tcp(&meta, &target).await;
                assert_eq!(opened.is_ok(), replaced, "{policy}, {last}");
                if let Err(error) = opened {
                    assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused);
                }
                if replaced {
                    break;
                }
            }
            if !replaced {
                // A new node cannot be marked dead yet, but its rank drops at once.
                let alive = router.alive_set();
                assert!(alive.is_failure_demoted(dead, ProbeDomain::Tcp, IpVersion::V4));
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    #[tokio::test]
    async fn direct_tries_the_next_address() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let open = listener.local_addr().unwrap();
        // Nothing listens on this loopback address.
        let closed = SocketAddr::new("127.0.0.2".parse().unwrap(), open.port());
        let stream = super::connect_direct_any(&[closed, open], Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(stream.peer_addr().unwrap(), open);
    }

    #[test]
    fn windows_process_names_match_with_or_without_exe() {
        let rule_set = |pattern: &str| {
            serde_json::json!({
                "rule_set": [{
                    "tag": "apps", "type": "inline", "rules": [{ "process_name": [pattern] }]
                }],
                "rules": [{ "rule_set": "apps", "outbound": "block" }]
            })
        };
        let inline = |pattern: &str| {
            serde_json::json!({
                "rules": [{ "process_name": [pattern], "outbound": "block" }]
            })
        };
        for (pattern, name, blocked) in [
            ("chrome.exe", "chrome.exe", true),
            ("chrome", "chrome.exe", true),
            ("chrome", "chrome.EXE", true),
            ("GoogleUpdate.exe", "GoogleUpdate.exe", true),
            ("微信", "微信", true),
            ("chrome.exe", "firefox.exe", false),
        ] {
            for route in [inline(pattern), rule_set(pattern)] {
                let router = json_router(serde_json::json!({ "route": route })).unwrap();
                let ip = Some("192.0.2.1".parse().unwrap());
                let decision = router.decide(None, ip, 443, local_src(), "tcp", Some(name));
                assert_eq!(
                    matches!(decision, RouteDecision::Block),
                    blocked,
                    "{route}, {name}: {decision:?}"
                );
            }
        }
    }

    #[test]
    fn routes_by_pname_domain_cidr_and_srs() {
        let srs_bytes = honk_router::srs::SrsRuleSet::from_source_json(
            r#"{ "version": 3, "rules": [{ "domain_suffix": ["anthropic.com"] }] }"#,
        )
        .expect("build srs")
        .to_bytes()
        .expect("encode srs");
        let dir = tempfile::tempdir().unwrap();
        let srs_path = dir.path().join("ai.srs");
        std::fs::write(&srs_path, &srs_bytes).unwrap();

        let json = format!(
            r#"{{
                "outbounds": [
                    {{ "tag": "proxy_a", "type": "socks", "server": "127.0.0.1", "server_port": 1080 }},
                    {{ "tag": "g_proxy", "type": "selector", "outbounds": ["proxy_a"] }}
                ],
                "route": {{
                    "rule_set": [
                        {{ "tag": "ai-bin", "type": "local", "format": "binary", "path": "{}" }}
                    ],
                    "rules": [
                        {{ "process_name": ["curl"], "outbound": "block" }},
                        {{ "rule_set": "ai-bin", "outbound": "g_proxy" }},
                        {{ "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" }}
                    ],
                    "final": "direct"
                }}
            }}"#,
            srs_path.display().to_string().replace('\\', "\\\\")
        );
        let cfg = Config::from_json_str(&json).expect("parse json");
        let router = UserspaceRouter::from_config(&cfg, None, None).expect("build router");
        let src: SocketAddr = "127.0.0.1:50000".parse().unwrap();

        assert!(matches!(
            router.decide(Some("example.com"), None, 443, src, "tcp", Some("curl.exe")),
            RouteDecision::Block
        ));
        assert!(matches!(
            router.decide(Some("api.anthropic.com"), None, 443, src, "tcp", None),
            RouteDecision::Node(n) if n.node.name == "proxy_a"
        ));
        assert!(matches!(
            router.decide(
                None,
                Some("10.1.2.3".parse().unwrap()),
                80,
                src,
                "tcp",
                None
            ),
            RouteDecision::Direct
        ));

        // Clash Direct mode overrides non-must proxy rules.
        *router.mode_state().write() = ModeState::new("Direct", "g_proxy");
        assert!(matches!(
            router.decide(Some("api.anthropic.com"), None, 443, src, "tcp", None),
            RouteDecision::Direct
        ));
    }

    #[test]
    fn reload_atomically_updates_rules_and_wires_dns_resolver() {
        let cfg1 = Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [{ "tag": "cf", "type": "udp", "server": "1.1.1.1" }]
                },
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": {
                    "rules": [{ "domain": ["blocked.example"], "outbound": "block" }],
                    "final": "direct"
                }
            }"#,
        )
        .expect("cfg1");
        let router = UserspaceRouter::from_config(&cfg1, None, None).expect("router");
        let src: SocketAddr = "127.0.0.1:50000".parse().unwrap();
        assert!(matches!(
            router.decide(Some("blocked.example"), None, 443, src, "tcp", None),
            RouteDecision::Block
        ));

        let cfg2 = Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": {
                    "rules": [{ "domain": ["other.example"], "outbound": "block" }],
                    "final": "direct"
                }
            }"#,
        )
        .expect("cfg2");
        router.reload(&cfg2).expect("reload");
        assert!(matches!(
            router.decide(Some("blocked.example"), None, 443, src, "tcp", None),
            RouteDecision::Direct
        ));
        assert!(matches!(
            router.decide(Some("other.example"), None, 443, src, "tcp", None),
            RouteDecision::Block
        ));
    }

    #[test]
    fn a_reload_keeps_fetched_nodes_and_a_refresh_keeps_the_reload() {
        let config = |final_outbound: &str, sections: serde_json::Value| {
            let mut value = serde_json::json!({
                "providers": [{ "type": "remote", "tag": "sub", "url": "https://example.com/s" }],
                "outbounds": [
                    { "tag": "own", "type": "socks", "server": "192.0.2.1", "server_port": 1080 }
                ],
                "route": { "final": final_outbound }
            });
            value
                .as_object_mut()
                .unwrap()
                .extend(sections.as_object().unwrap().clone());
            Config::from_json_str(&value.to_string()).unwrap()
        };
        let started = config("own", serde_json::json!({}));
        let router = UserspaceRouter::from_config(&started, None, None).unwrap();
        let provider = config(
            "own",
            serde_json::json!({ "outbounds": [
                { "tag": "own", "type": "socks", "server": "192.0.2.2", "server_port": 1080 }
            ] }),
        );
        let mut fetched = provider.nodes().next().unwrap().clone();
        fetched.name = "fetched".into();
        let nodes = || HashMap::from([("sub".to_owned(), vec![fetched.clone()])]);
        assert_eq!(router.set_subscription_nodes(nodes()).unwrap(), 1);

        let reloaded = config("direct", serde_json::json!({}));
        router.reload(&reloaded).unwrap();
        assert!(router.nodes().contains_key("fetched"));
        router.set_subscription_nodes(nodes()).unwrap();
        assert_eq!(router.config().routing.default_outbound.as_str(), "direct");

        assert!(router.restart_sections(&reloaded).is_empty());
        let listener = serde_json::json!({
            "inbounds": [{ "type": "socks", "listen": "127.0.0.1", "listen_port": 1080 }]
        });
        assert_eq!(
            router.restart_sections(&config("own", listener)),
            ["inbounds"]
        );
    }

    fn local_src() -> SocketAddr {
        "127.0.0.1:50000".parse().unwrap()
    }

    fn json_router(config: serde_json::Value) -> anyhow::Result<UserspaceRouter> {
        let config = Config::from_json_str(&config.to_string()).unwrap();
        UserspaceRouter::from_config(&config, None, None)
    }

    #[tokio::test]
    async fn a_group_switch_ends_the_flows_of_interrupting_groups_only() {
        use tokio::io::AsyncReadExt;
        for interrupt in [true, false] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let target = TargetAddr::Ip(listener.local_addr().unwrap());
            let config = serde_json::json!({
                "outbounds": [
                    {
                        "tag": "inner", "type": "selector", "outbounds": ["direct", "block"],
                        "interrupt_exist_connections": interrupt
                    },
                    { "tag": "outer", "type": "selector", "outbounds": ["inner"] }
                ],
                "route": { "final": "outer" }
            });
            let router = json_router(config.clone()).unwrap();
            // The callback must survive a reload.
            router
                .reload(&Config::from_json_str(&config.to_string()).unwrap())
                .unwrap();
            router.connection_tracker().enable();
            let meta = InboundMeta {
                inbound_name: "tun".into(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: local_src(),
            };
            let mut stream = router.open_tcp(&meta, &target).await.unwrap();
            let session = router.open_udp(&meta, &target).await.unwrap();
            router
                .groups()
                .set_selector_choice("inner", "block", SelectorNetworks::Both)
                .unwrap();
            let read = tokio::time::timeout(Duration::from_millis(100), stream.read_u8()).await;
            assert_eq!(read.is_ok(), interrupt);
            let receive =
                tokio::time::timeout(Duration::from_millis(100), session.recv_packet(&mut [0; 8]))
                    .await;
            assert_eq!(receive.is_ok(), interrupt);
        }
    }

    #[tokio::test]
    async fn process_lookup_follows_the_loaded_rules() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let meta = InboundMeta {
            inbound_name: "tun".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: local_src(),
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("apps.json");
        let config = |rule: serde_json::Value, find_process: bool| {
            let set = serde_json::json!({ "version": 3, "rules": [rule] });
            std::fs::write(&path, set.to_string()).unwrap();
            let config = serde_json::json!({
                "route": {
                    "find_process": find_process,
                    "rule_set": [{
                        "tag": "apps", "type": "local", "format": "source",
                        "path": path.to_str().unwrap()
                    }],
                    "rules": [{ "rule_set": "apps", "outbound": "block" }]
                }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let domain = serde_json::json!({ "domain_suffix": ["ads.example"] });
        let process_path = serde_json::json!({ "process_path": ["/usr/bin/curl"] });
        let process_name = serde_json::json!({
            "type": "logical", "mode": "or",
            "rules": [{ "process_name": ["curl"] }, { "domain": ["ads.example"] }]
        });

        let lookups = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let seen = Arc::clone(&lookups);
        let lookup: ProcessLookupFn = Arc::new(move |_, is_udp| {
            seen.lock().push((is_udp, std::thread::current().id()));
            Some("curl.exe".to_owned())
        });
        let router =
            UserspaceRouter::from_config(&config(domain.clone(), false), None, Some(lookup))
                .unwrap();
        for (rule, find_process, looked_up, blocked) in [
            (domain.clone(), false, false, false),
            (process_path, false, false, false),
            (process_name, false, true, true),
            (domain, true, true, false),
        ] {
            let case = format!("{rule}, find_process {find_process}");
            router.reload(&config(rule, find_process)).unwrap();
            let errors = [
                router.open_tcp(&meta, &target).await.err(),
                router.open_udp(&meta, &target).await.err(),
            ];
            for error in errors {
                let kind = error.map(|error| error.kind());
                let expected = blocked.then_some(io::ErrorKind::PermissionDenied);
                assert_eq!(kind, expected, "{case}");
            }
            let calls = std::mem::take(&mut *lookups.lock());
            let networks: Vec<bool> = calls.iter().map(|(is_udp, _)| *is_udp).collect();
            let expected: &[bool] = if looked_up { &[false, true] } else { &[] };
            assert_eq!(networks, expected, "{case}");
            let worker = std::thread::current().id();
            assert!(calls.iter().all(|(_, thread)| *thread != worker), "{case}");
        }
    }

    #[test]
    fn a_selector_can_default_to_a_built_in_outbound() {
        let ip = Some("192.0.2.1".parse().unwrap());
        for (tag, kind) in [
            ("direct", "direct"),
            ("block", "block"),
            ("REJECT", "block"),
        ] {
            let router = json_router(serde_json::json!({
                "outbounds": [
                    { "tag": "a", "type": "socks", "server": "127.0.0.1", "server_port": 1080 },
                    { "tag": tag, "type": kind },
                    { "tag": "proxy", "type": "selector", "outbounds": ["a", tag], "default": tag }
                ],
                "route": { "final": "proxy" }
            }))
            .unwrap();
            for protocol in ["tcp", "udp"] {
                let decision = router.decide(None, ip, 443, local_src(), protocol, None);
                let expected = if kind == "block" {
                    matches!(decision, RouteDecision::Block)
                } else {
                    matches!(decision, RouteDecision::Direct)
                };
                assert!(expected, "{tag}, {protocol}: {decision:?}");
            }
            // A probe of a built-in would fail and take it out of the group.
            assert_eq!(router.alive_set().registered_nodes().len(), 1);
        }
    }

    #[test]
    fn rules_that_do_not_compile_are_refused_and_keep_the_active_state() {
        let config = |tag: &str, path: &str| {
            serde_json::json!({
                "outbounds": [
                    { "tag": tag, "type": "socks", "server": "127.0.0.1", "server_port": 1080 }
                ],
                "route": {
                    "rule_set": [{ "tag": "ads", "type": "local", "format": "source", "path": path }],
                    "rules": [{ "rule_set": "ads", "outbound": "block" }]
                }
            })
        };
        let dir = tempfile::tempdir().unwrap();
        let ads = dir.path().join("ads.json");
        std::fs::write(
            &ads,
            r#"{ "version": 3, "rules": [{ "domain_suffix": ["ads.example"] }] }"#,
        )
        .unwrap();
        let missing = dir.path().join("missing.json");
        let missing = missing.to_str().unwrap();

        assert!(json_router(config("new", missing)).is_err());

        let router = json_router(config("old", ads.to_str().unwrap())).unwrap();
        let broken = Config::from_json_str(&config("new", missing).to_string()).unwrap();
        assert!(router.reload(&broken).is_err());
        assert!(matches!(
            router.decide(Some("x.ads.example"), None, 443, local_src(), "tcp", None),
            RouteDecision::Block
        ));
        let probed: Vec<_> = router
            .alive_set()
            .registered_nodes()
            .into_values()
            .map(|node| node.name)
            .collect();
        assert_eq!(probed, ["old"]);
    }

    #[test]
    fn a_reload_refuses_names_nothing_defines() {
        const URL: &str = "https://sub.invalid/";
        let config = |last: &str, member: &str, provider: &str| {
            let mut config = serde_json::json!({
                "outbounds": [
                    { "tag": "node", "type": "socks", "server": "192.0.2.1", "server_port": 1080 },
                    { "tag": "group", "type": "selector", "outbounds": [member] }
                ],
                "route": { "final": last }
            });
            if !provider.is_empty() {
                config["providers"] = serde_json::json!([
                    { "type": "remote", "tag": "sub", "url": provider }
                ]);
            }
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let router = UserspaceRouter::from_config(&config("node", "node", ""), None, None);
        let router = router.unwrap();
        for (last, member) in [("typo", "node"), ("node", "typo")] {
            router.reload(&config(last, member, "")).unwrap_err();
            assert_eq!(router.config().routing.default_outbound.as_str(), "node");
        }
        let error = router.reload(&config("typo", "node", "")).unwrap_err();
        assert!(error.to_string().contains("route.final 'typo'"), "{error}");

        router.reload(&config("group", "node", "")).unwrap();
        // The subscription may define the name once it is fetched.
        router.reload(&config("fetched", "node", URL)).unwrap();
        let node = Node::from_share_link("socks5://192.0.2.2:1080#fetched").unwrap();
        router
            .set_subscription_nodes(HashMap::from([("sub".to_owned(), vec![node])]))
            .unwrap();
        router.reload(&config("fetched", "node", URL)).unwrap();
        router.reload(&config("typo", "node", URL)).unwrap_err();
        // A changed subscription has not delivered its nodes yet.
        router
            .reload(&config("new", "node", "https://other.invalid/"))
            .unwrap();
    }

    #[test]
    fn rules_match_a_declared_clash_mode_across_reloads() {
        let config = serde_json::json!({
            "experimental": { "clash_api": { "mode_list": ["Work"] } },
            "route": { "rules": [{ "clash_mode": ["Work"], "outbound": "block" }] }
        });
        let router = json_router(config.clone()).unwrap();
        let decide = || router.decide(None, None, 443, local_src(), "tcp", None);
        assert!(matches!(decide(), RouteDecision::Direct));
        assert!(router.set_mode("Work"));
        assert!(matches!(decide(), RouteDecision::Block));
        let mode = router.mode_state().read().mode_id;
        assert_ne!(mode, 0);
        assert_eq!(honk_adapter::published_mode_id(), mode, "DNS rules see it");
        assert!(!router.set_mode("Unknown"));
        assert_eq!(honk_adapter::published_mode_id(), mode);
        router
            .reload(&Config::from_json_str(&config.to_string()).unwrap())
            .unwrap();
        assert!(matches!(decide(), RouteDecision::Block));
    }

    #[test]
    fn an_undefined_outbound_is_blocked() {
        let router = json_router(serde_json::json!({
            "route": { "rules": [{ "port": [443], "outbound": "typo" }], "final": "typo" }
        }))
        .unwrap();
        for protocol in ["tcp", "udp"] {
            for port in [80, 443] {
                assert!(matches!(
                    router.decide(None, None, port, local_src(), protocol, None),
                    RouteDecision::Block
                ));
            }
        }
        // The OS may be looking up the subscription that defines it.
        assert!(matches!(
            router.decide(
                None,
                Some([192, 168, 1, 1].into()),
                53,
                local_src(),
                "udp",
                None
            ),
            RouteDecision::Direct
        ));
    }

    #[tokio::test]
    async fn os_dns_answers_only_for_default_or_as_is_dns() {
        let lookup = async |dns: serde_json::Value| {
            let router = json_router(serde_json::json!({ "dns": dns })).unwrap();
            let state = router.state();
            UserspaceRouter::resolve_domain_addrs(&state, "localhost", 80, local_src()).await
        };
        assert!(
            json_router(serde_json::json!({}))
                .unwrap()
                .state()
                .os_dns_fallback
        );
        let server = serde_json::json!([{ "tag": "d", "type": "udp", "server": "127.0.0.1" }]);

        // The OS would resolve `localhost`.
        let refused = lookup(serde_json::json!({
            "servers": server, "rules": [{ "domain": ["localhost"], "action": "reject" }]
        }))
        .await;
        assert!(refused.is_err(), "{refused:?}");

        // The rule holds before the hosts server is asked.
        let hosts = serde_json::json!([
            { "tag": "h", "type": "hosts", "predefined": { "localhost": "127.0.0.1" } }
        ]);
        let refused = lookup(serde_json::json!({
            "servers": hosts, "rules": [{ "domain": ["localhost"], "action": "reject" }]
        }))
        .await;
        assert!(refused.is_err(), "{refused:?}");
        assert!(
            lookup(serde_json::json!({ "servers": hosts }))
                .await
                .is_ok()
        );

        let refusing = Config::from_json_str(
            r#"{ "dns": { "rules": [{ "domain": ["localhost"], "action": "reject" }] } }"#,
        )
        .unwrap();
        let mut state = UserspaceState::build(
            &refusing,
            &Arc::new(AliveDialerSet::new()),
            &Arc::new(ProxyRegistry::default_resolver().unwrap()),
            &[],
        )
        .unwrap();
        state.os_dns_fallback = true;
        UserspaceRouter::resolve_domain_addrs(&state, "localhost", 80, local_src())
            .await
            .unwrap();

        let as_is = lookup(serde_json::json!({ "servers": server, "final": "as_is" }))
            .await
            .unwrap();
        assert!(
            as_is.iter().all(|addr| addr.ip().is_loopback()),
            "{as_is:?}"
        );
    }

    #[tokio::test]
    async fn intercepted_dns_is_answered_by_the_configured_servers() {
        let router = json_router(serde_json::json!({ "dns": {
            "servers": [{ "tag": "h", "type": "hosts", "predefined": { "site.example": "192.0.2.7" } }],
            "rules": [{ "source_ip_cidr": ["198.51.100.0/24"], "action": "reject" }]
        } }))
        .unwrap();
        assert!(router.supports_dns());
        let a_query = |name: &str| {
            let mut query = b"\0\0\x01\0\0\x01\0\0\0\0\0\0".to_vec();
            for label in name.split('.') {
                query.push(label.len() as u8);
                query.extend_from_slice(label.as_bytes());
            }
            query.extend_from_slice(&[0, 0, 1, 0, 1]);
            query
        };
        let query = a_query("site.example");
        for stream in [false, true] {
            let answer = router
                .handle_dns(&query, local_src(), stream)
                .await
                .unwrap();
            assert_eq!(answer[..2], query[..2]);
            assert!(answer.ends_with(&[192, 0, 2, 7]), "{answer:?}");
            let rejected = router
                .handle_dns(&query, "198.51.100.9:5000".parse().unwrap(), stream)
                .await;
            assert!(
                rejected.is_none_or(|answer| !answer.ends_with(&[192, 0, 2, 7])),
                "the DNS rules do not see the client's address"
            );
        }
        let query = a_query("localhost");
        let as_is = json_router(serde_json::json!({ "dns": {
            "servers": [{ "tag": "d", "type": "udp", "server": "127.0.0.1" }], "final": "as_is"
        } }))
        .unwrap()
        .handle_dns(&query, local_src(), false)
        .await
        .unwrap();
        assert!(as_is.ends_with(&[127, 0, 0, 1]), "{as_is:?}");
        assert!(
            router
                .handle_dns(b"junk", local_src(), false)
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn reverse_mapping_matches_an_address_by_the_name_asked_for() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let config = |enabled: bool| {
            serde_json::json!({
                "dns": {
                    "servers": [{ "tag": "h", "type": "hosts",
                        "predefined": { "site.example": "127.0.0.1" } }],
                    "reverse_mapping": enabled
                },
                "route": {
                    "rules": [{ "domain": "site.example", "outbound": "block" }],
                    "final": "direct"
                }
            })
        };
        let query = honk_dns::forwarder::build_dns_query("site.example", 1);
        for enabled in [true, false] {
            let router = json_router(config(enabled)).unwrap();
            let opens = async || {
                (
                    router.open_tcp(&tun_meta(), &target).await.is_ok(),
                    router.open_udp(&tun_meta(), &target).await.is_ok(),
                )
            };
            assert_eq!(opens().await, (true, true));
            router.handle_dns(&query, local_src(), false).await.unwrap();
            assert_eq!(opens().await, (!enabled, !enabled));
            if enabled {
                let off = Config::from_json_str(&config(false).to_string()).unwrap();
                router.reload(&off).unwrap();
                assert_eq!(opens().await, (true, true));
                router
                    .reload(&Config::from_json_str(&config(true).to_string()).unwrap())
                    .unwrap();
                router.handle_dns(&query, local_src(), false).await.unwrap();
                assert_eq!(opens().await, (false, false));
                router.clear_dns_names();
                assert_eq!(opens().await, (true, true));
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn dns_uses_rule_sets_and_crosses_its_detour() {
        use crate::test_support::routed_udp::{Peer, front};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let dns = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dns_addr = dns.local_addr().unwrap();
        let _dns = Peer::start(dns, |mut stream, _| async move {
            while let Ok(len) = stream.read_u16().await {
                let mut reply = vec![0; len.into()];
                stream.read_exact(&mut reply).await.unwrap();
                let (_, qtype) = honk_dns::forwarder::parse_dns_question(&reply).unwrap();
                reply[2..4].copy_from_slice(&[0x81, 0x80]);
                if qtype == 1 {
                    reply[6..8].copy_from_slice(&1_u16.to_be_bytes());
                    let mut name_end = 12;
                    assert!(honk_dns::wire::skip_dns_name(&reply, &mut name_end));
                    reply.truncate(name_end + 4);
                    reply[10..12].copy_from_slice(&[0, 0]);
                    reply.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
                    reply.extend_from_slice(&[192, 0, 2, 1]);
                }
                stream.write_u16(reply.len() as u16).await.unwrap();
                stream.write_all(&reply).await.unwrap();
            }
        });
        let entry = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let entry_addr = entry.local_addr().unwrap();
        let entry = Peer::start(entry, move |stream, _| front(stream, dns_addr, false));

        for detour in ["front", "proxy"] {
            let crossed = entry.count();
            let router = json_router(serde_json::json!({
                "dns": {
                    "servers": [{
                        "tag": "remote", "type": "tcp", "server": dns_addr.ip(),
                        "server_port": dns_addr.port(), "detour": detour
                    }],
                    "rules": [{ "rule_set": ["ads"], "action": "reject" }]
                },
                "outbounds": [
                    { "tag": "front", "type": "socks", "server": entry_addr.ip(), "server_port": entry_addr.port() },
                    { "tag": "proxy", "type": "selector", "outbounds": ["front"] }
                ],
                "route": {
                    "rule_set": [{ "tag": "ads", "type": "inline", "rules": [{ "domain_suffix": ["ads.example"] }] }]
                }
            }))
            .unwrap();
            let state = router.state();
            let lookup =
                |host| UserspaceRouter::resolve_domain_addrs(&state, host, 443, local_src());
            let addrs = tokio::time::timeout(Duration::from_secs(5), lookup("site.example"))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(addrs, ["192.0.2.1:443".parse().unwrap()]);
            assert!(entry.count() > crossed, "{detour} was not used");
            assert!(lookup("x.ads.example").await.is_err());
        }
    }

    fn sniffing_router(rules: serde_json::Value, last: &str) -> UserspaceRouter {
        json_router(serde_json::json!({ "route": { "rules": rules, "final": last } })).unwrap()
    }

    fn tun_meta() -> InboundMeta {
        InboundMeta {
            inbound_name: "tun-in".to_owned(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: local_src(),
        }
    }

    /// Opens one TCP flow that starts with `data`; `None` when a rule blocks it.
    async fn sniffed_tcp(
        router: &UserspaceRouter,
        listener: &tokio::net::TcpListener,
        data: &[u8],
    ) -> Option<Vec<u8>> {
        use tokio::io::AsyncWriteExt;
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let (mut client, mut server) = tokio::io::duplex(4096);
        client.write_all(data).await.unwrap();
        match router
            .open_tcp_with_sniff(&tun_meta(), &target, &mut server)
            .await
        {
            Ok((_, buffered)) => Some(buffered),
            Err(error) => {
                assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
                None
            }
        }
    }

    #[tokio::test]
    async fn tcp_is_routed_by_what_its_first_bytes_show() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let plain = tls_hello("www.example.com", &[]);
        let ech = tls_hello("www.example.com", ECH);
        for (rule, data, blocked) in [
            (serde_json::json!({ "protocol": "tls" }), &plain, true),
            (
                serde_json::json!({ "protocol": "tls", "invert": true }),
                &plain,
                false,
            ),
            (
                serde_json::json!({ "domain_suffix": ["example.com"] }),
                &plain,
                true,
            ),
            (serde_json::json!({ "domain_is_ech": true }), &plain, false),
            (serde_json::json!({ "domain_is_ech": true }), &ech, true),
        ] {
            let mut full = rule.clone();
            full["outbound"] = "block".into();
            let router = sniffing_router(serde_json::json!([full]), "direct");
            let expected = (!blocked).then(|| data.clone());
            assert_eq!(
                sniffed_tcp(&router, &listener, data).await,
                expected,
                "{rule}"
            );
        }
    }

    #[tokio::test]
    async fn a_flow_whose_rule_needs_no_sniffing_is_not_read() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let router = sniffing_router(
            serde_json::json!([
                { "ip_cidr": ["127.0.0.0/8"], "outbound": "direct" },
                { "protocol": "tls", "outbound": "block" }
            ]),
            "block",
        );
        let hello = tls_hello("www.example.com", &[]);
        let opened = sniffed_tcp(&router, &listener, &hello).await;
        assert_eq!(opened, Some(Vec::new()));
    }

    #[tokio::test]
    async fn protocols_a_sniff_rule_does_not_ask_for_do_not_turn_sniffing_off() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let router = sniffing_router(
            serde_json::json!([
                { "action": "sniff", "sniffer": "tls" },
                { "protocol": "tls", "outbound": "block" }
            ]),
            "direct",
        );
        for _ in 0..4 {
            let opened = sniffed_tcp(&router, &listener, b"SSH-2.0-client\r\n").await;
            assert!(opened.is_some());
        }
        let hello = tls_hello("www.example.com", &[]);
        assert_eq!(sniffed_tcp(&router, &listener, &hello).await, None);
    }

    #[tokio::test]
    async fn udp_is_routed_by_what_its_first_packets_show() {
        let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let target = TargetAddr::Ip(peer.local_addr().unwrap());
        let mut stun = vec![0; 20];
        stun[1] = 1;
        stun[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
        let plain = quic_hello("www.example.com", &[]).to_vec();
        let ech = quic_hello("www.example.com", ECH).to_vec();
        for (rule, packets, blocked) in [
            (serde_json::json!({ "protocol": "stun" }), vec![stun], true),
            (
                serde_json::json!({ "domain_suffix": ["example.com"] }),
                plain.clone(),
                true,
            ),
            // The rest of the ClientHello never comes: the flow goes on without a name.
            (
                serde_json::json!({ "domain_suffix": ["example.com"] }),
                plain[..1].to_vec(),
                false,
            ),
            (serde_json::json!({ "domain_is_ech": true }), plain, false),
            (serde_json::json!({ "domain_is_ech": true }), ech, true),
        ] {
            let mut full = rule.clone();
            full["outbound"] = "block".into();
            let router = sniffing_router(serde_json::json!([full]), "direct");
            let (sender, mut more) = tokio::sync::mpsc::channel(4);
            let mut held = vec![packets[0].clone()];
            for packet in &packets[1..] {
                sender.send(packet.clone()).await.unwrap();
            }
            let opened = router
                .open_udp_with_sniff(&tun_meta(), &target, &mut held, Some(&mut more))
                .await;
            assert_eq!(opened.is_err(), blocked, "{rule}");
            assert_eq!(held, packets, "{rule}");
        }
    }

    crate::proxy_sniff_tests::proxy_sniff_tests!(|config: Config| {
        Arc::new(UserspaceRouter::from_config(&config, None, None).unwrap())
            as Arc<dyn InboundRouter>
    });
}
