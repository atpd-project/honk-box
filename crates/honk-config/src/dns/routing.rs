use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum StringOrVec {
    One(String),
    Many(Vec<String>),
}

impl StringOrVec {
    pub(super) fn into_vec(self) -> Vec<String> {
        match self {
            Self::One(s) => vec![s],
            Self::Many(v) => v,
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> OneOrMany<T> {
    fn into_vec(self) -> Vec<T> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }
}

fn parse_qtype_value<E: serde::de::Error>(v: serde_json::Value) -> Result<u16, E> {
    match v {
        serde_json::Value::Number(n) => n
            .as_u64()
            .and_then(|x| u16::try_from(x).ok())
            .ok_or_else(|| E::custom("invalid qtype number")),
        serde_json::Value::String(s) => {
            parse_qtype_token(&s).ok_or_else(|| E::custom("invalid qtype token"))
        }
        _ => Err(E::custom("qtype must be integer or string")),
    }
}

struct QtypeList(Vec<u16>);

impl<'de> Deserialize<'de> for QtypeList {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let list = match serde_json::Value::deserialize(d)? {
            serde_json::Value::Array(raw) => raw
                .into_iter()
                .map(parse_qtype_value)
                .collect::<Result<Vec<_>, _>>()?,
            single => vec![parse_qtype_value(single)?],
        };
        Ok(Self(list))
    }
}

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// DNS routing configuration (request and response rules).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsRouting {
    /// Request routing rules (`dns.rules` and `dns.final` on the wire).
    #[serde(flatten)]
    pub request: DnsRequestRouting,
    /// Response routing rules (`dns.response` on the wire).
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "DnsResponseRouting::is_default"
    )]
    pub response: DnsResponseRouting,
}

/// A response code answered without asking an upstream, by name on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsRcode(u8);

impl DnsRcode {
    pub const NOERROR: Self = Self(0);
    pub const REFUSED: Self = Self(5);
    const NAMES: [&str; 6] = [
        "NOERROR", "FORMERR", "SERVFAIL", "NXDOMAIN", "NOTIMP", "REFUSED",
    ];

    pub const fn code(self) -> u8 {
        self.0
    }

    /// Parse a DNS name such as `NXDOMAIN` or the sing-box `rcode://` spelling
    /// such as `name_error`.
    pub fn from_name(name: &str) -> Option<Self> {
        const SING_BOX_NAMES: [&str; 6] = [
            "success",
            "format_error",
            "server_failure",
            "name_error",
            "not_implemented",
            "refused",
        ];
        let name = name.trim();
        (0u8..)
            .zip(Self::NAMES.into_iter().zip(SING_BOX_NAMES))
            .find(|(_, (dns, sing_box))| {
                name.eq_ignore_ascii_case(dns) || name.eq_ignore_ascii_case(sing_box)
            })
            .map(|(code, _)| Self(code))
    }
}

impl Serialize for DnsRcode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(Self::NAMES[usize::from(self.0)])
    }
}

impl<'de> Deserialize<'de> for DnsRcode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::from_name(&name).ok_or_else(|| serde::de::Error::custom(UNKNOWN_DNS_RCODE))
    }
}

/// Request action: what to do with the DNS query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsRequestAction {
    /// Answer `dns.default_reject_rcode`, REFUSED when unset.
    Reject,
    /// Answer this code with no records.
    #[serde(skip_deserializing)]
    Answer(DnsRcode),
    /// Send no answer at all.
    #[serde(skip_deserializing)]
    Drop,
    /// Bypass routing, send directly to the connection's original destination.
    AsIs,
    /// Send to the named upstream.
    Upstream(String),
}

impl DnsRequestAction {
    /// Parse from a config token.
    pub fn parse(s: &str) -> Self {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("reject") {
            DnsRequestAction::Reject
        } else if trimmed.eq_ignore_ascii_case("asis") || trimmed.eq_ignore_ascii_case("as_is") {
            DnsRequestAction::AsIs
        } else {
            DnsRequestAction::Upstream(trimmed.to_owned())
        }
    }
}

/// Response action: what to do with the DNS response.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsResponseAction {
    /// Accept the response as-is.
    #[default]
    Accept,
    /// Drop the response — return empty success answer (NODATA).
    Reject,
    /// Re-query the specified upstream.
    Upstream(String),
}

