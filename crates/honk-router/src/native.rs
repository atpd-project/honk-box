//! Inspection and bounded source-time capture of the accepted compiled routing policy.

use std::{fmt::Write, time::Instant};

use super::{
    CompiledCondition, CompiledPredicate, ConnectionInfo, DomainRouting, PredicateInput,
    RouteMatch, Router,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchResult {
    Matched,
    NotMatched,
    Indeterminate,
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatedRule {
    pub result: MatchResult,
    pub conditions: Vec<MatchResult>,
}

pub struct Evaluation<'a> {
    pub outbound: Option<&'a str>,
    pub rules: Vec<EvaluatedRule>,
}

#[derive(Clone, Debug)]
pub struct ObservedRoute<'a> {
    pub matched: Option<RouteMatch<'a>>,
    pub rules: Vec<EvaluatedRule>,
    pub truncated: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TraceError {
    Steps,
    Deadline,
}

impl Router {
    pub fn route_full_observed(
        &self,
        conn: &ConnectionInfo,
        bitmap: Option<&DomainRouting>,
        max_steps: usize,
    ) -> ObservedRoute<'_> {
        // Reserve only evidence slots, never evaluate predicates here. Budget exhaustion
        // omits a suffix but cannot short-circuit the production decision below.
        let mut remaining = max_steps;
        let mut rules = Vec::with_capacity(max_steps.min(self.routes.len().saturating_add(1)));
        let mut truncated = false;
        for route in self.routes.iter() {
            if remaining == 0 {
                truncated = true;
                break;
            }
            remaining -= 1;
            let count = route.conditions.len().min(remaining);
            rules.push(EvaluatedRule {
                result: MatchResult::Skipped,
                conditions: vec![MatchResult::Skipped; count],
            });
            remaining -= count;
            if count < route.conditions.len() {
                truncated = true;
                break;
            }
        }
        if !truncated {
            if remaining == 0 {
                truncated = true;
            } else {
                rules.push(EvaluatedRule {
                    result: MatchResult::Skipped,
                    conditions: Vec::new(),
                });
            }
        }

        let matched = self.route_full_with_observer(conn, bitmap, |rule, condition, matched| {
            let Some(evaluated) = rules.get_mut(rule) else {
                return;
            };
            let result = if matched {
                MatchResult::Matched
            } else {
                MatchResult::NotMatched
            };
            if let Some(condition) = condition {
                if let Some(recorded) = evaluated.conditions.get_mut(condition) {
                    *recorded = result;
                }
            } else {
                evaluated.result = result;
            }
        });
        if matched.is_none()
            && let Some(fallback) = rules.get_mut(self.routes.len())
        {
            fallback.result = MatchResult::Matched;
        }
        ObservedRoute {
            matched,
            rules,
            truncated,
        }
    }

    pub fn condition_display(
        &self,
        compiled: &CompiledCondition,
        configured: &honk_config::routing::RoutingCondition,
    ) -> String {
        condition_display(compiled, configured)
    }
}

pub(super) fn configured_rule_expression(
    conditions: &[CompiledCondition],
    configured: &honk_config::routing::RoutingCondition,
) -> String {
    join_expressions(
        conditions
            .iter()
            .map(|condition| condition_display(condition, configured)),
    )
}

pub(super) fn condition_display(
    compiled: &CompiledCondition,
    configured: &honk_config::routing::RoutingCondition,
) -> String {
    let display = display_values(compiled, configured, compiled.not);
    // Compiling folds `invert` into a sole condition, whose values stay where they were written.
    if configured.invert && display.ends_with("()") {
        return display_values(compiled, configured, !compiled.not);
    }
    display
}

