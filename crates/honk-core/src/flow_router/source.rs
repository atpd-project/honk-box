//! Coherent per-generation snapshot contract and lookups for [`super::FlowRouter`].

use super::dns::FlowDns;
use honk_config::{config::*, dns::DnsServer, node::*, types::NodeProtocol};
use honk_endpoint::Endpoint;
use honk_group::{alive::*, group::*};
use honk_router::RouteAction;
use std::{net::IpAddr, net::SocketAddr, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GenerationStamp {
    pub(crate) policy_fingerprint: [u8; 32],
    pub(crate) mode_id: u8,
}

pub(crate) struct FlowSnapshot {
    pub(crate) stamp: GenerationStamp,
    pub(crate) generation: u64,
    pub(crate) config: Arc<honk_config::Config>,
    pub(crate) router: honk_router::Router,
    pub(crate) groups: Arc<GroupManager>,
    pub(crate) runtimes: Arc<honk_outbound::runtime::OutboundRuntimeRegistry>,
    pub(crate) endpoints: Option<Arc<honk_endpoint::EndpointManager>>,
    pub(crate) bridges: Arc<crate::bridged::Bridges>,
    pub(crate) dns: FlowDns,
    pub(crate) mode: crate::mode::ModeState,
    #[cfg(feature = "native_api")]
    pub(crate) native: Option<Arc<crate::observe::Observation>>,
    #[cfg(feature = "native_api")]
    pub(crate) native_catalog: Option<Arc<crate::observe::catalog::CatalogIdentity>>,
    pub(crate) os_resolver: Option<IpAddr>,
    pub(crate) outbound_override: Option<String>,
    pub(crate) needs_process_lookup: bool,
    pub(crate) connect_timeout: Duration,
}

#[async_trait::async_trait]
pub(crate) trait FlowStateSource: Send + Sync + 'static {
    async fn snapshot(&self) -> FlowSnapshot;
    fn bridges_hint(&self) -> Option<Arc<[honk_inbound::BridgeVia]>>;
}

pub(crate) enum ResolvedOutbound {
    Direct,
    Block,
    Node(Box<OwnedTarget>),
    Endpoint(Arc<dyn Endpoint>),
}

pub(crate) enum OverrideSelection {
    Name(String),
    #[cfg(feature = "native_api")]
    Node(uuid::Uuid),
}

pub(crate) fn ip_version(ip: IpAddr) -> IpVersion {
    if ip.is_ipv6() {
        IpVersion::V6
    } else {
        IpVersion::V4
    }
}

pub(crate) fn blocked() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "blocked by routing rule",
    )
}

pub(crate) fn empty_dns() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::AddrNotAvailable, "DNS lookup empty")
}

pub(crate) fn terminal_node<'a>(t: &'a OwnedTarget, snap: &'a FlowSnapshot) -> &'a Node {
    let id = t
        .route()
        .map(|r| r.exit())
        .or_else(|| t.node.resolved_chain_hops()?.last().copied());
    if let Some(rt) = id.and_then(|i| snap.runtimes.get_ref(&i)) {
        return rt.node.as_ref();
    }
    let hop = t.node.chain_hops().and_then(<[_]>::last);
    hop.and_then(|n| snap.groups.node_by_name(n))
        .unwrap_or(&t.node)
}

pub(crate) fn needs_pre_resolve(n: &Node, udp: bool) -> bool {
    use NodeProtocol as P;
    match (n.protocol(), &n.outbound) {
        (P::Direct | P::Bridge | P::Tailscale | P::WireGuard | P::Masque, _) => true,
        (P::Socks5, OutboundConfig::Socks5(c)) => c.version == SocksVersion::V4,
        (P::TrustTunnel, _) => udp,
        (P::VLess, OutboundConfig::Vless(c)) => {
            udp && c.udp_encoding == VlessUdpEncoding::PacketAddr
        }
        (P::VMess, OutboundConfig::Vmess(c)) => {
            udp && c
                .packet_encoding
                .as_deref()
                .is_some_and(|e| e.eq_ignore_ascii_case("packetaddr"))
        }
        _ => false,
    }
}

fn own(
    s: &FlowSnapshot,
    node: &Node,
    route: Option<Box<honk_config::route::Route>>,
) -> ResolvedOutbound {
    match node.id {
        DIRECT_NODE_ID if route.is_none() => ResolvedOutbound::Direct,
        BLOCK_NODE_ID => ResolvedOutbound::Block,
        _ => ResolvedOutbound::Node(Box::new(s.groups.own_target(Target { node, route }))),
    }
}