impl DnsResponseAction {
    /// Parse from a config token.
    pub fn parse(s: &str) -> Self {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("accept") {
            DnsResponseAction::Accept
        } else if trimmed.eq_ignore_ascii_case("reject") {
            DnsResponseAction::Reject
        } else {
            DnsResponseAction::Upstream(trimmed.to_owned())
        }
    }
}

/// How to match a domain name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsDomainMatcher {
    /// Exact full-domain match.
    Full(String),
    /// Dot-boundary suffix match (e.g. `.cn` matches `baidu.cn` but not `notcn`).
    Suffix(String),
    /// Case-sensitive substring match.
    Keyword(String),
    /// Regex match against the domain.
    Regex(String),
}

/// How to match a subscription tag, with group `subtag(...)` semantics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsTagMatcher {
    /// Case-sensitive whole-tag match.
    Exact(String),
    /// Case-sensitive substring match.
    Keyword(String),
    /// Regex match against the tag.
    Regex(String),
}

/// One AND-ed condition. Matchers within the condition are OR-ed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum DnsCond {
    /// Match the query name.
    Qname {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Domain matchers (OR-ed within).
        matchers: Vec<DnsDomainMatcher>,
    },
    /// Match the query type.
    Qtype {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// QTYPE values (OR-ed within).
        types: Vec<u16>,
    },
    /// Request only: match the client source address.
    Sip {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// IP hosts or CIDRs (OR-ed within).
        cidrs: Vec<String>,
    },
    /// Request only: match the subscription tags of the node whose server
    /// host is being resolved. Ordinary queries never match a rule holding it.
    Subtag {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Tag matchers (OR-ed within).
        tags: Vec<DnsTagMatcher>,
    },
    /// Request only: match the active Clash mode name (case-insensitive).
    ClashMode {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Mode names (OR-ed within).
        names: Vec<String>,
    },
    /// Response only: match the upstream that produced the answer.
    Upstream {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Upstream names (OR-ed within).
        names: Vec<String>,
    },
    /// Response only: match answer IPs.
    Ip {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// CIDRs to match against.
        #[serde(default)]
        cidrs: Vec<String>,
    },
    /// Match against one or more `route.rule_set` tags (OR-ed within).
    RuleSet {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Rule-set tags (OR-ed within).
        tags: Vec<String>,
        /// Accept empty answer IP lists when evaluating `ip_cidr` in response rules.
        #[serde(default)]
        ip_cidr_accept_empty: bool,
    },
    /// Request only: match the transport the client asked over.
    Network {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Transports (OR-ed within).
        networks: Vec<DnsNetwork>,
    },
    /// Request only: match the port the client sent the query to.
    Port {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Ports (OR-ed within).
        ports: Vec<u16>,
    },
    /// Request only: match the names that a listed DNS server prefers.
    PreferredBy {
        /// Negate this condition.
        #[serde(default)]
        not: bool,
        /// Tags of `tailscale`, `hosts` or `local` servers (OR-ed within).
        names: Vec<String>,
    },
    /// Match when all conditions of at least one entry match (`"type": "logical"`,
    /// `"mode": "or"`).
    AnyOf {
        /// Alternatives, each an AND-ed list.
        rules: Vec<Vec<DnsCond>>,
    },
    /// Whole-conjunction negation (`!(c1 && c2 && ...)`), used for sing-box
    /// multi-field `invert: true` DNS rules (#65).
    NotAll {
        /// Inner conditions that are AND-ed, then the conjunction is negated.
        conditions: Vec<DnsCond>,
    },
}

/// Transport of a client DNS query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DnsNetwork {
    Udp,
    Tcp,
}

impl DnsCond {
    /// Whether `test` holds for this condition or one nested in it.
    pub fn any(&self, test: &mut dyn FnMut(&Self) -> bool) -> bool {
        test(self)
            || match self {
                Self::AnyOf { rules } => rules.iter().flatten().any(|inner| inner.any(test)),
                Self::NotAll { conditions } => conditions.iter().any(|inner| inner.any(test)),
                _ => false,
            }
    }
}

pub(crate) const UNKNOWN_DNS_RCODE: &str =
    "a DNS rcode must be NOERROR, FORMERR, SERVFAIL, NXDOMAIN, NOTIMP or REFUSED";
