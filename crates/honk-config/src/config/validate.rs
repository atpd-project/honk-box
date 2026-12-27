use super::resolver::Resolvers;
use super::*;

impl Config {
    /// Maximum combined count of explicit groups and S1 synthetic single-node BPF slots (`2..=251`).
    pub const S1_USER_SLOTS: usize = 0xFC - 2;

    /// Whether `node` can back an S1 synthetic single-node BPF slot.
    pub fn is_s1_bare_node(node: &crate::node::Node) -> bool {
        !matches!(
            node.protocol(),
            crate::types::NodeProtocol::Direct
                | crate::types::NodeProtocol::Block
                | crate::types::NodeProtocol::Tailscale
                | crate::types::NodeProtocol::Bridge
        )
    }

    /// Whether at least one enabled subscription is declared.
    pub fn has_enabled_subscription(&self) -> bool {
        self.subscriptions.iter().any(|sub| sub.enabled)
    }

    /// Whether any enabled subscription currently has no nodes in this snapshot.
    pub fn awaiting_subscription_body(&self) -> bool {
        self.subscriptions.iter().any(|sub| {
            sub.enabled
                && !self
                    .nodes()
                    .any(|node| node.subscription_id == Some(sub.id))
        })
    }

    fn is_non_s1_routing_target(&self, target: &str) -> bool {
        matches!(target, Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE)
            || self.groups().any(|group| group.name == target)
            || self.tailscales().any(|ts| ts.name == target)
            || self.endpoints.iter().any(|ep| ep.tag() == target)
            || self.has_bridge(target)
    }

    fn is_resolved_s1_bare_target(&self, target: &str) -> bool {
        !self.is_non_s1_routing_target(target)
            && self
                .nodes()
                .any(|node| Self::is_s1_bare_node(node) && node.name == target)
    }

    /// Whether `target` resolves to a builtin, group, bare node, endpoint, tailscale, or bridge.
    pub fn is_valid_routing_target(&self, target: &str) -> bool {
        self.is_non_s1_routing_target(target)
            || self
                .nodes()
                .any(|node| Self::is_s1_bare_node(node) && node.name == target)
    }

    /// Whether `target` resolves to an S1 bare node directly referenced by routing rules or fallback.
    pub fn is_s1_routing_target(&self, target: &str) -> bool {
        self.is_resolved_s1_bare_target(target)
            && (self
                .routing
                .rules
                .iter()
                .any(|rule| rule.outbound.as_str() == target)
                || self.routing.default_outbound == target)
    }

    /// Deduplicated resolved bare-node routing targets (first-reference order) requiring S1 BPF slots.
    pub fn s1_routing_targets(&self) -> Vec<&str> {
        let mut seen = std::collections::HashSet::new();
        let mut targets = Vec::new();
        for target in self
            .routing
            .numbered_rules()
            .map(|(_, rule)| rule.outbound.as_str())
            .chain(std::iter::once(self.routing.default_outbound.as_str()))
        {
            if self.is_resolved_s1_bare_target(target) && seen.insert(target) {
                targets.push(target);
            }
        }
        targets
    }

    fn routing_target_setting(number: Option<usize>) -> SettingPath {
        match number {
            Some(number) => SettingPath::new("routing")
                .field("rules")
                .index(number)
                .field("outbound"),
            None => SettingPath::new("routing").field("fallback"),
        }
    }

    /// Enforce `G + S <= 250` eBPF routing slots when an eBPF inbound is configured.
    pub fn validate_s1_slot_limit(&self, source: &SourceRef) -> Result<(), DetailedConfigError> {
        if !self.has_ebpf_inbound() {
            return Ok(());
        }
        let group_count = self.group_count();
        let mut s1_targets = std::collections::HashSet::new();
        let mut offending = None;
        for (target, number) in self
            .routing
            .numbered_rules()
            .map(|(n, rule)| (rule.outbound.as_str(), Some(n)))
            .chain(std::iter::once((
                self.routing.default_outbound.as_str(),
                None,
            )))
        {
            if self.is_resolved_s1_bare_target(target)
                && s1_targets.insert(target)
                && offending.is_none()
                && group_count + s1_targets.len() > Self::S1_USER_SLOTS
            {
                offending = Some(number);
            }
        }
        if let Some(number) = offending {
            return Err(config_validation_error(
                source,
                Self::routing_target_setting(number),
                "S1_SYNTHETIC_GROUP_LIMIT",
                format!(
                    "eBPF routing slot limit exceeded: {group_count} groups + {} direct-node targets exceed maximum {} slots (2..=251)",
                    s1_targets.len(),
                    Self::S1_USER_SLOTS,
                ),
            ));
        }
        Ok(())
    }

    /// Reject any routing target absent from builtins, groups, nodes, endpoints, tailscales, or bridges.
    pub fn reject_unknown_routing_targets(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        for (target, number) in self
            .routing
            .numbered_rules()
            .map(|(n, rule)| (rule.outbound.as_str(), Some(n)))
            .chain(std::iter::once((
                self.routing.default_outbound.as_str(),
                None,
            )))
        {
            if !self.is_valid_routing_target(target) {
                return Err(config_validation_error(
                    source,
                    Self::routing_target_setting(number),
                    "unknown-routing-target",
                    "routing target is not a declared group, node, endpoint, tailscale, bridge, or builtin",
                ));
            }
        }
        Ok(())
    }