impl FlowSnapshot {
    fn known_resolver(&self, ip: IpAddr) -> bool {
        let ip = ip.to_canonical();
        if honk_config::experimental::is_non_public_ip(ip) || self.os_resolver == Some(ip) {
            return true;
        }
        if honk_transport::bootstrap::global_server().is_some_and(|s| s.ip().to_canonical() == ip) {
            return true;
        }
        if self.config.dns.servers.iter().any(|s| matches!(s, DnsServer::Udp(p) | DnsServer::Tcp(p) if p.server.parse().ok() == Some(ip))) { return true; }
        ["/run/systemd/resolve/resolv.conf", "/etc/resolv.conf"]
            .iter()
            .filter_map(|p| std::fs::read_to_string(p).ok())
            .any(|t| honk_transport::system_dns::parse_nameservers(&t).contains(&ip))
    }

    pub(crate) fn mode_override(&self, act: &RouteAction, hit: bool) -> OverrideSelection {
        use OverrideSelection as S;
        let base = self
            .outbound_override
            .as_deref()
            .filter(|_| !hit)
            .unwrap_or(&act.outbound);
        if act.must || base == "block" {
            return S::Name(base.into());
        }
        #[cfg(feature = "native_api")]
        if self.mode.is_native() {
            use crate::mode::ModeOverride as M;
            let Some(cat) = &self.native_catalog else {
                return S::Name("block".into());
            };
            return match self
                .mode
                .native_override(base, act.must, &self.config, &cat.groups)
            {
                M::Unchanged => S::Name(base.into()),
                M::Direct => S::Name("direct".into()),
                M::Block => S::Name("block".into()),
                M::Group(n) => S::Name(n),
                M::Node(id) => S::Node(id),
            };
        }
        let s = self.mode.global_selection();
        let builtin = s.eq_ignore_ascii_case("direct") || s.eq_ignore_ascii_case("block");
        let ep = self.endpoints.as_ref().is_some_and(|m| m.get(s).is_some());
        let ok = !s.is_empty()
            && (builtin
                || ep
                || self.config.nodes().any(|n| n.name == s)
                || self.groups.get_group_policy(s).is_some());
        S::Name(self.mode.override_outbound(base, act.must, ok))
    }

    pub(crate) fn allows_bridge(&self, sel: &OverrideSelection) -> bool {
        match sel {
            OverrideSelection::Name(n) => self.bridges.may_take(n),
            #[cfg(feature = "native_api")]
            OverrideSelection::Node(id) => self
                .groups
                .node(id)
                .or_else(|| self.config.nodes().find(|n| n.id == *id))
                .is_some_and(|n| self.bridges.may_take(&n.name)),
        }
    }

    pub(crate) fn resolve_outbound(
        &self,
        sel: OverrideSelection,
        dom: Option<&str>,
        host: &str,
        ip: Option<IpAddr>,
        port: u16,
        proto: &str,
    ) -> (ResolvedOutbound, Vec<String>) {
        use ResolvedOutbound as O;
        #[cfg_attr(
            not(feature = "native_api"),
            allow(clippy::infallible_destructuring_match)
        )]
        let name = match sel {
            OverrideSelection::Name(n) => n,
            #[cfg(feature = "native_api")]
            OverrideSelection::Node(id) => {
                return (
                    self.groups
                        .node(&id)
                        .or_else(|| self.config.nodes().find(|n| n.id == id))
                        .map_or(O::Block, |n| own(self, n, None)),
                    Vec::new(),
                );
            }
        };
        let t = name.trim();
        if t.eq_ignore_ascii_case("direct") || t.eq_ignore_ascii_case("must_direct") {
            return (O::Direct, Vec::new());
        }
        if t.eq_ignore_ascii_case("block") {
            return (O::Block, Vec::new());
        }
        if let Some(n) = self.groups.node_by_name(t) {
            return (O::Node(Box::new(OwnedTarget::node(n.clone()))), Vec::new());
        }
        if let Some(ep) = self.endpoints.as_ref().and_then(|m| m.get(t)) {
            return (O::Endpoint(ep), Vec::new());
        }
        let probe = if proto.eq_ignore_ascii_case("udp") {
            ProbeDomain::DataUdp
        } else {
            ProbeDomain::Tcp
        };
        let fam = ip.map(ip_version);
        let sa = SocketAddr::new(ip.unwrap_or([0, 0, 0, 0].into()), port);
        let tgt = if dom.is_some() {
            ScoreTarget::domain(host, port)
        } else {
            sa.into()
        };
        let ctx = ScoreSelectionContext {
            network: SelectionNetwork::from_probe_domain(probe),
            probe_domain: probe,
            target_family: fam,
            health_family: fam.unwrap_or(IpVersion::V4),
            target: Some(tgt),
        };
        let entry = self.groups.get_group_policy(t).and_then(|_| {
            self.groups
                .dial_plan_for_target(t, &ctx, None)
                .0
                .entries
                .into_iter()
                .next()
        });
        let Some(e) = entry else {
            let out = if port == 53 && ip.is_some_and(|i| self.known_resolver(i)) {
                O::Direct
            } else {
                O::Block
            };
            return (out, Vec::new());
        };
        let mut out = own(self, e.node, e.route);
        if let O::Node(ref mut n) = out {
            n.collapse = e.collapse;
        }
        (out, e.selection_chain)
    }
}