pub(crate) const DNS_RULE_IP_VERSION: &str = "ip_version in a DNS rule must be 4 or 6";
pub(crate) const DNS_RULE_LOGICAL: &str = "a logical DNS rule needs mode 'and' or 'or' and a non-empty 'rules' list, and takes no matcher fields of its own";
pub(crate) const DNS_RULE_ACTION_OPTION: &str =
    "'method' and 'rcode' belong to the DNS rule action 'reject', and 'rcode' to 'predefined'";
pub(crate) const DNS_RULE_REJECT_METHOD: &str =
    "the DNS rule reject method must be 'default' or 'drop', and 'drop' takes no rcode";
pub(crate) const DNS_RULE_PREDEFINED_RECORDS: &str = "the DNS rule action 'predefined' supports only 'rcode' in honk-box; use a hosts server for addresses";
pub(crate) const DNS_RULE_NO_FACT: &str = "a DNS query in honk-box carries no inbound or process; remove 'inbound' or 'process_name' from the DNS rule";
pub(crate) const FAKEIP_UNSUPPORTED: &str = "honk-box does not support the DNS server type 'fakeip'; remove the server and the rules that name it";
/// Fixed reasons a DNS section fails to load, safe to show to the operator.
pub(crate) const DNS_RULE_REASONS: &[&str] = &[
    UNKNOWN_DNS_RULE_KEY,
    EMPTY_DNS_RULE,
    MIXED_DNS_RULE,
    UNKNOWN_DNS_RCODE,
    DNS_RULE_IP_VERSION,
    DNS_RULE_LOGICAL,
    DNS_RULE_ACTION_OPTION,
    DNS_RULE_REJECT_METHOD,
    DNS_RULE_PREDEFINED_RECORDS,
    DNS_RULE_NO_FACT,
    FAKEIP_UNSUPPORTED,
];

pub(crate) const UNKNOWN_DNS_RULE_KEY: &str =
    "a DNS rule has an unsupported key; `honk-box check` names it";
pub(crate) const EMPTY_DNS_RULE: &str =
    "a DNS rule has no conditions; use dns.final for the default server";
pub(crate) const MIXED_DNS_RULE: &str =
    "a DNS rule mixes `conditions` with matcher fields; move them into `conditions`";

/// Keys of any `conditions[]` entry; [`DnsCond`] checks them per type.
pub(crate) const DNS_CONDITION_KEYS: &[&str] = &[
    "type",
    "not",
    "matchers",
    "types",
    "cidrs",
    "tags",
    "names",
    "ip_cidr_accept_empty",
    "networks",
    "ports",
    "rules",
    "conditions",
];

/// `conditions[]` that refuses unknown keys but keeps `_` comments.
#[derive(Default)]
struct StrictConditions(Vec<DnsCond>);

