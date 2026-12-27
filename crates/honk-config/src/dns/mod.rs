use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};

use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::types::DnsProtocol;

mod bind;
mod routing;
mod server;
#[cfg(test)]
mod tests;
mod upstream;
mod validation;

pub use bind::{DnsBindEndpoint, DnsBindError, DnsBindTransport};
pub use routing::{
    DnsCond, DnsDomainMatcher, DnsNetwork, DnsRcode, DnsRequestAction, DnsRequestRouting,
    DnsRequestRule, DnsResponseAction, DnsResponseRouting, DnsResponseRule, DnsRouting,
    DnsTagMatcher, parse_qtype_token,
};
pub use server::{
    DhcpDnsServer, DnsServer, DnsServerTlsConfig, DohDnsServer, GroupDnsServer,
    HostsDnsPredefinedValue, HostsDnsServer, LocalDnsServer, MdnsDnsServer, PlainDnsServer,
    RcodeDnsServer, ResolvedDnsServer, TailscaleDnsServer, TlsDnsServer,
};
pub(crate) use upstream::MANAGED_DOH_HEADERS;
pub use upstream::{DnsUpstream, DohMethod};

use routing::default_dns_request_fallback;
pub(crate) use routing::{DNS_CONDITION_KEYS, DNS_RULE_REASONS, FAKEIP_UNSUPPORTED};
#[cfg(test)]
pub(crate) use routing::{EMPTY_DNS_RULE, MIXED_DNS_RULE, UNKNOWN_DNS_RULE_KEY};

/// A canonical network plus the information needed for an admission warning.
pub struct DecodedNetwork {
    pub network: ipnet::IpNet,
    pub truncated: bool,
}

/// Decode a CIDR or bare IPv4/IPv6 host without allocating or resolving names.
pub fn decode_ip_or_cidr(value: &str) -> Option<DecodedNetwork> {
    let value = value.trim();
    let network: ipnet::IpNet = if value.contains('/') {
        value.parse().ok()?
    } else {
        value.parse::<IpAddr>().ok()?.into()
    };
    let canonical = network.trunc();
    Some(DecodedNetwork {
        network: canonical,
        truncated: canonical != network,
    })
}

pub const DEFAULT_CLIENT_SUBNET_PROBE_TARGET: Ipv4Addr = Ipv4Addr::new(1, 1, 1, 1);

/// Configured EDNS Client Subnet behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsClientSubnet {
    Preset(IpNet),
    Auto { target: Ipv4Addr },
}

impl DnsClientSubnet {
    pub const fn is_auto(self) -> bool {
        matches!(self, Self::Auto { .. })
    }
}

/// Error returned when `dns.client_subnet` is not supported.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid dns.client_subnet {value:?}: expected empty, auto, auto(IPv4), IP, or IP/prefix")]
pub struct DnsClientSubnetError {
    value: String,
}

impl DnsClientSubnetError {
    fn new(value: &str) -> Self {
        Self {
            value: value.to_string(),
        }
    }
}

/// Default source selected by `dns.use_host: true`.
pub const SYSTEM_HOSTS_PATH: &str = "/etc/hosts";

pub(crate) fn push_host_source(sources: &mut Vec<String>, value: &str) {
    let value = value.trim();
    let path = if ["true", "yes", "1", "on"]
        .iter()
        .any(|candidate| value.eq_ignore_ascii_case(candidate))
    {
        SYSTEM_HOSTS_PATH
    } else if value.is_empty()
        || ["false", "no", "0", "off"]
            .iter()
            .any(|candidate| value.eq_ignore_ascii_case(candidate))
    {
        return;
    } else {
        value
    };
    if !sources.iter().any(|source| source == path) {
        sources.push(path.to_owned());
    }
}

fn deserialize_host_sources<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum HostSources {
        Enabled(bool),
        One(String),
        Many(Vec<String>),
    }

    let mut sources = Vec::new();
    match HostSources::deserialize(deserializer)? {
        HostSources::Enabled(enabled) => {
            push_host_source(&mut sources, if enabled { "true" } else { "false" });
        }
        HostSources::One(source) => push_host_source(&mut sources, &source),
        HostSources::Many(values) => {
            for source in values {
                push_host_source(&mut sources, &source);
            }
        }
    }
    Ok(sources)
}