/// `negated` picks the values of `configured.not`.
fn display_values(
    compiled: &CompiledCondition,
    configured: &honk_config::routing::RoutingCondition,
    negated: bool,
) -> String {
    {
        macro_rules! field {
            ($name:ident $(. $field:ident)?) => {
                if negated {
                    configured.not.$name$(.$field)?.as_slice()
                } else {
                    configured.$name$(.$field)?.as_slice()
                }
            };
        }
        let (kind, fields): (&str, &[(&str, &[String])]) = match &compiled.predicate {
            CompiledPredicate::Domain(_) => (
                "domain",
                &[
                    ("full: ", field!(domain)),
                    ("suffix: ", field!(domain_suffix)),
                    ("keyword: ", field!(domain_keyword)),
                    ("regex: ", field!(domain_regex)),
                ],
            ),
            CompiledPredicate::DestinationIp(_) => ("dip", &[("", field!(ip))]),
            CompiledPredicate::SourceIp(_) => ("sip", &[("", field!(source_ip))]),
            CompiledPredicate::DestinationPort(_) => ("dport", &[("", field!(port))]),
            CompiledPredicate::SourcePort(_) => ("sport", &[("", field!(source_port))]),
            CompiledPredicate::Protocol(_) => ("l4proto", &[("", field!(protocol))]),
            CompiledPredicate::SniffedProtocol(_) => ("protocol", &[("", field!(protocol))]),
            CompiledPredicate::IpVersion(_) => ("ipversion", &[("", field!(ip_version))]),
            CompiledPredicate::Dscp(_) => ("dscp", &[("", field!(dscp))]),
            CompiledPredicate::ProcessName(_) => ("pname", &[("", field!(process_name))]),
            CompiledPredicate::Mac(_) => ("mac", &[("", field!(mac))]),
            CompiledPredicate::ClashMode(_) => ("clash_mode", &[("", field!(clash_mode))]),
            CompiledPredicate::Inbound(_) => ("inbound", &[("", field!(inbound))]),
            CompiledPredicate::InboundType(_) => ("inbound_type", &[("", field!(inbound_type))]),
            CompiledPredicate::AuthUser(_) => ("auth_user", &[("", field!(auth_user))]),
            CompiledPredicate::UserId(_) => ("user_id", &[("", field!(user_id))]),
            CompiledPredicate::AndroidUser(_) => ("android_user", &[("", field!(android_user))]),
            CompiledPredicate::PackageName(_) => ("package_name", &[("", field!(package_name))]),
            CompiledPredicate::ProcessPath(_) => ("process_path", &[("", field!(process_path))]),
            CompiledPredicate::ProcessPathRegex(_) => {
                ("process_path_regex", &[("", field!(process_path_regex))])
            }
            CompiledPredicate::PackageNameRegex(_) => {
                ("package_name_regex", &[("", field!(package_name_regex))])
            }
            CompiledPredicate::DomainIsEch => {
                return if compiled.not {
                    "!domain_is_ech".to_owned()
                } else {
                    "domain_is_ech".to_owned()
                };
            }
            CompiledPredicate::InterfaceName(_) => {
                ("interface_name", &[("", field!(interface_name))])
            }
            CompiledPredicate::User(_) => ("user", &[("", field!(user))]),
            CompiledPredicate::Client(_) => ("client", &[("", field!(client))]),
            CompiledPredicate::WifiSsid(_) => {
                ("wifi_ssid", &[("", field!(network_state.wifi_ssid))])
            }
            CompiledPredicate::DefaultInterfaceAddress(_) => (
                "default_interface_address",
                &[("", field!(network_state.default_interface_address))],
            ),
            CompiledPredicate::RuleSet { .. } => ("rule_set", &[("", field!(rule_set))]),
            CompiledPredicate::Logical { mode, .. } => {
                let mut display = String::new();
                if compiled.not {
                    display.push('!');
                }
                display.push_str("logical(");
                display.push_str(mode.as_str());
                display.push(')');
                return display;
            }
        };
        let mut display = String::new();
        if compiled.not {
            display.push('!');
        }
        display.push_str(kind);
        display.push('(');
        let mut separator = "";
        for (prefix, values) in fields {
            for value in *values {
                write!(display, "{separator}{prefix}{value}").unwrap();
                separator = ", ";
            }
        }
        display.push(')');
        display
    }
}

impl Router {
    pub fn configured_rule_expression(
        &self,
        conditions: &[CompiledCondition],
        configured: &honk_config::routing::RoutingCondition,
    ) -> String {
        configured_rule_expression(conditions, configured)
    }

    /// Steps `simulate` charges for the whole policy: the fallback plus every route and its conditions.
    pub fn trace_steps(&self) -> usize {
        1 + self
            .routes
            .iter()
            .map(|route| 1 + route.conditions.len())
            .sum::<usize>()
    }

