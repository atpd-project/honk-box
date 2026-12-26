use super::{
    DnsCond, DnsConfig, DnsRequestAction, DnsResponseAction, DnsServer, DnsTagMatcher, DohMethod,
    MANAGED_DOH_HEADERS,
};
use crate::diagnostic::{SettingPath, SourceRef};
use crate::error::{DetailedConfigError, ErrorCategory};
use crate::types::DnsProtocol;

impl DnsConfig {
    pub(crate) fn validate_upstream_options_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        if self.optimistic && (self.disable_cache || self.disable_expire) {
            return Err(DetailedConfigError::new(
                ErrorCategory::Validation,
                "invalid-config-value",
                source.clone(),
                SettingPath::new("dns").field("optimistic"),
                "dns.optimistic cannot be combined with dns.disable_cache or dns.disable_expire",
            ));
        }
        for (index, server) in self.servers.iter().enumerate() {
            let tag = server.tag().trim();
            if tag.is_empty() {
                let mut error = DetailedConfigError::new(
                    ErrorCategory::Validation,
                    "invalid-config-value",
                    source.clone(),
                    SettingPath::new("dns")
                        .field("servers")
                        .index(index + 1)
                        .field("tag"),
                    "DNS server tag must not be empty",
                );
                error.diagnostic.entry_index = Some(index + 1);
                return Err(error);
            }
            if let super::DnsServer::Rcode(rcode) = server
                && let Some(code) = &rcode.code
                && super::DnsRcode::from_name(code).is_none()
            {
                let mut error = DetailedConfigError::new(
                    ErrorCategory::Validation,
                    "invalid-config-value",
                    source.clone(),
                    SettingPath::new("dns")
                        .field("servers")
                        .index(index + 1)
                        .field("code"),
                    super::routing::UNKNOWN_DNS_RCODE,
                );
                error.diagnostic.entry_index = Some(index + 1);
                return Err(error);
            }
        }
        let upstreams = self.upstreams();
        for (index, upstream) in upstreams.iter().enumerate() {
            let is_doh = matches!(upstream.protocol, DnsProtocol::Https | DnsProtocol::H3);
            let rejection = if !is_doh && upstream.method != DohMethod::Post {
                Some((
                    "method",
                    "HTTP method is supported only for DoH and DoH3 upstreams",
                ))
            } else if !is_doh && !upstream.headers.is_empty() {
                Some((
                    "headers",
                    "custom HTTP headers are supported only for DoH and DoH3 upstreams",
                ))
            } else if is_doh && !upstream.headers.is_empty() {
                crate::node::headers::validate(&upstream.headers, MANAGED_DOH_HEADERS)
                    .err()
                    .map(|msg| ("headers", msg))
            } else {
                None
            };
            if let Some((field, message)) = rejection {
                let mut error = DetailedConfigError::new(
                    ErrorCategory::Validation,
                    "invalid-config-value",
                    source.clone(),
                    SettingPath::new("dns")
                        .field("upstream")
                        .index(index + 1)
                        .field(field),
                    message,
                );
                error.diagnostic.entry_index = Some(index + 1);
                return Err(error);
            }
            if upstream.protocol == DnsProtocol::Group {
                let (strategy, members) = upstream.group_spec();
                if !matches!(strategy, "fallback" | "parallel" | "round_robin") {
                    let mut error = DetailedConfigError::new(
                        ErrorCategory::Validation,
                        "invalid-config-value",
                        source.clone(),
                        SettingPath::new("dns")
                            .field("upstream")
                            .index(index + 1)
                            .field("strategy"),
                        "DNS group strategy must be one of fallback, parallel, or round_robin",
                    );
                    error.diagnostic.entry_index = Some(index + 1);
                    return Err(error);
                }
                if members.is_empty() {
                    let mut error = DetailedConfigError::new(
                        ErrorCategory::Validation,
                        "invalid-config-value",
                        source.clone(),
                        SettingPath::new("dns")
                            .field("upstream")
                            .index(index + 1)
                            .field("servers"),
                        "DNS group upstream requires at least one member server",
                    );
                    error.diagnostic.entry_index = Some(index + 1);
                    return Err(error);
                }
                for member in members {
                    if member == upstream.name {
                        let mut error = DetailedConfigError::new(
                            ErrorCategory::Validation,
                            "invalid-config-value",
                            source.clone(),
                            SettingPath::new("dns")
                                .field("upstream")
                                .index(index + 1)
                                .field("servers"),
                            "DNS group upstream cannot reference itself",
                        );
                        error.diagnostic.entry_index = Some(index + 1);
                        return Err(error);
                    }
                    if !upstreams.iter().any(|u| u.name == member) {
                        let mut error = DetailedConfigError::new(
                            ErrorCategory::Validation,
                            "unknown-dns-upstream",
                            source.clone(),
                            SettingPath::new("dns")
                                .field("upstream")
                                .index(index + 1)
                                .field("servers"),
                            "DNS group references an undeclared upstream",
                        );
                        error.diagnostic.entry_index = Some(index + 1);
                        return Err(error);
                    }
                }
            }
        }
        Ok(())
    }
    fn check_upstream_reference(
        &self,
        target: &str,
        source: &SourceRef,
        index: Option<usize>,
        setting: impl FnOnce() -> SettingPath,
    ) -> Result<(), DetailedConfigError> {
        if self
            .upstreams()
            .iter()
            .any(|upstream| upstream.name == target)
        {
            return Ok(());
        }
        let mut error = DetailedConfigError::new(
            ErrorCategory::Validation,
            "unknown-dns-upstream",
            source.clone(),
            setting(),
            "DNS routing references an undeclared upstream",
        );
        error.diagnostic.entry_index = index.map(|index| index + 1);
        Err(error)
    }

    /// The server that looks up another's name must exist, and must not need
    /// that other server itself.
    pub(crate) fn validate_server_resolvers_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        let upstreams = self.upstreams();
        for (index, server) in self.servers.iter().enumerate() {
            let Some(resolver) = server.to_upstream().and_then(|u| u.domain_resolver) else {
                continue;
            };
            let mut chain = super::lookup_chain(&upstreams, resolver.server()).peekable();
            let message = if let Some(message) = resolver.node_rejection() {
                message
            } else if let Some(first) = chain.peek() {
                if first.protocol == DnsProtocol::Group {
                    "domain_resolver cannot name a dns server group"
                } else if chain.any(|upstream| upstream.name == server.tag()) {
                    "domain_resolver leads back to this dns server"
                } else {
                    continue;
                }
            } else {
                "domain_resolver references an undeclared dns server tag"
            };
            return Err(DetailedConfigError::new(
                ErrorCategory::Validation,
                "invalid-domain-resolver",
                source.clone(),
                SettingPath::new("dns")
                    .field("servers")
                    .index(index + 1)
                    .field("domain_resolver"),
                message,
            ));
        }
        Ok(())
    }

    pub(crate) fn validate_upstream_references_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        let routing = &self.routing;
        for (index, rule) in routing.request.rules.iter().enumerate() {
            let setting = || {
                SettingPath::new("dns")
                    .field("rules")
                    .index(index + 1)
                    .field("preferred_by")
            };
            let mut servers = Vec::new();
            for condition in &rule.conditions {
                condition.any(&mut |condition| {
                    if let DnsCond::PreferredBy { names, .. } = condition {
                        servers.extend(names.iter().cloned());
                    }
                    false
                });
            }
            for tag in &servers {
                self.check_upstream_reference(tag, source, Some(index), setting)?;
                if self.servers.iter().any(|server| {
                    server.tag() == tag
                        && !matches!(
                            server,
                            DnsServer::Tailscale(_) | DnsServer::Hosts(_) | DnsServer::Local(_)
                        )
                }) {
                    let mut error = DetailedConfigError::new(
                        ErrorCategory::Validation,
                        "unsupported-preferred-by",
                        source.clone(),
                        setting(),
                        "preferred_by in a DNS rule must name DNS servers of type tailscale, hosts or local",
                    );
                    error.diagnostic.entry_index = Some(index + 1);
                    return Err(error);
                }
            }
            if let DnsRequestAction::Upstream(target) = &rule.action {
                self.check_upstream_reference(target, source, Some(index), || {
                    SettingPath::new("dns")
                        .field("routing")
                        .field("request")
                        .field("rules")
                        .index(index + 1)
                        .field("action")
                })?;
            }
        }
        if let DnsRequestAction::Upstream(target) = &routing.request.fallback {
            self.check_upstream_reference(target, source, None, || {
                SettingPath::new("dns")
                    .field("routing")
                    .field("request")
                    .field("fallback")
            })?;
        }
        for (index, rule) in routing.response.rules.iter().enumerate() {
            if let DnsResponseAction::Upstream(target) = &rule.action {
                self.check_upstream_reference(target, source, Some(index), || {
                    SettingPath::new("dns")
                        .field("routing")
                        .field("response")
                        .field("rules")
                        .index(index + 1)
                        .field("action")
                })?;
            }
        }
        if let DnsResponseAction::Upstream(target) = &routing.response.fallback {
            self.check_upstream_reference(target, source, None, || {
                SettingPath::new("dns")
                    .field("routing")
                    .field("response")
                    .field("fallback")
            })?;
        }
        Ok(())
    }

    /// A `subtag()` rule resolves node server hosts on the dial path, so its
    /// upstream must be pinned `-> direct`: an unpinned upstream follows
    /// traffic routing, which may pick a node whose dial needs this lookup.
    pub(crate) fn validate_node_host_rules_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        for (index, rule) in self.routing.request.rules.iter().enumerate() {
            if !rule.conditions.iter().any(|condition| {
                condition.any(&mut |condition| matches!(condition, DnsCond::Subtag { .. }))
            }) {
                continue;
            }
            let rejection = if rule.conditions.iter().any(|condition| match condition {
                DnsCond::Qname { .. } => false,
                // Built without the parser, an empty tag list, keyword or regex would claim every tag.
                DnsCond::Subtag { tags, .. } => {
                    tags.is_empty()
                        || tags.iter().any(|tag| match tag {
                            DnsTagMatcher::Exact(value)
                            | DnsTagMatcher::Keyword(value)
                            | DnsTagMatcher::Regex(value) => value.is_empty(),
                        })
                }
                _ => true,
            }) {
                Some((
                    "subtag-dns-condition",
                    "conditions",
                    "a subtag() DNS rule combines only with qname() and names its tags",
                ))
            } else {
                match &rule.action {
                    // Every declaration counts: the runtime keeps the last one.
                    DnsRequestAction::Upstream(name) => {
                        self.upstreams()
                            .iter()
                            .any(|upstream| {
                                upstream.name == *name
                                    && !upstream.outbound.as_deref().is_some_and(|outbound| {
                                        outbound.eq_ignore_ascii_case("direct")
                                    })
                            })
                            .then_some((
                                "subtag-dns-upstream-route",
                                "action",
                                "a subtag() DNS rule's upstream must be declared `-> direct`",
                            ))
                    }
                    DnsRequestAction::AsIs
                    | DnsRequestAction::Reject
                    | DnsRequestAction::Answer(_)
                    | DnsRequestAction::Drop => Some((
                        "subtag-dns-action",
                        "action",
                        "a subtag() DNS rule must select an upstream",
                    )),
                }
            };
            if let Some((code, field, message)) = rejection {
                let mut error = DetailedConfigError::new(
                    ErrorCategory::Validation,
                    code,
                    source.clone(),
                    SettingPath::new("dns")
                        .field("routing")
                        .field("request")
                        .field("rules")
                        .index(index + 1)
                        .field(field),
                    message,
                );
                error.diagnostic.entry_index = Some(index + 1);
                return Err(error);
            }
        }
        let mut seen_tags = std::collections::HashSet::new();
        for (index, server) in self.servers.iter().enumerate() {
            let tag = server.tag().trim();
            if !seen_tags.insert(tag.to_owned()) {
                let mut error = DetailedConfigError::new(
                    ErrorCategory::Validation,
                    "duplicate-dns-server",
                    source.clone(),
                    SettingPath::new("dns")
                        .field("servers")
                        .index(index + 1)
                        .field("tag"),
                    "duplicate DNS server tag; each dns.servers entry must have a unique tag",
                );
                error.diagnostic.entry_index = Some(index + 1);
                return Err(error);
            }
        }
        Ok(())
    }
}