/// DNS configuration (`"dns"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DnsConfig {
    /// Standalone DNS listener endpoint. Empty disables the listener.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bind: String,
    /// Ordered hosts sources loaded into one generation-pinned snapshot.
    #[serde(
        rename = "use_host",
        alias = "hosts",
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deserialize_host_sources"
    )]
    pub hosts: Vec<String>,
    /// EDNS Client Subnet preset or automatic first-public-hop inference.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub client_subnet: String,
    /// Generation-pinned result of automatic inference; never serialized.
    #[serde(skip)]
    pub resolved_client_subnet: Option<IpNet>,
    /// Typed DNS servers (`sing-box` 1.12+ `dns.servers[]`).
    #[serde(default = "default_dns_servers")]
    pub servers: Vec<DnsServer>,
    #[serde(flatten)]
    pub routing: DnsRouting,
    /// Answer of `"action": "reject"` rules without their own `rcode`; REFUSED when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reject_rcode: Option<DnsRcode>,
    /// DNS request strategy
    pub strategy: DnsStrategy,
    /// Cache settings
    pub cache: DnsCacheConfig,
    /// Per-domain fixed TTL overrides. Key = domain, value = TTL seconds.
    /// A value of 0 means "never cache".
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub fixed_domain_ttl: HashMap<String, u32>,
    /// Keep an independent DNS cache per upstream server (`sing-box` `dns.independent_cache`).
    #[serde(skip_serializing_if = "is_false")]
    pub independent_cache: bool,
    /// Store reverse IP→domain mappings for answered records (`sing-box` `dns.reverse_mapping`).
    #[serde(skip_serializing_if = "is_false")]
    pub reverse_mapping: bool,
    /// Disable DNS caching (`sing-box` `dns.disable_cache`).
    #[serde(skip_serializing_if = "is_false")]
    pub disable_cache: bool,
    /// Disable DNS cache TTL expiration (`sing-box` `dns.disable_expire`).
    #[serde(skip_serializing_if = "is_false")]
    pub disable_expire: bool,
    /// Enable optimistic stale-while-revalidate caching (`sing-box` `dns.optimistic`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub optimistic: bool,
    /// Optional DNS cache capacity (`sing-box` `dns.cache_capacity`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_capacity: Option<u32>,
    /// Optional default DNS query timeout duration string (`sing-box` `dns.timeout`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
}

pub(super) fn is_false(v: &bool) -> bool {
    !*v
}

impl DnsConfig {
    /// Normalize cross-field `sing-box` DNS semantics after deserialization:
    /// - Default an omitted `final` action to the first declared upstream (or `"default"`).
    /// - Mirror `disable_cache` and `cache_capacity` onto `self.cache`.
    pub fn normalize(&mut self) {
        if matches!(
            &self.routing.request.fallback,
            DnsRequestAction::Upstream(name) if name.is_empty()
        ) {
            self.routing.request.fallback = self
                .servers
                .iter()
                .find_map(DnsServer::to_upstream)
                .map(|u| DnsRequestAction::Upstream(u.name))
                .unwrap_or_else(default_dns_request_fallback);
        }
        if self.disable_cache {
            self.cache.enabled = false;
        }
        if self.optimistic
            && !self.disable_cache
            && !self.disable_expire
            && self.cache.stale_reply_ttl == 0
        {
            self.cache.stale_reply_ttl = 30;
        }
        if let Some(cap) = self.cache_capacity
            && cap > 0
            && self.cache.max_size == default_cache_size()
        {
            // sing-box raises a smaller capacity to this one.
            self.cache.max_size = cap.max(1024) as usize;
        }
    }

    /// Return all non-synthetic DNS upstream servers in declaration order.
    pub fn upstreams(&self) -> Vec<DnsUpstream> {
        self.servers
            .iter()
            .filter_map(DnsServer::to_upstream)
            .collect()
    }

