//! Whether the DNS server that a `domain_resolver` names can be asked at all.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};

use super::Config;
use crate::dns::{DnsUpstream, lookup_chain};
use crate::node::{Group, Node};
use crate::types::DnsProtocol;

/// Error resolving `route.default_domain_resolver` to a direct numeric UDP/TCP endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DefaultDomainResolverError {
    #[error("route.default_domain_resolver must not be empty")]
    Empty,
    #[error(
        "route.default_domain_resolver literal must be a valid [udp://|tcp://]IP:port endpoint"
    )]
    MalformedLiteral,
    #[error("route.default_domain_resolver references an undeclared dns server tag")]
    UnknownTag,
    #[error(
        "route.default_domain_resolver references a dns server with an unsupported bootstrap protocol (expected plain udp or tcp)"
    )]
    UnsupportedServerProtocol,
    #[error(
        "route.default_domain_resolver references a dns server without a numeric IP endpoint; hostname endpoints cannot bootstrap themselves"
    )]
    NonNumericServerEndpoint,
}

impl DefaultDomainResolverError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownTag => "unknown-default-domain-resolver",
            Self::Empty
            | Self::MalformedLiteral
            | Self::UnsupportedServerProtocol
            | Self::NonNumericServerEndpoint => "invalid-default-domain-resolver",
        }
    }

    pub const fn message(self) -> &'static str {
        match self {
            Self::Empty => "route.default_domain_resolver must not be empty",
            Self::MalformedLiteral => {
                "route.default_domain_resolver literal must be a valid [udp://|tcp://]IP:port endpoint"
            }
            Self::UnknownTag => {
                "route.default_domain_resolver references an undeclared dns server tag"
            }
            Self::UnsupportedServerProtocol => {
                "route.default_domain_resolver references a dns server with an unsupported bootstrap protocol (expected plain udp or tcp)"
            }
            Self::NonNumericServerEndpoint => {
                "route.default_domain_resolver references a dns server without a numeric IP endpoint; hostname endpoints cannot bootstrap themselves"
            }
        }
    }
}

impl Config {
    /// Resolves `route.default_domain_resolver` to a direct numeric `[udp://|tcp://]IP:port`
    /// endpoint.
    ///
    /// Accepts either a literal numeric endpoint (`IP:port`, `[IPv6]:port`, `udp://IP:port`,
    /// `tcp://IP:port`) or a tag referencing a declared plain `udp`/`tcp` server in
    /// `dns.servers[]` with a numeric IP endpoint. Fails closed on empty values, unknown tags,
    /// malformed literals, unsupported protocols, and hostname endpoints.
    pub fn resolve_default_domain_resolver(
        &self,
    ) -> Result<Option<String>, DefaultDomainResolverError> {
        let Some(resolver) = self.routing.default_domain_resolver.as_ref() else {
            return Ok(None);
        };
        let raw = resolver.server().trim();
        if raw.is_empty() {
            return Err(DefaultDomainResolverError::Empty);
        }
        if let Some((scheme, rest)) = raw.split_once("://") {
            let prefix = if scheme.eq_ignore_ascii_case("udp") {
                "udp"
            } else if scheme.eq_ignore_ascii_case("tcp") {
                "tcp"
            } else {
                return Err(DefaultDomainResolverError::MalformedLiteral);
            };
            let addr = rest
                .parse::<SocketAddr>()
                .map_err(|_| DefaultDomainResolverError::MalformedLiteral)?;
            return Ok(Some(format!("{prefix}://{addr}")));
        }
        if let Ok(addr) = raw.parse::<SocketAddr>() {
            return Ok(Some(addr.to_string()));
        }
        if let Some(upstream) = self
            .dns
            .upstreams()
            .into_iter()
            .rfind(|upstream| upstream.name == raw)
        {
            let prefix = match upstream.protocol {
                DnsProtocol::Udp => "udp",
                DnsProtocol::Tcp => "tcp",
                _ => return Err(DefaultDomainResolverError::UnsupportedServerProtocol),
            };
            let addr = upstream
                .address
                .trim()
                .parse::<SocketAddr>()
                .map_err(|_| DefaultDomainResolverError::NonNumericServerEndpoint)?;
            return Ok(Some(format!("{prefix}://{addr}")));
        }
        if raw.parse::<IpAddr>().is_ok()
            || raw.contains(':')
            || raw.contains('[')
            || raw.contains(']')
            || raw.contains('/')
        {
            return Err(DefaultDomainResolverError::MalformedLiteral);
        }
        Err(DefaultDomainResolverError::UnknownTag)
    }
}