    pub fn simulate(
        &self,
        input: PredicateInput<'_>,
        max_steps: usize,
        deadline: Instant,
    ) -> Result<Evaluation<'_>, TraceError> {
        // Charge skipped evidence too: the response must never hide a suffix of the policy.
        let mut remaining = max_steps.checked_sub(1).ok_or(TraceError::Steps)?;
        for route in self.routes.iter() {
            check_deadline(deadline)?;
            remaining = remaining
                .checked_sub(1)
                .and_then(|n| n.checked_sub(route.conditions.len()))
                .ok_or(TraceError::Steps)?;
        }
        let mut rules = Vec::with_capacity(self.routes.len() + 1);
        let mut stopped = false;
        let mut candidate = None;
        let mut disagreement = false;
        for route in self.routes.iter() {
            check_deadline(deadline)?;
            let mut result = if stopped {
                MatchResult::Skipped
            } else if route.conditions.is_empty() {
                MatchResult::NotMatched
            } else {
                MatchResult::Matched
            };
            let mut conditions = Vec::with_capacity(route.conditions.len());
            for condition in &route.conditions {
                check_deadline(deadline)?;
                let next = if matches!(result, MatchResult::NotMatched | MatchResult::Skipped) {
                    MatchResult::Skipped
                } else {
                    match self.evaluate_predicate::<true>(
                        &condition.predicate,
                        &input,
                        None,
                        Some(deadline),
                    ) {
                        Some(value) if value != condition.not => MatchResult::Matched,
                        Some(_) => MatchResult::NotMatched,
                        None => MatchResult::Indeterminate,
                    }
                };
                check_deadline(deadline)?;
                conditions.push(next);
                match next {
                    MatchResult::NotMatched => result = MatchResult::NotMatched,
                    MatchResult::Indeterminate => result = MatchResult::Indeterminate,
                    MatchResult::Matched | MatchResult::Skipped => {}
                }
            }
            if route.invert {
                result = match result {
                    MatchResult::Matched => MatchResult::NotMatched,
                    MatchResult::NotMatched => MatchResult::Matched,
                    unknown => unknown,
                };
            }
            if matches!(result, MatchResult::Matched | MatchResult::Indeterminate) {
                add_candidate(&mut candidate, &mut disagreement, &route.action.outbound);
            }
            stopped |= result == MatchResult::Matched;
            rules.push(EvaluatedRule { result, conditions });
        }
        if !stopped {
            add_candidate(&mut candidate, &mut disagreement, &self.fallback().outbound);
        }
        rules.push(EvaluatedRule {
            result: if stopped {
                MatchResult::Skipped
            } else {
                MatchResult::Matched
            },
            conditions: Vec::new(),
        });
        check_deadline(deadline)?;
        Ok(Evaluation {
            outbound: if disagreement { None } else { candidate },
            rules,
        })
    }
}

fn add_candidate<'a>(candidate: &mut Option<&'a str>, disagreement: &mut bool, next: &'a str) {
    if let Some(previous) = candidate {
        *disagreement |= *previous != next;
    } else {
        *candidate = Some(next);
    }
}

pub fn check_deadline(deadline: Instant) -> Result<(), TraceError> {
    if Instant::now() >= deadline {
        Err(TraceError::Deadline)
    } else {
        Ok(())
    }
}