impl<'de> Deserialize<'de> for StrictConditions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<serde_json::Map<String, serde_json::Value>>::deserialize(deserializer)?
            .into_iter()
            .map(|mut condition| {
                condition.retain(|key, _| !key.starts_with('_'));
                DnsCond::deserialize(serde_json::Value::Object(condition)).map_err(|error| {
                    if error.to_string().starts_with("unknown field") {
                        serde::de::Error::custom(UNKNOWN_DNS_RULE_KEY)
                    } else {
                        serde::de::Error::custom(error)
                    }
                })
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

/// A single request routing rule.
///
/// All conditions are AND-ed; first matching rule wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsRequestRule {
    /// Conditions that must all be true.
    pub conditions: Vec<DnsCond>,
    /// Action to take when all conditions match.
    pub action: DnsRequestAction,
}

impl Serialize for DnsRequestRule {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        let simple = self.conditions.len() == 1
            && matches!(
                &self.conditions[0],
                DnsCond::Qname { .. }
                    | DnsCond::Sip { .. }
                    | DnsCond::ClashMode { .. }
                    | DnsCond::Qtype { .. }
                    | DnsCond::RuleSet { .. }
            );
        if simple {
            match &self.conditions[0] {
                DnsCond::Qname { not, matchers } => {
                    let mut domain = Vec::new();
                    let mut domain_suffix = Vec::new();
                    let mut domain_keyword = Vec::new();
                    let mut domain_regex = Vec::new();
                    for m in matchers {
                        match m {
                            DnsDomainMatcher::Full(v) => domain.push(v.as_str()),
                            DnsDomainMatcher::Suffix(v) => domain_suffix.push(v.as_str()),
                            DnsDomainMatcher::Keyword(v) => domain_keyword.push(v.as_str()),
                            DnsDomainMatcher::Regex(v) => domain_regex.push(v.as_str()),
                        }
                    }
                    if !domain.is_empty() {
                        map.serialize_entry("domain", &domain)?;
                    }
                    if !domain_suffix.is_empty() {
                        map.serialize_entry("domain_suffix", &domain_suffix)?;
                    }
                    if !domain_keyword.is_empty() {
                        map.serialize_entry("domain_keyword", &domain_keyword)?;
                    }
                    if !domain_regex.is_empty() {
                        map.serialize_entry("domain_regex", &domain_regex)?;
                    }
                    if *not {
                        map.serialize_entry("invert", not)?;
                    }
                }
                DnsCond::Sip { not, cidrs } => {
                    if !cidrs.is_empty() {
                        map.serialize_entry("source_ip_cidr", cidrs)?;
                    }
                    if *not {
                        map.serialize_entry("invert", not)?;
                    }
                }
                DnsCond::ClashMode { not, names } => {
                    if !names.is_empty() {
                        map.serialize_entry("clash_mode", names)?;
                    }
                    if *not {
                        map.serialize_entry("invert", not)?;
                    }
                }
                DnsCond::Qtype { not, types } => {
                    if !types.is_empty() {
                        map.serialize_entry("query_type", types)?;
                    }
                    if *not {
                        map.serialize_entry("invert", not)?;
                    }
                }
                DnsCond::RuleSet {
                    not,
                    tags,
                    ip_cidr_accept_empty,
                } => {
                    if !tags.is_empty() {
                        map.serialize_entry("rule_set", tags)?;
                    }
                    if *ip_cidr_accept_empty {
                        map.serialize_entry("rule_set_ip_cidr_accept_empty", ip_cidr_accept_empty)?;
                    }
                    if *not {
                        map.serialize_entry("invert", not)?;
                    }
                }
                _ => {}
            }
            match &self.action {
                DnsRequestAction::Upstream(s) => map.serialize_entry("server", s)?,
                DnsRequestAction::AsIs => map.serialize_entry("action", "as_is")?,
                action => serialize_reject(&mut map, action)?,
            }
        } else {
            if !self.conditions.is_empty() {
                map.serialize_entry("conditions", &self.conditions)?;
            }
            match &self.action {
                DnsRequestAction::Upstream(_) | DnsRequestAction::AsIs => {
                    map.serialize_entry("action", &self.action)?;
                }
                action => serialize_reject(&mut map, action)?,
            }
        }
        map.end()
    }
}

fn serialize_reject<M: SerializeMap>(
    map: &mut M,
    action: &DnsRequestAction,
) -> Result<(), M::Error> {
    map.serialize_entry("action", "reject")?;
    match action {
        DnsRequestAction::Answer(rcode) => map.serialize_entry("rcode", rcode),
        DnsRequestAction::Drop => map.serialize_entry("method", "drop"),
        _ => Ok(()),
    }
}

/// The flat matcher fields of a request rule or of a logical rule's child.
#[derive(Default)]
struct FlatMatchers {
    kind: Option<String>,
    mode: Option<String>,
    rules: Vec<LogicalChild>,
    names: Vec<DnsDomainMatcher>,
    source_ip_cidr: Vec<String>,
    clash_mode: Vec<String>,
    query_type: Vec<u16>,
    ip_version: Option<u8>,
    network: Vec<DnsNetwork>,
    port: Vec<u16>,
    preferred_by: Vec<String>,
    rule_set: Vec<String>,
    rule_set_ip_cidr_accept_empty: bool,
    invert: bool,
}

struct LogicalChild(FlatMatchers);