    /// The server a node's `domain_resolver` names, dialed directly unless it has a
    /// detour. `None` when `tag` names no server that can be asked so.
    pub fn node_resolver(&self, tag: &str) -> Option<DnsUpstream> {
        let upstreams = self.upstreams();
        lookup_chain(&upstreams, tag)
            .all(|upstream| {
                !matches!(
                    upstream.protocol,
                    DnsProtocol::Group | DnsProtocol::Tailscale
                )
            })
            .then(|| {
                self.direct_resolver(tag).or_else(|| {
                    let named = |upstream: &&DnsUpstream| upstream.name == tag.trim();
                    let detoured = upstreams.iter().rfind(named)?;
                    let asks =
                        !matches!(detoured.protocol, DnsProtocol::Hosts | DnsProtocol::Rcode);
                    asks.then(|| detoured.clone())
                })
            })?
    }

    /// The server `tag`, dialed directly: one without a detour follows traffic
    /// routing, which may pick a node whose dial needs the answer.
    pub fn direct_resolver(&self, tag: &str) -> Option<DnsUpstream> {
        let tag = tag.trim();
        // The runtime keeps the last declaration of a tag.
        let mut upstream = self
            .upstreams()
            .into_iter()
            .rfind(|upstream| upstream.name == tag)?;
        if matches!(
            upstream.protocol,
            DnsProtocol::Hosts | DnsProtocol::Rcode | DnsProtocol::Group | DnsProtocol::Tailscale
        ) {
            return None;
        }
        match upstream.outbound.as_deref() {
            None => {
                upstream.name = Self::direct_name(tag);
                upstream.outbound = Some("direct".to_owned());
            }
            Some(outbound) if outbound.eq_ignore_ascii_case("direct") => {}
            Some(_) => return None,
        }
        Some(upstream)
    }

    /// What [`Self::direct_resolver`] calls its direct copy of the server `tag`.
    pub fn direct_name(tag: &str) -> String {
        format!("{} (direct)", tag.trim())
    }

    pub fn has_upstreams(&self) -> bool {
        !self.servers.is_empty()
    }

