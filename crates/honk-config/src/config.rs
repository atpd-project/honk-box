mod decode;
mod diagnostics;
mod overlong;
mod resolver;
mod routing_targets;
mod seed;
mod strict;
mod validate;
use decode::parse_json_str_detailed;
pub(crate) use decode::{parse_json_value_detailed, safe_json_reason_pub};
pub use resolver::DefaultDomainResolverError;
pub use seed::ConfigSeed;
use seed::RawConfigSeed;
pub use strict::unknown_sing_box_keys;

use crate::diagnostic::{
    DetailedDiagnostic, DiagnosticSources, SettingPath, SourceRef, finish_attempt,
    report_detailed_diagnostics,
};
use crate::error::{DetailedConfigError, ErrorCategory};
use serde::de::DeserializeSeed;
use serde::{Deserialize, Serialize};
use serde_path_to_error::{Deserializer as PathDeserializer, Segment, Track};

use crate::ConfigDiagnostic;
use crate::dns::DnsConfig;
use crate::experimental::{ExperimentalConfig, ExperimentalRuntimeConfig};
use crate::group::Group;
pub use crate::inbound::{
    DEFAULT_TPROXY_MARK, EbpfInboundConfig, VpnServerBypass, VpnServerBypassConfig,
};
use crate::node::Node;
use crate::routing::RoutingConfig;
use crate::subscription::Subscription;
use crate::tailscale::TailscaleConfig;
use crate::types::{DialMode, DnsProtocol};

/// Stable identity of the built-in `direct` node across reloads and restarts.
pub const DIRECT_NODE_ID: uuid::Uuid =
    uuid::Uuid::from_u128(0x00000000_0000_4000_8000_00000000d1ec);
/// Stable identity of the built-in `block` node across reloads and restarts.
pub const BLOCK_NODE_ID: uuid::Uuid = uuid::Uuid::from_u128(0x00000000_0000_4000_8000_00000000b10c);

/// `preconnect_node_count` sentinel for the dae `'auto'` value: preconnect
/// `min(nodes, 8)` nodes. Kept as a `usize` sentinel so the serde formats
/// stay plain integers; `0` means disabled.
pub const PRECONNECT_NODE_COUNT_AUTO: usize = usize::MAX;

/// Named HTTP client configuration (`http_clients[]` in `sing-box`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HttpClientConfig {
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detour: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disable_http3: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout_ms: Option<u64>,
}

/// The CA certificates honk trusts instead of its built-in Mozilla list
/// (`certificate` section).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CertificateConfig {
    pub store: CertificateStore,
    #[serde(
        deserialize_with = "crate::inbound::deser_listable_strings",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub certificate: Vec<String>,
    #[serde(
        deserialize_with = "crate::inbound::deser_listable_strings",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub certificate_path: Vec<String>,
    #[serde(
        deserialize_with = "crate::inbound::deser_listable_strings",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub certificate_directory_path: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CertificateStore {
    #[default]
    System,
    Mozilla,
    None,
}

/// Operational logging and DNS syslog audit configuration (`log` section).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LogConfig {
    #[serde(default, skip_serializing_if = "is_false_bool")]
    pub disabled: bool,
    #[serde(
        default = "default_log_level",
        skip_serializing_if = "String::is_empty"
    )]
    pub level: String,
    /// Optional append-only operational log file. Relative paths resolve below
    /// [`ExperimentalRuntimeConfig::data_dir`]; empty keeps file logging disabled.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub output: String,
    #[serde(
        default = "crate::types::default_true",
        skip_serializing_if = "is_true_bool"
    )]
    pub timestamp: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub syslog_addr: String,
    #[serde(default, skip_serializing_if = "is_false_bool")]
    pub syslog_dns_enabled: bool,
    #[serde(default, skip_serializing_if = "is_false_bool")]
    pub syslog_cee_enabled: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub syslog_hostname: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub syslog_app_name: Option<String>,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            disabled: false,
            level: default_log_level(),
            output: String::new(),
            timestamp: true,
            syslog_addr: String::new(),
            syslog_dns_enabled: false,
            syslog_cee_enabled: false,
            syslog_hostname: String::new(),
            syslog_app_name: None,
        }
    }
}

impl LogConfig {
    /// Effective log level, respecting `disabled: true` and `"off"`.
    pub fn effective_level(&self) -> &str {
        if self.disabled || self.level.eq_ignore_ascii_case("off") {
            return "off";
        }
        let trimmed = self.level.trim();
        if trimmed.is_empty() { "info" } else { trimmed }
    }

    /// Effective RFC 5424 APP-NAME for DNS syslog audit (`"honk"` when unset).
    pub fn effective_syslog_app_name(&self) -> &str {
        self.syslog_app_name.as_deref().unwrap_or("honk")
    }
}

/// A unified outbound entry in [`Config::outbounds`] (either a proxy node or a policy group).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OutboundItem {
    Node(Box<Node>),
    Group(Box<Group>),
}

impl OutboundItem {
    pub fn as_node(&self) -> Option<&Node> {
        match self {
            Self::Node(n) => Some(n),
            Self::Group(_) => None,
        }
    }

    pub fn as_node_mut(&mut self) -> Option<&mut Node> {
        match self {
            Self::Node(n) => Some(n),
            Self::Group(_) => None,
        }
    }

    pub fn as_group(&self) -> Option<&Group> {
        match self {
            Self::Group(g) => Some(g),
            Self::Node(_) => None,
        }
    }

    pub fn as_group_mut(&mut self) -> Option<&mut Group> {
        match self {
            Self::Group(g) => Some(g),
            Self::Node(_) => None,
        }
    }
}

impl From<Node> for OutboundItem {
    fn from(node: Node) -> Self {
        Self::Node(Box::new(node))
    }
}

impl From<Group> for OutboundItem {
    fn from(group: Group) -> Self {
        Self::Group(Box::new(group))
    }
}

/// Main honk configuration.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Config {
    pub log: LogConfig,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inbounds: Vec<crate::inbound::InboundConfig>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outbounds: Vec<OutboundItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<crate::endpoint::EndpointConfig>,
    #[serde(rename = "providers", skip_serializing_if = "Vec::is_empty")]
    pub subscriptions: Vec<Subscription>,
    #[serde(rename = "route")]
    pub routing: RoutingConfig,
    pub dns: DnsConfig,
    pub experimental: ExperimentalConfig,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub http_clients: Vec<HttpClientConfig>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub services: Vec<crate::experimental::SystemServiceConfig>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub certificate_providers: Vec<crate::experimental::CertificateProviderConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<CertificateConfig>,
    /// Only while it is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ntp: Option<crate::ntp::NtpConfig>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub network_namespaces: Vec<crate::netns::NetworkNamespaceConfig>,
}

fn is_false_bool(v: &bool) -> bool {
    !*v
}

fn is_true_bool(v: &bool) -> bool {
    *v
}

/// Whether a configured interface entry means "the default-route interface":
/// empty, or `auto` ignoring surrounding whitespace and ASCII case.
pub fn is_auto_interface(name: &str) -> bool {
    let name = name.trim();
    name.is_empty() || name.eq_ignore_ascii_case("auto")
}

/// Host CIDRs (`addr/32`, `addr/128`) for every global-scoped address on
/// `iface`. An auto entry (see [`is_auto_interface`]) is `default_interface`.
/// Missing or unresolved interfaces yield an empty list.
fn interface_host_cidrs(iface: &str, default_interface: Option<&str>) -> Vec<String> {
    let iface = iface.trim();
    let iface = if is_auto_interface(iface) {
        match default_interface {
            Some(name) if !name.is_empty() => name,
            _ => return Vec::new(),
        }
    } else {
        iface
    };
    // getifaddrs(3) — no `ip` subprocess needed. Link-local addresses
    // (v4 169.254/16, v6 fe80::/10) are excluded, matching the old
    // "not scope link" filter.
    #[cfg(not(unix))]
    {
        let _ = iface;
        Vec::new()
    }
    #[cfg(unix)]
    {
        let mut cidrs = Vec::new();
        // SAFETY: getifaddrs allocates a linked list freed by freeifaddrs;
        // all pointers are checked before dereference.
        unsafe {
            let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
            if libc::getifaddrs(&mut head) != 0 {
                return cidrs;
            }
            let mut cur = head;
            while !cur.is_null() {
                let ifa = &*cur;
                let name = std::ffi::CStr::from_ptr(ifa.ifa_name).to_string_lossy();
                if name == iface && !ifa.ifa_addr.is_null() {
                    let family = (*ifa.ifa_addr).sa_family as i32;
                    if family == libc::AF_INET {
                        // s_addr is network byte order in memory — read it in
                        // native order to get the wire bytes as-is.
                        let a = (*(ifa.ifa_addr as *const libc::sockaddr_in))
                            .sin_addr
                            .s_addr
                            .to_ne_bytes();
                        if !(a[0] == 169 && a[1] == 254) {
                            cidrs.push(format!("{}.{}.{}.{}/32", a[0], a[1], a[2], a[3]));
                        }
                    } else if family == libc::AF_INET6 {
                        let a = (*(ifa.ifa_addr as *const libc::sockaddr_in6))
                            .sin6_addr
                            .s6_addr;
                        if !(a[0] == 0xfe && (a[1] & 0xc0) == 0x80) {
                            cidrs.push(format!("{}/128", std::net::Ipv6Addr::from(a)));
                        }
                    }
                }
                cur = ifa.ifa_next;
            }
            libc::freeifaddrs(head);
        }
        cidrs
    }
}

