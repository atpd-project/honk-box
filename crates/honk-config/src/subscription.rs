use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use std::collections::{HashMap, HashSet};

use crate::Config;
use crate::diagnostic::SourceRef;
use crate::node::{DialerOptions, Node};
use crate::types::SubscriptionType;

/// A proxy subscription (e.g., subscription link).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// Runtime/persisted subscription identifier (not required in declarative config JSON).
    #[serde(default = "uuid::Uuid::new_v4")]
    pub id: uuid::Uuid,
    #[serde(rename = "type", default = "default_provider_type")]
    pub kind: String,
    #[serde(rename = "tag", alias = "name")]
    pub name: String,
    /// Where the body is: an HTTP(S) URL, or the file of a `local` provider.
    #[serde(default)]
    pub url: String,
    /// sing-box's `path`; [`Subscription::normalize`] moves it to the field honk reads.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(default)]
    pub sub_type: SubscriptionType,
    /// Update interval in seconds (0 = manual)
    #[serde(
        default = "default_update_interval",
        deserialize_with = "deserialize_update_interval"
    )]
    pub update_interval: u64,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub headers: Vec<SubscriptionHeader>,
    #[serde(default = "crate::types::default_true")]
    pub enabled: bool,
    /// Keep the fetched body for offline startup; only with `global.store_subscribe`.
    #[serde(default = "crate::types::default_true")]
    pub cache: bool,
    /// How the fetch leaves: empty or `routing` follows the routing rules,
    /// `direct` goes straight to the host, anything else names a group.
    #[serde(default)]
    pub download_detour: String,
    /// sing-box's replacement for `download_detour`. Loading a configuration
    /// moves a known client's `detour` there, so what is left names no client.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http_client: Option<HttpClientRef>,
    /// Local copy that supplies the nodes until a stored or fetched body does.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub initial_path: String,
    /// Dial options that replace those of every node of this subscription.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_dialer: Option<DialerOverride>,
    /// Last update time (runtime/persisted state, not a declarative config input).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<Timestamp>,
    /// Number of nodes from this subscription (runtime/persisted state, not a declarative config input).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub node_count: u32,
    /// Created at (runtime/persisted state, not a declarative config input).
    #[serde(default = "Timestamp::now")]
    pub created_at: Timestamp,
    /// The dae file that declared this subscription; `None` when it was not
    /// parsed from one.
    #[serde(skip)]
    pub source: Option<DeclaringSource>,
}

const HTTP_CLIENT_REFERENCE: &str =
    "http_client must be the tag of an http_clients entry or an object with only 'detour'";

pub(crate) fn http_client_reason(reason: &str) -> Option<&'static str> {
    (reason == HTTP_CLIENT_REFERENCE).then_some(HTTP_CLIENT_REFERENCE)
}

/// A download's `http_client`: an `http_clients[]` tag or an inline client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum HttpClientRef {
    Tag(String),
    Inline { detour: String },
}

impl<'de> Deserialize<'de> for HttpClientRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Inline {
            #[serde(default)]
            detour: String,
        }
        match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::String(tag) => Ok(Self::Tag(tag)),
            value => serde_json::from_value::<Inline>(value)
                .map(|Inline { detour }| Self::Inline { detour })
                .map_err(|_| serde::de::Error::custom(HTTP_CLIENT_REFERENCE)),
        }
    }
}

/// `providers[].override_dialer`: an unset option keeps the node's own.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DialerOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detour: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bind_interface: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inet4_bind_address: Option<std::net::Ipv4Addr>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inet6_bind_address: Option<std::net::Ipv6Addr>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_mark: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connect_timeout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_fast_open: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_multi_path: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_fragment: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_resolver: Option<crate::routing::DomainResolverConfig>,
}

impl DialerOverride {
    /// Whether `node` can still be dialed with these options.
    pub fn apply_to_node(&self, node: &mut crate::node::Node) -> bool {
        self.apply(&mut node.dialer);
        node.id = node.derive_id();
        node.dialer.detour.is_none() || node.supports_tunneled_dial()
    }

    /// An empty string clears the node's own value.
    pub fn apply(&self, dialer: &mut DialerOptions) {
        fn text(own: &mut Option<String>, new: &Option<String>) {
            if let Some(new) = new {
                *own = Some(new.trim().to_owned()).filter(|value| !value.is_empty());
            }
        }
        text(&mut dialer.detour, &self.detour);
        text(&mut dialer.bind_interface, &self.bind_interface);
        text(&mut dialer.connect_timeout, &self.connect_timeout);
        if let Some(resolver) = &self.domain_resolver {
            dialer.domain_resolver = Some(resolver.clone()).filter(|new| !new.is_unset());
        }
        dialer.inet4_bind_address = self.inet4_bind_address.or(dialer.inet4_bind_address);
        dialer.inet6_bind_address = self.inet6_bind_address.or(dialer.inet6_bind_address);
        dialer.routing_mark = self.routing_mark.or(dialer.routing_mark);
        dialer.udp_fragment = self.udp_fragment.or(dialer.udp_fragment);
        dialer.tcp_fast_open = self.tcp_fast_open.unwrap_or(dialer.tcp_fast_open);
        dialer.tcp_multi_path = self.tcp_multi_path.unwrap_or(dialer.tcp_multi_path);
    }
}

/// Reparsing an unchanged document yields a fresh source table, so equality
/// compares only the table index and an identical reload stays unchanged.
#[derive(Debug, Clone)]
pub struct DeclaringSource(pub SourceRef);