impl FlatMatchers {
    /// Reads the value of `key`; `false` leaves it to the caller.
    fn read<'de, A: MapAccess<'de>>(&mut self, key: &str, map: &mut A) -> Result<bool, A::Error> {
        let mut names = |matcher: fn(String) -> DnsDomainMatcher| {
            let values = map.next_value::<StringOrVec>()?.into_vec();
            self.names.extend(values.into_iter().map(matcher));
            Ok::<_, A::Error>(())
        };
        match key {
            "domain" => names(DnsDomainMatcher::Full)?,
            "domain_suffix" => names(DnsDomainMatcher::Suffix)?,
            "domain_keyword" => names(DnsDomainMatcher::Keyword)?,
            "domain_regex" => names(DnsDomainMatcher::Regex)?,
            "source_ip_cidr" => self.source_ip_cidr = map.next_value::<StringOrVec>()?.into_vec(),
            "clash_mode" => self.clash_mode = map.next_value::<StringOrVec>()?.into_vec(),
            "query_type" => self.query_type = map.next_value::<QtypeList>()?.0,
            "ip_version" => {
                self.ip_version = map.next_value()?;
                if !matches!(self.ip_version, None | Some(4 | 6)) {
                    return Err(serde::de::Error::custom(DNS_RULE_IP_VERSION));
                }
            }
            "network" => self.network = map.next_value::<OneOrMany<DnsNetwork>>()?.into_vec(),
            "port" => self.port = map.next_value::<OneOrMany<u16>>()?.into_vec(),
            "preferred_by" => self.preferred_by = map.next_value::<StringOrVec>()?.into_vec(),
            "rule_set" => self.rule_set = map.next_value::<StringOrVec>()?.into_vec(),
            "rule_set_ip_cidr_accept_empty" | "rule_set_ipcidr_accept_empty" => {
                self.rule_set_ip_cidr_accept_empty = map.next_value()?;
            }
            "invert" => self.invert = map.next_value()?,
            "type" => self.kind = map.next_value()?,
            "mode" => self.mode = map.next_value()?,
            "rules" => self.rules = map.next_value()?,
            "inbound" | "process_name" => return Err(serde::de::Error::custom(DNS_RULE_NO_FACT)),
            _ if key.starts_with('_') => {
                map.next_value::<IgnoredAny>()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The AND-ed conditions; empty without matcher fields.
    fn into_conditions(self) -> Result<Vec<DnsCond>, &'static str> {
        let mut out = Vec::new();
        if !self.names.is_empty() {
            out.push(DnsCond::Qname {
                not: false,
                matchers: self.names,
            });
        }
        if !self.source_ip_cidr.is_empty() {
            out.push(DnsCond::Sip {
                not: false,
                cidrs: self.source_ip_cidr,
            });
        }
        if !self.clash_mode.is_empty() {
            out.push(DnsCond::ClashMode {
                not: false,
                names: self.clash_mode,
            });
        }
        if !self.query_type.is_empty() {
            out.push(DnsCond::Qtype {
                not: false,
                types: self.query_type,
            });
        }
        if let Some(version) = self.ip_version {
            out.push(DnsCond::Qtype {
                not: false,
                types: vec![if version == 4 { 1 } else { 28 }],
            });
        }
        if !self.network.is_empty() {
            out.push(DnsCond::Network {
                not: false,
                networks: self.network,
            });
        }
        if !self.port.is_empty() {
            out.push(DnsCond::Port {
                not: false,
                ports: self.port,
            });
        }
        if !self.preferred_by.is_empty() {
            out.push(DnsCond::PreferredBy {
                not: false,
                names: self.preferred_by,
            });
        }
        if !self.rule_set.is_empty() {
            out.push(DnsCond::RuleSet {
                not: false,
                tags: self.rule_set,
                ip_cidr_accept_empty: self.rule_set_ip_cidr_accept_empty,
            });
        }
        match self.kind.as_deref() {
            None | Some("" | "default") if self.mode.is_none() && self.rules.is_empty() => {}
            Some("logical") if out.is_empty() && !self.rules.is_empty() => {
                let rules = self
                    .rules
                    .into_iter()
                    .map(|LogicalChild(child)| match child.into_conditions()? {
                        conditions if conditions.is_empty() => Err(EMPTY_DNS_RULE),
                        conditions => Ok(conditions),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                match self.mode.as_deref() {
                    Some("and") => out.extend(rules.into_iter().flatten()),
                    Some("or") => out.push(DnsCond::AnyOf { rules }),
                    _ => return Err(DNS_RULE_LOGICAL),
                }
            }
            _ => return Err(DNS_RULE_LOGICAL),
        }
        // `invert` negates the whole conjunction, not each condition (#65).
        if self.invert && !out.is_empty() {
            let negated_in_place = match out.as_mut_slice() {
                [
                    DnsCond::Qname { not, .. }
                    | DnsCond::Sip { not, .. }
                    | DnsCond::ClashMode { not, .. }
                    | DnsCond::Qtype { not, .. }
                    | DnsCond::Network { not, .. }
                    | DnsCond::Port { not, .. }
                    | DnsCond::PreferredBy { not, .. }
                    | DnsCond::RuleSet { not, .. },
                ] => {
                    *not = !*not;
                    true
                }
                _ => false,
            };
            if !negated_in_place {
                out = vec![DnsCond::NotAll { conditions: out }];
            }
        }
        Ok(out)
    }
}

impl<'de> Deserialize<'de> for LogicalChild {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ChildVisitor;

        impl<'de> Visitor<'de> for ChildVisitor {
            type Value = LogicalChild;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a DNS rule object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut child = FlatMatchers::default();
                while let Some(key) = map.next_key::<String>()? {
                    if !child.read(&key, &mut map)? {
                        return Err(serde::de::Error::custom(UNKNOWN_DNS_RULE_KEY));
                    }
                }
                Ok(LogicalChild(child))
            }
        }

        deserializer.deserialize_map(ChildVisitor)
    }
}

impl<'de> Deserialize<'de> for DnsRequestRule {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DnsRequestRuleVisitor;

        impl<'de> Visitor<'de> for DnsRequestRuleVisitor {
            type Value = DnsRequestRule;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a DNS request routing rule object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                use serde::de::Error;

                let mut flat = FlatMatchers::default();
                let mut server: Option<String> = None;
                let mut action: Option<serde_json::Value> = None;
                let mut method: Option<String> = None;
                let mut rcode: Option<DnsRcode> = None;
                let mut records = false;
                let mut conditions = StrictConditions::default();

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "server" => server = map.next_value()?,
                        "action" => action = map.next_value()?,
                        "method" => method = map.next_value()?,
                        "rcode" => rcode = map.next_value()?,
                        "answer" | "ns" | "extra" => {
                            let value = map.next_value::<serde_json::Value>()?;
                            records |= !(value.is_null()
                                || value.as_array().is_some_and(|items| items.is_empty()));
                        }
                        "conditions" => conditions = map.next_value()?,
                        _ => {
                            if !flat.read(&key, &mut map)? {
                                return Err(A::Error::custom(UNKNOWN_DNS_RULE_KEY));
                            }
                        }
                    }
                }

                let named = action
                    .as_ref()
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned);
                if records {
                    return Err(A::Error::custom(DNS_RULE_PREDEFINED_RECORDS));
                }
                let action = match (server, named.as_deref()) {
                    (None, Some("reject")) => match (method.as_deref(), rcode) {
                        (None | Some("" | "default"), None) => DnsRequestAction::Reject,
                        (None | Some("" | "default"), Some(rcode)) => {
                            DnsRequestAction::Answer(rcode)
                        }
                        (Some("drop"), None) => DnsRequestAction::Drop,
                        _ => return Err(A::Error::custom(DNS_RULE_REJECT_METHOD)),
                    },
                    (None, Some("predefined")) if method.is_none() => {
                        DnsRequestAction::Answer(rcode.unwrap_or(DnsRcode::NOERROR))
                    }
                    _ if method.is_some() || rcode.is_some() => {
                        return Err(A::Error::custom(DNS_RULE_ACTION_OPTION));
                    }
                    (Some(server), _) => DnsRequestAction::Upstream(server),
                    (None, Some("as_is" | "asis")) => DnsRequestAction::AsIs,
                    (None, _) => match action {
                        Some(action) => serde_json::from_value::<DnsRequestAction>(action)
                            .map_err(|_| A::Error::custom("unsupported DNS rule action"))?,
                        None => {
                            return Err(A::Error::custom("DNS rule requires server or action"));
                        }
                    },
                };