/// Parse `/proc/net/route` and select a real destination/mask-zero route.
pub fn default_route_interface_from(text: &str) -> Option<String> {
    let mut best: Option<(u32, String)> = None;
    for line in text.lines().skip(1) {
        let mut fields = line.split_whitespace();
        let Some(interface) = fields.next() else {
            continue;
        };
        let Some(destination) = fields.next() else {
            continue;
        };
        let Some(metric) = fields.nth(4) else {
            continue;
        };
        let Some(mask) = fields.next() else {
            continue;
        };
        if destination != "00000000" || mask != "00000000" {
            continue;
        }
        let metric = metric.parse::<u32>().unwrap_or(u32::MAX);
        if best.as_ref().is_none_or(|(current, _)| metric < *current) {
            best = Some((metric, interface.to_string()));
        }
    }
    best.map(|(_, interface)| interface)
}

#[cfg(test)]
mod default_route_tests {
    use super::default_route_interface_from;

    #[test]
    fn default_route_parser_waits_for_a_real_default_and_uses_lowest_metric() {
        let header = "Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT\n";
        let no_default = format!("{header}campus0 0000A8C0 00000000 0001 0 0 10 00FFFFFF 0 0 0\n");
        assert_eq!(default_route_interface_from(&no_default), None);

        let routes = format!(
            "{header}ethernet0 00000000 00000000 0003 0 0 600 00000000 0 0 0\n\
             wifi0 00000000 00000000 0003 0 0 100 00000000 0 0 0\n"
        );
        assert_eq!(
            default_route_interface_from(&routes).as_deref(),
            Some("wifi0")
        );
    }
}

fn default_log_level() -> String {
    "info".into()
}

fn config_validation_error(
    source: &SourceRef,
    setting: SettingPath,
    code: &'static str,
    message: impl Into<std::borrow::Cow<'static, str>>,
) -> DetailedConfigError {
    DetailedConfigError::new(
        ErrorCategory::Validation,
        code,
        source.clone(),
        setting,
        message,
    )
}

fn remap_group_node_ids<'a>(
    groups: impl Iterator<Item = &'a mut Group>,
    node_ids: impl Iterator<Item = (uuid::Uuid, uuid::Uuid, bool)>,
    source: &SourceRef,
) -> Result<(), DetailedConfigError> {
    struct Identity {
        canonical: uuid::Uuid,
        ambiguous: bool,
        includes_chain: bool,
    }

    let mut stored = std::collections::HashMap::<_, Identity>::new();
    let mut changed = false;
    let mut ambiguous_chain = false;
    for (previous, canonical, chain) in node_ids {
        changed |= previous != canonical;
        if previous.is_nil() {
            continue;
        }
        stored
            .entry(previous)
            .and_modify(|identity| {
                identity.ambiguous = true;
                identity.includes_chain |= chain;
                ambiguous_chain |= identity.includes_chain;
            })
            .or_insert(Identity {
                canonical,
                ambiguous: false,
                includes_chain: chain,
            });
    }
    if !changed && !ambiguous_chain {
        return Ok(());
    }

    for (group_index, group) in groups.enumerate() {
        let mut members = Vec::with_capacity(if changed { group.nodes.len() } else { 0 });
        for (member_index, id) in group.nodes.iter().enumerate() {
            let id = match stored.get(id) {
                Some(identity) if !identity.ambiguous => identity.canonical,
                Some(identity) if identity.includes_chain => {
                    let ordinal = group_index + 1;
                    let mut error = config_validation_error(
                        source,
                        SettingPath::new("groups")
                            .index(ordinal)
                            .field("nodes")
                            .index(member_index + 1),
                        "ambiguous-group-node-reference",
                        "group references an ID shared by several node declarations",
                    );
                    error.diagnostic.value = crate::diagnostic::SafeValue::Ordinal(ordinal);
                    error.diagnostic.entry_index = Some(ordinal);
                    return Err(error);
                }
                // Preserve the existing policy for ambiguous physical aliases.
                _ => *id,
            };
            if changed && !members.contains(&id) {
                members.push(id);
            }
        }
        if changed {
            group.nodes = members;
            for tag in &mut group.outbounds {
                if let Ok(parsed) = uuid::Uuid::parse_str(tag)
                    && let Some(identity) = stored.get(&parsed)
                    && !identity.ambiguous
                {
                    *tag = identity.canonical.to_string();
                }
            }
        }
    }
    Ok(())
}

impl Config {
    /// The built-in `direct` node name (usable as a group member without
    /// being declared in the config).
    pub const BUILTIN_DIRECT_NODE: &'static str = "direct";
    /// The built-in `block` node name.
    pub const BUILTIN_BLOCK_NODE: &'static str = "block";

    /// Gateway eBPF configuration from the first `inbounds[type="ebpf"]` entry,
    /// or the default [`EbpfInboundConfig`] when no eBPF inbound is configured.
    pub fn ebpf_inbound(&self) -> &EbpfInboundConfig {
        static DEFAULT_EBPF: std::sync::LazyLock<EbpfInboundConfig> =
            std::sync::LazyLock::new(EbpfInboundConfig::default);
        self.inbounds
            .iter()
            .find_map(|ib| ib.as_ebpf())
            .unwrap_or(&DEFAULT_EBPF)
    }

    /// Mutable gateway eBPF configuration, lazily creating an `inbounds[type="ebpf"]`
    /// entry if none is present.
    pub fn ebpf_inbound_mut(&mut self) -> &mut EbpfInboundConfig {
        if let Some(pos) = self
            .inbounds
            .iter()
            .position(|ib| ib.kind() == crate::inbound::InboundType::Ebpf)
        {
            return self.inbounds[pos]
                .as_ebpf_mut()
                .expect("ebpf inbound carries EbpfInboundConfig");
        }
        self.inbounds.push(crate::inbound::InboundConfig::from_ebpf(
            "ebpf-in".to_owned(),
            EbpfInboundConfig::default(),
        ));
        self.inbounds
            .last_mut()
            .expect("just pushed ebpf inbound")
            .as_ebpf_mut()
            .expect("ebpf inbound carries EbpfInboundConfig")
    }

    /// Cross-platform runtime tuning under `experimental.runtime`.
    pub fn runtime(&self) -> &ExperimentalRuntimeConfig {
        &self.experimental.runtime
    }

    /// Mutable cross-platform runtime tuning under `experimental.runtime`.
    pub fn runtime_mut(&mut self) -> &mut ExperimentalRuntimeConfig {
        &mut self.experimental.runtime
    }

    /// Whether `inbounds[]` contains an explicit `type: "ebpf"` gateway entry.
    pub fn has_ebpf_inbound(&self) -> bool {
        self.inbounds
            .iter()
            .any(|ib| ib.kind() == crate::inbound::InboundType::Ebpf)
    }

    /// Configured MCP service entry inside `services[]`, if present.
    pub fn mcp(&self) -> Option<&crate::experimental::McpServiceConfig> {
        self.services.iter().find_map(|svc| match svc {
            crate::experimental::SystemServiceConfig::Mcp(mcp) => Some(mcp),
            _ => None,
        })
    }

    /// Mutable reference to the configured MCP service entry inside `services[]`, if present.
    pub fn mcp_mut(&mut self) -> Option<&mut crate::experimental::McpServiceConfig> {
        self.services.iter_mut().find_map(|svc| match svc {
            crate::experimental::SystemServiceConfig::Mcp(mcp) => Some(mcp),
            _ => None,
        })
    }

    /// The `type: "api"` entries of `services[]`.
    pub fn api_services(&self) -> impl Iterator<Item = &crate::experimental::ApiServiceConfig> {
        self.services.iter().filter_map(|svc| match svc {
            crate::experimental::SystemServiceConfig::Api(api) => Some(api),
            _ => None,
        })
    }

    /// Set or clear the MCP service entry inside `services[]`.
    pub fn set_mcp(&mut self, mcp: Option<crate::experimental::McpServiceConfig>) {
        self.services
            .retain(|svc| !matches!(svc, crate::experimental::SystemServiceConfig::Mcp(_)));
        if let Some(mcp) = mcp {
            self.services
                .push(crate::experimental::SystemServiceConfig::Mcp(mcp));
        }
    }

    /// Iterate over all configured Tailscale endpoints inside `endpoints[]`.
    pub fn tailscales(&self) -> impl Iterator<Item = &TailscaleConfig> {
        self.endpoints
            .iter()
            .filter_map(crate::endpoint::EndpointConfig::as_tailscale)
    }

    /// Mutably iterate over all configured Tailscale endpoints inside `endpoints[]`.
    pub fn tailscales_mut(&mut self) -> impl Iterator<Item = &mut TailscaleConfig> {
        self.endpoints
            .iter_mut()
            .filter_map(crate::endpoint::EndpointConfig::as_tailscale_mut)
    }

    /// Whether at least one Tailscale endpoint is configured.
    pub fn has_tailscales(&self) -> bool {
        self.tailscales().next().is_some()
    }

    /// Append a Tailscale endpoint configuration into `endpoints[]`.
    pub fn push_tailscale(&mut self, ts: TailscaleConfig) {
        self.endpoints
            .push(crate::endpoint::EndpointConfig::from_tailscale(ts));
    }

