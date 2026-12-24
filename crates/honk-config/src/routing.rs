mod action_reasons;

pub(crate) use action_reasons::{
    ROUTE_ACTION_REQUIRES_OUTBOUND, ROUTE_RULE_REQUIRES_OUTBOUND_OR_ACTION, SNIFF_MUST_OR_MARK,
    SNIFF_OVERRIDE_DESTINATION, SNIFF_TIMEOUT, SNIFF_UNKNOWN_SNIFFER, UNSUPPORTED_ROUTE_ACTION,
    action_option_reason, action_outbound_conflict_reason, action_rule_reason,
};

use std::collections::BTreeMap;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

/// skb mark bits reserved for datapath classification and pending decisions.
pub const DATAPATH_RESERVED_MARK_MASK: u32 = 0xc000_0000;

/// Maximum nesting depth for top-level `"type": "logical"` routing rules
/// (matches `sing-box` `maxLogicalRuleDepth`).
pub const MAX_LOGICAL_RULE_DEPTH: usize = 16;

/// Logical combinator mode for `"type": "logical"` routing rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogicalMode {
    And,
    Or,
}

impl LogicalMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::And => "and",
            Self::Or => "or",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "and" => Some(Self::And),
            "or" => Some(Self::Or),
            _ => None,
        }
    }
}

/// A routing rule that matches traffic and sends it to an outbound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutingRule {
    pub name: String,
    /// Match conditions
    pub condition: RoutingCondition,
    /// Outbound target
    pub outbound: RoutingOutbound,
    /// Priority (lower = higher priority)
    pub priority: u32,
    /// If true, this is a terminal "must" rule: matching it selects the
    /// outbound and tells the control plane to skip TLS/HTTP sniffing.
    pub must: bool,
    /// fwmark to set on matched connections (0 = no mark).
    pub mark: u32,
}

/// A sing-box `"action": "sniff"` rule. It selects no outbound: a flow that
/// reaches it is sniffed, and only later rules see the result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SniffRule {
    pub name: String,
    pub condition: RoutingCondition,
    pub priority: u32,
    /// How many [`RoutingConfig::rules`] entries are configured before it.
    pub position: usize,
    /// Protocols to look for; empty means every supported one.
    pub sniffer: Vec<String>,
    pub timeout_ms: Option<u64>,
}

/// The first payload is held back while honk sniffs, so the wait stays bounded.
const MAX_SNIFF_TIMEOUT_MS: u64 = 10_000;

/// sing-box's inbound and rule spellings of a per-flow destination override.
const SNIFF_OVERRIDE_KEYS: &[&str] = &["sniff_override_destination", "override_destination"];

/// `sniffer` names, as in sing-box. The position is the protocol's bit in
/// compiled `protocol` matchers.
pub const SNIFFED_PROTOCOLS: &[&str] = &[
    "quic",
    "dns",
    "stun",
    "dtls",
    "ntp",
    "bittorrent",
    "tls",
    "http",
    "ssh",
    "rdp",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct WireCondition {
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    domain: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    domain_suffix: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    domain_keyword: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    domain_regex: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    ip_cidr: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    source_ip_cidr: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_scalar_list"
    )]
    port: Vec<String>,
    #[serde(default, skip_serializing, deserialize_with = "deser_string_or_list")]
    port_range: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_scalar_list"
    )]
    source_port: Vec<String>,
    #[serde(default, skip_serializing, deserialize_with = "deser_string_or_list")]
    source_port_range: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    protocol: Vec<String>,
    #[serde(default, skip_serializing, deserialize_with = "deser_string_or_list")]
    network: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    process_name: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    mac: Vec<String>,
    #[serde(default, skip_serializing, deserialize_with = "deser_string_or_list")]
    source_mac_address: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_scalar_list"
    )]
    ip_version: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_scalar_list"
    )]
    dscp: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    clash_mode: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    inbound: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    inbound_type: Vec<String>,
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    auth_user: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_scalar_list"
    )]
    user_id: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_scalar_list"
    )]
    android_user: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    package_name: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    process_path: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    process_path_regex: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    package_name_regex: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    domain_is_ech: bool,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    interface_name: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    user: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    client: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    rule_set: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    rule_set_ip_cidr_match_source: bool,
    #[serde(default, skip_serializing)]
    ip_is_private: bool,
    #[serde(default, skip_serializing)]
    source_ip_is_private: bool,
    /// Keys no field above claims. Ignoring one would widen the rule.
    #[serde(flatten, skip_serializing)]
    unknown: BTreeMap<String, IgnoredAny>,
}

/// The loader keeps operator-supplied names out of its errors, so this names
/// the command that prints them.
pub(crate) const UNKNOWN_ROUTE_RULE_KEY: &str =
    "a route rule has an unsupported key; `honk-box check` names it";

const PRIVATE_IP_CIDRS: &[&str] = &[
    "10.0.0.0/8",
    "100.64.0.0/10",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "::1/128",
    "fc00::/7",
    "fe80::/10",
];

fn normalize_port_range(raw: String) -> String {
    raw.trim().replace(':', "-")
}

fn deser_string_or_list<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => Ok(vec![s]),
        serde_json::Value::Array(items) => items
            .into_iter()
            .map(|v| match v {
                serde_json::Value::String(s) => Ok(s),
                _ => Err(serde::de::Error::custom(
                    "rule condition entries must be strings",
                )),
            })
            .collect(),
        _ => Err(serde::de::Error::custom(
            "rule condition must be a string or array of strings",
        )),
    }
}

fn deser_scalar_list<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => Ok(vec![s]),
        serde_json::Value::Number(n) => Ok(vec![n.to_string()]),
        serde_json::Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    serde_json::Value::String(s) => out.push(s),
                    serde_json::Value::Number(n) => out.push(n.to_string()),
                    _ => {
                        return Err(serde::de::Error::custom(
                            "rule condition entries must be strings or integers",
                        ));
                    }
                }
            }
            Ok(out)
        }
        _ => Err(serde::de::Error::custom(
            "rule condition must be a string, integer, or array",
        )),
    }
}