impl PartialEq for DeclaringSource {
    fn eq(&self, other: &Self) -> bool {
        self.0.index() == other.0.index()
    }
}
impl Eq for DeclaringSource {}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn default_provider_type() -> String {
    "remote".to_owned()
}

fn default_update_interval() -> u64 {
    86400 // 24 hours
}

fn deserialize_update_interval<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<u64, D::Error> {
    struct UpdateIntervalVisitor;

    impl serde::de::Visitor<'_> for UpdateIntervalVisitor {
        type Value = u64;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an integer number of seconds or a duration string like \"12h\"")
        }

        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
            Ok(v)
        }

        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
            u64::try_from(v).map_err(|_| E::custom("update_interval must be non-negative"))
        }

        fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
            parse_duration_secs(v).map_err(E::custom)
        }
    }

    deserializer.deserialize_any(UpdateIntervalVisitor)
}

fn parse_duration_secs(raw: &str) -> Result<u64, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(default_update_interval());
    }
    let mut total = 0u64;
    let mut num = 0u64;
    let mut has_digits = false;
    for &b in s.as_bytes() {
        if b.is_ascii_digit() {
            num = num.saturating_mul(10).saturating_add(u64::from(b - b'0'));
            has_digits = true;
            continue;
        }
        if !has_digits {
            return Err(format!("invalid update_interval duration '{raw}'"));
        }
        let mult = match b {
            b'd' | b'D' => 86_400,
            b'h' | b'H' => 3_600,
            b'm' | b'M' => 60,
            b's' | b'S' => 1,
            _ => return Err(format!("invalid update_interval duration '{raw}'")),
        };
        total = total.saturating_add(num.saturating_mul(mult));
        num = 0;
        has_digits = false;
    }
    if has_digits {
        total = total.saturating_add(num);
    }
    Ok(total)
}

impl Subscription {
    /// The configured user agent: the request's may change with the binary, the cache identity
    /// must not.
    pub fn cache_user_agent(&self) -> &str {
        self.user_agent.as_deref().unwrap_or_default()
    }

    /// The body is a local file, not a download.
    pub fn is_local(&self) -> bool {
        self.kind == "local"
    }

    /// Moves `path` to `url` for a local provider and to `initial_path` for a remote one. A
    /// value already there is kept, and `path` of a local provider then fails validation.
    ///
    /// The store keeps no copy of a local file.
    pub fn normalize(&mut self) {
        self.cache &= !self.is_local();
        let target = if self.is_local() {
            &mut self.url
        } else {
            &mut self.initial_path
        };
        if target.trim().is_empty() {
            *target = std::mem::take(&mut self.path);
        } else if !self.is_local() {
            self.path.clear();
        }
    }
}

impl Default for Subscription {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            kind: default_provider_type(),
            name: String::new(),
            url: String::new(),
            path: String::new(),
            sub_type: SubscriptionType::default(),
            update_interval: default_update_interval(),
            user_agent: None,
            headers: Vec::new(),
            enabled: true,
            cache: true,
            download_detour: String::new(),
            http_client: None,
            initial_path: String::new(),
            override_dialer: None,
            last_updated: None,
            node_count: 0,
            created_at: Timestamp::now(),
            source: None,
        }
    }
}

/// Custom HTTP header for subscription fetch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionHeader {
    pub key: String,
    pub value: String,
}

/// Full fetch identity, matching the cache filename key: URL plus configured
/// UA plus headers. URL-only reload matching can swap identities between
/// same-URL subscriptions with different fetch options.
pub fn same_subscription_fetch_identity(a: &Subscription, b: &Subscription) -> bool {
    a.kind == b.kind
        && a.url == b.url
        && a.cache_user_agent() == b.cache_user_agent()
        && a.headers == b.headers
}

/// Preserves in-memory subscription nodes and IDs when fetch identity and `override_dialer` match.
pub fn rebase_subscription_nodes(current: &Config, candidate: &mut Config) -> HashSet<uuid::Uuid> {
    let (mut static_nodes, mut candidate_sub_nodes, mut remaining) = (
        Vec::with_capacity(candidate.node_count()),
        HashMap::<uuid::Uuid, Vec<Node>>::new(),
        Vec::with_capacity(candidate.outbounds.len()),
    );
    for item in std::mem::take(&mut candidate.outbounds) {
        match item {
            crate::OutboundItem::Node(node) => match node.subscription_id {
                Some(id) => candidate_sub_nodes.entry(id).or_default().push(*node),
                None => static_nodes.push(*node),
            },
            group => remaining.push(group),
        }
    }
    candidate.outbounds = remaining;
    let (mut matched, mut retained) = (HashSet::new(), HashSet::new());
    for sub in candidate.subscriptions.iter_mut().filter(|s| s.enabled) {
        let candidate_id = sub.id;
        if let Some(prev) = current
            .subscriptions
            .iter()
            .find(|p| same_subscription_fetch_identity(p, sub) && !matched.contains(&p.id))
        {
            matched.insert(prev.id);
            sub.id = prev.id;
            let same_dialer = prev.override_dialer == sub.override_dialer;
            let cur: Vec<_> = current
                .nodes()
                .filter(|n| same_dialer && n.subscription_id == Some(prev.id))
                .cloned()
                .collect();
            if !cur.is_empty() {
                retained.insert(prev.id);
                static_nodes.extend(cur);
                continue;
            }
        }
        if let Some(mut nodes) = candidate_sub_nodes.remove(&candidate_id) {
            for node in &mut nodes {
                node.subscription_id = Some(sub.id);
            }
            static_nodes.extend(nodes);
        }
    }
    candidate.extend_nodes(static_nodes);
    retained
}