    /// Iterate over all proxy nodes in `outbounds[]`.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.outbounds.iter().filter_map(OutboundItem::as_node)
    }

    /// Mutably iterate over all proxy nodes in `outbounds[]`.
    pub fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.outbounds
            .iter_mut()
            .filter_map(OutboundItem::as_node_mut)
    }

    /// Iterate over all policy groups in `outbounds[]`.
    pub fn groups(&self) -> impl Iterator<Item = &Group> {
        self.outbounds.iter().filter_map(OutboundItem::as_group)
    }

    /// Mutably iterate over all policy groups in `outbounds[]`.
    pub fn groups_mut(&mut self) -> impl Iterator<Item = &mut Group> {
        self.outbounds
            .iter_mut()
            .filter_map(OutboundItem::as_group_mut)
    }

    /// Clone all proxy nodes into a `Vec<Node>`.
    pub fn nodes_vec(&self) -> Vec<Node> {
        self.nodes().cloned().collect()
    }

    /// Clone all policy groups into a `Vec<Group>`.
    pub fn groups_vec(&self) -> Vec<Group> {
        self.groups().cloned().collect()
    }

    /// Number of proxy nodes in `outbounds[]`.
    pub fn node_count(&self) -> usize {
        self.nodes().count()
    }

    /// Number of policy groups in `outbounds[]`.
    pub fn group_count(&self) -> usize {
        self.groups().count()
    }

    /// Append a proxy node to `outbounds[]`.
    pub fn push_node(&mut self, node: Node) {
        self.outbounds.push(OutboundItem::Node(Box::new(node)));
    }

    /// Append a policy group to `outbounds[]`.
    pub fn push_group(&mut self, group: Group) {
        self.outbounds.push(OutboundItem::Group(Box::new(group)));
    }

    /// Append multiple proxy nodes to `outbounds[]`.
    pub fn extend_nodes(&mut self, nodes: impl IntoIterator<Item = Node>) {
        self.outbounds
            .extend(nodes.into_iter().map(|n| OutboundItem::Node(Box::new(n))));
    }

    /// Append multiple policy groups to `outbounds[]`.
    pub fn extend_groups(&mut self, groups: impl IntoIterator<Item = Group>) {
        self.outbounds
            .extend(groups.into_iter().map(|g| OutboundItem::Group(Box::new(g))));
    }

    /// Retain only proxy nodes matching `f` (groups are preserved untouched).
    pub fn retain_nodes(&mut self, mut f: impl FnMut(&Node) -> bool) {
        self.outbounds.retain(|item| match item {
            OutboundItem::Node(n) => f(n),
            OutboundItem::Group(_) => true,
        });
    }

    /// Retain only policy groups matching `f` (nodes are preserved untouched).
    pub fn retain_groups(&mut self, mut f: impl FnMut(&Group) -> bool) {
        self.outbounds.retain(|item| match item {
            OutboundItem::Group(g) => f(g),
            OutboundItem::Node(_) => true,
        });
    }

    /// Replace all proxy nodes in `outbounds[]` while preserving groups.
    pub fn set_nodes(&mut self, nodes: Vec<Node>) {
        self.retain_nodes(|_| false);
        self.extend_nodes(nodes);
    }

    /// Replace all policy groups in `outbounds[]` while preserving nodes.
    pub fn set_groups(&mut self, groups: Vec<Group>) {
        self.retain_groups(|_| false);
        self.extend_groups(groups);
    }

    /// Resolve programmatic groups against the current nodes and subscriptions in-place.
    pub fn resolve_programmatic_groups(&mut self) {
        let nodes = self.nodes_vec();
        let mut groups = self.groups_vec();
        crate::group::resolve_programmatic_groups(&mut groups, &nodes, &self.subscriptions);
        let mut group_iter = groups.into_iter();
        for item in &mut self.outbounds {
            if let OutboundItem::Group(g) = item
                && let Some(updated) = group_iter.next()
            {
                **g = updated;
            }
        }
    }

    /// Inject the built-in `direct`/`block` nodes and any synthesized `tailscale`
    /// instance outbounds unless already present. Idempotent.
    pub fn ensure_builtin_nodes(&mut self) {
        let builtins: Vec<Node> = std::iter::once(Self::builtin_direct_node())
            .chain(std::iter::once(Self::builtin_block_node()))
            .chain(
                self.endpoints
                    .iter()
                    .filter_map(crate::endpoint::EndpointConfig::as_tailscale)
                    .map(Self::builtin_tailscale_node),
            )
            .collect();
        for builtin in builtins {
            if !self.nodes().any(|n| n.name == builtin.name) {
                self.push_node(builtin);
            }
        }
    }

    /// The built-in node registered under `name`, falling back to a fresh
    /// built-in definition when [`Self::ensure_builtin_nodes`] has not run.
    /// `None` for any non-built-in name.
    pub fn builtin_node(&self, name: &str) -> Option<crate::node::Node> {
        let fresh = match name {
            Self::BUILTIN_DIRECT_NODE => Self::builtin_direct_node(),
            Self::BUILTIN_BLOCK_NODE => Self::builtin_block_node(),
            _ => {
                let ts = self.tailscales().find(|ts| ts.name == name)?;
                Self::builtin_tailscale_node(ts)
            }
        };
        Some(
            self.nodes()
                .find(|n| n.name == name)
                .cloned()
                .unwrap_or(fresh),
        )
    }

    pub(crate) fn has_bridge(&self, name: &str) -> bool {
        self.nodes()
            .any(|node| node.name == name && node.protocol() == crate::types::NodeProtocol::Bridge)
    }

    /// Synthesize a built-in node representing a configured `tailscale { ... }` instance.
    pub fn builtin_tailscale_node(ts: &crate::tailscale::TailscaleConfig) -> crate::node::Node {
        crate::node::Node {
            id: ts.id,
            name: ts.name.clone(),
            address: ts.effective_control_url().to_owned(),
            host: ts.name.clone(),
            port: 0,
            outbound: crate::node::OutboundConfig::Tailscale,
            ..Default::default()
        }
    }

    /// A fresh built-in `direct` node definition.
    pub fn builtin_direct_node() -> crate::node::Node {
        crate::node::Node {
            id: DIRECT_NODE_ID,
            name: Self::BUILTIN_DIRECT_NODE.to_string(),
            outbound: crate::node::OutboundConfig::Direct,
            ..Default::default()
        }
    }

    /// A fresh built-in `block` node definition.
    pub fn builtin_block_node() -> crate::node::Node {
        crate::node::Node {
            id: BLOCK_NODE_ID,
            name: Self::BUILTIN_BLOCK_NODE.to_string(),
            outbound: crate::node::OutboundConfig::Block,
            ..Default::default()
        }
    }

    /// Current host CIDRs on configured LAN/WAN interfaces, used to detect
    /// address changes rather than synthesize routing rules. Missing
    /// interfaces and an unresolved `auto` entry are omitted; `auto` entries
    /// use `default_interface`, the caller's resolution.
    pub fn local_direct_cidrs(&self, default_interface: Option<&str>) -> Vec<String> {
        let mut cidrs = Vec::new();
        let ebpf = self.ebpf_inbound();
        for iface in &ebpf.lan_interface {
            cidrs.extend(interface_host_cidrs(iface, default_interface));
        }
        for iface in &ebpf.wan_interface {
            cidrs.extend(interface_host_cidrs(iface, default_interface));
        }
        cidrs.sort();
        cidrs.dedup();
        cidrs
    }

    pub fn from_file(path: &str) -> Result<Self, crate::ConfigError> {
        let mut diagnostics = Vec::new();
        let result = Self::from_file_with_detailed_diagnostics(path, &mut diagnostics);
        report_detailed_diagnostics(&diagnostics);
        result.map_err(DetailedConfigError::into_legacy)
    }

    /// Compatibility projection of the detailed data API; never logs.
    pub fn from_file_with_diagnostics(
        path: &str,
        diagnostics: &mut Vec<ConfigDiagnostic>,
    ) -> Result<Self, crate::ConfigError> {
        let mut detailed = Vec::new();
        let result = Self::from_file_with_detailed_diagnostics(path, &mut detailed);
        diagnostics.extend(detailed.iter().map(DetailedDiagnostic::to_legacy));
        result.map_err(DetailedConfigError::into_legacy)
    }

    /// Load with failure-preserving diagnostics. Each format owns a separate source table.
    pub fn from_file_with_detailed_diagnostics(
        path: &str,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Self, DetailedConfigError> {
        let result = Self::load_file_attempt(path, diagnostics);
        finish_attempt(result, diagnostics)
    }

    /// Load a bounded JSON candidate, retaining the exact consumed source bytes.
    /// Overlay paths must already be authorized by the caller.
    pub fn from_json_file_with_sources(
        path: &std::path::Path,
        overlay: &std::collections::HashMap<std::path::PathBuf, std::sync::Arc<str>>,
        limits: crate::sources::SourceLimits,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<crate::sources::LoadedConfig, DetailedConfigError> {
        crate::sources::load_json_sources(path, overlay, limits, diagnostics)
    }

    /// Load a JSON config tree held entirely in memory; see
    /// [`load_json_sources_in_memory`](crate::sources::load_json_sources_in_memory).
    pub fn from_json_sources_in_memory(
        path: &std::path::Path,
        sources: &std::collections::HashMap<std::path::PathBuf, std::sync::Arc<str>>,
        limits: crate::sources::SourceLimits,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<crate::sources::LoadedConfig, DetailedConfigError> {
        crate::sources::load_json_sources_in_memory(path, sources, limits, diagnostics)
    }

    fn load_file_attempt(
        path: &str,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Self, DetailedConfigError> {
        let source = DiagnosticSources::new(Some(path.into())).root();
        let content: std::sync::Arc<str> = std::fs::read_to_string(path)
            .map_err(|error| DetailedConfigError::from_config_error(error.into(), source.clone()))?
            .into();
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase);
        if ext.as_deref() == Some("dae") {
            return Err(DetailedConfigError::new(
                ErrorCategory::Parse,
                "unsupported-config-format",
                source,
                SettingPath::new("config"),
                "legacy .dae configuration format was removed; use JSON configuration",
            ));
        }
        let mut config = parse_json_str_detailed(&content, diagnostics, source.clone())?;
        if let Some(base_dir) = std::path::Path::new(path).parent() {
            config.resolve_relative_rule_set_paths(base_dir);
        }
        config.derive_physical_node_ids(&source)?;
        config.resolve_programmatic_groups();
        Ok(config)
    }

    /// Resolve relative `route.rule_set[].path` and `initial_path` entries against
    /// `base_dir` (the directory containing the configuration file).
    ///
    /// Absolute paths are left untouched. To preserve backwards compatibility with
    /// deployments that place relative rule-set files under the process working
    /// directory instead of alongside the config file, a relative path is kept as-is
    /// when the file does not exist under `base_dir` but already exists relative to
    /// the current working directory.
    pub fn resolve_relative_rule_set_paths(&mut self, base_dir: &std::path::Path) {
        if base_dir.as_os_str().is_empty() {
            return;
        }
        for rs in &mut self.routing.rule_set {
            let tag = rs.tag.trim().to_owned();
            if let Some(resolved) = resolve_rule_set_path(&rs.path, &tag, base_dir) {
                rs.path = resolved;
            }
            if let Some(resolved) = resolve_rule_set_path(&rs.initial_path, &tag, base_dir) {
                rs.initial_path = resolved;
            }
        }
    }

    pub fn to_file(&self, path: &str) -> Result<(), crate::ConfigError> {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);

        if ext.as_deref() == Some("dae") {
            return Err(crate::ConfigError::Serialization(
                "legacy .dae configuration format was removed; use .json".into(),
            ));
        }
        let content = self.to_json_string()?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Serialize the configuration to a pretty-printed JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::ConfigError> {
        serde_json::to_string_pretty(self)
            .map_err(|e| crate::ConfigError::Serialization(e.to_string()))
    }

    /// Parse a configuration from a JSON string (canonical honk JSON or sing-box JSON).
    pub fn from_json_str(s: &str) -> Result<Self, crate::ConfigError> {
        let mut diagnostics = Vec::new();
        let result = Self::from_json_str_with_detailed_diagnostics(s, &mut diagnostics);
        report_detailed_diagnostics(&diagnostics);
        result.map_err(DetailedConfigError::into_legacy)
    }

    pub fn from_json_str_with_detailed_diagnostics(
        s: &str,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Self, DetailedConfigError> {
        let source = DiagnosticSources::new(None).root();
        let result =
            parse_json_str_detailed(s, diagnostics, source.clone()).and_then(|mut config| {
                config.derive_physical_node_ids(&source)?;
                config.resolve_programmatic_groups();
                Ok(config)
            });
        finish_attempt(result, diagnostics)
    }

    /// Keep structured chain IDs as membership aliases until their hops bind.
    fn derive_physical_node_ids(&mut self, source: &SourceRef) -> Result<(), DetailedConfigError> {
        let check_tolerance_ms = self.runtime().check_tolerance_ms;
        for group in self.groups_mut() {
            if group.policy == crate::group::GroupPolicy::URLTest && !group.own.tolerance {
                group.tolerance = check_tolerance_ms;
            }
        }
        for ts in self.tailscales_mut() {
            ts.id = ts.derived_id();
        }
        let preserve_aliases = self.groups().any(|group| !group.nodes.is_empty())
            && self
                .nodes()
                .any(|node| !node.id.is_nil() && node.chain_hops().is_some());
        let used_group_node_ids: std::collections::HashSet<uuid::Uuid> = if preserve_aliases {
            self.groups()
                .flat_map(|group| group.nodes.iter())
                .copied()
                .collect()
        } else {
            std::collections::HashSet::new()
        };
        let endpoints = &self.endpoints;
        let mut identities: Vec<_> = self
            .outbounds
            .iter_mut()
            .filter_map(OutboundItem::as_node_mut)
            .filter_map(|node| {
                let previous = node.id;
                let chain = match node.outbound {
                    crate::node::OutboundConfig::Direct | crate::node::OutboundConfig::Block => {
                        return None;
                    }
                    crate::node::OutboundConfig::Chain(_) => true,
                    crate::node::OutboundConfig::Tailscale => {
                        let ts = endpoints
                            .iter()
                            .filter_map(crate::endpoint::EndpointConfig::as_tailscale)
                            .find(|ts| ts.name == node.name)?;
                        node.id = ts.id;
                        false
                    }
                    _ => {
                        node.id = node.derive_id();
                        false
                    }
                };
                Some((node, previous, chain))
            })
            .collect();
        if preserve_aliases {
            let physical_ids: std::collections::HashSet<_> = identities
                .iter()
                .filter_map(|(node, _, chain)| (!*chain).then_some(node.id))
                .collect();
            if identities
                .iter()
                .any(|(node, _, chain)| *chain && physical_ids.contains(&node.id))
            {
                // Keep a chain's stored alias distinct even when normalization
                // gives a formerly different physical node that same ID.
                let used: std::collections::HashSet<_> = identities
                    .iter()
                    .map(|(_, previous, _)| *previous)
                    .chain(used_group_node_ids)
                    .collect();
                let mut aliases = (1..=u128::MAX)
                    .rev()
                    .map(uuid::Uuid::from_u128)
                    .filter(|id| !physical_ids.contains(id) && !used.contains(id));
                for (node, _, chain) in &mut identities {
                    if *chain && physical_ids.contains(&node.id) {
                        node.id = aliases.next().expect("unused stored membership alias");
                    }
                }
            }
        }
        let remaps: Vec<_> = identities
            .into_iter()
            .map(|(node, previous, chain)| (previous, node.id, chain))
            .collect();
        remap_group_node_ids(self.groups_mut(), remaps.into_iter(), source)
    }

    /// Index of the first group from which some leaf's route through group
    /// exits is longer than `MAX_CHAIN_HOPS`. Each leaf is composed with the
    /// exits on its path by [`group_graph::compose`], as selection dials it.
    /// The walk reaches as far as selection does: the same depth limit, each
    /// group once per path, only the first node a `final` names. It also counts
    /// a zero-hop leaf in every group, so an exit stack alone counts.
    ///
    /// [`group_graph::compose`]: crate::group_graph::compose
    fn overlong_group_route(&self) -> Option<usize> {
        if self.groups().all(|group| group.exit.is_none()) {
            return None;
        }
        let groups = self.groups_vec();
        let nodes = self.nodes_vec();
        let graph = crate::group_graph::GroupGraph::new(&groups, &nodes);
        let mut walk = overlong::Overlong::new(&graph);
        (0..graph.len()).find(|root| walk.overlong(*root))
    }

    /// Assemble an owned candidate with all provider nodes present. Membership
    /// is rebuilt only after identities and stored member aliases are final.
    /// Group exits and route lengths are checked against the rebuilt snapshot.
    pub fn assemble(
        mut self,
        rebuild_membership: impl FnOnce(&mut [Group], &[Node], &[Subscription]),
    ) -> Result<Self, DetailedConfigError> {
        let source = DiagnosticSources::new(None).root();
        self.validate_globals_detailed(&source)?;
        let mut nodes = self.nodes_vec();
        let mut changed = crate::node::bind_node_collection(&mut nodes)?
            .into_iter()
            .peekable();
        let remaps: Option<Vec<_>> = if changed.peek().is_some() {
            Some(
                nodes
                    .iter()
                    .enumerate()
                    .map(|(index, node)| {
                        let previous = changed
                            .next_if(|(changed_index, _)| *changed_index == index)
                            .map_or(node.id, |(_, id)| id);
                        (previous, node.id, node.chain_hops().is_some())
                    })
                    .collect(),
            )
        } else {
            None
        };
        let mut groups = self.groups_vec();
        if let Some(remaps) = remaps {
            remap_group_node_ids(groups.iter_mut(), remaps.into_iter(), &source)?;
        }
        rebuild_membership(&mut groups, &nodes, &self.subscriptions);
        let mut node_iter = nodes.into_iter();
        let mut group_iter = groups.into_iter();
        for item in &mut self.outbounds {
            match item {
                OutboundItem::Node(n) => {
                    if let Some(updated) = node_iter.next() {
                        **n = updated;
                    }
                }
                OutboundItem::Group(g) => {
                    if let Some(updated) = group_iter.next() {
                        **g = updated;
                    }
                }
            }
        }
        self.validate_assembled_references(&source)?;
        Ok(self)
    }

    /// Verify a fully assembled snapshot before admitting it to a runtime.
    /// This checks the stored chain bindings before validating group exits and
    /// the other references in the rebuilt membership.
    pub fn validate_assembled(&self) -> Result<(), DetailedConfigError> {
        let source = DiagnosticSources::new(None).root();
        self.validate_globals_detailed(&source)?;
        crate::node::validate_node_collection(&self.nodes_vec())?;
        self.validate_assembled_references(&source)
    }

    fn validate_assembled_references(&self, source: &SourceRef) -> Result<(), DetailedConfigError> {
        // Provider display names are not operator declarations of reserved builtins.
        self.validate_references_detailed(source)?;

        let node_ids: std::collections::HashSet<_> = self.nodes().map(|node| node.id).collect();
        let group_names: std::collections::HashSet<_> =
            self.groups().map(|group| group.name.as_str()).collect();
        let target_exists = |target: &str| {
            matches!(target, Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE)
                || self.nodes().any(|node| node.name == target)
                || group_names.contains(target)
                || self.tailscales().any(|ts| ts.name == target)
        };
        let error = |setting, code, message, ordinal| {
            let mut error = DetailedConfigError::new(
                ErrorCategory::Validation,
                code,
                source.clone(),
                setting,
                message,
            );
            error.diagnostic.value = crate::diagnostic::SafeValue::Ordinal(ordinal);
            error.diagnostic.entry_index = Some(ordinal);
            error
        };

        for (group_index, group) in self.groups().enumerate() {
            for (outbound_index, tag) in group.outbounds.iter().enumerate() {
                let parsed_uuid = uuid::Uuid::parse_str(tag).ok();
                let known = matches!(
                    tag.as_str(),
                    Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE | "dns"
                ) || group_names.contains(tag.as_str())
                    || self.tailscales().any(|ts| ts.name == *tag)
                    || self
                        .nodes()
                        .any(|node| node.name == *tag || parsed_uuid == Some(node.id));
                if !known {
                    return Err(error(
                        SettingPath::new("groups")
                            .index(group_index + 1)
                            .field("outbounds")
                            .index(outbound_index + 1),
                        "invalid-group-outbound-reference",
                        "group references an unknown outbound tag",
                        group_index + 1,
                    ));
                }
            }
            for (member_index, node_id) in group.nodes.iter().enumerate() {
                if !node_ids.contains(node_id) {
                    return Err(error(
                        SettingPath::new("groups")
                            .index(group_index + 1)
                            .field("nodes")
                            .index(member_index + 1),
                        "invalid-group-node-reference",
                        "group references a node outside the assembled collection",
                        group_index + 1,
                    ));
                }
            }
            for (nested_index, nested_name) in group.groups.iter().enumerate() {
                if !group_names.contains(nested_name.as_str()) {
                    return Err(error(
                        SettingPath::new("groups")
                            .index(group_index + 1)
                            .field("groups")
                            .index(nested_index + 1),
                        "invalid-nested-group-reference",
                        "group references an unknown nested group",
                        group_index + 1,
                    ));
                }
            }
            if let Some(final_outbound) = group.final_outbound.as_deref()
                && !target_exists(final_outbound)
            {
                return Err(error(
                    SettingPath::new("groups")
                        .index(group_index + 1)
                        .field("final"),
                    "invalid-group-final-target",
                    "group final target is not an assembled node, group, or builtin",
                    group_index + 1,
                ));
            }
            if let Some(exit) = group.exit.as_deref() {
                let reject = |code, message| {
                    error(
                        SettingPath::new("groups")
                            .index(group_index + 1)
                            .field("exit"),
                        code,
                        message,
                        group_index + 1,
                    )
                };
                if group_names.contains(exit)
                    || matches!(exit, Self::BUILTIN_DIRECT_NODE | Self::BUILTIN_BLOCK_NODE)
                {
                    return Err(reject(
                        "unsupported-group-exit-target",
                        "group exit must be a proxy node, not a group or builtin",
                    ));
                }
                let mut matches = self.nodes().filter(|node| node.name == exit);
                match (matches.next(), matches.next()) {
                    (None, _) => {
                        return Err(reject(
                            "invalid-group-exit-target",
                            "group exit is not an assembled node",
                        ));
                    }
                    (Some(_), Some(_)) => {
                        return Err(reject(
                            "ambiguous-group-exit-target",
                            "group exit name matches several assembled nodes",
                        ));
                    }
                    (Some(node), None) if node.chain_hops().is_some() => {
                        return Err(reject(
                            "unsupported-group-exit-target",
                            "group exit must not be a proxy chain",
                        ));
                    }
                    (Some(node), None) if !node.supports_tunneled_dial() => {
                        return Err(reject(
                            "unsupported-group-exit-target",
                            "group exit must support tunneled dial",
                        ));
                    }
                    (Some(_), None) => {}
                }
            }
        }
        if let Some(group_index) = self.overlong_group_route() {
            return Err(error(
                SettingPath::new("groups")
                    .index(group_index + 1)
                    .field("exit"),
                "group-exit-route-too-long",
                "group exit makes a member's route longer than four hops",
                group_index + 1,
            ));
        }
        for (upstream_index, upstream) in self.dns.upstreams().iter().enumerate() {
            if let Some(outbound) = upstream.outbound.as_deref()
                && !target_exists(outbound)
            {
                return Err(error(
                    SettingPath::new("dns")
                        .field("upstream")
                        .index(upstream_index + 1)
                        .field("outbound"),
                    "invalid-dns-detour-target",
                    "DNS detour target is not an assembled node, group, or builtin",
                    upstream_index + 1,
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod builtin_nodes_tests {
    use super::*;

    #[test]
    fn test_is_auto_interface_trims_and_ignores_ascii_case() {
        for auto in ["auto", "AUTO", "Auto", " auto ", "\tAuTo\n", "", "  "] {
            assert!(is_auto_interface(auto), "{auto:?}");
        }
        for named in ["eth0", "auto0", "au to", "autó", "lo"] {
            assert!(!is_auto_interface(named), "{named:?}");
        }
    }

    #[test]
    fn test_validate_accepts_supported_dns_bind() {
        let mut config = Config::default();
        config.dns.bind = "tcp+udp://localhost:0".into();
        config.validate().unwrap();
    }

    #[test]
    fn test_validate_rejects_invalid_subscriptions() {
        let valid = crate::subscription::Subscription {
            name: "sub".into(),
            url: "https://example.test/feed".into(),
            ..Default::default()
        };
        let mut config = Config::default();
        config.subscriptions.push(valid.clone());
        config.validate().unwrap();

        for (name, url) in [
            ("", "https://example.test/feed"),
            ("sub", ""),
            ("sub", "ftp://example.test/feed"),
        ] {
            let mut config = Config::default();
            let mut sub = valid.clone();
            sub.name = name.into();
            sub.url = url.into();
            config.subscriptions.push(sub);
            assert!(
                config.validate().is_err(),
                "name={name:?} url={url:?} must fail validation"
            );
        }
    }

    #[test]
    fn test_validate_rejects_zero_check_interval() {
        let mut config = Config::default();
        config.runtime_mut().check_interval_secs = 0;
        let error = config.validate().unwrap_err();
        assert!(
            error.to_string().contains("global.check_interval"),
            "validation error must identify global.check_interval: {error}"
        );
    }

    #[test]
    fn test_validate_rejects_unknown_dial_mode() {
        let mut config = Config::default();
        config.ebpf_inbound_mut().dial_mode = "domain???".into();
        let error = config.validate().unwrap_err();
        assert!(error.to_string().contains("global.dial_mode"));
    }

    #[test]
    fn test_validate_tls_fragment_globals() {
        let mut ok = Config::default();
        ok.runtime_mut().tls_fragment = true;
        ok.runtime_mut().tls_fragment_length = "50-100".into();
        ok.runtime_mut().tls_fragment_interval = "10ms-20ms".into();
        ok.validate().unwrap();

        let mut bad_len = Config::default();
        bad_len.runtime_mut().tls_fragment_length = "100-50".into();
        let err = bad_len.validate().unwrap_err();
        assert!(err.to_string().contains("global.tls_fragment_length"));

        let mut bad_interval = Config::default();
        bad_interval.runtime_mut().tls_fragment_interval = "bogus".into();
        let err = bad_interval.validate().unwrap_err();
        assert!(err.to_string().contains("global.tls_fragment_interval"));
    }

    #[test]
    fn test_validate_rejects_invalid_structured_dns_bind_clearly() {
        let config = Config::from_json_str(r#"{"dns":{"bind":"udp://localhost"}}"#).unwrap();
        let error = config.validate().unwrap_err();
        assert!(matches!(error, crate::ConfigError::Validation(_)));
        assert!(
            error.to_string().contains("dns.bind"),
            "validation error must identify dns.bind: {error}"
        );
    }

    #[test]
    fn test_from_json_accepts_legacy_null_dns_routing_fields() {
        let config =
            Config::from_json_str(r#"{"dns":{"routing":{"request":null,"response":null}}}"#)
                .unwrap();

        assert!(config.dns.routing.request.rules.is_empty());
        assert!(config.dns.routing.response.rules.is_empty());
    }

    #[test]
    fn test_from_file_rejects_removed_honk_policy_in_json() {
        let file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
        std::fs::write(
            file.path(),
            r#"{"outbounds":[{"type":"honk","tag":"proxy"}]}"#,
        )
        .unwrap();
        let error = Config::from_file(file.path().to_str().unwrap()).unwrap_err();
        assert!(matches!(error, crate::ConfigError::Parse(_)));
        assert!(error.to_string().contains("outbounds"), "{error}");
    }

    #[test]
    fn test_validate_rejects_invalid_structured_dns_client_subnet() {
        let config =
            Config::from_json_str(r#"{"dns":{"client_subnet":"auto(dns.google)"}}"#).unwrap();
        let error = config.validate().unwrap_err();
        assert!(matches!(error, crate::ConfigError::Validation(_)));
        assert!(error.to_string().contains("dns.client_subnet"));
    }

    #[test]
    fn test_validate_requires_absolute_data_dir() {
        let mut config = Config::default();
        assert_eq!(
            std::path::Path::new(&config.runtime().data_dir),
            crate::paths::default_data_dir()
        );
        config.validate().unwrap();

        for invalid in ["", "relative/data"] {
            config.runtime_mut().data_dir = invalid.into();
            let error = config.validate().unwrap_err();
            assert!(error.to_string().contains("global.data_dir"));
        }
    }

    #[test]
    fn test_validate_rejects_datapath_reserved_routing_marks() {
        let mut config = Config::default();
        config.routing.rules.push(crate::routing::RoutingRule {
            name: "reserved-mark".into(),
            condition: crate::routing::RoutingCondition::default(),
            outbound: crate::routing::RoutingOutbound::Simple("direct".into()),
            priority: 0,
            must: false,
            mark: 0,
        });

        for reserved_bit in [0x4000_0000, 0x8000_0000] {
            config.routing.rules[0].mark = reserved_bit;
            let error = config
                .validate_detailed()
                .expect_err("reserved routing mark must fail");
            assert_eq!(error.diagnostic.code, "invalid-config-value");
            assert_eq!(
                error.diagnostic.setting.to_string(),
                "routing.rules[1].mark"
            );
        }

        // Direct rule marks may use the TPROXY bit; the global listener mark may not.
        config.routing.rules[0].mark = 0x3fff_ffff;
        for global in [
            0x8000_0000,
            DEFAULT_TPROXY_MARK,
            DEFAULT_TPROXY_MARK | 0x100,
        ] {
            config.ebpf_inbound_mut().routing_mark = global;
            let error = config.validate_detailed().unwrap_err();
            assert_eq!(error.diagnostic.setting.to_string(), "global.routing_mark");
        }
        config.ebpf_inbound_mut().routing_mark = 0x37ff_ffff;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_rejects_reserved_group_ordinal_overflow() {
        let mut config = Config::default();
        for index in 0..=250 {
            config.push_group(crate::group::Group {
                name: format!("group-{index}"),
                ..Default::default()
            });
        }
        let error = config
            .validate()
            .expect_err("reserved user-group ordinal must fail validation");
        assert!(error.to_string().contains("too many outbound groups"));

        config.outbounds.pop();
        assert!(
            config.validate().is_ok(),
            "the last valid group ordinal must pass"
        );
    }

    #[test]
    fn test_validate_rejects_unknown_transport() {
        let mut config = Config::default();
        config.push_node(
            crate::node::Node::from_share_link("trojan://secret@1.2.3.4:443#bad").unwrap(),
        );
        {
            let node = config.nodes_mut().next().unwrap();
            node.transport_mut().unwrap().transport = "kcp".into();
            node.id = node.derive_id();
        }
        assert!(config.validate().is_err());
        for ok in ["", "tcp", "ws", "grpc"] {
            {
                let node = config.nodes_mut().next().unwrap();
                node.transport_mut().unwrap().transport = ok.into();
                node.id = node.derive_id();
            }
            assert!(config.validate().is_ok(), "transport '{ok}' must pass");
        }
    }

    #[test]
    fn test_validate_rejects_incompatible_vless_selected_paths() {
        use crate::node::{Udp443Policy, VlessMultiplex, VlessUdpEncoding};

        let base = crate::node::Node::from_share_link(
            "vless://00000000-0000-0000-0000-000000000001@example.com:443#vless",
        )
        .unwrap();
        let mut config = Config::default();
        config.push_node(base.clone());

        for configure in [
            |vless: &mut crate::node::VlessConfig| {
                vless.udp_encoding = VlessUdpEncoding::UotV2;
            },
            |vless: &mut crate::node::VlessConfig| {
                vless.multiplex = VlessMultiplex::H2 { padding: false };
            },
            |vless: &mut crate::node::VlessConfig| {
                vless.multiplex = VlessMultiplex::xray(8, 0, Udp443Policy::Allow);
            },
        ] {
            {
                let node = config.nodes_mut().next().unwrap();
                *node = base.clone();
                let vless = node.vless_mut().unwrap();
                vless.flow = Some("xtls-rprx-vision".into());
                configure(vless);
                node.id = node.derive_id();
            }
            assert!(config.validate().is_err());
        }

        {
            let node = config.nodes_mut().next().unwrap();
            *node = base;
            let vless = node.vless_mut().unwrap();
            vless.flow = Some("xtls-rprx-vision".into());
            vless.multiplex = VlessMultiplex::xray(-1, 8, Udp443Policy::Allow);
            node.id = node.derive_id();
        }
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_rejects_reserved_builtin_names_and_protocols() {
        for (name, protocol) in [
            ("direct", crate::types::NodeProtocol::Socks5),
            ("block", crate::types::NodeProtocol::Socks5),
            ("web-proxy", crate::types::NodeProtocol::Direct),
            ("web-proxy", crate::types::NodeProtocol::Block),
        ] {
            let outbound = match protocol {
                crate::types::NodeProtocol::Socks5 => {
                    crate::node::OutboundConfig::Socks5(Default::default())
                }
                crate::types::NodeProtocol::Direct => crate::node::OutboundConfig::Direct,
                crate::types::NodeProtocol::Block => crate::node::OutboundConfig::Block,
                _ => unreachable!(),
            };
            let mut config = Config::default();
            let mut node =
                crate::node::Node::from_share_link("socks5://1.2.3.4:8080#web-proxy").unwrap();
            node.name = name.into();
            node.outbound = outbound;
            config.push_node(node);
            assert!(config.validate().is_err(), "{name}/{protocol:?}");
        }
    }

    #[test]
    fn test_ensure_builtin_nodes_injects_direct_and_block_once() {
        let mut config = Config::default();
        assert!(!config.nodes().any(|n| n.name == "direct"));
        config.ensure_builtin_nodes();
        let nodes = config.nodes_vec();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].name, "direct");
        assert_eq!(nodes[0].id, DIRECT_NODE_ID);
        assert_eq!(nodes[0].protocol(), crate::types::NodeProtocol::Direct);
        assert_eq!(nodes[1].name, "block");
        assert_eq!(nodes[1].id, BLOCK_NODE_ID);
        assert_eq!(nodes[1].protocol(), crate::types::NodeProtocol::Block);
        config.ensure_builtin_nodes();
        assert_eq!(config.node_count(), 2);
        assert!(config.validate().is_ok(), "built-ins stay valid");
    }

    #[test]
    fn test_builtin_node_resolves_registered_or_fresh() {
        let mut config = Config::default();
        let fresh = config.builtin_node("direct").unwrap();
        assert_eq!(fresh.id, DIRECT_NODE_ID);
        assert!(config.builtin_node("proxy").is_none());
        let mut registered = Config::builtin_block_node();
        registered.subscription_id = Some(uuid::Uuid::new_v4());
        config.push_node(registered.clone());
        assert_eq!(
            config.builtin_node("block").unwrap().subscription_id,
            registered.subscription_id,
            "a registered built-in wins over the fresh definition"
        );
    }

    fn test_node(name: &str) -> crate::node::Node {
        let mut node =
            crate::node::Node::from_share_link("trojan://secret@example.com:443").unwrap();
        node.name = name.into();
        node
    }

    fn rule_to(outbound: &str) -> crate::routing::RoutingRule {
        crate::routing::RoutingRule {
            name: String::new(),
            condition: crate::routing::RoutingCondition::default(),
            outbound: crate::routing::RoutingOutbound::Simple(outbound.into()),
            priority: 0,
            must: false,
            mark: 0,
        }
    }

    #[test]
    fn test_validate_accepts_bare_node_outbounds() {
        let mut config = Config::default();
        config.push_node(test_node("vn"));

        config.routing.rules.push(rule_to("vn"));
        assert!(config.validate_detailed().is_ok());

        config.routing.rules.clear();
        config.routing.default_outbound = "vn".into();
        assert!(config.validate_detailed().is_ok());
    }

    #[test]
    fn test_validate_accepts_group_and_builtin_outbounds() {
        let mut config = Config::default();
        config.push_node(test_node("vn"));
        config.push_group(crate::group::Group {
            name: "proxy".into(),
            ..Default::default()
        });
        for outbound in ["proxy", "direct", "block"] {
            config.routing.rules = vec![rule_to(outbound)];
            config.routing.default_outbound = outbound.into();
            assert!(config.validate().is_ok(), "outbound '{outbound}' must pass");
        }
    }

    #[test]
    fn test_validate_rejects_unknown_outbounds() {
        let mut config = Config::default();
        config.routing.rules.push(rule_to("missing"));
        let error = config.validate_detailed().unwrap_err();
        assert_eq!(error.diagnostic.code, "unknown-routing-target");
        assert_eq!(
            error.diagnostic.setting.to_string(),
            "routing.rules[1].outbound"
        );

        config.routing.rules.clear();
        config.routing.default_outbound = "missing".into();
        let error = config.validate_detailed().unwrap_err();
        assert_eq!(error.diagnostic.code, "unknown-routing-target");
        assert_eq!(error.diagnostic.setting.to_string(), "routing.fallback");
    }

    #[test]
    fn test_validate_rejects_node_group_name_collision() {
        let mut config = Config::default();
        config.push_node(test_node("dup"));
        config.push_group(crate::group::Group {
            name: "dup".into(),
            ..Default::default()
        });
        let error = config.validate_detailed().unwrap_err();
        assert_eq!(error.diagnostic.code, "invalid-config-value");
        assert_eq!(error.diagnostic.setting.to_string(), "groups[1].name");
    }

    #[test]
    fn test_vpn_bypass_validation() {
        let mut config = Config::default();
        config.ebpf_inbound_mut().wan_interface = vec!["eth0".into()];
        config.ebpf_inbound_mut().vpn_server_bypass = VpnServerBypassConfig {
            enabled: true,
            network: vec!["udp".into(), "tcp".into()],
            ip_cidr: vec!["198.51.100.1".into(), "2001:db8::/32".into()],
            port: vec![4500],
            port_range: vec!["5000:5010".into()],
            vpn_interface_address: vec!["10.0.0.1/32".into()],
        };
        assert!(config.validate_detailed().is_ok());

        // JSON parsing via inbounds[type=ebpf] with Listable scalars/arrays
        let parsed = Config::from_json_str(
            r#"{
                "inbounds": [{
                    "type": "ebpf",
                    "tag": "ebpf-in",
                    "wan_interface": ["eth0"],
                    "vpn_server_bypass": {
                        "enabled": true,
                        "network": "udp",
                        "ip_cidr": "198.51.100.1/32",
                        "port": 4500,
                        "port_range": "5000:5010",
                        "vpn_interface_address": "10.0.0.1/32"
                    }
                }]
            }"#,
        )
        .expect("vpn_server_bypass parses");
        assert!(parsed.ebpf_inbound().vpn_server_bypass.enabled);
        assert!(parsed.validate_detailed().is_ok());

        // Removed flat keys must be strictly rejected
        assert!(
            Config::from_json_str(
                r#"{"inbounds":[{"type":"ebpf","wan_interface":["eth0"],"vpn_server_ip":["198.51.100.1"]}]}"#
            )
            .is_err()
        );
        assert!(
            Config::from_json_str(
                r#"{"inbounds":[{"type":"ebpf","wan_interface":["eth0"],"vpn_server_l4proto":["udp"]}]}"#
            )
            .is_err()
        );

        // Disabled gate returns Ok(None) even with fields present
        let mut disabled = config.clone();
        disabled.ebpf_inbound_mut().vpn_server_bypass.enabled = false;
        assert!(
            disabled
                .ebpf_inbound()
                .vpn_server_bypass()
                .unwrap()
                .is_none()
        );

        // Default route rejected
        let mut bad_ip = config.clone();
        bad_ip.ebpf_inbound_mut().vpn_server_bypass.ip_cidr = vec!["0.0.0.0/0".into()];
        assert!(bad_ip.validate_detailed().is_err());
        bad_ip.ebpf_inbound_mut().vpn_server_bypass.ip_cidr = vec!["::/0".into()];
        assert!(bad_ip.validate_detailed().is_err());

        // Invalid IP rejected
        let mut bad_ip2 = config.clone();
        bad_ip2.ebpf_inbound_mut().vpn_server_bypass.ip_cidr = vec!["not_an_ip".into()];
        assert!(bad_ip2.validate_detailed().is_err());

        // Port 53 rejected
        let mut bad_port = config.clone();
        bad_port.ebpf_inbound_mut().vpn_server_bypass.port = vec![53];
        bad_port
            .ebpf_inbound_mut()
            .vpn_server_bypass
            .port_range
            .clear();
        assert!(bad_port.validate_detailed().is_err());
        bad_port.ebpf_inbound_mut().vpn_server_bypass.port.clear();
        bad_port.ebpf_inbound_mut().vpn_server_bypass.port_range = vec!["50:60".into()];
        assert!(bad_port.validate_detailed().is_err());

        // Port 0 rejected
        bad_port.ebpf_inbound_mut().vpn_server_bypass.port = vec![0];
        bad_port
            .ebpf_inbound_mut()
            .vpn_server_bypass
            .port_range
            .clear();
        assert!(bad_port.validate_detailed().is_err());

        // Port range start > end rejected
        bad_port.ebpf_inbound_mut().vpn_server_bypass.port.clear();
        bad_port.ebpf_inbound_mut().vpn_server_bypass.port_range = vec!["100:50".into()];
        assert!(bad_port.validate_detailed().is_err());

        // Missing wan_interface rejected
        let mut bad_wan = config.clone();
        bad_wan.ebpf_inbound_mut().wan_interface.clear();
        assert!(bad_wan.validate_detailed().is_err());

        // Missing port & port_range rejected
        let mut no_port = config.clone();
        no_port.ebpf_inbound_mut().vpn_server_bypass.port.clear();
        no_port
            .ebpf_inbound_mut()
            .vpn_server_bypass
            .port_range
            .clear();
        assert!(no_port.validate_detailed().is_err());

        // Invalid network rejected
        let mut bad_proto = config.clone();
        bad_proto.ebpf_inbound_mut().vpn_server_bypass.network = vec!["icmp".into()];
        assert!(bad_proto.validate_detailed().is_err());

        // Over 4096 entries rejected
        let mut big = config.clone();
        big.ebpf_inbound_mut().vpn_server_bypass.network.clear(); // default: both tcp and udp = 2
        big.ebpf_inbound_mut().vpn_server_bypass.port.clear();
        big.ebpf_inbound_mut().vpn_server_bypass.port_range = vec!["1:2049".into()]; // 2049 * 2 = 4098 > 4096
        assert!(big.validate_detailed().is_err());

        let mut many_ips = config.clone();
        many_ips.ebpf_inbound_mut().vpn_server_bypass.ip_cidr = (0..4097u32)
            .map(|i| std::net::Ipv4Addr::from(0x0a00_0000 + i).to_string())
            .collect();
        assert!(many_ips.validate_detailed().is_err());
        many_ips.ebpf_inbound_mut().vpn_server_bypass.ip_cidr.pop();
        assert!(many_ips.validate_detailed().is_ok());
    }

    #[test]
    fn nfqueue_defaults_follow_the_platform_and_preserve_explicit_intent() {
        let default_cfg = Config::from_json_str("{}").expect("empty config parses");
        assert_eq!(
            default_cfg.ebpf_inbound().nfqueue_enable,
            !cfg!(target_os = "android")
        );

        let explicit_on = Config::from_json_str(
            r#"{"inbounds":[{"type":"ebpf","tag":"ebpf-in","nfqueue_enable":true}]}"#,
        )
        .expect("explicit true parses");
        assert!(explicit_on.ebpf_inbound().nfqueue_enable);

        let explicit_off = Config::from_json_str(
            r#"{"inbounds":[{"type":"ebpf","tag":"ebpf-in","nfqueue_enable":false}]}"#,
        )
        .expect("explicit false parses");
        assert!(!explicit_off.ebpf_inbound().nfqueue_enable);

        assert!(
            Config::from_json_str(r#"{"experimental":{"udp_nfqueue":{"enabled":true}}}"#).is_err(),
            "removed legacy experimental.udp_nfqueue must be rejected"
        );
    }

    #[test]
    fn validates_duplicate_tags_and_rule_set_cross_references() {
        // Duplicate inbound tag rejected
        let dup_in = Config::from_json_str(
            r#"{
                "inbounds": [
                    { "type": "mixed", "tag": "m1", "listen": "127.0.0.1", "listen_port": 1080 },
                    { "type": "mixed", "tag": "m1", "listen": "127.0.0.1", "listen_port": 1081 }
                ]
            }"#,
        )
        .unwrap();
        assert!(dup_in.validate_detailed().is_err());

        // Unknown route.rules[].rule_set rejected
        let bad_route_rs = Config::from_json_str(
            r#"{
                "route": {
                    "rules": [{ "rule_set": ["missing-rs"], "outbound": "direct" }],
                    "final": "direct"
                }
            }"#,
        )
        .unwrap();
        assert!(bad_route_rs.validate_detailed().is_err());

        // Unknown dns.rules[].rule_set rejected
        let bad_dns_rs = Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [{ "tag": "cf", "type": "udp", "server": "1.1.1.1" }],
                    "rules": [{ "rule_set": ["missing-rs"], "server": "cf" }],
                    "final": "cf"
                }
            }"#,
        )
        .unwrap();
        assert!(bad_dns_rs.validate_detailed().is_err());

        // Unknown http_clients[].detour rejected
        let bad_http = Config::from_json_str(
            r#"{
                "http_clients": [{ "tag": "h1", "detour": "no-such-node" }]
            }"#,
        )
        .unwrap();
        assert!(bad_http.validate_detailed().is_err());

        // Standalone services[type=mcp] parsing and fail-closed validation
        let mcp_ok = Config::from_json_str(
            r#"{
                "services": [{
                    "type": "mcp",
                    "tag": "mcp-ro",
                    "listen": "127.0.0.1:9092",
                    "path": "/mcp",
                    "read_only": true
                }]
            }"#,
        )
        .unwrap();
        let mcp = mcp_ok.mcp().expect("mcp parsed");
        assert!(mcp.enabled);
        assert!(mcp.read_only);
        assert!(mcp.deny_public);
        assert!(mcp_ok.validate_detailed().is_ok());

        // Non-loopback MCP without secret rejected (fail-closed)
        let mcp_no_secret = Config::from_json_str(
            r#"{
                "services": [{
                    "type": "mcp",
                    "listen": "0.0.0.0:9092"
                }]
            }"#,
        )
        .unwrap();
        assert!(mcp_no_secret.validate_detailed().is_err());

        // MCP without listen requires native_api enabled
        let mcp_no_api = Config::from_json_str(
            r#"{
                "services": [{
                    "type": "mcp",
                    "path": "/mcp"
                }]
            }"#,
        )
        .unwrap();
        assert!(mcp_no_api.validate_detailed().is_err());
    }

    #[test]
    fn services_cert_providers_and_http_clients_round_trip_and_validate() {
        let raw = r#"{
            "http_clients": [{ "tag": "hc-main", "detour": "direct" }],
            "services": [
                { "type": "oomkiller", "tag": "oom", "memory_limit": 268435456 },
                { "type": "derp", "tag": "derp1", "listen": "127.0.0.1:3340", "verify_client_url": "https://verify.example/check" },
                { "type": "resolved", "tag": "res1", "listen": "127.0.0.1:5353" }
            ],
            "certificate_providers": [
                { "type": "acme", "tag": "le", "domain": ["example.com"] },
                { "type": "origin_ca", "tag": "cf", "certificate": ["CERT"], "key": ["KEY"] }
            ]
        }"#;
        let cfg = Config::from_json_str(raw).unwrap();
        assert!(cfg.validate_detailed().is_ok());
        let serialized = cfg.to_json_string().unwrap();
        let reparsed = Config::from_json_str(&serialized).unwrap();
        assert_eq!(reparsed.http_clients.len(), 1);
        assert_eq!(reparsed.services.len(), 3);
        assert_eq!(reparsed.certificate_providers.len(), 2);

        // Duplicate service tag rejected
        let dup_svc = Config::from_json_str(
            r#"{
                "services": [
                    { "type": "oomkiller", "tag": "s1" },
                    { "type": "resolved", "tag": "s1", "listen": "127.0.0.1:5353" }
                ]
            }"#,
        )
        .unwrap();
        assert!(dup_svc.validate_detailed().is_err());

        // Unknown service type is rejected fail-closed.
        let mut bogus_diags = Vec::new();
        assert!(
            Config::from_json_str_with_detailed_diagnostics(
                r#"{ "services": [{ "type": "bogus_svc" }] }"#,
                &mut bogus_diags,
            )
            .is_err(),
            "expected unknown service type to be rejected"
        );

        // OriginCa with cert but no key rejected fail-closed
        let missing_key = Config::from_json_str(
            r#"{
                "certificate_providers": [
                    { "type": "origin_ca", "tag": "cf", "certificate": ["CERT"] }
                ]
            }"#,
        )
        .unwrap();
        assert!(missing_key.validate_detailed().is_err());
    }

    #[test]
    fn route_neighbor_options_and_rule_set_http_client_validate_and_roundtrip() {
        let raw = r#"{
            "http_clients": [{ "tag": "hc-rs", "detour": "direct" }],
            "route": {
                "find_neighbor": false,
                "dhcp_lease_files": [],
                "rule_set": [
                    {
                        "tag": "geo-cn",
                        "type": "remote",
                        "format": "binary",
                        "url": "https://example.com/geo-cn.srs",
                        "http_client": "hc-rs"
                    }
                ]
            }
        }"#;
        let cfg = Config::check_sing_box_strict(raw).expect("strict parse should succeed");
        assert!(!cfg.routing.find_neighbor);
        assert!(cfg.routing.dhcp_lease_files.is_empty());
        assert_eq!(cfg.routing.rule_set[0].http_client, "hc-rs");

        for unsupported in [
            r#"{"route":{"find_neighbor":true}}"#,
            r#"{"route":{"dhcp_lease_files":["/var/lib/misc/dnsmasq.leases"]}}"#,
        ] {
            let err = Config::from_json_str(unsupported)
                .unwrap()
                .validate_detailed()
                .unwrap_err();
            assert_eq!(err.diagnostic.code, "unsupported-option");
        }

        let bad = Config::from_json_str(
            r#"{
                "route": {
                    "rule_set": [
                        {
                            "tag": "geo-cn",
                            "type": "remote",
                            "url": "https://example.com/geo-cn.srs",
                            "http_client": "missing-client"
                        }
                    ]
                }
            }"#,
        )
        .unwrap();
        assert!(bad.validate_detailed().is_err());
    }

    #[test]
    fn from_file_and_sources_resolve_relative_rule_set_paths_against_config_dir() {
        let dir = tempfile::tempdir().expect("tempdir");
        let rs_dir = dir.path().join("rule_set/geoip");
        std::fs::create_dir_all(&rs_dir).expect("mkdir");
        let cn_path = rs_dir.join("cn.srs");
        let init_path = dir.path().join("rule_set/init.json");
        std::fs::write(&cn_path, b"").expect("write cn.srs");
        std::fs::write(&init_path, b"{}").expect("write init.json");

        let abs_path = dir.path().join("abs.srs");
        let cfg_path = dir.path().join("config.json");
        let json = serde_json::json!({
            "route": {
                "rule_set": [
                    {
                        "tag": "geoip/cn",
                        "type": "local",
                        "format": "binary",
                        "path": "./rule_set/{tag}.srs"
                    },
                    {
                        "tag": "remote-seeded",
                        "type": "remote",
                        "format": "source",
                        "url": "https://example.com/r.json",
                        "initial_path": "./rule_set/init.json"
                    },
                    {
                        "tag": "abs-local",
                        "type": "local",
                        "format": "binary",
                        "path": abs_path.to_string_lossy()
                    }
                ]
            }
        });
        std::fs::write(&cfg_path, serde_json::to_string_pretty(&json).unwrap())
            .expect("write config");

        let cfg = Config::from_file(cfg_path.to_str().unwrap()).expect("from_file");
        assert_eq!(
            std::path::PathBuf::from(&cfg.routing.rule_set[0].path),
            dir.path().join("rule_set/{tag}.srs")
        );
        assert_eq!(
            std::path::PathBuf::from(&cfg.routing.rule_set[1].initial_path),
            init_path
        );
        assert_eq!(
            std::path::PathBuf::from(&cfg.routing.rule_set[2].path),
            abs_path
        );

        let mut diags = Vec::new();
        let loaded = Config::from_json_file_with_sources(
            &cfg_path,
            &std::collections::HashMap::new(),
            crate::sources::SourceLimits::default(),
            &mut diags,
        )
        .expect("from_json_file_with_sources");
        let expected_base = std::fs::canonicalize(dir.path()).unwrap();
        assert_eq!(
            std::path::PathBuf::from(&loaded.config.routing.rule_set[0].path),
            expected_base.join("rule_set/{tag}.srs")
        );
        assert_eq!(
            std::path::PathBuf::from(&loaded.config.routing.rule_set[1].initial_path),
            expected_base.join("rule_set/init.json")
        );
        assert_eq!(
            std::path::PathBuf::from(&loaded.config.routing.rule_set[2].path),
            abs_path
        );
    }

    #[test]
    fn resolve_relative_rule_set_paths_preserves_cwd_fallback_when_missing_in_config_dir() {
        let cwd_dir = std::env::current_dir().expect("cwd");
        let probe_name = format!(".honk-test-rs-cwd-fallback-{}.json", std::process::id());
        let probe_path = cwd_dir.join(&probe_name);
        std::fs::write(&probe_path, b"{}").expect("write cwd probe");

        let other_dir = tempfile::tempdir().expect("tempdir");
        let mut cfg = Config::from_json_str(&format!(
            r#"{{
                "route": {{
                    "rule_set": [
                        {{
                            "tag": "cwd-only",
                            "type": "local",
                            "format": "source",
                            "path": "./{probe_name}"
                        }}
                    ]
                }}
            }}"#
        ))
        .expect("parse");
        cfg.resolve_relative_rule_set_paths(other_dir.path());
        let _ = std::fs::remove_file(&probe_path);

        assert_eq!(cfg.routing.rule_set[0].path, format!("./{probe_name}"));
    }
}

fn resolve_rule_set_path(raw: &str, tag: &str, base_dir: &std::path::Path) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || base_dir.as_os_str().is_empty() {
        return None;
    }
    let rel = std::path::Path::new(trimmed);
    if rel.is_absolute() {
        return None;
    }
    let clean_rel = rel.strip_prefix(".").unwrap_or(rel);
    let candidate = base_dir.join(clean_rel);
    let expanded_candidate =
        std::path::PathBuf::from(candidate.to_string_lossy().replace("{tag}", tag));
    let expanded_cwd = std::path::PathBuf::from(trimmed.replace("{tag}", tag));
    if !expanded_candidate.exists() && expanded_cwd.exists() {
        return None;
    }
    Some(candidate.to_string_lossy().into_owned())
}
