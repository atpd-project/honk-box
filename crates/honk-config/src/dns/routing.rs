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

/// Request action: what to do with the DNS query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsRequestAction {
    /// Drop the query — return empty success answer.
    Reject,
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
    /// Whole-conjunction negation (`!(c1 && c2 && ...)`), used for sing-box
    /// multi-field `invert: true` DNS rules (#65).
    NotAll {
        /// Inner conditions that are AND-ed, then the conjunction is negated.
        conditions: Vec<DnsCond>,
    },
}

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
                DnsRequestAction::Reject => map.serialize_entry("action", "reject")?,
                DnsRequestAction::AsIs => map.serialize_entry("action", "as_is")?,
                DnsRequestAction::Upstream(s) => map.serialize_entry("server", s)?,
            }
        } else {
            if !self.conditions.is_empty() {
                map.serialize_entry("conditions", &self.conditions)?;
            }
            map.serialize_entry("action", &self.action)?;
        }
        map.end()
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
                let mut domain = Vec::new();
                let mut domain_suffix = Vec::new();
                let mut domain_keyword = Vec::new();
                let mut domain_regex = Vec::new();
                let mut source_ip_cidr = Vec::new();
                let mut clash_mode = Vec::new();
                let mut rule_set = Vec::new();
                let mut rule_set_ip_cidr_accept_empty = false;
                let mut query_type = Vec::new();
                let mut invert = false;
                let mut server: Option<String> = None;
                let mut action_val: Option<serde_json::Value> = None;
                let mut conditions = StrictConditions::default();

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "domain" => domain = map.next_value::<StringOrVec>()?.into_vec(),
                        "domain_suffix" => {
                            domain_suffix = map.next_value::<StringOrVec>()?.into_vec();
                        }
                        "domain_keyword" => {
                            domain_keyword = map.next_value::<StringOrVec>()?.into_vec();
                        }
                        "domain_regex" => {
                            domain_regex = map.next_value::<StringOrVec>()?.into_vec();
                        }
                        "source_ip_cidr" => {
                            source_ip_cidr = map.next_value::<StringOrVec>()?.into_vec();
                        }
                        "clash_mode" => clash_mode = map.next_value::<StringOrVec>()?.into_vec(),
                        "rule_set" => rule_set = map.next_value::<StringOrVec>()?.into_vec(),
                        "rule_set_ip_cidr_accept_empty" | "rule_set_ipcidr_accept_empty" => {
                            rule_set_ip_cidr_accept_empty = map.next_value()?;
                        }
                        "query_type" => query_type = map.next_value::<QtypeList>()?.0,
                        "invert" => invert = map.next_value()?,
                        "server" => server = map.next_value()?,
                        "action" => action_val = map.next_value()?,
                        "conditions" => conditions = map.next_value()?,
                        _ if key.starts_with('_') => {
                            let _ = map.next_value::<IgnoredAny>()?;
                        }
                        _ => return Err(serde::de::Error::custom(UNKNOWN_DNS_RULE_KEY)),
                    }
                }

                let action = if let Some(server) = server {
                    DnsRequestAction::Upstream(server)
                } else if let Some(action) = action_val {
                    match action {
                        serde_json::Value::String(s) if s == "reject" => DnsRequestAction::Reject,
                        serde_json::Value::String(s) if s == "predefined" => {
                            return Err(serde::de::Error::custom(
                                "DNS rule action 'predefined' is not yet supported by honk-box; use 'reject' or route to a server instead",
                            ));
                        }
                        serde_json::Value::String(s) if s == "as_is" || s == "asis" => {
                            DnsRequestAction::AsIs
                        }
                        other => serde_json::from_value::<DnsRequestAction>(other)
                            .map_err(|_| serde::de::Error::custom("unsupported DNS rule action"))?,
                    }
                } else {
                    return Err(serde::de::Error::custom(
                        "DNS rule requires server or action",
                    ));
                };

                let StrictConditions(conditions) = conditions;
                let flat = {
                    let mut out = Vec::new();
                    let mut matchers = Vec::new();
                    for v in domain {
                        matchers.push(DnsDomainMatcher::Full(v));
                    }
                    for v in domain_suffix {
                        matchers.push(DnsDomainMatcher::Suffix(v));
                    }
                    for v in domain_keyword {
                        matchers.push(DnsDomainMatcher::Keyword(v));
                    }
                    for v in domain_regex {
                        matchers.push(DnsDomainMatcher::Regex(v));
                    }
                    let field_count = usize::from(!matchers.is_empty())
                        + usize::from(!source_ip_cidr.is_empty())
                        + usize::from(!clash_mode.is_empty())
                        + usize::from(!query_type.is_empty())
                        + usize::from(!rule_set.is_empty());
                    // Sing-box `invert: true` negates the whole rule conjunction
                    // `!(c1 && c2 && ...)`, not each condition independently (#65).
                    let leaf_not = invert && field_count == 1;
                    if !matchers.is_empty() {
                        out.push(DnsCond::Qname {
                            not: leaf_not,
                            matchers,
                        });
                    }
                    if !source_ip_cidr.is_empty() {
                        out.push(DnsCond::Sip {
                            not: leaf_not,
                            cidrs: source_ip_cidr,
                        });
                    }
                    if !clash_mode.is_empty() {
                        out.push(DnsCond::ClashMode {
                            not: leaf_not,
                            names: clash_mode,
                        });
                    }
                    if !query_type.is_empty() {
                        out.push(DnsCond::Qtype {
                            not: leaf_not,
                            types: query_type,
                        });
                    }
                    if !rule_set.is_empty() {
                        out.push(DnsCond::RuleSet {
                            not: leaf_not,
                            tags: rule_set,
                            ip_cidr_accept_empty: rule_set_ip_cidr_accept_empty,
                        });
                    }
                    if invert && field_count > 1 {
                        vec![DnsCond::NotAll { conditions: out }]
                    } else {
                        out
                    }
                };
                // The router reads an empty condition list as "match every query".
                let conditions = match (conditions.is_empty(), flat.is_empty()) {
                    (true, true) => return Err(serde::de::Error::custom(EMPTY_DNS_RULE)),
                    (true, false) => flat,
                    (false, true) if !invert => conditions,
                    (false, _) => return Err(serde::de::Error::custom(MIXED_DNS_RULE)),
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
        DnsRequestAction::Reject => serializer.serialize_str("reject"),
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
