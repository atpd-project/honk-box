//! Whether the DNS server that a `domain_resolver` names can be asked at all.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;

use super::Config;
use crate::dns::{DnsUpstream, lookup_chain};
use crate::node::{Group, Node};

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