    /// Files read by `hosts` servers, in server order.
    pub fn server_hosts_paths(&self) -> Vec<String> {
        self.servers
            .iter()
            .filter_map(|server| match server {
                DnsServer::Hosts(hosts) => Some(hosts.source_paths()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// Replace all DNS servers with the given upstreams.
    pub fn set_upstreams(&mut self, upstreams: impl IntoIterator<Item = DnsUpstream>) {
        self.servers = upstreams.into_iter().map(DnsServer::from).collect();
    }

    /// Append a DNS upstream server.
    pub fn push_upstream(&mut self, upstream: DnsUpstream) {
        self.servers.push(DnsServer::from(upstream));
    }

    /// Return the configured standalone endpoint, or `None` when disabled.
    pub fn bind_endpoint(&self) -> Result<Option<DnsBindEndpoint>, DnsBindError> {
        if self.bind.is_empty() {
            Ok(None)
        } else {
            DnsBindEndpoint::parse(&self.bind).map(Some)
        }
    }

    pub fn client_subnet_mode(&self) -> Result<Option<DnsClientSubnet>, DnsClientSubnetError> {
        let value = self.client_subnet.trim();
        if value.is_empty() {
            return Ok(None);
        }
        if value.eq_ignore_ascii_case("auto") {
            return Ok(Some(DnsClientSubnet::Auto {
                target: DEFAULT_CLIENT_SUBNET_PROBE_TARGET,
            }));
        }
        let lowercase = value.to_ascii_lowercase();
        if lowercase.starts_with("auto(") && lowercase.ends_with(')') {
            let target = value[5..value.len() - 1]
                .trim()
                .parse::<Ipv4Addr>()
                .map_err(|_| DnsClientSubnetError::new(value))?;
            return Ok(Some(DnsClientSubnet::Auto { target }));
        }
        if let Ok(network) = value.parse::<IpNet>() {
            return Ok(Some(DnsClientSubnet::Preset(network.trunc())));
        }
        let address = value
            .parse::<IpAddr>()
            .map_err(|_| DnsClientSubnetError::new(value))?;
        let network = match address {
            IpAddr::V4(v4) => IpNet::V4(Ipv4Net::new(v4, 32).expect("IPv4 /32 is valid")),
            IpAddr::V6(v6) => IpNet::V6(Ipv6Net::new(v6, 128).expect("IPv6 /128 is valid")),
        };
        Ok(Some(DnsClientSubnet::Preset(network)))
    }

    pub fn effective_client_subnet(&self) -> Result<Option<IpNet>, DnsClientSubnetError> {
        Ok(match self.client_subnet_mode()? {
            Some(DnsClientSubnet::Preset(network)) => Some(network),
            Some(DnsClientSubnet::Auto { .. }) => self.resolved_client_subnet,
            None => None,
        })
    }
}

/// DNS resolution strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DnsStrategy {
    /// Prefer IPv4
    #[serde(alias = "preferipv4")]
    PreferIpv4,
    /// Prefer IPv6
    #[serde(alias = "preferipv6")]
    PreferIpv6,
    /// IPv4 only
    #[serde(alias = "ipv4only")]
    Ipv4Only,
    /// IPv6 only
    #[serde(alias = "ipv6only")]
    Ipv6Only,
    /// Both IPv4 and IPv6 (sing-box `as_is` alias)
    #[default]
    #[serde(alias = "as_is", alias = "asis")]
    Both,
}

/// The server `tag`, the one that looks up its host name, and so on. A loop
/// comes back to its first server once.
pub(crate) fn lookup_chain<'a>(
    upstreams: &'a [DnsUpstream],
    tag: &str,
) -> impl Iterator<Item = &'a DnsUpstream> {
    let find = |tag: &str| {
        upstreams
            .iter()
            .rfind(|upstream| upstream.name == tag.trim())
    };
    std::iter::successors(find(tag), move |upstream| {
        find(upstream.domain_resolver.as_ref()?.server())
    })
    .take(upstreams.len() + 1)
}

/// DNS cache configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsCacheConfig {
    /// Enable DNS cache
    #[serde(default = "crate::types::default_true")]
    pub enabled: bool,
    /// Cache TTL in seconds; zero keeps the answer's own.
    #[serde(default)]
    pub ttl: u64,
    /// Reply TTL in seconds of an expired answer served while the upstream
    /// fails; zero serves none.
    #[serde(default)]
    pub stale_reply_ttl: u32,
    /// Maximum cache entries
    #[serde(default = "default_cache_size")]
    pub max_size: usize,
}

fn default_cache_size() -> usize {
    10000
}

impl Default for DnsCacheConfig {
    fn default() -> Self {
        Self {
            enabled: crate::types::default_true(),
            ttl: 0,
            stale_reply_ttl: 0,
            max_size: default_cache_size(),
        }
    }
}

fn default_dns_servers() -> Vec<DnsServer> {
    let tag = "default".to_owned();
    // Android names its servers in no file, and its own resolver's queries can
    // come back through honk's port-53 interception.
    if cfg!(target_os = "android") {
        return vec![DnsServer::Udp(PlainDnsServer {
            tag,
            server: "223.5.5.5".to_owned(),
            server_port: Some(53),
            ..Default::default()
        })];
    }
    vec![DnsServer::Local(LocalDnsServer {
        tag,
        ..Default::default()
    })]
}

impl DnsConfig {
    /// Parse `dns.timeout` (sing-box duration string such as `"10s"` or `"500ms"`).
    pub fn query_timeout(&self) -> Option<std::time::Duration> {
        self.timeout
            .as_deref()
            .and_then(crate::types::parse_duration_ms)
            .filter(|&ms| ms > 0)
            .map(std::time::Duration::from_millis)
    }
}

impl Default for DnsConfig {
    fn default() -> Self {
        Self {
            bind: String::new(),
            hosts: Vec::new(),
            client_subnet: String::new(),
            resolved_client_subnet: None,
            servers: default_dns_servers(),
            routing: DnsRouting::default(),
            default_reject_rcode: None,
            strategy: DnsStrategy::Both,
            cache: DnsCacheConfig::default(),
            fixed_domain_ttl: HashMap::new(),
            independent_cache: false,
            reverse_mapping: false,
            disable_cache: false,
            disable_expire: false,
            optimistic: false,
            cache_capacity: None,
            timeout: None,
        }
    }
}