                let StrictConditions(conditions) = conditions;
                let invert = flat.invert;
                let flat = flat.into_conditions().map_err(A::Error::custom)?;
                // The router reads an empty condition list as "match every query".
                let conditions = match (conditions.is_empty(), flat.is_empty()) {
                    (true, true) => return Err(A::Error::custom(EMPTY_DNS_RULE)),
                    (true, false) => flat,
                    (false, true) if !invert => conditions,
                    (false, _) => return Err(A::Error::custom(MIXED_DNS_RULE)),
                };

                Ok(DnsRequestRule { conditions, action })
            }
        }

        deserializer.deserialize_map(DnsRequestRuleVisitor)
    }
}

/// A single response routing rule.
///
/// All conditions are AND-ed; first matching rule wins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WireDnsResponseRule")]
pub struct DnsResponseRule {
    /// Conditions that must all be true.
    pub conditions: Vec<DnsCond>,
    /// Action to take when all conditions match.
    pub action: DnsResponseAction,
}

#[derive(Deserialize)]
struct WireDnsResponseRule {
    conditions: StrictConditions,
    action: DnsResponseAction,
    #[serde(flatten)]
    unknown: BTreeMap<String, IgnoredAny>,
}

impl TryFrom<WireDnsResponseRule> for DnsResponseRule {
    type Error = &'static str;

