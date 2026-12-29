//! Static load-error reasons for route-rule actions.

/// Load-error reasons for action rules: static literals per known action,
/// never echoing operator input; `honk-box check` names the option key.
pub(crate) const UNSUPPORTED_ROUTE_ACTION: &str = "unsupported route rule action";
pub(crate) const ROUTE_ACTION_REQUIRES_OUTBOUND: &str =
    "route rule action 'route' requires outbound";
pub(crate) const ROUTE_RULE_REQUIRES_OUTBOUND_OR_ACTION: &str =
    "route rule requires outbound or action";

pub(crate) const SNIFF_OVERRIDE_DESTINATION: &str = "route rule action 'sniff' cannot override the destination: \
     honk-box decides that globally with the ebpf inbound's dial_mode; remove the option";
pub(crate) const SNIFF_MUST_OR_MARK: &str =
    "route rule action 'sniff' cannot be combined with must or mark";
pub(crate) const RESOLVE_MUST_OR_MARK: &str =
    "route rule action 'resolve' cannot be combined with must or mark";
pub(crate) const SNIFF_UNKNOWN_SNIFFER: &str = "route rule action 'sniff' has an unknown sniffer: use quic, dns, stun, dtls, ntp, \
     bittorrent, tls, http, ssh or rdp";
pub(crate) const SNIFF_TIMEOUT: &str =
    "route rule action 'sniff' needs a timeout between 1ms and 10s, for example \"300ms\"";

pub(crate) fn action_option_reason(action: &str) -> &'static str {
    match action {
        "sniff" => {
            "route rule action 'sniff' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        "resolve" => {
            "route rule action 'resolve' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        "hijack-dns" => {
            "route rule action 'hijack-dns' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        "route-options" => {
            "route rule action 'route-options' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        "route" => {
            "route rule action 'route' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        "reject" => {
            "route rule action 'reject' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        "direct" => {
            "route rule action 'direct' has an unsupported option; `honk-box check` names it; remove the option or the rule"
        }
        _ => UNSUPPORTED_ROUTE_ACTION,
    }
}

pub(crate) fn action_outbound_conflict_reason(action: &str) -> &'static str {
    match action {
        "sniff" => "route rule action 'sniff' cannot be combined with outbound",
        "resolve" => "route rule action 'resolve' cannot be combined with outbound",
        "hijack-dns" => "route rule action 'hijack-dns' cannot be combined with outbound",
        "route-options" => "route rule action 'route-options' cannot be combined with outbound",
        "reject" => "route rule action 'reject' cannot be combined with outbound",
        "direct" => "route rule action 'direct' cannot be combined with outbound",
        _ => UNSUPPORTED_ROUTE_ACTION,
    }
}

/// The static form of an action-rule load error, when `reason` is one: the
/// decoder matches serde error text against these literals, never echoes it.
pub(crate) fn action_rule_reason(reason: &str) -> Option<&'static str> {
    const ACTIONS: &[&str] = &[
        "sniff",
        "resolve",
        "hijack-dns",
        "route-options",
        "route",
        "reject",
        "direct",
    ];
    [
        UNSUPPORTED_ROUTE_ACTION,
        ROUTE_ACTION_REQUIRES_OUTBOUND,
        ROUTE_RULE_REQUIRES_OUTBOUND_OR_ACTION,
        SNIFF_OVERRIDE_DESTINATION,
        SNIFF_MUST_OR_MARK,
        RESOLVE_MUST_OR_MARK,
        SNIFF_UNKNOWN_SNIFFER,
        SNIFF_TIMEOUT,
    ]
    .into_iter()
    .chain(ACTIONS.iter().copied().map(action_option_reason))
    .chain(ACTIONS.iter().copied().map(action_outbound_conflict_reason))
    .find(|known| *known == reason)
}