pub fn missing_input(predicate: &CompiledPredicate) -> &'static str {
    match predicate {
        CompiledPredicate::Domain(_) => "domain",
        CompiledPredicate::DestinationIp(_) | CompiledPredicate::IpVersion(_) => "dst_ip",
        CompiledPredicate::SourceIp(_) => "src_ip",
        CompiledPredicate::DestinationPort(_) => "dst_port",
        CompiledPredicate::SourcePort(_) => "src_port",
        CompiledPredicate::Protocol(_) => "network",
        CompiledPredicate::SniffedProtocol(_) => "protocol",
        CompiledPredicate::Dscp(_) => "dscp",
        CompiledPredicate::ProcessName(_) => "pname",
        CompiledPredicate::Mac(_) => "src_mac",
        CompiledPredicate::ClashMode(_) => "clash_mode",
        CompiledPredicate::Inbound(_) => "inbound",
        CompiledPredicate::InboundType(_) => "inbound_type",
        CompiledPredicate::AuthUser(_) => "auth_user",
        CompiledPredicate::UserId(_) => "user_id",
        CompiledPredicate::AndroidUser(_) => "android_user",
        CompiledPredicate::PackageName(_) => "package_name",
        CompiledPredicate::ProcessPath(_) | CompiledPredicate::ProcessPathRegex(_) => {
            "process_path"
        }
        CompiledPredicate::PackageNameRegex(_) => "package_name",
        CompiledPredicate::DomainIsEch => "domain_is_ech",
        CompiledPredicate::InterfaceName(_) => "interface_name",
        CompiledPredicate::User(_) => "user",
        CompiledPredicate::Client(_) => "client",
        CompiledPredicate::WifiSsid(_) => "wifi_ssid",
        CompiledPredicate::DefaultInterfaceAddress(_) => "default_interface_address",
        CompiledPredicate::RuleSet { .. } => "rule_set",
        CompiledPredicate::Logical { .. } => "logical",
    }
}

pub(super) fn bounded_expression(mut expression: String) -> String {
    if expression.len() > 512 {
        let mut end = 512;
        // Truncated displays must stay above the recorder's byte cap, including UTF-8 cuts.
        while !expression.is_char_boundary(end) {
            end += 1;
        }
        expression.truncate(end);
        expression.push('…');
    }
    expression
}

pub(super) fn join_expressions(expressions: impl Iterator<Item = impl AsRef<str>>) -> String {
    let mut joined = String::new();
    for expression in expressions {
        if !joined.is_empty() {
            joined.push_str(" && ");
        }
        joined.push_str(expression.as_ref());
        if joined.len() > 512 {
            return bounded_expression(joined);
        }
    }
    if joined.is_empty() {
        "empty rule (never matches)".into()
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trace_agrees_with_live_routing_on_an_inverted_rule() {
        let config = honk_config::Config::from_json_str(
            r#"{
                "outbounds": [
                    { "tag": "direct", "type": "direct" },
                    { "tag": "block", "type": "block" }
                ],
                "route": {
                    "rules": [{
                        "domain_suffix": ["example.com"],
                        "port": [443],
                        "invert": true,
                        "outbound": "block"
                    }],
                    "final": "direct"
                }
            }"#,
        )
        .unwrap();
        let router = Router::from_config(&config.routing).unwrap();
        let deadline = Instant::now() + std::time::Duration::from_secs(5);
        for (domain, outbound) in [("www.example.com", "direct"), ("other.test", "block")] {
            let live = router.route_action(&ConnectionInfo {
                domain: Some(domain.to_owned()),
                dst_port: 443,
                ..Default::default()
            });
            assert_eq!(live.0.outbound, outbound);
            let input = PredicateInput {
                domain: Some(domain),
                dst_port: Some(443),
                protocol: "tcp",
                ..Default::default()
            };
            let traced = router.simulate(input, 100, deadline).unwrap();
            assert_eq!(traced.outbound, Some(outbound), "{domain}");
        }
        let unknown = PredicateInput {
            domain: Some("www.example.com"),
            protocol: "tcp",
            ..Default::default()
        };
        let traced = router.simulate(unknown, 100, deadline).unwrap();
        assert_eq!(traced.outbound, None);
        assert_eq!(traced.rules[0].result, MatchResult::Indeterminate);
    }

    #[test]
    fn expressions_show_what_an_inverted_rule_negates() {
        let config = honk_config::Config::from_json_str(
            r#"{
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": {
                    "rules": [
                        { "domain": ["a.test"], "invert": true, "outbound": "direct" },
                        { "domain": ["a.test"], "port": [443], "invert": true, "outbound": "direct" }
                    ],
                    "final": "direct"
                }
            }"#,
        )
        .unwrap();
        let router = Router::from_config(&config.routing).unwrap();
        let shown: Vec<_> = router
            .compiled_routes()
            .iter()
            .map(|route| route.expression.as_str())
            .collect();
        assert_eq!(
            shown,
            [
                "!domain(full: a.test)",
                "!(domain(full: a.test) && dport(443))"
            ]
        );
    }
}
