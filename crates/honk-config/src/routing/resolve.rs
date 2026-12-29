use super::{RESOLVE_MUST_OR_MARK, SniffRule, WireRule};

/// What a sing-box `"action": "resolve"` rule does with the destination name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolveOptions {
    /// Tag of the DNS server to ask; `None` follows the DNS rules.
    pub server: Option<String>,
    /// The addresses only select the rule: the outbound still gets the name.
    pub route_only: bool,
}

impl WireRule {
    pub(super) fn resolve_option_keys(&self) -> impl Iterator<Item = &'static str> {
        [
            ("server", self.server.is_some()),
            ("route_only", self.route_only.is_some()),
            ("match_only", self.match_only.is_some()),
        ]
        .into_iter()
        .filter_map(|(key, set)| set.then_some(key))
    }

    /// Options that are set but belong to another action.
    pub(super) fn misplaced_options(&self) -> impl Iterator<Item = &'static str> {
        let action = self.action.as_deref();
        let sniff = action != Some("sniff");
        let no_target = matches!(action, Some("route-options" | "hijack-dns"));
        [
            ("sniffer", sniff && !self.sniffer.is_empty()),
            ("timeout", sniff && self.timeout.is_some()),
            ("must", no_target && self.must),
            ("mark", no_target && self.mark != 0),
        ]
        .into_iter()
        .filter_map(|(key, set)| set.then_some(key))
        .chain(
            self.resolve_option_keys()
                .filter(move |_| action != Some("resolve")),
        )
    }

    pub(super) fn into_resolve_rule(self) -> Result<SniffRule, String> {
        if self.must || self.mark != 0 {
            return Err(RESOLVE_MUST_OR_MARK.to_owned());
        }
        let options = ResolveOptions {
            server: self.server.clone(),
            route_only: self.route_only == Some(true) || self.match_only == Some(true),
        };
        Ok(SniffRule {
            resolve: Some(options),
            ..self.into_flow_rule()?
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routing::RoutingConfig;

    #[test]
    fn resolve_rules_keep_their_position_and_options() {
        let routing: RoutingConfig = serde_json::from_str(
            r#"{ "rules": [
                { "action": "resolve", "server": "local", "route_only": true },
                { "ip_cidr": "10.0.0.0/8", "outbound": "direct" },
                { "action": "sniff" },
                { "action": "resolve", "domain_suffix": "example.com", "match_only": true },
                { "action": "resolve" }
            ] }"#,
        )
        .unwrap();
        let options = |server: Option<&str>, route_only| {
            Some(ResolveOptions {
                server: server.map(str::to_owned),
                route_only,
            })
        };
        let rules: Vec<_> = routing
            .sniff_rules
            .iter()
            .map(|rule| (rule.position, rule.resolve.clone()))
            .collect();
        assert_eq!(
            rules,
            [
                (0, options(Some("local"), true)),
                (1, None),
                (1, options(None, true)),
                (1, options(None, false)),
            ]
        );
        let encoded = serde_json::to_value(&routing).unwrap();
        assert_eq!(encoded["rules"][0]["action"], "resolve");
        let round: RoutingConfig = serde_json::from_value(encoded).unwrap();
        assert_eq!(round.sniff_rules, routing.sniff_rules);
    }
}
