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

    /// Replace any config-wide unresolved/missing subscription routing target warnings
    /// in `diagnostics` with the exact state of `self` (preserving existing file source).
    pub fn sync_unresolved_routing_target_warnings(
        &self,
        source: &SourceRef,
        awaiting: bool,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) {
        let source = diagnostics
            .iter()
            .find(|d| {
                matches!(
                    d.code,
                    "unresolved-routing-target-awaiting-subscription"
                        | "missing-subscription-routing-target"
                )
            })
            .map_or_else(|| source.clone(), |d| d.source.clone());
        diagnostics.retain(|d| {
            !matches!(
                d.code,
                "unresolved-routing-target-awaiting-subscription"
                    | "missing-subscription-routing-target"
            )
        });
        self.append_unresolved_routing_target_warnings(&source, awaiting, diagnostics);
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
}
