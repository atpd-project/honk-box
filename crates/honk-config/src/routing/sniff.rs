use super::{
    ResolveOptions, RoutingCondition, SNIFF_MUST_OR_MARK, SNIFF_OVERRIDE_DESTINATION,
    SNIFF_TIMEOUT, SNIFF_UNKNOWN_SNIFFER, WireLogicalSubRule, WireRule,
};

/// A sing-box `"action": "sniff"` or `"action": "resolve"` rule. It selects no
/// outbound: a flow that reaches it is sniffed, or its destination name looked
/// up, and only later rules see the result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SniffRule {
    pub name: String,
    pub condition: RoutingCondition,
    pub priority: u32,
    /// How many [`RoutingConfig::rules`](super::RoutingConfig::rules) entries are configured before it.
    pub position: usize,
    /// Protocols to look for; empty means every supported one.
    pub sniffer: Vec<String>,
    pub timeout_ms: Option<u64>,
    /// `Some` for a `resolve` rule, which sniffs nothing.
    pub resolve: Option<ResolveOptions>,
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

impl super::RoutingConfig {
    /// Every sniff and resolve rule, numbered like [`Self::numbered_rules`].
    pub(crate) fn numbered_sniff_rules(&self) -> impl Iterator<Item = (usize, &SniffRule)> {
        self.sniff_rules.iter().enumerate().map(|(nth, rule)| {
            let before = rule.position.min(self.rules.len());
            (before + nth + 1, rule)
        })
    }
}

impl WireRule {
    pub(super) fn from_sniff_rule(rule: &SniffRule) -> Self {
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
            action: Some(
                if rule.resolve.is_some() {
                    "resolve"
                } else {
                    "sniff"
                }
                .to_owned(),
            ),
            sniffer: rule.sniffer.clone(),
            timeout: rule.timeout_ms.map(|ms| format!("{ms}ms")),
            server: rule.resolve.as_ref().and_then(|r| r.server.clone()),
            route_only: rule.resolve.as_ref().map(|resolve| resolve.route_only),
            match_only: None,
            priority: rule.priority,
            must: false,
            mark: 0,
        }
    }

    pub(super) fn has_sniff_options(&self) -> bool {
        !self.sniffer.is_empty() || self.timeout.is_some()
    }

    pub(super) fn into_sniff_rule(self) -> Result<SniffRule, String> {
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
        Ok(SniffRule {
            timeout_ms,
            ..self.into_flow_rule()?
        })
    }

    /// The parts that `sniff` and `resolve` rules share.
    pub(super) fn into_flow_rule(self) -> Result<SniffRule, String> {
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
            timeout_ms: None,
            resolve: None,
        })
    }
}
