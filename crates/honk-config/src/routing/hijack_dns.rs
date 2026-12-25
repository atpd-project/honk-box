//! `hijack-dns` route rules, which honk carries out in the tun inbounds' `dns_hijack`.

use super::{WireCondition, WireLogicalSubRule};

impl WireLogicalSubRule {
    /// The tags of the inbounds whose DNS these conditions take, empty for every inbound.
    /// `None` when they take only part of the DNS of an inbound: `dns_hijack` cannot do that.
    pub(super) fn dns_scope(&self) -> Option<Vec<String>> {
        if self.invert || !self.not.is_empty() {
            return None;
        }
        let logical = self
            .rule_type
            .as_deref()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("logical"));
        if self.rules.is_empty() {
            if logical {
                return None;
            }
            return self.cond.dns_scope();
        }
        if !self.cond.is_empty() {
            return None;
        }
        let scopes = self.rules.iter().map(Self::dns_scope);
        if !self
            .mode
            .as_deref()
            .is_some_and(|mode| mode.eq_ignore_ascii_case("or"))
        {
            let mut all = Vec::new();
            for scope in scopes {
                let scope = scope?;
                if all.is_empty() {
                    all = scope;
                } else if !scope.is_empty() {
                    all.retain(|tag| scope.contains(tag));
                    if all.is_empty() {
                        return None;
                    }
                }
            }
            return Some(all);
        }
        let scopes: Vec<_> = scopes.flatten().collect();
        if scopes.is_empty() {
            None
        } else if scopes.iter().any(Vec::is_empty) {
            Some(Vec::new())
        } else {
            Some(scopes.concat())
        }
    }
}

impl WireCondition {
    fn dns_scope(&self) -> Option<Vec<String>> {
        let others = Self {
            port: Vec::new(),
            port_range: Vec::new(),
            protocol: Vec::new(),
            network: Vec::new(),
            inbound: Vec::new(),
            ..self.clone()
        };
        let any_port = self.port.is_empty() && self.port_range.is_empty();
        let port = any_port
            || self.port.iter().any(|port| port.trim() == "53")
            || self.port_range.iter().any(|range| {
                range.split_once(':').is_some_and(|(first, last)| {
                    let bound = |text: &str, open: u16| match text.trim() {
                        "" => Some(open),
                        text => text.parse().ok(),
                    };
                    bound(first, 0).is_some_and(|first| first <= 53)
                        && bound(last, u16::MAX).is_some_and(|last| last >= 53)
                })
            });
        // DNS starts over UDP, so a rule for UDP alone means DNS as a whole.
        let network = self.network.is_empty()
            || self
                .network
                .iter()
                .any(|network| network.trim().eq_ignore_ascii_case("udp"));
        let protocol = self.protocol.is_empty()
            || self
                .protocol
                .iter()
                .any(|protocol| protocol.trim().eq_ignore_ascii_case("dns"));
        let known = self.unknown.keys().all(|key| key.starts_with('_'));
        (port && network && protocol && known && others.is_empty()).then(|| self.inbound.clone())
    }
}

#[cfg(test)]
mod tests {
    use crate::Config;

    /// The `dns_hijack` of the tun inbounds `one` and `two`, and the number of warnings.
    fn hijacked(rule: serde_json::Value) -> ([bool; 2], usize) {
        let tun =
            |tag, address| serde_json::json!({ "type": "tun", "tag": tag, "address": [address] });
        let input = serde_json::json!({
            "inbounds": [tun("one", "172.19.0.1/30"), tun("two", "172.19.1.1/30")],
            "route": { "rules": [rule], "final": "direct" }
        });
        let mut diagnostics = Vec::new();
        let config =
            Config::from_json_str_with_detailed_diagnostics(&input.to_string(), &mut diagnostics)
                .unwrap();
        let taken = |index: usize| {
            config.inbounds[index].as_tun().unwrap().dns_hijack == ["any:53".to_owned()]
        };
        let warnings = diagnostics
            .iter()
            .filter(|d| d.code == "ignored-action-only-rule")
            .count();
        ([taken(0), taken(1)], warnings)
    }

    #[test]
    fn a_hijack_dns_rule_turns_on_the_dns_hijack_of_its_tun_inbounds() {
        for (rule, taken) in [
            (serde_json::json!({ "port": 53 }), [true, true]),
            (serde_json::json!({ "protocol": "dns" }), [true, true]),
            (serde_json::json!({}), [true, true]),
            (
                serde_json::json!({ "port_range": "1:1000", "network": "udp" }),
                [true, true],
            ),
            (
                serde_json::json!({ "inbound": "two", "port": [53, 853], "network": ["tcp", "udp"] }),
                [false, true],
            ),
            (
                serde_json::json!({ "type": "logical", "mode": "or",
                    "rules": [{ "protocol": "dns" }, { "port": 53 }] }),
                [true, true],
            ),
            (
                serde_json::json!({ "type": "logical", "mode": "and",
                    "rules": [{ "inbound": ["one"] }, { "port": 53 }] }),
                [true, false],
            ),
        ] {
            let mut rule = rule;
            rule["action"] = "hijack-dns".into();
            assert_eq!(hijacked(rule.clone()), (taken, 0), "{rule}");
        }
    }

    #[test]
    fn a_hijack_dns_rule_for_part_of_the_dns_is_ignored_with_a_warning() {
        for rule in [
            serde_json::json!({ "port": 5353 }),
            serde_json::json!({ "protocol": "tls" }),
            serde_json::json!({ "port_range": ["54:"] }),
            serde_json::json!({ "network": "icmp" }),
            serde_json::json!({ "type": "logical", "mode": "and", "rules": [] }),
            serde_json::json!({ "port": 53, "ip_cidr": "192.0.2.53/32" }),
            serde_json::json!({ "port": 53, "invert": true }),
            serde_json::json!({ "port": 53, "future_condition": true }),
            serde_json::json!({ "port": 53, "inbound": "three" }),
            serde_json::json!({ "type": "logical", "mode": "and",
                "rules": [{ "inbound": "one" }, { "inbound": "two" }] }),
        ] {
            let mut rule = rule;
            rule["action"] = "hijack-dns".into();
            assert_eq!(hijacked(rule.clone()), ([false, false], 1), "{rule}");
        }
    }
}
