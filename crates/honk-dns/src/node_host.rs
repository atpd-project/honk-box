//! Node server hosts claimed by DNS hosts aliases, a node's `domain_resolver`
//! or `subtag()` request rules.

use std::collections::HashMap;
use std::io;
use std::net::IpAddr;
use std::sync::Arc;

use honk_config::config::Config;
use honk_config::dns::{DnsCond, DnsConfig, DnsStrategy, DnsUpstream};
use honk_config::node::Node;
use honk_config::routing::DomainResolverConfig;

use super::DnsService;

/// Lowercase node server host to the tags of every subscription serving it.
pub type NodeHosts = HashMap<String, Vec<String>>;

/// The node hosts `config`'s `subtag()` rules may claim; empty without one.
pub fn index(config: &Config) -> NodeHosts {
    let mut hosts = NodeHosts::new();
    if !config.dns.routing.request.rules.iter().any(|rule| {
        rule.conditions
            .iter()
            .any(|condition| matches!(condition, DnsCond::Subtag { .. }))
    }) {
        return hosts;
    }
    for node in config.nodes() {
        let tags: Vec<&String> = config
            .subscriptions
            .iter()
            .filter(|subscription| Some(subscription.id) == node.subscription_id)
            .map(|subscription| &subscription.name)
            .collect();
        if tags.is_empty() {
            continue;
        }
        for host in named_hosts(node) {
            let entry = hosts.entry(host).or_default();
            for tag in &tags {
                if !entry.contains(tag) {
                    entry.push((*tag).clone());
                }
            }
        }
    }
    hosts
}

fn named_hosts(node: &Node) -> impl Iterator<Item = String> {
    let download = node.xhttp_download().map(|peer| peer.address.as_str());
    std::iter::once(node.host())
        .chain(download)
        .filter_map(host_name)
}

/// `host` as it is looked up; `None` for an address.
fn host_name(host: &str) -> Option<String> {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    (!host.is_empty() && host.parse::<IpAddr>().is_err()).then_some(host)
}

/// The DNS server a claimed node host is looked up through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeHostUpstream {
    pub upstream: String,
    /// `None` keeps `dns.strategy`.
    pub strategy: Option<DnsStrategy>,
}

/// The `domain_resolver` of each node and of the time server, with the names it is for.
fn declared(config: &Config) -> impl Iterator<Item = (&str, &DomainResolverConfig, Vec<String>)> {
    let nodes = config.nodes().filter_map(|node| {
        let resolver = node.dialer.domain_resolver()?;
        Some((node.name.as_str(), resolver, named_hosts(node).collect()))
    });
    let ntp = config.ntp.iter().filter_map(|ntp| {
        let resolver = ntp.domain_resolver.as_ref()?;
        (!resolver.server().trim().is_empty()).then(|| {
            (
                "ntp",
                resolver,
                host_name(ntp.target().0).into_iter().collect(),
            )
        })
    });
    nodes.chain(ntp)
}

/// The node hosts of `config` that have a `domain_resolver`.
pub fn resolvers(config: &Config) -> HashMap<String, NodeHostUpstream> {
    let mut hosts = HashMap::new();
    for (name, resolver, names) in declared(config) {
        let claim = NodeHostUpstream {
            // A server that cannot be used has no direct copy, so its lookups fail.
            upstream: config.dns.node_resolver(resolver.server()).map_or_else(
                || DnsConfig::direct_name(resolver.server()),
                |upstream| upstream.name,
            ),
            strategy: resolver.strategy(),
        };
        for host in names {
            let used = hosts.entry(host).or_insert_with(|| claim.clone());
            if *used != claim {
                tracing::warn!(
                    node = %name,
                    used = %used.upstream,
                    "nodes with the same server name have different domain_resolver values; the first one applies"
                );
            }
        }
    }
    hosts
}

/// The servers of `config` and the direct copies that look up the names of
/// nodes and of other servers.
pub fn upstreams(config: &Config) -> Vec<DnsUpstream> {
    let mut upstreams = config.dns.upstreams();
    let of_servers = upstreams
        .iter()
        .filter_map(|upstream| upstream.domain_resolver.as_ref());
    let tags: std::collections::BTreeSet<&str> = declared(config)
        .map(|(_, resolver, _)| resolver)
        .chain(of_servers)
        .map(|resolver| resolver.server().trim())
        .collect();
    let copies: Vec<_> = tags
        .into_iter()
        .filter_map(|tag| config.dns.direct_resolver(tag))
        .filter(|copy| !upstreams.iter().any(|upstream| upstream.name == copy.name))
        .collect();
    upstreams.extend(copies);
    upstreams
}