impl WireCondition {
    fn from_positive(c: &RoutingCondition) -> Self {
        Self {
            domain: c.domain.clone(),
            domain_suffix: c.domain_suffix.clone(),
            domain_keyword: c.domain_keyword.clone(),
            domain_regex: c.domain_regex.clone(),
            ip_cidr: c.ip.clone(),
            source_ip_cidr: c.source_ip.clone(),
            port: c.port.clone(),
            port_range: Vec::new(),
            source_port: c.source_port.clone(),
            source_port_range: Vec::new(),
            protocol: c.protocol.clone(),
            network: Vec::new(),
            process_name: c.process_name.clone(),
            mac: c.mac.clone(),
            source_mac_address: Vec::new(),
            ip_version: c.ip_version.clone(),
            dscp: c.dscp.clone(),
            clash_mode: c.clash_mode.clone(),
            inbound: c.inbound.clone(),
            inbound_type: c.inbound_type.clone(),
            auth_user: c.auth_user.clone(),
            user_id: c.user_id.clone(),
            android_user: c.android_user.clone(),
            package_name: c.package_name.clone(),
            process_path: c.process_path.clone(),
            process_path_regex: c.process_path_regex.clone(),
            package_name_regex: c.package_name_regex.clone(),
            domain_is_ech: c.domain_is_ech,
            interface_name: c.interface_name.clone(),
            user: c.user.clone(),
            client: c.client.clone(),
            rule_set: c.rule_set.clone(),
            rule_set_ip_cidr_match_source: c.rule_set_ip_cidr_match_source,
            ip_is_private: false,
            source_ip_is_private: false,
            unknown: BTreeMap::new(),
        }
    }