    /// Append redacted warnings for unresolved routing targets when any subscription is enabled.
    /// Pre-merge callers pass `awaiting = true`; post-merge callers pass `self.awaiting_subscription_body()`.
    pub fn append_unresolved_routing_target_warnings(
        &self,
        source: &SourceRef,
        awaiting: bool,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) {
        if !self.has_enabled_subscription() {
            return;
        }
        let (code, message) = if awaiting {
            (
                "unresolved-routing-target-awaiting-subscription",
                "routing target is not yet resolved; traffic fails closed to block until a subscription provides it",
            )
        } else {
            (
                "missing-subscription-routing-target",
                "routing target is missing after subscription merge; traffic fails closed to block",
            )
        };
        for (target, number) in self
            .routing
            .numbered_rules()
            .map(|(n, rule)| (rule.outbound.as_str(), Some(n)))
            .chain(std::iter::once((
                self.routing.default_outbound.as_str(),
                None,
            )))
        {
            if !self.is_valid_routing_target(target) {
                let setting = Self::routing_target_setting(number);
                if !diagnostics
                    .iter()
                    .any(|d| d.code == code && d.setting == setting && d.source.same_table(source))
                {
                    diagnostics.push(DetailedDiagnostic::warning(
                        code,
                        source.clone(),
                        setting,
                        crate::diagnostic::SafeValue::Redacted,
                        message,
                    ));
                }
            }
        }
    }