    fn try_from(wire: WireDnsResponseRule) -> Result<Self, Self::Error> {
        if wire.unknown.keys().any(|key| !key.starts_with('_')) {
            return Err(UNKNOWN_DNS_RULE_KEY);
        }
        Ok(Self {
            conditions: wire.conditions.0,
            action: wire.action,
        })
    }
}

pub(super) fn default_dns_request_fallback() -> DnsRequestAction {
    DnsRequestAction::Upstream("default".to_string())
}

fn unset_dns_request_fallback() -> DnsRequestAction {
    DnsRequestAction::Upstream(String::new())
}

fn serialize_dns_final_action<S: serde::Serializer>(
    action: &DnsRequestAction,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match action {
        // `final` cannot carry reject options.
        DnsRequestAction::Reject | DnsRequestAction::Answer(_) | DnsRequestAction::Drop => {
            serializer.serialize_str("reject")
        }
        DnsRequestAction::AsIs => serializer.serialize_str("as_is"),
        DnsRequestAction::Upstream(s) => serializer.serialize_str(s),
    }
}

fn deserialize_dns_final_action<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<DnsRequestAction, D::Error> {
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(s) => Ok(DnsRequestAction::parse(&s)),
        other => serde_json::from_value::<DnsRequestAction>(other)
            .map_err(|_| serde::de::Error::custom("invalid dns.final action")),
    }
}

/// Request routing: rules + fallback action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsRequestRouting {
    /// Ordered list of rules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<DnsRequestRule>,
    /// Fallback action when no rule matches. Default: `Upstream("default")`.
    #[serde(
        rename = "final",
        alias = "fallback",
        default = "unset_dns_request_fallback",
        serialize_with = "serialize_dns_final_action",
        deserialize_with = "deserialize_dns_final_action"
    )]
    pub fallback: DnsRequestAction,
}

impl DnsRequestRouting {
    /// Whether a request rule matches the names a DNS server prefers.
    pub fn uses_preferred_by(&self) -> bool {
        let mut conditions = self.rules.iter().flat_map(|rule| &rule.conditions);
        conditions.any(|condition| {
            condition.any(&mut |inner| matches!(inner, DnsCond::PreferredBy { .. }))
        })
    }
}

impl Default for DnsRequestRouting {
    fn default() -> Self {
        Self {
            rules: vec![],
            fallback: default_dns_request_fallback(),
        }
    }
}

/// Response routing: rules + fallback action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsResponseRouting {
    /// Ordered list of rules.
    #[serde(default)]
    pub rules: Vec<DnsResponseRule>,
    /// Fallback action when no rule matches. Default: `Accept`.
    #[serde(default)]
    pub fallback: DnsResponseAction,
}

impl Default for DnsResponseRouting {
    fn default() -> Self {
        Self {
            rules: vec![],
            fallback: DnsResponseAction::Accept,
        }
    }
}

impl DnsResponseRouting {
    fn is_default(&self) -> bool {
        self.rules.is_empty() && self.fallback == DnsResponseAction::Accept
    }
}

impl DnsRouting {
    /// Return the active request routing rules.
    pub fn effective_request(&self) -> Cow<'_, DnsRequestRouting> {
        Cow::Borrowed(&self.request)
    }
}

/// Parse a QTYPE token (e.g. "a", "AAAA", "https", "65") into a `u16`.
///
/// Returns `None` for unrecognised names.
pub fn parse_qtype_token(s: &str) -> Option<u16> {
    let s = s.trim();
    if let Ok(n) = s.parse::<u16>() {
        return Some(n);
    }

    match s.to_ascii_uppercase().as_str() {
        "A" => Some(1),
        "AAAA" => Some(28),
        "CNAME" => Some(5),
        "MX" => Some(15),
        "TXT" => Some(16),
        "NS" => Some(2),
        "PTR" => Some(12),
        "SOA" => Some(6),
        "SRV" => Some(33),
        "HTTPS" => Some(65),
        "SVCB" => Some(64),
        "ANY" | "*" => Some(255),
        _ => None,
    }
}
