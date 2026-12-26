//! DNS rules as the native API of both engines spells them.

use honk_config::dns::{
    DnsCond, DnsDomainMatcher, DnsNetwork, DnsRequestAction, DnsResponseAction, DnsTagMatcher,
};

/// A wire `action` and its `upstream`.
pub(crate) type Action = (&'static str, Option<String>);

pub(crate) fn request_action(action: &DnsRequestAction) -> Action {
    match action {
        DnsRequestAction::Upstream(name) => ("upstream", Some(name.clone())),
        DnsRequestAction::AsIs => ("asis", None),
        DnsRequestAction::Reject | DnsRequestAction::Answer(_) | DnsRequestAction::Drop => {
            ("reject", None)
        }
    }
}

pub(crate) fn response_action(action: &DnsResponseAction) -> Action {
    match action {
        DnsResponseAction::Upstream(name) => ("requery", Some(name.clone())),
        DnsResponseAction::Accept => ("accept", None),
        DnsResponseAction::Reject => ("reject", None),
    }
}

/// A readable form of parsed conditions, for rules whose source text is not known.
pub(crate) fn display(conditions: &[DnsCond]) -> String {
    let render = |name: &str, not: bool, args: Vec<String>| {
        format!("{}{name}({})", if not { "!" } else { "" }, args.join(", "))
    };
    conditions
        .iter()
        .map(|condition| match condition {
            DnsCond::Qname { not, matchers } => render(
                "qname",
                *not,
                matchers
                    .iter()
                    .map(|matcher| match matcher {
                        DnsDomainMatcher::Full(value) => format!("full: {value}"),
                        DnsDomainMatcher::Suffix(value) => format!("suffix: {value}"),
                        DnsDomainMatcher::Keyword(value) => format!("keyword: {value}"),
                        DnsDomainMatcher::Regex(value) => format!("regex: {value}"),
                    })
                    .collect(),
            ),
            DnsCond::Qtype { not, types } => {
                render("qtype", *not, types.iter().map(u16::to_string).collect())
            }
            DnsCond::Sip { not, cidrs } => render("sip", *not, cidrs.clone()),
            DnsCond::Subtag { not, tags } => render(
                "subtag",
                *not,
                tags.iter()
                    .map(|tag| match tag {
                        DnsTagMatcher::Exact(value) => value.clone(),
                        DnsTagMatcher::Keyword(value) => format!("keyword: {value}"),
                        DnsTagMatcher::Regex(value) => format!("regex: {value}"),
                    })
                    .collect(),
            ),
            DnsCond::Upstream { not, names } => render("upstream", *not, names.clone()),
            DnsCond::ClashMode { not, names } => render("clash_mode", *not, names.clone()),
            DnsCond::Ip { not, cidrs } => render("ip", *not, cidrs.clone()),
            DnsCond::RuleSet { not, tags, .. } => render("rule_set", *not, tags.clone()),
            DnsCond::Network { not, networks } => render(
                "network",
                *not,
                networks
                    .iter()
                    .map(|network| match network {
                        DnsNetwork::Udp => "udp".to_owned(),
                        DnsNetwork::Tcp => "tcp".to_owned(),
                    })
                    .collect(),
            ),
            DnsCond::Port { not, ports } => {
                render("port", *not, ports.iter().map(u16::to_string).collect())
            }
            DnsCond::PreferredBy { not, names } => render("preferred_by", *not, names.clone()),
            DnsCond::AnyOf { rules } => {
                let rules: Vec<_> = rules.iter().map(|rule| display(rule)).collect();
                format!("(({}))", rules.join(") || ("))
            }
            DnsCond::NotAll { conditions } => {
                format!("!({})", display(conditions))
            }
        })
        .collect::<Vec<_>>()
        .join(" && ")
}