    /// Borrow `self.routing`, or clone it with missing subscription targets rewritten to `"block"`
    /// so userspace `Router` fails closed without mutating `self.routing`.
    pub fn routing_for_router(&self) -> std::borrow::Cow<'_, crate::routing::RoutingConfig> {
        if !self.has_enabled_subscription() {
            return std::borrow::Cow::Borrowed(&self.routing);
        }
        let has_missing = self
            .routing
            .rules
            .iter()
            .any(|rule| !self.is_valid_routing_target(rule.outbound.as_str()))
            || !self.is_valid_routing_target(&self.routing.default_outbound);
        if !has_missing {
            return std::borrow::Cow::Borrowed(&self.routing);
        }
        let mut routing = self.routing.clone();
        for rule in &mut routing.rules {
            if !self.is_valid_routing_target(rule.outbound.as_str()) {
                rule.outbound =
                    crate::routing::RoutingOutbound::Simple(Self::BUILTIN_BLOCK_NODE.to_owned());
            }
        }
        if !self.is_valid_routing_target(&routing.default_outbound) {
            routing.default_outbound = Self::BUILTIN_BLOCK_NODE.to_owned();
        }
        std::borrow::Cow::Owned(routing)
    }

    pub(super) fn validate_globals_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        self.experimental.native_api.validate_detailed(source)?;
        if self.experimental.clash_api.is_exposed() {
            return Err(config_validation_error(
                source,
                SettingPath::new("experimental")
                    .field("clash_api")
                    .field("secret"),
                "unsafe-api-bind",
                "the Clash API on a non-loopback address requires a secret; set experimental.clash_api.secret, or bind external_controller to 127.0.0.1",
            ));
        }
        self.validate_clash_modes_detailed(source)?;
        let ebpf = self.ebpf_inbound();
        let runtime = self.runtime();
        if self.log.syslog_dns_enabled
            && !self
                .log
                .syslog_addr
                .parse::<std::net::SocketAddr>()
                .is_ok_and(|address| {
                    let ip = address.ip().to_canonical();
                    address.port() != 0
                        && !ip.is_unspecified()
                        && !ip.is_multicast()
                        && !matches!(ip, std::net::IpAddr::V4(ip) if ip.is_broadcast())
                })
        {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("syslog_addr"),
                "invalid-config-value",
                "DNS syslog requires a unicast IP address and nonzero port",
            ));
        }

        for (value, limit, field, auto) in [
            (
                self.log.syslog_hostname.as_str(),
                255,
                "syslog_hostname",
                true,
            ),
            (
                self.log.effective_syslog_app_name(),
                48,
                "syslog_app_name",
                false,
            ),
        ] {
            if !(auto && value.is_empty()) && !crate::check::valid_syslog_header_field(value, limit)
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("global").field(field),
                    "invalid-config-value",
                    "syslog header fields require printable ASCII without spaces and must fit their RFC 5424 byte limits",
                ));
            }
        }

        if let Err(mut error) =
            crate::check::validate_dns_check_targets(runtime.effective_udp_check_dns())
        {
            error.diagnostic.source = source.clone();
            return Err(error);
        }
        if ebpf.dial_mode.parse::<DialMode>().is_err() {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("dial_mode"),
                "invalid-config-value",
                "dial_mode must be ip, domain, domain+, or domain++",
            ));
        }
        // Not `is_absolute`: on Windows that needs a drive letter, which the default has not.
        if !std::path::Path::new(&runtime.data_dir).has_root() {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("data_dir"),
                "invalid-config-value",
                "data_dir must be a non-empty absolute path",
            ));
        }
        if self.dns.bind_endpoint().is_err() {
            return Err(config_validation_error(
                source,
                SettingPath::new("dns").field("bind"),
                "invalid-config-value",
                "dns.bind must be a supported endpoint",
            ));
        }
        if self.dns.client_subnet_mode().is_err() {
            return Err(config_validation_error(
                source,
                SettingPath::new("dns").field("client_subnet"),
                "invalid-config-value",
                "client_subnet must be empty, auto, auto(IPv4), IPv4, or IPv4/prefix",
            ));
        }
        self.dns.validate_upstream_options_detailed(source)?;
        self.dns.validate_server_resolvers_detailed(source)?;
        self.dns.validate_upstream_references_detailed(source)?;
        self.dns.validate_node_host_rules_detailed(source)?;
        if runtime.check_interval_secs == 0 {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("check_interval"),
                "invalid-config-value",
                "check_interval must be a positive duration",
            ));
        }
        if let Err(msg) = crate::node::parse_tls_fragment_length(&runtime.tls_fragment_length) {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("tls_fragment_length"),
                "invalid-config-value",
                msg,
            ));
        }
        if let Err(msg) =
            crate::node::parse_tls_fragment_interval_ms(&runtime.tls_fragment_interval)
        {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("tls_fragment_interval"),
                "invalid-config-value",
                msg,
            ));
        }
        if ebpf.tproxy_mark != DEFAULT_TPROXY_MARK {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("tproxy_mark"),
                "invalid-config-value",
                "tproxy_mark does not match the compiled datapath mark",
            ));
        }
        let reserved = crate::routing::DATAPATH_RESERVED_MARK_MASK;
        // Transparent listeners carry the global mark; daens routes the TPROXY bit to local delivery.
        if ebpf.routing_mark & (reserved | DEFAULT_TPROXY_MARK) != 0 {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field("routing_mark"),
                "invalid-config-value",
                "routing_mark overlaps datapath-reserved or TPROXY mark bits",
            ));
        }
        for (number, rule) in self.routing.numbered_rules() {
            if rule.mark & reserved != 0 {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("routing")
                        .field("rules")
                        .index(number)
                        .field("mark"),
                    "invalid-config-value",
                    "routing mark overlaps datapath-reserved mark bits",
                ));
            }
        }
        if self.routing.default_mark & reserved != 0 {
            return Err(config_validation_error(
                source,
                SettingPath::new("routing").field("fallback"),
                "invalid-config-value",
                "routing mark overlaps datapath-reserved mark bits",
            ));
        }

        if let Err((field, message)) = ebpf.vpn_server_bypass() {
            return Err(config_validation_error(
                source,
                SettingPath::new("global").field(field),
                "invalid-config-value",
                message,
            ));
        }

        Ok(())
    }

    fn validate_node_resolver(
        &self,
        source: &SourceRef,
        setting: SettingPath,
        dialer: &crate::node::DialerOptions,
        resolvers: &Resolvers<'_>,
    ) -> Result<(), DetailedConfigError> {
        let resolver = dialer.domain_resolver();
        let detour = dialer.detour.as_deref();
        match resolver.and_then(|resolver| resolvers.refusal(resolver.server(), detour)) {
            Some(message) => Err(config_validation_error(
                source,
                setting.field("domain_resolver"),
                "invalid-domain-resolver",
                message,
            )),
            None => Ok(()),
        }
    }

    pub(super) fn validate_reserved_names_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        for (index, node) in self.nodes().enumerate() {
            if matches!(node.protocol(), crate::types::NodeProtocol::Tailscale) {
                let matches_declared = self
                    .tailscales()
                    .any(|ts| ts.name == node.name && ts.id == node.id);
                if !matches_declared {
                    return Err(config_validation_error(
                        source,
                        SettingPath::new("nodes").index(index + 1).field("protocol"),
                        "reserved-node-protocol",
                        "node protocol tailscale is reserved for tailscale instances",
                    ));
                }
                continue;
            }
            if matches!(
                node.protocol(),
                crate::types::NodeProtocol::Direct | crate::types::NodeProtocol::Block
            ) {
                continue;
            }
            if matches!(
                node.name.as_str(),
                Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE
            ) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("nodes").index(index + 1).field("name"),
                    "invalid-config-value",
                    "node name is reserved for a builtin direct/block node",
                ));
            }
        }
        for (index, ts) in self.tailscales().enumerate() {
            if ts.id.is_nil() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("tailscale").index(index + 1).field("id"),
                    "invalid-config-value",
                    "tailscale instance has no derived ID",
                ));
            }
            if matches!(
                ts.name.as_str(),
                Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE
            ) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("tailscale").index(index + 1).field("name"),
                    "invalid-config-value",
                    "tailscale name is reserved for a builtin direct/block node",
                ));
            }
        }
        Ok(())
    }

    /// A download detour: empty or `routing` for the routing rules, `direct`,
    /// a bridge or a group name.
    pub(super) fn valid_download_detour(&self, detour: &str) -> bool {
        matches!(detour, "" | Self::BUILTIN_DIRECT_NODE | "routing")
            || self.has_bridge(detour)
            || self.groups().any(|group| group.name == detour)
    }

    /// Custom Clash mode declarations, `default_mode`, and every mode a
    /// `clash_mode(...)` traffic or DNS request condition names.
    pub(super) fn validate_clash_modes_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        use crate::experimental::{
            BUILTIN_CLASH_MODES, MAX_CLASH_MODE_NAME_LEN, MAX_CLASH_MODES, clash_mode_id,
        };
        let api = &self.experimental.clash_api;
        let mode_list = || {
            SettingPath::new("experimental")
                .field("clash_api")
                .field("mode_list")
        };
        let mut custom: Vec<&str> = Vec::new();
        for (index, name) in api.mode_list.iter().enumerate() {
            let name = name.trim();
            if name.is_empty()
                || name.len() > MAX_CLASH_MODE_NAME_LEN
                || name.chars().any(char::is_control)
            {
                return Err(config_validation_error(
                    source,
                    mode_list().index(index + 1),
                    "invalid-clash-mode",
                    "a Clash mode name must be non-empty, at most 64 bytes and free of control characters",
                ));
            }
            if BUILTIN_CLASH_MODES
                .iter()
                .any(|builtin| builtin.eq_ignore_ascii_case(name))
            {
                continue;
            }
            if custom.iter().any(|seen| seen.eq_ignore_ascii_case(name)) {
                return Err(config_validation_error(
                    source,
                    mode_list().index(index + 1),
                    "duplicate-clash-mode",
                    "Clash mode names must be unique, ignoring ASCII case",
                ));
            }
            custom.push(name);
        }
        if BUILTIN_CLASH_MODES.len() + custom.len() > MAX_CLASH_MODES {
            return Err(config_validation_error(
                source,
                mode_list(),
                "too-many-clash-modes",
                "at most 61 custom Clash modes may be declared",
            ));
        }
        let modes = api.effective_modes();
        if clash_mode_id(&modes, &api.default_mode).is_none() {
            return Err(config_validation_error(
                source,
                SettingPath::new("experimental")
                    .field("clash_api")
                    .field("default_mode"),
                "unknown-clash-mode",
                "default_mode must be Rule, Global, Direct or a mode_list entry",
            ));
        }
        let unknown = |names: &[String]| {
            names
                .iter()
                .any(|name| clash_mode_id(&modes, name).is_none())
        };
        for (number, condition) in self.routing.numbered_conditions() {
            let mut has_unknown = false;
            condition.visit_conditions(&mut |cond| {
                if unknown(&cond.clash_mode) || unknown(&cond.not.clash_mode) {
                    has_unknown = true;
                }
            });
            if has_unknown {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("routing").field("rules").index(number),
                    "unknown-clash-mode",
                    "clash_mode() names a mode that is neither built in nor in mode_list",
                ));
            }
        }
        for (index, rule) in self.dns.routing.request.rules.iter().enumerate() {
            let names_unknown = rule.conditions.iter().any(|condition| {
                condition.any(&mut |condition| {
                    matches!(condition, crate::dns::DnsCond::ClashMode { names, .. } if unknown(names))
                })
            });
            if names_unknown {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("dns")
                        .field("routing")
                        .field("request")
                        .field("rules")
                        .index(index + 1),
                    "unknown-clash-mode",
                    "clash_mode() names a mode that is neither built in nor in mode_list",
                ));
            }
        }
        // dae input omits such rules at parse time; structured input reaches here.
        for (index, rule) in self.dns.routing.response.rules.iter().enumerate() {
            if rule.conditions.iter().any(|condition| {
                condition.any(&mut |condition| {
                    matches!(condition, crate::dns::DnsCond::ClashMode { .. })
                })
            }) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("dns")
                        .field("routing")
                        .field("response")
                        .field("rules")
                        .index(index + 1),
                    "request-only-dns-condition",
                    "clash_mode() is valid only in DNS request rules",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn validate_references_detailed(
        &self,
        source: &SourceRef,
    ) -> Result<(), DetailedConfigError> {
        if self.group_count() > Self::S1_USER_SLOTS {
            return Err(config_validation_error(
                source,
                SettingPath::new("groups"),
                "invalid-config-value",
                "too many outbound groups",
            ));
        }
        for (index, group) in self.groups().enumerate() {
            if group
                .icon
                .as_deref()
                .is_some_and(|icon| !crate::node::Group::valid_icon(icon))
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("groups").index(index + 1).field("icon"),
                    "invalid-config-value",
                    crate::node::Group::INVALID_ICON,
                ));
            }
            if group.name.is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("groups").index(index + 1).field("name"),
                    "invalid-config-value",
                    "group name must not be empty",
                ));
            }
            for (field, pattern) in [
                ("filter", group.filter.as_deref()),
                ("exclude_filter", group.exclude_filter.as_deref()),
            ] {
                if let Some(pattern) = pattern
                    && regex::Regex::new(pattern).is_err()
                {
                    return Err(config_validation_error(
                        source,
                        SettingPath::new("groups").index(index + 1).field(field),
                        "invalid-group-filter-regex",
                        "invalid group regex pattern",
                    ));
                }
            }
            if self.nodes().any(|node| {
                !matches!(
                    node.protocol(),
                    crate::types::NodeProtocol::Direct
                        | crate::types::NodeProtocol::Block
                        | crate::types::NodeProtocol::Tailscale
                ) && node.name == group.name
            }) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("groups").index(index + 1).field("name"),
                    "invalid-config-value",
                    "group name must not duplicate a node name",
                ));
            }
            if self.subscriptions.is_empty()
                && let Some(default) = group
                    .default
                    .as_deref()
                    .map(str::trim)
                    .filter(|d| !d.is_empty())
                && group.filter.is_none()
                && group.exclude_filter.is_none()
                && group.providers.is_empty()
                && !group.use_all_providers
                && (!group.outbounds.is_empty()
                    || !group.groups.is_empty()
                    || !group.nodes.is_empty())
            {
                let in_group = group.outbounds.iter().any(|m| m == default)
                    || group.groups.iter().any(|g| g == default)
                    || group
                        .nodes
                        .iter()
                        .any(|id| self.nodes().any(|n| n.id == *id && n.name == default));
                if !in_group {
                    return Err(config_validation_error(
                        source,
                        SettingPath::new("groups").index(index + 1).field("default"),
                        "unknown-group-default",
                        "outbound group 'default' must name a member of the group",
                    ));
                }
            }
        }
        let resolvers = Resolvers::of(self);
        let is_config_node = |name: &str| {
            self.nodes().any(|node| {
                !matches!(
                    node.protocol(),
                    crate::types::NodeProtocol::Direct
                        | crate::types::NodeProtocol::Block
                        | crate::types::NodeProtocol::Tailscale
                ) && node.name == name
            })
        };
        if !self.has_enabled_subscription() {
            self.reject_unknown_routing_targets(source)?;
        }
        self.validate_s1_slot_limit(source)?;
        if self.routing.find_neighbor {
            return Err(config_validation_error(
                source,
                SettingPath::new("route").field("find_neighbor"),
                "unsupported-option",
                "route.find_neighbor is not implemented in honk",
            ));
        }
        if !self.routing.dhcp_lease_files.is_empty() {
            return Err(config_validation_error(
                source,
                SettingPath::new("route").field("dhcp_lease_files"),
                "unsupported-option",
                "route.dhcp_lease_files is not implemented in honk",
            ));
        }
        for (index, subscription) in self.subscriptions.iter().enumerate() {
            if subscription.name.is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("subscriptions")
                        .index(index + 1)
                        .field("name"),
                    "invalid-config-value",
                    "subscription name must not be empty",
                ));
            }
            let provider = |field| SettingPath::new("providers").index(index + 1).field(field);
            if !subscription.is_local() && subscription.kind != "remote" {
                return Err(config_validation_error(
                    source,
                    provider("type"),
                    "invalid-config-value",
                    "provider type must be remote or local",
                ));
            }
            if subscription.is_local()
                && (subscription.url.trim().is_empty()
                    || subscription.url.contains("://")
                    || !subscription.path.is_empty())
            {
                return Err(config_validation_error(
                    source,
                    provider("path"),
                    "invalid-config-value",
                    "a local provider needs path and takes no url",
                ));
            }
            if subscription.url.is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("subscriptions")
                        .index(index + 1)
                        .field("url"),
                    "invalid-config-value",
                    "subscription URL must not be empty",
                ));
            }
            if !subscription.is_local()
                && !subscription.url.starts_with("http://")
                && !subscription.url.starts_with("https://")
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("subscriptions")
                        .index(index + 1)
                        .field("url"),
                    "invalid-config-value",
                    "subscription URL must use http:// or https://",
                ));
            }
            if !self.valid_download_detour(&subscription.download_detour) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("subscriptions")
                        .index(index + 1)
                        .field("download_detour"),
                    "invalid-subscription-detour-target",
                    "subscription download detour must be direct, routing or a group",
                ));
            }
            if subscription.http_client.is_some() {
                return Err(config_validation_error(
                    source,
                    provider("http_client"),
                    "unknown-provider-http-client",
                    "providers.http_client references an undeclared http_clients tag",
                ));
            }
            if let Some(dialer) = &subscription.override_dialer {
                let mut options = crate::node::DialerOptions::default();
                dialer.apply(&mut options);
                options.validate_detailed_at(source, provider("override_dialer"))?;
                self.validate_node_resolver(
                    source,
                    provider("override_dialer"),
                    &options,
                    &resolvers,
                )?;
                if options
                    .detour
                    .is_some_and(|detour| !self.nodes().any(|node| node.name == detour))
                {
                    return Err(config_validation_error(
                        source,
                        provider("override_dialer").field("detour"),
                        "invalid-detour-reference",
                        "override_dialer.detour must name a proxy outbound of this configuration",
                    ));
                }
            }
        }
        let mut seen_tailscales = std::collections::HashSet::new();
        for (index, ts) in self.tailscales().enumerate() {
            if let Err((field, message)) = ts.validate() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("tailscale").index(index + 1).field(field),
                    "invalid-config-value",
                    message,
                ));
            }
            if !seen_tailscales.insert(ts.name.as_str()) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("tailscale").index(index + 1).field("name"),
                    "duplicate-tailscale-name",
                    "duplicate tailscale instance name",
                ));
            }
            if matches!(
                ts.name.as_str(),
                Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE
            ) || is_config_node(&ts.name)
                || self.groups().any(|group| group.name == ts.name)
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("tailscale").index(index + 1).field("name"),
                    "tailscale-name-collision",
                    "tailscale instance name collides with a node, group, or builtin",
                ));
            }
            if let Some(detour) = ts.detour.as_deref()
                && !detour.is_empty()
            {
                let valid_detour = detour == Self::BUILTIN_DIRECT_NODE
                    || (detour != ts.name
                        && (is_config_node(detour) || self.groups().any(|g| g.name == detour)));
                if !valid_detour {
                    return Err(config_validation_error(
                        source,
                        SettingPath::new("tailscale")
                            .index(index + 1)
                            .field("detour"),
                        "invalid-tailscale-detour",
                        "tailscale detour must reference direct, a node, or a group without cycles",
                    ));
                }
            }
        }
        for (index, upstream) in self.dns.upstreams().iter().enumerate() {
            if upstream.protocol == DnsProtocol::Tailscale
                && !self.tailscales().any(|ts| ts.name == upstream.address)
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("dns").field("upstream").index(index + 1),
                    "unknown-tailscale-upstream",
                    "DNS tailscale:// upstream references an undeclared tailscale instance",
                ));
            }
        }
        let mut seen_inbounds = std::collections::HashSet::new();
        for (index, inbound) in self.inbounds.iter().enumerate() {
            if let Some((field, message)) = inbound.unsupported_parse_only_field() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("inbounds").index(index + 1).field(field),
                    "unsupported-inbound-option",
                    message,
                ));
            }
            if inbound.validate().is_err() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("inbounds").index(index + 1),
                    "invalid-inbound",
                    "invalid inbound configuration",
                ));
            }
            if !seen_inbounds.insert(inbound.tag()) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("inbounds").index(index + 1).field("tag"),
                    "duplicate-inbound-tag",
                    "duplicate inbound tag",
                ));
            }
        }
        let mut seen_endpoints = std::collections::HashSet::new();
        for (index, ep) in self.endpoints.iter().enumerate() {
            if let Err(message) = ep.validate() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("endpoints").index(index + 1),
                    "invalid-endpoint",
                    message,
                ));
            }
            if !seen_endpoints.insert(ep.tag()) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("endpoints").index(index + 1).field("tag"),
                    "duplicate-endpoint-tag",
                    "duplicate endpoint tag",
                ));
            }
        }
        let mut seen_http_clients = std::collections::HashSet::new();
        for (index, client) in self.http_clients.iter().enumerate() {
            if client.tag.trim().is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("http_clients")
                        .index(index + 1)
                        .field("tag"),
                    "invalid-config-value",
                    "http_client tag must not be empty",
                ));
            }
            if !seen_http_clients.insert(client.tag.as_str()) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("http_clients")
                        .index(index + 1)
                        .field("tag"),
                    "duplicate-http-client-tag",
                    "duplicate http_client tag",
                ));
            }
            if let Some(detour) = client.detour.as_deref()
                && !detour.is_empty()
                && detour != Self::BUILTIN_DIRECT_NODE
                && !is_config_node(detour)
                && !self.groups().any(|g| g.name == detour)
                && !seen_endpoints.contains(detour)
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("http_clients")
                        .index(index + 1)
                        .field("detour"),
                    "unknown-http-client-detour",
                    "http_client detour references an undeclared outbound, group, or endpoint",
                ));
            }
        }
        if let Some(ntp) = &self.ntp {
            let detour = ntp.detour();
            if detour != Self::BUILTIN_DIRECT_NODE
                && !is_config_node(detour)
                && !self.groups().any(|group| group.name == detour)
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("ntp").field("detour"),
                    "unknown-ntp-detour",
                    "ntp.detour references an undeclared outbound or group",
                ));
            }
            if let Some(resolver) = &ntp.domain_resolver {
                let refusal = resolver.node_rejection().or_else(|| {
                    let named = (!resolver.is_unset()).then(|| resolver.server())?;
                    resolvers.refusal(named, None)
                });
                if let Some(message) = refusal {
                    return Err(config_validation_error(
                        source,
                        SettingPath::new("ntp").field("domain_resolver"),
                        "invalid-domain-resolver",
                        message,
                    ));
                }
            }
        }
        if let Some(default_client) = self.routing.default_http_client.as_deref()
            && !default_client.trim().is_empty()
            && !seen_http_clients.contains(default_client)
        {
            return Err(config_validation_error(
                source,
                SettingPath::new("route").field("default_http_client"),
                "unknown-default-http-client",
                "route.default_http_client references an undeclared http_clients tag",
            ));
        }
        for (index, rs) in self.routing.rule_set.iter().enumerate() {
            let client = rs.http_client.trim();
            if !client.is_empty() && !seen_http_clients.contains(client) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route")
                        .field("rule_set")
                        .index(index + 1)
                        .field("http_client"),
                    "unknown-rule-set-http-client",
                    "route.rule_set.http_client references an undeclared http_clients tag",
                ));
            }
        }
        // A fetched node has only the value of its checked `override_dialer`.
        for (index, node) in self.nodes().enumerate() {
            if node.subscription_id.is_none() {
                let setting = SettingPath::new("nodes").index(index + 1);
                self.validate_node_resolver(source, setting, &node.dialer, &resolvers)?;
            }
        }
        if let Some(resolver) = self.routing.default_domain_resolver.as_ref() {
            let server = resolver.server().trim();
            let is_direct_addr = server
                .strip_prefix("udp://")
                .or_else(|| server.strip_prefix("tcp://"))
                .unwrap_or(server)
                .parse::<std::net::SocketAddr>()
                .is_ok();
            let exists = !server.is_empty()
                && (is_direct_addr
                    || self.dns.upstreams().iter().any(|u| {
                        u.name == server
                            && !matches!(u.protocol, DnsProtocol::Hosts | DnsProtocol::Rcode)
                    }));
            if !exists {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route").field("default_domain_resolver"),
                    "unknown-default-domain-resolver",
                    "route.default_domain_resolver references an undeclared dns server tag",
                ));
            }
        }
        for (number, rule) in self.routing.numbered_sniff_rules() {
            if let Some(server) = rule.resolve.as_ref().and_then(|r| r.server.as_deref())
                && !self.dns.upstreams().iter().any(|u| u.name == server)
            {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route")
                        .field("rules")
                        .index(number)
                        .field("server"),
                    "unknown-resolve-server",
                    "a route rule with action 'resolve' references an undeclared dns server tag",
                ));
            }
        }
        if let Some(strategy) = self.routing.default_domain_match_strategy.as_deref()
            && !strategy.is_empty()
            && !matches!(strategy, "as_is" | "prefer_fqdn" | "prefer_sniffhost")
        {
            return Err(config_validation_error(
                source,
                SettingPath::new("route").field("default_domain_match_strategy"),
                "invalid-config-value",
                "route.default_domain_match_strategy must be one of as_is, prefer_fqdn, or prefer_sniffhost",
            ));
        }
        let mut seen_rule_sets = std::collections::HashSet::new();
        for (index, rs) in self.routing.rule_set.iter().enumerate() {
            if rs.tag.trim().is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route")
                        .field("rule_set")
                        .index(index + 1)
                        .field("tag"),
                    "invalid-config-value",
                    "rule_set tag must not be empty",
                ));
            }
            if !seen_rule_sets.insert(rs.tag.as_str()) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route")
                        .field("rule_set")
                        .index(index + 1)
                        .field("tag"),
                    "duplicate-rule-set-tag",
                    "duplicate rule_set tag",
                ));
            }
        }
        for (number, condition) in self.routing.numbered_conditions() {
            let mut missing_rule_set = false;
            let mut unresolved = false;
            condition.visit_conditions(&mut |cond| {
                unresolved |= !cond.preferred_by.is_empty();
                for tag in cond.rule_set.iter().chain(cond.not.rule_set.iter()) {
                    if !seen_rule_sets.contains(tag.as_str()) {
                        missing_rule_set = true;
                    }
                }
            });
            if unresolved {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route")
                        .field("rules")
                        .index(number)
                        .field("preferred_by"),
                    "unsupported-preferred-by",
                    "preferred_by must name a wireguard endpoint with allowed_ips or a tailscale endpoint without accept_routes; list other addresses in ip_cidr",
                ));
            }
            if missing_rule_set {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("route")
                        .field("rules")
                        .index(number)
                        .field("rule_set"),
                    "unknown-rule-set",
                    "route rule references an undeclared rule_set tag",
                ));
            }
        }
        for (index, rule) in self.dns.routing.request.rules.iter().enumerate() {
            let undeclared = rule.conditions.iter().any(|condition| {
                condition.any(&mut |condition| match condition {
                    crate::dns::DnsCond::RuleSet { tags, .. } => tags
                        .iter()
                        .any(|tag| !seen_rule_sets.contains(tag.as_str())),
                    _ => false,
                })
            });
            if undeclared {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("dns")
                        .field("request")
                        .field("rules")
                        .index(index + 1)
                        .field("rule_set"),
                    "unknown-rule-set",
                    "DNS rule references an undeclared rule_set tag",
                ));
            }
        }
        for (index, rule) in self.dns.routing.response.rules.iter().enumerate() {
            let undeclared = rule.conditions.iter().any(|condition| {
                condition.any(&mut |condition| match condition {
                    crate::dns::DnsCond::RuleSet { tags, .. } => tags
                        .iter()
                        .any(|tag| !seen_rule_sets.contains(tag.as_str())),
                    _ => false,
                })
            });
            if undeclared {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("dns")
                        .field("response")
                        .field("rules")
                        .index(index + 1)
                        .field("rule_set"),
                    "unknown-rule-set",
                    "DNS rule references an undeclared rule_set tag",
                ));
            }
        }
        let mut seen_services = std::collections::HashSet::new();
        for (index, svc) in self.services.iter().enumerate() {
            let tag = svc.tag().trim();
            if tag.is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("services").index(index + 1).field("tag"),
                    "invalid-config-value",
                    "service tag must not be empty",
                ));
            }
            if !seen_services.insert(tag) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("services").index(index + 1).field("tag"),
                    "duplicate-tag",
                    "duplicate service tag",
                ));
            }
            match svc {
                crate::experimental::SystemServiceConfig::Mcp(mcp) => {
                    mcp.validate_detailed(source)?;
                    if mcp.enabled && mcp.listen.is_empty() && !self.experimental.native_api.enabled
                    {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("services").field("mcp").field("listen"),
                            "invalid-config-value",
                            "MCP service without listen requires experimental.native_api to be enabled",
                        ));
                    }
                }
                crate::experimental::SystemServiceConfig::SsmApi { listen, .. } => {
                    if listen.parse::<std::net::SocketAddr>().is_err() {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("services")
                                .index(index + 1)
                                .field("listen"),
                            "invalid-config-value",
                            "service listen must be a valid ip:port socket address",
                        ));
                    }
                }
                crate::experimental::SystemServiceConfig::Resolved { listen, .. } => {
                    if let Some(addr) = listen.as_deref()
                        && !addr.trim().is_empty()
                        && addr.parse::<std::net::SocketAddr>().is_err()
                    {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("services")
                                .index(index + 1)
                                .field("listen"),
                            "invalid-config-value",
                            "resolved service listen must be a valid ip:port socket address",
                        ));
                    }
                }
                crate::experimental::SystemServiceConfig::Derp {
                    listen,
                    verify_client_url,
                    ..
                } => {
                    if listen.parse::<std::net::SocketAddr>().is_err() {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("services")
                                .index(index + 1)
                                .field("listen"),
                            "invalid-config-value",
                            "derp service listen must be a valid ip:port socket address",
                        ));
                    }
                    if let Some(raw_url) = verify_client_url.as_deref()
                        && !raw_url.trim().is_empty()
                    {
                        let valid = url::Url::parse(raw_url)
                            .is_ok_and(|u| matches!(u.scheme(), "http" | "https"));
                        if !valid {
                            return Err(config_validation_error(
                                source,
                                SettingPath::new("services")
                                    .index(index + 1)
                                    .field("verify_client_url"),
                                "invalid-config-value",
                                "derp service verify_client_url must be a valid http/https URL",
                            ));
                        }
                    }
                }
                crate::experimental::SystemServiceConfig::OomKiller { .. } => {}
                crate::experimental::SystemServiceConfig::Api(api) => {
                    use crate::subscription::HttpClientRef;
                    let client = api
                        .dashboard
                        .as_ref()
                        .and_then(|dashboard| dashboard.http_client.as_ref());
                    let invalid = api.invalid_field().or(match client {
                        Some(HttpClientRef::Tag(_)) => Some((
                            "dashboard",
                            "dashboard.http_client references an undeclared http_clients tag",
                        )),
                        Some(HttpClientRef::Inline { detour })
                            if !self.valid_download_detour(detour) =>
                        {
                            Some((
                                "dashboard",
                                "dashboard.http_client detour must be direct, routing or a group",
                            ))
                        }
                        _ => None,
                    });
                    if let Some((field, message)) = invalid {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("services").index(index + 1).field(field),
                            "invalid-config-value",
                            message,
                        ));
                    }
                }
            }
        }
        let mut seen_cert_providers = std::collections::HashSet::new();
        for (index, cp) in self.certificate_providers.iter().enumerate() {
            let tag = cp.tag().trim();
            if tag.is_empty() {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("certificate_providers")
                        .index(index + 1)
                        .field("tag"),
                    "invalid-config-value",
                    "certificate_provider tag must not be empty",
                ));
            }
            if !seen_cert_providers.insert(tag) {
                return Err(config_validation_error(
                    source,
                    SettingPath::new("certificate_providers")
                        .index(index + 1)
                        .field("tag"),
                    "duplicate-tag",
                    "duplicate certificate_provider tag",
                ));
            }
            match cp {
                crate::experimental::CertificateProviderConfig::OriginCa {
                    certificate,
                    certificate_path,
                    key,
                    key_path,
                    ..
                } => {
                    let has_cert = !certificate.is_empty()
                        || certificate_path
                            .as_deref()
                            .is_some_and(|p| !p.trim().is_empty());
                    let has_key = !key.is_empty()
                        || key_path.as_deref().is_some_and(|p| !p.trim().is_empty());
                    if has_cert && !has_key {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("certificate_providers")
                                .index(index + 1)
                                .field("key"),
                            "invalid-config-value",
                            "certificate_provider requires key or key_path when certificate is set",
                        ));
                    }
                }
                crate::experimental::CertificateProviderConfig::Acme {
                    domain,
                    certificate_path,
                    key_path,
                    alternative_http_port,
                    alternative_tls_port,
                    external_account,
                    dns01_challenge,
                    ..
                } => {
                    let has_files = certificate_path
                        .as_deref()
                        .is_some_and(|p| !p.trim().is_empty())
                        && key_path.as_deref().is_some_and(|p| !p.trim().is_empty());
                    if domain.is_empty() && !has_files {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("certificate_providers")
                                .index(index + 1)
                                .field("domain"),
                            "invalid-config-value",
                            "acme certificate_provider requires domain or certificate_path+key_path",
                        ));
                    }
                    if *alternative_http_port == Some(0) {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("certificate_providers")
                                .index(index + 1)
                                .field("alternative_http_port"),
                            "invalid-config-value",
                            "alternative_http_port must be greater than 0",
                        ));
                    }
                    if *alternative_tls_port == Some(0) {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("certificate_providers")
                                .index(index + 1)
                                .field("alternative_tls_port"),
                            "invalid-config-value",
                            "alternative_tls_port must be greater than 0",
                        ));
                    }
                    if let Some(eab) = external_account
                        && (eab.key_id.trim().is_empty() || eab.mac_key.trim().is_empty())
                    {
                        return Err(config_validation_error(
                            source,
                            SettingPath::new("certificate_providers")
                                .index(index + 1)
                                .field("external_account"),
                            "invalid-config-value",
                            "external_account requires non-empty key_id and mac_key",
                        ));
                    }
                    if let Some(dns01) = dns01_challenge {
                        let ok = match dns01 {
                            crate::experimental::AcmeDns01ChallengeConfig::Cloudflare {
                                api_token,
                            } => !api_token.trim().is_empty(),
                            crate::experimental::AcmeDns01ChallengeConfig::Alidns {
                                access_key_id,
                                access_key_secret,
                                ..
                            } => {
                                !access_key_id.trim().is_empty()
                                    && !access_key_secret.trim().is_empty()
                            }
                            crate::experimental::AcmeDns01ChallengeConfig::Acmedns {
                                username,
                                password,
                                subdomain,
                                server_url,
                            } => {
                                !username.trim().is_empty()
                                    && !password.trim().is_empty()
                                    && !subdomain.trim().is_empty()
                                    && !server_url.trim().is_empty()
                            }
                        };
                        if !ok {
                            return Err(config_validation_error(
                                source,
                                SettingPath::new("certificate_providers")
                                    .index(index + 1)
                                    .field("dns01_challenge"),
                                "invalid-config-value",
                                "dns01_challenge credentials must not be empty",
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Validate operator configuration through the legacy error API.
    pub fn validate(&self) -> Result<(), crate::ConfigError> {
        self.validate_detailed()
            .map_err(DetailedConfigError::into_legacy)
    }

    /// Validate operator configuration while retaining typed diagnostics.
    pub fn validate_detailed(&self) -> Result<(), DetailedConfigError> {
        let source = DiagnosticSources::new(None).root();
        self.validate_globals_detailed(&source)?;
        crate::node::validate_partial_node_collection(&self.nodes_vec())?;
        self.validate_reserved_names_detailed(&source)?;
        self.validate_references_detailed(&source)
    }
}