tokio::task_local! {
    /// The node hosts whose lookup the current task is part of.
    static ASKING: Vec<String>;
}

struct NodeHostRouting(DnsService);

/// The process-wide hook. Hosts the current generation does not claim are
/// declined synchronously, so bootstrap keeps them without a boxed lookup; a claimed lookup
/// is decided again by the generation it leases, and a host a reload stopped
/// claiming in between still resolves through bootstrap.
pub fn resolver(service: &DnsService) -> Arc<dyn honk_transport::bootstrap::NodeHostResolver> {
    Arc::new(NodeHostRouting(service.clone()))
}

impl honk_transport::bootstrap::NodeHostResolver for NodeHostRouting {
    fn lookup(&self, host: &str) -> Option<honk_transport::bootstrap::NodeHostLookup> {
        if !self.0.claims_node_host(host) {
            return None;
        }
        let service = self.0.clone();
        let host = host.to_owned();
        let mut asking = ASKING.try_with(Clone::clone).unwrap_or_default();
        if asking.contains(&host) {
            return Some(Box::pin(async move {
                Err(io::Error::other(format!(
                    "the DNS server for {host} is reached through a node that needs its answer first"
                )))
            }));
        }
        asking.push(host.clone());
        Some(Box::pin(async move {
            match ASKING.scope(asking, service.resolve_node_host(&host)).await {
                Ok(Some(addresses)) => Ok(addresses),
                Ok(None) => {
                    honk_transport::bootstrap::resolve_with(
                        honk_transport::bootstrap::global(),
                        &host,
                    )
                    .await
                }
                Err(error) => {
                    crate::logging::warn_throttled!(
                        host = %host,
                        error = %format_args!("{error:#}"),
                        "node host lookup through its DNS hosts alias, domain_resolver or subtag() rule failed"
                    );
                    Err(io::Error::other(error))
                }
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_config::node::Node;

    #[test]
    fn indexes_named_hosts_of_subscription_nodes_under_a_subtag_rule() {
        let mut config = honk_config::Config::from_json_str(
            r#"{
                "providers": [
                    { "type": "remote", "tag": "MyAirport", "url": "https://sub.invalid/" },
                    { "type": "remote", "tag": "Other", "url": "https://other.invalid/" }
                ],
                "dns": {
                    "servers": [{ "tag": "providerdoh", "type": "udp", "server": "192.0.2.53", "server_port": 53, "detour": "direct" }],
                    "rules": [{ "conditions": [{ "type": "subtag", "tags": [{ "exact": "MyAirport" }] }], "server": "providerdoh" }]
                }
            }"#,
        )
        .unwrap();
        let (airport, other) = (config.subscriptions[0].id, config.subscriptions[1].id);
        for (address, subscription_id) in [
            ("Node.Example.:443", Some(airport)),
            ("node.example:8443", Some(other)),
            ("manual.example:443", None),
            ("192.0.2.1:443", Some(airport)),
        ] {
            config.push_node(Node {
                address: address.into(),
                subscription_id,
                ..Default::default()
            });
        }

        let hosts = index(&config);
        assert_eq!(
            hosts.len(),
            1,
            "static nodes and IP literals are not claimable"
        );
        assert_eq!(hosts["node.example"], ["MyAirport", "Other"]);

        config.dns.routing.request.rules.clear();
        assert!(index(&config).is_empty());
    }

    #[test]
    fn the_ntp_server_is_looked_up_through_its_own_resolver() {
        let config = honk_config::Config::from_json_str(
            r#"{
                "ntp": { "enabled": true, "server": "time.example", "domain_resolver": "clockdns" },
                "dns": { "servers": [{ "tag": "clockdns", "type": "udp", "server": "192.0.2.53" }] }
            }"#,
        )
        .unwrap();
        assert!(resolvers(&config).contains_key("time.example"));
    }

    #[test]
    fn indexes_the_xhttp_download_host_of_a_subscription_node() {
        let mut config = honk_config::Config::from_json_str(
            r#"{
                "providers": [{ "type": "remote", "tag": "MyAirport", "url": "https://sub.invalid/" }],
                "dns": {
                    "rules": [{ "conditions": [{ "type": "subtag", "tags": [{ "exact": "MyAirport" }] }], "server": "providerdoh" }]
                }
            }"#,
        )
        .unwrap();
        let mut link =
            url::Url::parse("vless://b831381d-6324-4d53-ad4f-8cda48b30811@up.example:443").unwrap();
        link.query_pairs_mut()
            .append_pair("type", "xhttp")
            .append_pair("security", "tls")
            .append_pair(
                "extra",
                r#"{"downloadSettings":{"address":"down.example","port":8443,"network":"xhttp","security":"tls","alpn":["h2"]}}"#,
            );
        let mut node = Node::from_share_link(link.as_str()).unwrap();
        node.subscription_id = Some(config.subscriptions[0].id);
        config.push_node(node);

        let mut hosts: Vec<_> = index(&config).into_keys().collect();
        hosts.sort();
        assert_eq!(hosts, ["down.example", "up.example"]);
    }

    #[test]
    fn servers_that_look_up_server_names_are_dialed_directly() {
        let config = honk_config::Config::from_json_str(
            r#"{ "dns": { "servers": [
                { "tag": "routed", "type": "udp", "server": "192.0.2.53" },
                { "tag": "proxied", "type": "udp", "server": "192.0.2.54", "detour": "proxy" },
                { "tag": "a", "type": "tls", "server": "a.example", "domain_resolver": "routed" },
                { "tag": "b", "type": "tls", "server": "b.example", "domain_resolver": "proxied" }
            ] } }"#,
        )
        .unwrap();
        let upstreams = upstreams(&config);
        let names: Vec<_> = upstreams.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, ["routed", "proxied", "a", "b", "routed (direct)"]);
        assert_eq!(upstreams[4].outbound.as_deref(), Some("direct"));
    }

    #[test]
    fn hook_declines_indexed_hosts_no_rule_claims() {
        struct NoPool;

        #[async_trait::async_trait]
        impl crate::forwarder::DnsUpstreamPool for NoPool {
            async fn query(&self, _: &str, _: &[u8]) -> anyhow::Result<Vec<u8>> {
                anyhow::bail!("declined and unawaited lookups never query")
            }
        }

        let dns = honk_config::Config::from_json_str(
            r#"{
                "dns": {
                    "rules": [{
                        "conditions": [
                            { "type": "subtag", "tags": [{ "exact": "MyAirport" }] },
                            { "type": "qname", "matchers": [{ "suffix": "private.example" }] }
                        ],
                        "server": "providerdoh"
                    }]
                }
            }"#,
        )
        .unwrap()
        .dns;
        let forwarder = crate::forwarder::DnsForwarder::new(
            Arc::new(NoPool),
            Arc::new(tokio::sync::Mutex::new(crate::cache::DnsCache::new(8))),
            Arc::new(crate::routing::DnsRouter::new_from_dns_config(&dns).unwrap()),
        )
        .with_node_hosts(
            ["node.private.example", "node.public.example"]
                .map(|host| (host.to_owned(), vec!["MyAirport".to_owned()]))
                .into(),
        );
        let hook = resolver(&DnsService::with_forwarder(Arc::new(forwarder)));

        assert!(hook.lookup("Node.Private.Example.").is_some());
        for unclaimed in ["node.public.example", "unindexed.private.example"] {
            assert!(hook.lookup(unclaimed).is_none(), "{unclaimed}");
        }
    }

    /// Answers every A query with 192.0.2.90 and every other query with NODATA.
    #[derive(Default)]
    struct AnswerPool(std::sync::Mutex<Vec<(String, String, u16)>>);

    #[async_trait::async_trait]
    impl crate::forwarder::DnsUpstreamPool for AnswerPool {
        async fn query(&self, upstream: &str, raw_query: &[u8]) -> anyhow::Result<Vec<u8>> {
            let query = crate::query::QueryContext::parse(raw_query)?;
            self.0.lock().unwrap().push((
                upstream.to_owned(),
                query.qname().unwrap().to_domain_name().unwrap(),
                query.qtype().unwrap().get(),
            ));
            let mut response = crate::forwarder::make_empty_response(raw_query, &query);
            if query.qtype().unwrap().get() == 1 {
                response.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
                response.extend_from_slice(&[192, 0, 2, 90]);
                response[6..8].copy_from_slice(&1u16.to_be_bytes());
            }
            Ok(response)
        }
    }

    fn alias_hook(
        rules: &str,
        node_hosts: &[&str],
    ) -> (
        tempfile::NamedTempFile,
        Arc<dyn honk_transport::bootstrap::NodeHostResolver>,
        Arc<AnswerPool>,
    ) {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), rules).unwrap();
        let mut dns = honk_config::Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [{ "tag": "providerdoh", "type": "udp", "server": "192.0.2.53", "server_port": 53, "detour": "direct" }],
                    "rules": [{ "conditions": [{ "type": "subtag", "tags": [{ "exact": "MyAirport" }] }], "server": "providerdoh" }]
                }
            }"#,
        )
        .unwrap()
        .dns;
        dns.hosts = vec![file.path().to_string_lossy().into_owned()];
        let pool = Arc::new(AnswerPool::default());
        let forwarder = crate::forwarder::DnsForwarder::new(
            Arc::clone(&pool) as _,
            Arc::new(tokio::sync::Mutex::new(crate::cache::DnsCache::new(8))),
            Arc::new(crate::routing::DnsRouter::new_from_dns_config(&dns).unwrap()),
        )
        .with_policy_from_config(&dns)
        .unwrap()
        .with_hosts_from_config(&dns)
        .unwrap()
        .with_node_hosts(
            node_hosts
                .iter()
                .map(|host| ((*host).to_owned(), vec!["MyAirport".to_owned()]))
                .collect(),
        );
        let hook = resolver(&DnsService::with_forwarder(Arc::new(forwarder)));
        (file, hook, pool)
    }

    #[tokio::test]
    async fn a_domain_resolver_asks_its_server_directly_with_its_own_strategy() {
        let mut config = honk_config::Config::from_json_str(
            r#"{
                "providers": [{ "type": "remote", "tag": "MyAirport", "url": "https://sub.invalid/" }],
                "dns": {
                    "servers": [
                        { "tag": "plain", "type": "udp", "server": "192.0.2.53" },
                        { "tag": "pinned", "type": "udp", "server": "192.0.2.54", "detour": "direct" }
                    ],
                    "rules": [{ "conditions": [{ "type": "subtag", "tags": [{ "exact": "MyAirport" }] }], "server": "pinned" }]
                },
                "outbounds": [
                    { "type": "socks", "tag": "a", "server": "A.Example", "server_port": 1080, "domain_resolver": "plain" },
                    { "type": "socks", "tag": "b", "server": "b.example", "server_port": 1080,
                      "domain_resolver": { "server": "pinned", "strategy": "ipv4_only" } },
                    { "type": "socks", "tag": "twin", "server": "a.example", "server_port": 1081, "domain_resolver": "pinned" },
                    { "type": "socks", "tag": "none", "server": "none.example", "server_port": 1080 }
                ]
            }"#,
        )
        .unwrap();
        // Both come from a subscription, whose nodes are not checked with the configuration.
        for (host, tag) in [("foreign.example", "theirs"), ("rule.example", "")] {
            let mut node = Node::from_share_link(&format!("socks5://{host}:1080#{host}")).unwrap();
            node.subscription_id = Some(config.subscriptions[0].id);
            node.dialer.domain_resolver = Some(honk_config::routing::DomainResolverConfig::Server(
                tag.into(),
            ));
            config.push_node(node);
        }

        let servers: Vec<_> = upstreams(&config)
            .into_iter()
            .map(|server| (server.name, server.outbound))
            .collect();
        let direct = Some("direct".to_owned());
        assert_eq!(
            servers,
            [
                ("plain".to_owned(), None),
                ("pinned".to_owned(), direct.clone()),
                ("plain (direct)".to_owned(), direct),
            ]
        );

        let pool = Arc::new(AnswerPool::default());
        let forwarder = crate::forwarder::DnsForwarder::new(
            Arc::clone(&pool) as _,
            Arc::new(tokio::sync::Mutex::new(crate::cache::DnsCache::new(8))),
            Arc::new(crate::routing::DnsRouter::new_from_dns_config(&config.dns).unwrap()),
        )
        .with_nodes_of(&config);
        let hook = resolver(&DnsService::with_forwarder(Arc::new(forwarder)));
        for (host, server, qtypes) in [
            ("a.example", "plain (direct)", &[1, 28][..]),
            ("B.example", "pinned", &[1]),
            // No server of this name exists, so the real pool fails the lookup.
            ("foreign.example", "theirs (direct)", &[1, 28]),
            ("rule.example", "pinned", &[1, 28]),
        ] {
            let addresses = hook.lookup(host).expect("claimed").await.unwrap();
            assert_eq!(addresses, [IpAddr::from([192, 0, 2, 90])], "{host}");
            let mut asked = std::mem::take(&mut *pool.0.lock().unwrap());
            asked.sort();
            let expected: Vec<_> = qtypes
                .iter()
                .map(|qtype| (server.to_owned(), host.to_ascii_lowercase(), *qtype))
                .collect();
            assert_eq!(asked, expected);
        }
        assert!(hook.lookup("none.example").is_none());
    }

    #[tokio::test]
    async fn a_lookup_that_needs_its_own_answer_fails_at_once() {
        /// Dials a node, whose name it has to look up, for each query.
        #[derive(Default)]
        struct Behind {
            hook: std::sync::OnceLock<Arc<dyn honk_transport::bootstrap::NodeHostResolver>>,
            errors: std::sync::Mutex<Vec<String>>,
        }

        #[async_trait::async_trait]
        impl crate::forwarder::DnsUpstreamPool for Behind {
            async fn query(&self, _: &str, _: &[u8]) -> anyhow::Result<Vec<u8>> {
                let dialed = self.hook.get().unwrap().lookup("node.example").unwrap();
                let error = dialed.await.unwrap_err();
                self.errors.lock().unwrap().push(error.to_string());
                Err(error.into())
            }
        }

        let config = honk_config::Config::from_json_str(
            r#"{
                "dns": { "servers": [{ "tag": "behind", "type": "udp", "server": "192.0.2.53", "detour": "node" }] },
                "outbounds": [{ "type": "socks", "tag": "node", "server": "node.example", "server_port": 1080,
                                "domain_resolver": "behind" }]
            }"#,
        )
        .unwrap();
        let pool = Arc::new(Behind::default());
        let forwarder = crate::forwarder::DnsForwarder::new(
            Arc::clone(&pool) as _,
            Arc::new(tokio::sync::Mutex::new(crate::cache::DnsCache::new(8))),
            Arc::new(crate::routing::DnsRouter::new_from_dns_config(&config.dns).unwrap()),
        )
        .with_nodes_of(&config);
        let hook = resolver(&DnsService::with_forwarder(Arc::new(forwarder)));
        assert!(pool.hook.set(Arc::clone(&hook)).is_ok());
        assert!(hook.lookup("node.example").unwrap().await.is_err());
        let errors = pool.errors.lock().unwrap();
        assert!(!errors.is_empty());
        for error in errors.iter() {
            assert!(error.contains("needs its answer first"), "{error}");
        }
    }

    #[tokio::test]
    async fn hook_claims_hosts_aliases_and_resolves_their_target() {
        let (_file, hook, pool) = alias_hook(
            "full:node.example literal.example\n\
             full:literal.example 192.0.2.80\n\
             full:chained.example node.example\n\
             full:claimed.example provider.example\n\
             regexp:^rx[0-9]+\\. literal.example\n\
             keyword:kwnode node.example\n",
            &["provider.example"],
        );
        let literal = [IpAddr::from([192, 0, 2, 80])];

        for host in [
            "Node.Example.",
            "chained.example",
            "rx12.example",
            "a-kwnode.example",
        ] {
            let lookup = hook.lookup(host).expect("alias claims the host");
            assert_eq!(lookup.await.unwrap(), literal, "{host}");
        }
        let claimed = hook
            .lookup("claimed.example")
            .expect("alias claims the host");
        assert_eq!(claimed.await.unwrap(), [IpAddr::from([192, 0, 2, 90])]);
        let mut queries = pool.0.lock().unwrap().clone();
        queries.sort_unstable();
        assert_eq!(
            queries,
            [
                ("providerdoh".to_owned(), "provider.example".to_owned(), 1),
                ("providerdoh".to_owned(), "provider.example".to_owned(), 28),
            ]
        );

        for unclaimed in ["literal.example", "other.example"] {
            assert!(hook.lookup(unclaimed).is_none(), "{unclaimed}");
        }
    }
}