/// Finds the servers that can be asked before any proxy is up, then those behind proxies that
/// need no more than these, and so on. What is left waits for its own answer.
pub(super) struct Resolvers<'a> {
    config: &'a Config,
    upstreams: Vec<DnsUpstream>,
    known: HashSet<&'a str>,
    /// The server that looks up a node host, for every node with that host.
    claims: HashMap<String, &'a str>,
    /// Nodes and groups that can be reached.
    usable: HashSet<&'a str>,
}

impl<'a> Resolvers<'a> {
    pub(super) fn of(config: &'a Config) -> Self {
        let nodes = || config.nodes().map(|node| node.name.as_str());
        let groups = || config.groups().map(|group| group.name.as_str());
        let mut claims = HashMap::new();
        for node in config.nodes() {
            if let Some(resolver) = node.dialer.domain_resolver() {
                for host in named_hosts(node) {
                    claims.entry(host).or_insert(resolver.server().trim());
                }
            }
        }
        let mut resolvers = Resolvers {
            config,
            upstreams: config.dns.upstreams(),
            known: nodes().chain(groups()).collect(),
            claims,
            usable: HashSet::new(),
        };
        loop {
            let servers: HashSet<&str> = resolvers
                .claims
                .values()
                .copied()
                .filter(|server| resolvers.reaches(server))
                .collect();
            let nodes = config
                .nodes()
                .filter(|node| resolvers.dials(node, &servers))
                .map(|node| node.name.as_str());
            let groups = config
                .groups()
                .filter(|group| resolvers.enters(group))
                .map(|group| group.name.as_str());
            let usable: HashSet<&str> = nodes.chain(groups).collect();
            if usable.len() == resolvers.usable.len() {
                return resolvers;
            }
            resolvers.usable = usable;
        }
    }

    /// Whether the server `tag` can be asked, and so can those that look up its name.
    fn reaches(&self, tag: &str) -> bool {
        lookup_chain(&self.upstreams, tag).all(|upstream| {
            let detour = upstream.outbound.as_deref().unwrap_or("direct");
            self.is_usable(detour)
        })
    }

    /// Names that are not configured are reported elsewhere.
    fn is_usable(&self, name: &str) -> bool {
        !self.known.contains(name) || self.usable.contains(name)
    }

    /// Whether `node` can be dialed while only `servers` answer. The outbound in front of it
    /// looks its name up.
    fn dials(&self, node: &Node, servers: &HashSet<&str>) -> bool {
        let front = node.dialer.detour.as_ref();
        if let Some(front) = front.or_else(|| node.chain_hops()?.first()) {
            return self.is_usable(front);
        }
        named_hosts(node)
            .filter_map(|host| self.claims.get(&host))
            .all(|server| servers.contains(server))
    }

    fn enters(&self, group: &Group) -> bool {
        // Members that come from a provider or a filter are not known yet.
        (group.outbounds.is_empty() && group.groups.is_empty())
            || group.filter.is_some()
            || group.exclude_filter.is_some()
            || group.use_all_providers
            || !group.providers.is_empty()
            || group
                .outbounds
                .iter()
                .chain(&group.groups)
                .chain(&group.final_outbound)
                .any(|member| self.is_usable(member))
    }

    /// Why a dialer with `detour` cannot name `tag`. With one the server is never asked.
    pub(super) fn refusal(&self, tag: &str, detour: Option<&str>) -> Option<&'static str> {
        if self.config.dns.node_resolver(tag).is_none() {
            Some("domain_resolver must name a dns server that can look names up")
        } else if detour.is_none() && !self.reaches(tag) {
            Some("domain_resolver names a dns server behind outbounds that need its answer first")
        } else {
            None
        }
    }
}

/// The names looked up to dial `node`, as in `honk_dns::node_host`.
fn named_hosts(node: &Node) -> impl Iterator<Item = String> {
    let download = node.xhttp_download().map(|peer| peer.address.as_str());
    std::iter::once(node.host())
        .chain(download)
        .map(|host| host.trim_end_matches('.').to_ascii_lowercase())
        .filter(|host| !host.is_empty() && host.parse::<IpAddr>().is_err())
}