    fn from_not(c: &RoutingNotCondition) -> Self {
        Self {
            domain: c.domain.clone(),
            domain_suffix: c.domain_suffix.clone(),
            domain_keyword: c.domain_keyword.clone(),
            domain_regex: c.domain_regex.clone(),
            ip_cidr: c.ip.clone(),
            source_ip_cidr: c.source_ip.clone(),
            port: c.port.clone(),
            port_range: Vec::new(),
            source_port: c.source_port.clone(),
            source_port_range: Vec::new(),
            protocol: c.protocol.clone(),
            network: Vec::new(),
            process_name: c.process_name.clone(),
            mac: c.mac.clone(),
            source_mac_address: Vec::new(),
            ip_version: c.ip_version.clone(),
            dscp: c.dscp.clone(),
            clash_mode: c.clash_mode.clone(),
            inbound: c.inbound.clone(),
            inbound_type: c.inbound_type.clone(),
            auth_user: c.auth_user.clone(),
            user_id: c.user_id.clone(),
            android_user: c.android_user.clone(),
            package_name: c.package_name.clone(),
            process_path: c.process_path.clone(),
            process_path_regex: c.process_path_regex.clone(),
            package_name_regex: c.package_name_regex.clone(),
            domain_is_ech: c.domain_is_ech,
            interface_name: c.interface_name.clone(),
            user: c.user.clone(),
            client: c.client.clone(),
            rule_set: c.rule_set.clone(),
            rule_set_ip_cidr_match_source: c.rule_set_ip_cidr_match_source,
            ip_is_private: false,
            source_ip_is_private: false,
            unknown: BTreeMap::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.domain.is_empty()
            && self.domain_suffix.is_empty()
            && self.domain_keyword.is_empty()
            && self.domain_regex.is_empty()
            && self.ip_cidr.is_empty()
            && self.source_ip_cidr.is_empty()
            && self.port.is_empty()
            && self.port_range.is_empty()
            && self.source_port.is_empty()
            && self.source_port_range.is_empty()
            && self.protocol.is_empty()
            && self.network.is_empty()
            && self.process_name.is_empty()
            && self.mac.is_empty()
            && self.source_mac_address.is_empty()
            && self.ip_version.is_empty()
            && self.dscp.is_empty()
            && self.clash_mode.is_empty()
            && self.inbound.is_empty()
            && self.inbound_type.is_empty()
            && self.auth_user.is_empty()
            && self.user_id.is_empty()
            && self.android_user.is_empty()
            && self.package_name.is_empty()
            && self.process_path.is_empty()
            && self.process_path_regex.is_empty()
            && self.package_name_regex.is_empty()
            && !self.domain_is_ech
            && self.interface_name.is_empty()
            && self.user.is_empty()
            && self.client.is_empty()
            && self.rule_set.is_empty()
            && !self.ip_is_private
            && !self.source_ip_is_private
    }

    fn normalize_sing_box_fields(&mut self) {
        self.protocol.append(&mut self.network);
        self.port
            .extend(self.port_range.drain(..).map(normalize_port_range));
        self.source_port
            .extend(self.source_port_range.drain(..).map(normalize_port_range));
        self.mac.append(&mut self.source_mac_address);
        if self.ip_is_private {
            for cidr in PRIVATE_IP_CIDRS {
                if !self.ip_cidr.iter().any(|c| c == cidr) {
                    self.ip_cidr.push((*cidr).to_owned());
                }
            }
        }
        if self.source_ip_is_private {
            for cidr in PRIVATE_IP_CIDRS {
                if !self.source_ip_cidr.iter().any(|c| c == cidr) {
                    self.source_ip_cidr.push((*cidr).to_owned());
                }
            }
        }
    }

    fn into_positive(mut self) -> RoutingCondition {
        self.normalize_sing_box_fields();
        RoutingCondition {
            domain: self.domain,
            domain_suffix: self.domain_suffix,
            domain_keyword: self.domain_keyword,
            domain_regex: self.domain_regex,
            ip: self.ip_cidr,
            source_ip: self.source_ip_cidr,
            port: self.port,
            source_port: self.source_port,
            protocol: self.protocol,
            process_name: self.process_name,
            mac: self.mac,
            ip_version: self.ip_version,
            dscp: self.dscp,
            clash_mode: self.clash_mode,
            inbound: self.inbound,
            inbound_type: self.inbound_type,
            auth_user: self.auth_user,
            user_id: self.user_id,
            android_user: self.android_user,
            package_name: self.package_name,
            process_path: self.process_path,
            process_path_regex: self.process_path_regex,
            package_name_regex: self.package_name_regex,
            domain_is_ech: self.domain_is_ech,
            interface_name: self.interface_name,
            user: self.user,
            client: self.client,
            rule_set: self.rule_set,
            rule_set_ip_cidr_match_source: self.rule_set_ip_cidr_match_source,
            invert: false,
            not: RoutingNotCondition::default(),
            logical_mode: None,
            logical_rules: Vec::new(),
        }
    }

    fn into_not(mut self) -> RoutingNotCondition {
        self.normalize_sing_box_fields();
        RoutingNotCondition {
            domain: self.domain,
            domain_suffix: self.domain_suffix,
            domain_keyword: self.domain_keyword,
            domain_regex: self.domain_regex,
            ip: self.ip_cidr,
            source_ip: self.source_ip_cidr,
            port: self.port,
            source_port: self.source_port,
            protocol: self.protocol,
            process_name: self.process_name,
            mac: self.mac,
            ip_version: self.ip_version,
            dscp: self.dscp,
            clash_mode: self.clash_mode,
            inbound: self.inbound,
            inbound_type: self.inbound_type,
            auth_user: self.auth_user,
            user_id: self.user_id,
            android_user: self.android_user,
            package_name: self.package_name,
            process_path: self.process_path,
            process_path_regex: self.process_path_regex,
            package_name_regex: self.package_name_regex,
            domain_is_ech: self.domain_is_ech,
            interface_name: self.interface_name,
            user: self.user,
            client: self.client,
            rule_set: self.rule_set,
            rule_set_ip_cidr_match_source: self.rule_set_ip_cidr_match_source,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct WireLogicalSubRule {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    rule_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rules: Vec<WireLogicalSubRule>,
    #[serde(flatten)]
    cond: WireCondition,
    #[serde(default, skip_serializing_if = "WireCondition::is_empty")]
    not: WireCondition,
    #[serde(default, skip_serializing_if = "is_false")]
    invert: bool,
}

impl WireLogicalSubRule {
    fn from_condition(condition: &RoutingCondition) -> Self {
        if let Some(mode) = condition.logical_mode {
            Self {
                rule_type: Some("logical".to_owned()),
                mode: Some(mode.as_str().to_owned()),
                rules: condition
                    .logical_rules
                    .iter()
                    .map(Self::from_condition)
                    .collect(),
                cond: WireCondition::default(),
                not: WireCondition::default(),
                invert: condition.invert,
            }
        } else {
            Self {
                rule_type: None,
                mode: None,
                rules: Vec::new(),
                cond: WireCondition::from_positive(condition),
                not: WireCondition::from_not(&condition.not),
                invert: condition.invert,
            }
        }
    }

    fn collect_unknown_keys(&self, prefix: &str, out: &mut Vec<String>) {
        for key in self.cond.unknown.keys().filter(|k| !k.starts_with('_')) {
            out.push(format!("{prefix}{key}"));
        }
        for key in self.not.unknown.keys().filter(|k| !k.starts_with('_')) {
            out.push(format!("{prefix}not.{key}"));
        }
        for (idx, child) in self.rules.iter().enumerate() {
            child.collect_unknown_keys(&format!("{prefix}rules[{idx}]."), out);
        }
    }

    fn into_condition(self, depth: usize) -> Result<RoutingCondition, &'static str> {
        if depth > MAX_LOGICAL_RULE_DEPTH {
            return Err("logical rule nested deeper than 16");
        }
        let mut unknown = Vec::new();
        self.collect_unknown_keys("", &mut unknown);
        if !unknown.is_empty() {
            return Err(UNKNOWN_ROUTE_RULE_KEY);
        }
        match self.rule_type.as_deref() {
            Some("logical") => {
                let mode = self
                    .mode
                    .as_deref()
                    .and_then(LogicalMode::parse)
                    .ok_or("logical rule requires mode 'and' or 'or'")?;
                if self.rules.is_empty() {
                    return Err("logical rule requires non-empty 'rules' array");
                }
                if !self.cond.is_empty() || !self.not.is_empty() {
                    return Err("logical rule cannot mix match fields with 'rules'");
                }
                let mut children = Vec::with_capacity(self.rules.len());
                for child in self.rules {
                    children.push(child.into_condition(depth + 1)?);
                }
                Ok(RoutingCondition {
                    logical_mode: Some(mode),
                    logical_rules: children,
                    invert: self.invert,
                    ..Default::default()
                })
            }
            None | Some("default") => {
                if self.mode.is_some() || !self.rules.is_empty() {
                    return Err("route rule 'mode'/'rules' require type 'logical'");
                }
                let mut condition = self.cond.into_positive();
                condition.invert = self.invert;
                if !self.not.is_empty() {
                    condition.not = self.not.into_not();
                }
                Ok(condition)
            }
            Some(_) => Err("unsupported route rule type"),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct WireRule {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    rule_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rules: Vec<WireLogicalSubRule>,
    #[serde(flatten)]
    cond: WireCondition,
    #[serde(default, skip_serializing_if = "WireCondition::is_empty")]
    not: WireCondition,
    #[serde(default, skip_serializing_if = "is_false")]
    invert: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    outbound: Option<RoutingOutbound>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    sniffer: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    timeout: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    priority: u32,
    #[serde(default, skip_serializing_if = "is_false")]
    must: bool,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    mark: u32,
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

enum ParsedWireRule {
    Rule(Box<RoutingRule>),
    /// `position` is filled in by the caller, which knows the kept rules.
    Sniff(Box<SniffRule>),
    /// sing-box action with no honk-box routing equivalent; carries the
    /// action name so the drop can be reported instead of silent.
    ///
    /// Bare `resolve`/`hijack-dns`/`route-options` rules stay a warning, not
    /// an error: they appear in nearly every sing-box template, and honk
    /// intercepts DNS at the gateway/TUN layer, so the bare forms are close
    /// to no-ops. Anything
    /// that would change behaviour beyond that — action option fields, or
    /// an action combined with `outbound` — fails closed in `into_parsed`.
    ActionOnly(&'static str),
}

/// sing-box route-rule action option fields without a honk equivalent:
/// carrying one must fail closed instead of dropping with the rule. The
/// `sniff` options are [`WireRule`] fields, accepted on that action only.
const ACTION_OPTION_KEYS: &[&str] = &[
    // resolve
    "strategy",
    "disable_cache",
    "disable_expire",
    "rewrite_ttl",
    "client_subnet",
    // route / route-options
    "override_address",
    "override_port",
    "network_strategy",
    "network_type",
    "fallback_network_type",
    "fallback_delay",
    "udp_connect",
    "udp_timeout",
    // reject
    "method",
    "no_drop",
];

impl WireRule {
    fn from_rule(rule: &RoutingRule) -> Self {
        if let Some(mode) = rule.condition.logical_mode {
            Self {
                name: rule.name.clone(),
                rule_type: Some("logical".to_owned()),
                mode: Some(mode.as_str().to_owned()),
                rules: rule
                    .condition
                    .logical_rules
                    .iter()
                    .map(WireLogicalSubRule::from_condition)
                    .collect(),
                cond: WireCondition::default(),
                not: WireCondition::default(),
                invert: rule.condition.invert,
                outbound: Some(rule.outbound.clone()),
                action: None,
                sniffer: Vec::new(),
                timeout: None,
                priority: rule.priority,
                must: rule.must,
                mark: rule.mark,
            }
        } else {
            let pos = WireCondition::from_positive(&rule.condition);
            let neg = WireCondition::from_not(&rule.condition.not);
            Self {
                name: rule.name.clone(),
                rule_type: None,
                mode: None,
                rules: Vec::new(),
                cond: pos,
                not: neg,
                invert: rule.condition.invert,
                outbound: Some(rule.outbound.clone()),
                action: None,
                sniffer: Vec::new(),
                timeout: None,
                priority: rule.priority,
                must: rule.must,
                mark: rule.mark,
            }
        }
    }

    fn from_sniff_rule(rule: &SniffRule) -> Self {
        let WireLogicalSubRule {
            rule_type,
            mode,
            rules,
            cond,
            not,
            invert,
        } = WireLogicalSubRule::from_condition(&rule.condition);
        Self {
            name: rule.name.clone(),
            rule_type,
            mode,
            rules,
            cond,
            not,
            invert,
            outbound: None,
            action: Some("sniff".to_owned()),
            sniffer: rule.sniffer.clone(),
            timeout: rule.timeout_ms.map(|ms| format!("{ms}ms")),
            priority: rule.priority,
            must: false,
            mark: 0,
        }
    }

    fn has_sniff_options(&self) -> bool {
        !self.sniffer.is_empty() || self.timeout.is_some()
    }

    fn into_sniff_rule(self) -> Result<SniffRule, String> {
        if SNIFF_OVERRIDE_KEYS
            .iter()
            .any(|key| self.cond.unknown.contains_key(*key))
        {
            return Err(SNIFF_OVERRIDE_DESTINATION.to_owned());
        }
        if self.must || self.mark != 0 {
            return Err(SNIFF_MUST_OR_MARK.to_owned());
        }
        if self
            .sniffer
            .iter()
            .any(|name| !SNIFFED_PROTOCOLS.contains(&name.as_str()))
        {
            return Err(SNIFF_UNKNOWN_SNIFFER.to_owned());
        }
        let timeout_ms = self
            .timeout
            .as_deref()
            .map(|raw| {
                crate::types::parse_duration_ms(raw)
                    .filter(|ms| (1..=MAX_SNIFF_TIMEOUT_MS).contains(ms))
                    .ok_or_else(|| SNIFF_TIMEOUT.to_owned())
            })
            .transpose()?;
        let condition = WireLogicalSubRule {
            rule_type: self.rule_type,
            mode: self.mode,
            rules: self.rules,
            cond: self.cond,
            not: self.not,
            invert: self.invert,
        }
        .into_condition(0)
        .map_err(str::to_owned)?;
        Ok(SniffRule {
            name: self.name,
            condition,
            priority: self.priority,
            position: 0,
            sniffer: self.sniffer,
            timeout_ms,
        })
    }

    fn dropped_action(&self) -> Option<&'static str> {
        let action = self.action.as_deref()?;
        ["resolve", "hijack-dns", "route-options"]
            .into_iter()
            .find(|name| self.outbound.is_none() && *name == action)
    }

    fn unknown_keys(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .cond
            .unknown
            .keys()
            .filter(|key| !key.starts_with('_'))
            .cloned()
            .chain(
                self.not
                    .unknown
                    .keys()
                    .filter(|key| !key.starts_with('_'))
                    .map(|key| format!("not.{key}")),
            )
            .collect();
        for (idx, child) in self.rules.iter().enumerate() {
            child.collect_unknown_keys(&format!("rules[{idx}]."), &mut out);
        }
        if self.action.as_deref() != Some("sniff") {
            if !self.sniffer.is_empty() {
                out.push("sniffer".to_owned());
            }
            if self.timeout.is_some() {
                out.push("timeout".to_owned());
            }
        }
        out
    }

    fn into_parsed(self) -> Result<ParsedWireRule, String> {
        if let Some(action) = self.action.as_deref() {
            // Validate first so error messages only ever name known actions,
            // never an operator-supplied value.
            if !matches!(
                action,
                "route"
                    | "reject"
                    | "direct"
                    | "sniff"
                    | "resolve"
                    | "hijack-dns"
                    | "route-options"
            ) {
                return Err(UNSUPPORTED_ROUTE_ACTION.to_owned());
            }
            if ACTION_OPTION_KEYS
                .iter()
                .any(|option| self.cond.unknown.contains_key(*option))
                || (action != "sniff" && self.has_sniff_options())
            {
                return Err(action_option_reason(action).to_owned());
            }
            match (action, self.outbound.is_some()) {
                ("route", true) | ("reject" | "direct", false) => {}
                ("route", false) => {
                    return Err(ROUTE_ACTION_REQUIRES_OUTBOUND.to_owned());
                }
                ("sniff", false) => {
                    return self
                        .into_sniff_rule()
                        .map(|rule| ParsedWireRule::Sniff(Box::new(rule)));
                }
                ("resolve" | "hijack-dns" | "route-options", false) => {
                    let action = self.dropped_action().expect("known action-only rule");
                    return Ok(ParsedWireRule::ActionOnly(action));
                }
                (
                    "sniff" | "resolve" | "hijack-dns" | "route-options" | "reject" | "direct",
                    true,
                ) => {
                    return Err(action_outbound_conflict_reason(action).to_owned());
                }
                _ => return Err(UNSUPPORTED_ROUTE_ACTION.to_owned()),
            }
        }
        if self.has_sniff_options() || !self.unknown_keys().is_empty() {
            return Err(UNKNOWN_ROUTE_RULE_KEY.to_owned());
        }
        let outbound = match (self.outbound, self.action.as_deref()) {
            (Some(out), _) => out,
            (None, Some("reject")) => RoutingOutbound::Simple("block".to_owned()),
            (None, Some("direct")) => RoutingOutbound::Simple("direct".to_owned()),
            (None, _) => return Err(ROUTE_RULE_REQUIRES_OUTBOUND_OR_ACTION.to_owned()),
        };
        let condition = WireLogicalSubRule {
            rule_type: self.rule_type,
            mode: self.mode,
            rules: self.rules,
            cond: self.cond,
            not: self.not,
            invert: self.invert,
        }
        .into_condition(0)
        .map_err(str::to_owned)?;
        Ok(ParsedWireRule::Rule(Box::new(RoutingRule {
            name: self.name,
            condition,
            outbound,
            priority: self.priority,
            must: self.must,
            mark: self.mark,
        })))
    }
}

/// Keys of one `route.rules[]` entry that honk does not support. Empty for a
/// rule the loader drops with a warning, or one that fails to decode at all.
/// A dropped-action rule carrying an action option fails closed instead of
/// dropping, so its keys are named like any other unsupported key.
pub(crate) fn unknown_rule_keys(rule: &serde_json::Value) -> Vec<String> {
    WireRule::deserialize(rule)
        .ok()
        .filter(|wire| {
            wire.dropped_action().is_none()
                || wire.has_sniff_options()
                || ACTION_OPTION_KEYS
                    .iter()
                    .any(|option| wire.cond.unknown.contains_key(*option))
        })
        .map(|wire| wire.unknown_keys())
        .unwrap_or_default()
}

impl Serialize for RoutingRule {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        WireRule::from_rule(self).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for RoutingRule {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = WireRule::deserialize(deserializer)?;
        match wire.into_parsed().map_err(serde::de::Error::custom)? {
            ParsedWireRule::Rule(rule) => Ok(*rule),
            ParsedWireRule::Sniff(_) | ParsedWireRule::ActionOnly(_) => {
                Err(serde::de::Error::custom(
                    "action-only rule cannot be deserialized as standalone RoutingRule",
                ))
            }
        }
    }
}

/// Conditions for matching traffic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RoutingCondition {
    #[serde(default)]
    pub domain: Vec<String>,
    #[serde(default)]
    pub domain_suffix: Vec<String>,
    #[serde(default)]
    pub domain_keyword: Vec<String>,
    #[serde(default)]
    pub domain_regex: Vec<String>,
    #[serde(default)]
    pub ip: Vec<String>,
    #[serde(default)]
    pub source_ip: Vec<String>,
    #[serde(default)]
    pub port: Vec<String>,
    #[serde(default)]
    pub source_port: Vec<String>,
    #[serde(default)]
    pub protocol: Vec<String>,
    #[serde(default)]
    pub process_name: Vec<String>,
    #[serde(default)]
    pub mac: Vec<String>,
    #[serde(default)]
    pub ip_version: Vec<String>,
    #[serde(default)]
    pub dscp: Vec<String>,
    /// Active Clash mode names (`clash_mode(...)`), matched case-insensitively.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clash_mode: Vec<String>,
    /// Inbound listener tags (`inbound(...)`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inbound: Vec<String>,
    /// Inbound listener types (`inbound_type(...)`), matched case-insensitively.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inbound_type: Vec<String>,
    /// Authenticated inbound user names (`auth_user(...)`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub auth_user: Vec<String>,
    /// Process numeric user IDs (`user_id` / `uid`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_id: Vec<String>,
    /// Android multi-user profile IDs (`android_user`, derived as `uid / 100000`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub android_user: Vec<String>,
    /// Android application package names (`package_name`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package_name: Vec<String>,
    /// Process executable paths (`process_path`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub process_path: Vec<String>,
    /// Process executable path regular expressions (`process_path_regex`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub process_path_regex: Vec<String>,
    /// Android application package name regular expressions (`package_name_regex`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package_name_regex: Vec<String>,
    /// Match TLS connections carrying an ECH extension (`domain_is_ech`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub domain_is_ech: bool,
    /// Network interface names (`interface_name`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interface_name: Vec<String>,
    /// OS process user names (`user`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user: Vec<String>,
    /// Sniffed protocol client identifiers (`client`, e.g. `chromium`/`quic-go`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub client: Vec<String>,
    /// `sing-box` rule-set tags (`rule_set: ["geosite-cn", ...]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rule_set: Vec<String>,
    /// Match `ip_cidr` inside referenced `rule_set`s against source IP instead of destination IP.
    #[serde(default, skip_serializing_if = "is_false")]
    pub rule_set_ip_cidr_match_source: bool,
    /// Invert the full conjunction of this rule's matchers (`NOT(a AND b)`),
    /// matching sing-box rule-level `invert: true` semantics.
    #[serde(default, skip_serializing_if = "is_false")]
    pub invert: bool,
    /// Negated matchers (dae `!matcher(...)`): a rule matches iff every
    /// positive matcher matches and none of these do.
    #[serde(default)]
    pub not: RoutingNotCondition,
    /// Logical combinator mode (`sing-box` `"type": "logical"`, `"mode": "and"|"or"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logical_mode: Option<LogicalMode>,
    /// Child conditions for a logical rule (`sing-box` `"rules": [...]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub logical_rules: Vec<RoutingCondition>,
}

/// Negated matcher set of a routing rule, mirroring [`RoutingCondition`]
/// field for field. Kept as a separate struct so existing serde configs
/// without a `not` key keep parsing unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RoutingNotCondition {
    #[serde(default)]
    pub domain: Vec<String>,
    #[serde(default)]
    pub domain_suffix: Vec<String>,
    #[serde(default)]
    pub domain_keyword: Vec<String>,
    #[serde(default)]
    pub domain_regex: Vec<String>,
    #[serde(default)]
    pub ip: Vec<String>,
    #[serde(default)]
    pub source_ip: Vec<String>,
    #[serde(default)]
    pub port: Vec<String>,
    #[serde(default)]
    pub source_port: Vec<String>,
    #[serde(default)]
    pub protocol: Vec<String>,
    #[serde(default)]
    pub process_name: Vec<String>,
    #[serde(default)]
    pub mac: Vec<String>,
    #[serde(default)]
    pub ip_version: Vec<String>,
    #[serde(default)]
    pub dscp: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clash_mode: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inbound: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inbound_type: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub auth_user: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_id: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub android_user: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package_name: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub process_path: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub process_path_regex: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package_name_regex: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub domain_is_ech: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interface_name: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub client: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rule_set: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub rule_set_ip_cidr_match_source: bool,
}

impl RoutingCondition {
    fn matchers(&self) -> impl Iterator<Item = (&'static str, &[String])> {
        [
            ("domain", self.domain.as_slice()),
            ("suffix", self.domain_suffix.as_slice()),
            ("keyword", self.domain_keyword.as_slice()),
            ("regex", self.domain_regex.as_slice()),
            ("dip", self.ip.as_slice()),
            ("src_ip", self.source_ip.as_slice()),
            ("dport", self.port.as_slice()),
            ("sport", self.source_port.as_slice()),
            ("protocol", self.protocol.as_slice()),
            ("process", self.process_name.as_slice()),
            ("smac", self.mac.as_slice()),
            ("ip_version", self.ip_version.as_slice()),
            ("dscp", self.dscp.as_slice()),
            ("clash_mode", self.clash_mode.as_slice()),
            ("inbound", self.inbound.as_slice()),
            ("inbound_type", self.inbound_type.as_slice()),
            ("auth_user", self.auth_user.as_slice()),
            ("user_id", self.user_id.as_slice()),
            ("android_user", self.android_user.as_slice()),
            ("package_name", self.package_name.as_slice()),
            ("process_path", self.process_path.as_slice()),
            ("process_path_regex", self.process_path_regex.as_slice()),
            ("package_name_regex", self.package_name_regex.as_slice()),
            ("interface_name", self.interface_name.as_slice()),
            ("user", self.user.as_slice()),
            ("client", self.client.as_slice()),
            ("rule_set", self.rule_set.as_slice()),
        ]
        .into_iter()
        .filter(|(_, values)| !values.is_empty())
    }

    /// Visit this condition and every nested logical child condition.
    pub fn visit_conditions(&self, visitor: &mut impl FnMut(&RoutingCondition)) {
        visitor(self);
        for child in &self.logical_rules {
            child.visit_conditions(visitor);
        }
    }

    /// Clash-style `(rule, rulePayload)` pair for connection metadata.
    pub fn clash_rule_parts(&self) -> Option<(&'static str, String)> {
        if let Some(mode) = self.logical_mode {
            return Some(("logical", format!("mode={}", mode.as_str())));
        }
        self.matchers()
            .next()
            .map(|(kind, values)| (kind, values.join(",")))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClashRuleDisplay {
    Simple {
        rule_type: &'static str,
        payload: String,
    },
    Match,
}

impl ClashRuleDisplay {
    pub fn rule_type(&self) -> &'static str {
        match self {
            Self::Simple { rule_type, .. } => rule_type,
            Self::Match => "match",
        }
    }

    pub fn payload(&self) -> &str {
        match self {
            Self::Simple { payload, .. } => payload,
            Self::Match => "",
        }
    }
}

fn clash_api_rule_type(kind: &'static str) -> &'static str {
    match kind {
        "suffix" => "domain-suffix",
        "keyword" => "domain-keyword",
        "regex" => "domain-regex",
        "dip" => "ip-cidr",
        "src_ip" => "src-ip-cidr",
        "dport" => "dst-port",
        "sport" => "src-port",
        "process" => "process-name",
        "smac" => "src-mac",
        "ip_version" => "ip-version",
        "clash_mode" => "clash-mode",
        "inbound_type" => "inbound-type",
        "auth_user" => "auth-user",
        "user_id" => "user-id",
        "android_user" => "android-user",
        "package_name" => "package-name",
        "process_path" => "process-path",
        "process_path_regex" => "process-path-regex",
        "package_name_regex" => "package-name-regex",
        "interface_name" => "interface-name",
        "rule_set" => "rule-set",
        other => other,
    }
}

/// A routing target: one group tag or the built-in `direct`/`block`.
/// `Config::validate` rejects bare node names (they have no eBPF outbound id);
/// partially wired chain/balancer variants were removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RoutingOutbound {
    Simple(String),
}

impl RoutingOutbound {
    pub fn as_str(&self) -> &str {
        let Self::Simple(name) = self;
        name
    }
}

/// `sing-box`-compatible rule-set entry under `route.rule_set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RuleSetConfig {
    pub tag: String,
    #[serde(rename = "type", default = "default_rule_set_type")]
    pub kind: String,
    #[serde(default = "default_rule_set_format")]
    pub format: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    /// Optional local seed file used when `type == "remote"` and no cached copy exists yet.
    /// Mutually exclusive with `path` (matches `sing-box` `RemoteRuleSet.InitialPath`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub initial_path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub download_detour: String,
    /// Named `http_clients[].tag` used for remote rule-set fetches (`sing-box` `rule_set.http_client`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub http_client: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub update_interval: String,
    /// Inline headless rules when `type == "inline"`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<serde_json::Value>,
}

fn default_rule_set_type() -> String {
    "local".to_string()
}

fn default_rule_set_format() -> String {
    "binary".to_string()
}

/// `sing-box` `route.default_domain_resolver` value (either a DNS server tag
/// string or an options object).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DomainResolverConfig {
    Server(String),
    Options(DomainResolverOptions),
}

impl DomainResolverConfig {
    pub fn server(&self) -> &str {
        match self {
            Self::Server(tag) => tag.as_str(),
            Self::Options(opts) => opts.server.as_str(),
        }
    }
}

impl RoutingConfig {
    pub fn default_domain_resolver_server(&self) -> &str {
        self.default_domain_resolver
            .as_ref()
            .map(DomainResolverConfig::server)
            .unwrap_or("")
    }
}

/// Structured form of `sing-box` `route.default_domain_resolver`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DomainResolverOptions {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub disable_cache: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewrite_ttl: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_subnet: Option<String>,
}

/// Routing configuration (`"route"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutingConfig {
    /// Routing rules
    pub rules: Vec<RoutingRule>,
    /// `"action": "sniff"` rules, in configured order. When present they decide
    /// which gateway flows are sniffed; without any, `dial_mode` alone does.
    pub sniff_rules: Vec<SniffRule>,
    /// Declared `sing-box` rule-sets (`.srs` binary or source) referenced by `rule_set` matchers.
    pub rule_set: Vec<RuleSetConfig>,
    /// Default outbound when no rules match
    pub default_outbound: String,
    /// Makes the fallback action terminal, like a matched `must` rule.
    pub default_must: bool,
    /// Fallback direct mark (0 = no mark).
    pub default_mark: u32,
    /// Enable process discovery for `process_name` / `process_path` rules (`sing-box` `route.find_process`).
    pub find_process: bool,
    /// Enable neighbor discovery for MAC/hostname rules (`sing-box` `route.find_neighbor`).
    pub find_neighbor: bool,
    /// DHCP lease file paths for neighbor discovery (`sing-box` `route.dhcp_lease_files`).
    pub dhcp_lease_files: Vec<String>,
    /// Automatically bind to the default outbound interface (`sing-box` `route.auto_detect_interface`).
    pub auto_detect_interface: bool,
    /// Accept Android VPN traffic (`sing-box` `route.override_android_vpn`).
    pub override_android_vpn: bool,
    /// Explicit default outbound interface (`sing-box` `route.default_interface`).
    pub default_interface: Option<String>,
    /// Default DNS server used to resolve domain names in outbound dialers (`sing-box` `route.default_domain_resolver`).
    pub default_domain_resolver: Option<DomainResolverConfig>,
    /// Default network strategy (`sing-box` `route.default_network_strategy`).
    pub default_network_strategy: Option<String>,
    /// Preferred outbound interface types (`sing-box` `route.default_network_type`).
    pub default_network_type: Vec<String>,
    /// Fallback outbound interface types (`sing-box` `route.default_fallback_network_type`).
    pub default_fallback_network_type: Vec<String>,
    /// Delay before falling back to secondary network types (`sing-box` `route.default_fallback_delay`).
    pub default_fallback_delay: Option<String>,
    /// Default named HTTP client tag (`sing-box` `route.default_http_client`).
    pub default_http_client: Option<String>,
    /// Default domain matching strategy (`sing-box` `route.default_domain_match_strategy`).
    pub default_domain_match_strategy: Option<String>,
    /// Action-only rules dropped while parsing, as (one-based rule
    /// ordinal, action name); the config loader turns these into
    /// warnings so the drop is not silent. Never serialized.
    pub(crate) dropped_action_only_rules: Vec<(usize, &'static str)>,
    /// True when `"final"` was explicitly provided in `"route"`.
    pub(crate) final_explicit: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct WireRouting {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rules: Vec<WireRule>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    rule_set: Vec<RuleSetConfig>,
    #[serde(rename = "final", default, skip_serializing_if = "Option::is_none")]
    final_outbound: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    default_must: bool,
    #[serde(skip_serializing_if = "is_zero_u32")]
    default_mark: u32,
    #[serde(skip_serializing_if = "is_false")]
    find_process: bool,
    #[serde(skip_serializing_if = "is_false")]
    find_neighbor: bool,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    dhcp_lease_files: Vec<String>,
    #[serde(skip_serializing_if = "is_false")]
    auto_detect_interface: bool,
    #[serde(skip_serializing_if = "is_false")]
    override_android_vpn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_interface: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_domain_resolver: Option<DomainResolverConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_network_strategy: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    default_network_type: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    default_fallback_network_type: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_fallback_delay: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_http_client: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_domain_match_strategy: Option<String>,
}

impl Serialize for RoutingConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        WireRouting {
            rules: self.wire_rules(),
            rule_set: self.rule_set.clone(),
            final_outbound: Some(self.default_outbound.clone()),
            default_must: self.default_must,
            default_mark: self.default_mark,
            find_process: self.find_process,
            find_neighbor: self.find_neighbor,
            dhcp_lease_files: self.dhcp_lease_files.clone(),
            auto_detect_interface: self.auto_detect_interface,
            override_android_vpn: self.override_android_vpn,
            default_interface: self.default_interface.clone(),
            default_domain_resolver: self.default_domain_resolver.clone(),
            default_network_strategy: self.default_network_strategy.clone(),
            default_network_type: self.default_network_type.clone(),
            default_fallback_network_type: self.default_fallback_network_type.clone(),
            default_fallback_delay: self.default_fallback_delay.clone(),
            default_http_client: self.default_http_client.clone(),
            default_domain_match_strategy: self.default_domain_match_strategy.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for RoutingConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = WireRouting::deserialize(deserializer)?;
        let mut rules = Vec::with_capacity(wire.rules.len());
        let mut sniff_rules = Vec::new();
        let mut dropped_action_only_rules = Vec::new();
        for (index, raw) in wire.rules.into_iter().enumerate() {
            match raw.into_parsed().map_err(serde::de::Error::custom)? {
                ParsedWireRule::Rule(rule) => rules.push(*rule),
                ParsedWireRule::Sniff(mut rule) => {
                    rule.position = rules.len();
                    sniff_rules.push(*rule);
                }
                ParsedWireRule::ActionOnly(action) => {
                    dropped_action_only_rules.push((index + 1, action));
                }
            }
        }
        let final_explicit = wire
            .final_outbound
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        let default_outbound = wire
            .final_outbound
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(default_outbound);
        Ok(Self {
            rules,
            sniff_rules,
            rule_set: wire.rule_set,
            default_outbound,
            default_must: wire.default_must,
            default_mark: wire.default_mark,
            find_process: wire.find_process,
            find_neighbor: wire.find_neighbor,
            dhcp_lease_files: wire.dhcp_lease_files,
            auto_detect_interface: wire.auto_detect_interface,
            override_android_vpn: wire.override_android_vpn,
            default_interface: wire.default_interface,
            default_domain_resolver: wire.default_domain_resolver,
            default_network_strategy: wire.default_network_strategy,
            default_network_type: wire.default_network_type,
            default_fallback_network_type: wire.default_fallback_network_type,
            default_fallback_delay: wire.default_fallback_delay,
            default_http_client: wire.default_http_client,
            default_domain_match_strategy: wire.default_domain_match_strategy,
            dropped_action_only_rules,
            final_explicit,
        })
    }
}

fn default_outbound() -> String {
    "direct".to_string()
}

impl Default for RoutingConfig {
    fn default() -> Self {
        Self {
            rules: vec![],
            sniff_rules: vec![],
            rule_set: vec![],
            default_outbound: "direct".to_string(),
            default_must: false,
            default_mark: 0,
            find_process: false,
            find_neighbor: false,
            dhcp_lease_files: vec![],
            auto_detect_interface: false,
            override_android_vpn: false,
            default_interface: None,
            default_domain_resolver: None,
            default_network_strategy: None,
            default_network_type: vec![],
            default_fallback_network_type: vec![],
            default_fallback_delay: None,
            default_http_client: None,
            default_domain_match_strategy: None,
            dropped_action_only_rules: Vec::new(),
            final_explicit: false,
        }
    }
}

impl RoutingConfig {
    /// Conditions of every rule with its one-based position in the
    /// serialized `rules` list.
    pub(crate) fn numbered_conditions(&self) -> impl Iterator<Item = (usize, &RoutingCondition)> {
        let shift = |index: usize| {
            self.sniff_rules
                .iter()
                .filter(|rule| rule.position <= index)
                .count()
        };
        self.rules
            .iter()
            .enumerate()
            .map(move |(index, rule)| (index + shift(index) + 1, &rule.condition))
            .chain(self.sniff_rules.iter().enumerate().map(|(nth, rule)| {
                let before = rule.position.min(self.rules.len());
                (before + nth + 1, &rule.condition)
            }))
    }

    fn wire_rules(&self) -> Vec<WireRule> {
        let mut out = Vec::with_capacity(self.rules.len() + self.sniff_rules.len());
        let mut sniff = self.sniff_rules.iter().peekable();
        for (index, rule) in self.rules.iter().enumerate() {
            while let Some(rule) = sniff.next_if(|rule| rule.position <= index) {
                out.push(WireRule::from_sniff_rule(rule));
            }
            out.push(WireRule::from_rule(rule));
        }
        out.extend(sniff.map(WireRule::from_sniff_rule));
        out
    }

    pub fn clash_rule_display(&self, rule: &RoutingRule) -> ClashRuleDisplay {
        rule.condition
            .clash_rule_parts()
            .map(|(kind, payload)| ClashRuleDisplay::Simple {
                rule_type: clash_api_rule_type(kind),
                payload,
            })
            .unwrap_or(ClashRuleDisplay::Match)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clash_rule_parts_picks_first_condition_kind() {
        let cond = RoutingCondition {
            rule_set: vec!["category-dev".into()],
            ..Default::default()
        };
        assert_eq!(
            cond.clash_rule_parts(),
            Some(("rule_set", "category-dev".to_string()))
        );

        let cond = RoutingCondition {
            ip: vec!["1.0.0.0/8".into()],
            ..Default::default()
        };
        assert_eq!(
            cond.clash_rule_parts(),
            Some(("dip", "1.0.0.0/8".to_string()))
        );

        let cond = RoutingCondition {
            port: vec!["22".into(), "80".into(), "443".into()],
            ..Default::default()
        };
        assert_eq!(
            cond.clash_rule_parts(),
            Some(("dport", "22,80,443".to_string()))
        );

        assert_eq!(RoutingCondition::default().clash_rule_parts(), None);
    }

    #[test]
    fn structured_complex_outbound_is_rejected() {
        let encoded = r#"{"type":"or","outbounds":["direct","proxy"]}"#;
        assert!(serde_json::from_str::<RoutingOutbound>(encoded).is_err());
    }

    #[test]
    fn inbound_and_auth_user_conditions_round_trip() {
        let raw = r#"{
            "inbound": ["mixed-in"],
            "inbound_type": ["mixed"],
            "auth_user": ["alice"],
            "not": { "auth_user": ["guest"] },
            "outbound": "proxy"
        }"#;
        let rule: RoutingRule = serde_json::from_str(raw).unwrap();
        assert_eq!(rule.condition.inbound, ["mixed-in"]);
        assert_eq!(rule.condition.inbound_type, ["mixed"]);
        assert_eq!(rule.condition.auth_user, ["alice"]);
        assert_eq!(rule.condition.not.auth_user, ["guest"]);
        let round: RoutingRule =
            serde_json::from_str(&serde_json::to_string(&rule).unwrap()).unwrap();
        assert_eq!(round, rule);
    }

    #[test]
    fn singbox_rule_set_route_round_trips() {
        let raw = r#"{
            "rule_set": [
                {
                    "tag": "geosite-cn",
                    "type": "local",
                    "format": "binary",
                    "path": "/etc/honk-box/geosite-cn.srs"
                }
            ],
            "rules": [
                {
                    "rule_set": "geosite-cn",
                    "outbound": "direct"
                }
            ],
            "final": "proxy"
        }"#;
        let routing: RoutingConfig = serde_json::from_str(raw).unwrap();
        assert_eq!(routing.rule_set.len(), 1);
        assert_eq!(routing.rule_set[0].tag, "geosite-cn");
        assert_eq!(routing.rule_set[0].format, "binary");
        assert_eq!(routing.rules[0].condition.rule_set, ["geosite-cn"]);
        let round: RoutingConfig =
            serde_json::from_str(&serde_json::to_string(&routing).unwrap()).unwrap();
        assert_eq!(round, routing);
    }

    #[test]
    fn sniff_rules_keep_their_position_and_options() {
        let routing: RoutingConfig = serde_json::from_str(
            r#"{
            "rules": [
                { "ip_cidr": "10.0.0.0/8", "outbound": "direct" },
                { "action": "sniff", "inbound": "lan", "sniffer": "tls", "timeout": "0.5s" },
                { "action": "hijack-dns", "port": 53 },
                { "domain_suffix": "example.com", "outbound": "proxy" },
                {
                    "action": "sniff",
                    "type": "logical",
                    "mode": "or",
                    "rules": [{ "port": 80 }, { "port": 443 }],
                    "sniffer": ["http", "quic"]
                }
            ],
            "final": "direct"
        }"#,
        )
        .unwrap();
        assert_eq!(routing.rules.len(), 2);
        let [tls, late] = routing.sniff_rules.as_slice() else {
            panic!("both sniff rules must be kept: {:?}", routing.sniff_rules);
        };
        assert_eq!((tls.position, late.position), (1, 2));
        assert_eq!((tls.timeout_ms, late.timeout_ms), (Some(500), None));
        assert_eq!(tls.sniffer, ["tls"]);
        assert_eq!(tls.condition.inbound, ["lan"]);
        assert_eq!(late.sniffer, ["http", "quic"]);
        assert_eq!(late.condition.logical_rules.len(), 2);

        let encoded = serde_json::to_value(&routing).unwrap();
        assert_eq!(encoded["rules"][1]["action"], "sniff");
        let positions: Vec<_> = routing.numbered_conditions().map(|(n, _)| n).collect();
        assert_eq!(positions, [1, 3, 2, 4]);
        let round: RoutingConfig = serde_json::from_value(encoded).unwrap();
        assert_eq!(round.rules, routing.rules);
        assert_eq!(round.sniff_rules, routing.sniff_rules);
    }

    #[test]
    fn singbox_logical_route_rule_round_trips_and_validates() {
        let raw = r#"{
            "rules": [
                {
                    "type": "logical",
                    "mode": "or",
                    "invert": true,
                    "rules": [
                        { "domain_suffix": ["example.com"], "port": [443] },
                        {
                            "type": "logical",
                            "mode": "and",
                            "rules": [
                                { "network": "udp" },
                                { "port": 53, "invert": true }
                            ]
                        }
                    ],
                    "outbound": "proxy"
                }
            ],
            "final": "direct"
        }"#;
        let routing: RoutingConfig = serde_json::from_str(raw).unwrap();
        assert_eq!(routing.rules.len(), 1);
        let cond = &routing.rules[0].condition;
        assert_eq!(cond.logical_mode, Some(LogicalMode::Or));
        assert!(cond.invert);
        assert_eq!(cond.logical_rules.len(), 2);
        assert_eq!(cond.logical_rules[1].logical_mode, Some(LogicalMode::And));
        assert!(cond.logical_rules[1].logical_rules[1].invert);
        let round: RoutingConfig =
            serde_json::from_str(&serde_json::to_string(&routing).unwrap()).unwrap();
        assert_eq!(round, routing);

        // Invalid mode, empty rules, mixed match fields, and unknown nested keys fail closed.
        for bad in [
            r#"{"type":"logical","mode":"xor","rules":[{"port":80}],"outbound":"proxy"}"#,
            r#"{"type":"logical","mode":"and","rules":[],"outbound":"proxy"}"#,
            r#"{"type":"logical","mode":"and","port":80,"rules":[{"network":"tcp"}],"outbound":"proxy"}"#,
            r#"{"type":"logical","mode":"or","rules":[{"bogus_field":"x"}],"outbound":"proxy"}"#,
        ] {
            assert!(
                serde_json::from_str::<RoutingRule>(bad).is_err(),
                "expected error for invalid logical rule: {bad}"
            );
        }
    }
}
