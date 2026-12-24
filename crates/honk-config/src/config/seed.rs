use std::collections::{HashMap, HashSet};

use serde::de::{DeserializeSeed, Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::{Config, OutboundItem};
use crate::diagnostic::{
    DetailedDiagnostic, DiagnosticSources, SettingPath, SourceRef, report_detailed_diagnostics,
};
use crate::inbound::InboundType;
use crate::node::{Group, Node, RawNodeSeed};

pub(crate) const CONFIG_FIELDS: &[&str] = &[
    "log",
    "inbounds",
    "outbounds",
    "endpoints",
    "route",
    "dns",
    "providers",
    "experimental",
    "$schema",
    "ntp",
    "certificate",
    "certificate_providers",
    "http_clients",
    "network_namespaces",
    "services",
    "include",
];

/// Public data-only adapter. Its serde errors are always redacted.
pub struct ConfigSeed<'a> {
    pub diagnostics: &'a mut Vec<DetailedDiagnostic>,
    pub source: SourceRef,
}

/// Internal adapter used by format-specific loaders before they project errors.
pub(super) struct RawConfigSeed<'a> {
    pub(super) diagnostics: &'a mut Vec<DetailedDiagnostic>,
    pub(super) source: SourceRef,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum Field {
    #[serde(rename = "$schema")]
    Schema,
    Log,
    Inbounds,
    Outbounds,
    Endpoints,
    Providers,
    Route,
    Dns,
    Ntp,
    Certificate,
    CertificateProviders,
    HttpClients,
    NetworkNamespaces,
    Services,
    // Expanded by the source loader before parsing; a seed that still
    // sees it (candidate validation, export reload) ignores it.
    Include,
    Experimental,
    #[serde(other)]
    Ignore,
}

impl<'de> DeserializeSeed<'de> for ConfigSeed<'_> {
    type Value = Config;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Config, D::Error> {
        RawConfigSeed {
            diagnostics: self.diagnostics,
            source: self.source,
        }
        .deserialize(deserializer)
        .map_err(|_| D::Error::custom("invalid configuration fields"))
    }
}

impl<'de> DeserializeSeed<'de> for RawConfigSeed<'_> {
    type Value = Config;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Config, D::Error> {
        deserializer.deserialize_struct("Config", CONFIG_FIELDS, self)
    }
}

fn normalize_log_level(level: &str) -> Result<String, String> {
    let trimmed = level.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "trace" | "debug" | "info" | "warn" | "error" | "off" => Ok(trimmed.to_ascii_lowercase()),
        "warning" => Ok("warn".to_owned()),
        "fatal" | "panic" => Ok("error".to_owned()),
        other => Err(format!(
            "log.level: unsupported value '{other}'; expected one of trace, debug, info, warn, warning, error, fatal, panic, off"
        )),
    }
}

impl<'de> Visitor<'de> for RawConfigSeed<'_> {
    type Value = Config;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a configuration")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Config, A::Error> {
        let mut config = Config::default();
        let mut seen = 0u32;
        let mut log_input: Option<crate::config::LogConfig> = None;
        let mut auto_detect_interface = false;
        let mut default_interface: Option<String> = None;
        let mut service_native_api: Option<crate::experimental::NativeApiConfig> = None;
        let mut builtin_tags = HashMap::new();
        let mut first_outbound_tag: Option<String> = None;
        while let Some(raw_key) = map.next_key::<std::borrow::Cow<'de, str>>()? {
            if raw_key.starts_with('_') {
                map.next_value::<serde::de::IgnoredAny>()?;
                continue;
            }
            let field =
                Field::deserialize(serde::de::value::StrDeserializer::<A::Error>::new(&raw_key))?;
            if matches!(field, Field::Ignore) {
                map.next_value::<serde::de::IgnoredAny>()?;
                // The key name is operator-supplied and stays out of the
                // diagnostic; the warning still marks the drop as visible.
                self.diagnostics.push(DetailedDiagnostic::warning(
                    "unknown-config-field",
                    self.source.clone(),
                    SettingPath::new("config"),
                    crate::diagnostic::SafeValue::Redacted,
                    "unknown top-level setting is ignored; check for a misspelled or unsupported key",
                ));
                continue;
            }
            let bit = 1u32 << (field as u8);
            if seen & bit != 0 {
                return Err(A::Error::custom("duplicate configuration field"));
            }
            seen |= bit;
            match field {
                Field::Schema | Field::Include => {
                    map.next_value::<serde::de::IgnoredAny>()?;
                }
                Field::Ntp => {
                    let val: serde_json::Value = map.next_value()?;
                    let enabled = val
                        .as_object()
                        .and_then(|o| o.get("enabled"))
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false);
                    if enabled {
                        return Err(A::Error::custom(
                            "ntp.enabled=true is not supported by honk-box; remove the 'ntp' section or set 'ntp.enabled': false",
                        ));
                    }
                    if !val.is_null() {
                        self.diagnostics.push(DetailedDiagnostic::warning(
                            "ignored-config-section",
                            self.source.clone(),
                            SettingPath::new("ntp"),
                            crate::diagnostic::SafeValue::Redacted,
                            "disabled ntp section is ignored by honk-box; it has no effect",
                        ));
                    }
                }
                Field::Certificate => {
                    let val: serde_json::Value = map.next_value()?;
                    let non_empty = val.as_object().is_some_and(|o| !o.is_empty());
                    if non_empty {
                        return Err(A::Error::custom(
                            "top-level 'certificate' section is not supported by honk-box; configure TLS certificates per outbound/inbound or remove 'certificate'",
                        ));
                    }
                }
                Field::NetworkNamespaces => {
                    map.next_value::<serde::de::IgnoredAny>()?;
                    self.diagnostics.push(DetailedDiagnostic::warning(
                        "ignored-config-section",
                        self.source.clone(),
                        SettingPath::new("network_namespaces"),
                        crate::diagnostic::SafeValue::Redacted,
                        "section is accepted for sing-box compatibility but not implemented by honk-box; it has no effect",
                    ));
                }
                Field::CertificateProviders => {
                    config.certificate_providers = map.next_value()?;
                }
                Field::HttpClients => {
                    config.http_clients = map.next_value()?;
                }
                Field::Log => log_input = Some(map.next_value()?),
                Field::Inbounds => {
                    config.inbounds = map.next_value_seed(InboundsSeed {
                        diagnostics: self.diagnostics,
                        source: self.source.clone(),
                    })?;
                }
                Field::Outbounds => {
                    config.outbounds = map.next_value_seed(OutboundsSeed {
                        diagnostics: self.diagnostics,
                        source: self.source.clone(),
                        builtin_tags: &mut builtin_tags,
                        first_outbound_tag: &mut first_outbound_tag,
                    })?;
                }
                Field::Endpoints => {
                    let raw: Vec<serde_json::Value> = map.next_value()?;
                    config.endpoints = match parse_endpoints_with_diagnostics(raw) {
                        Ok(endpoints) => endpoints,
                        Err((idx, field, message)) => {
                            let mut setting = SettingPath::new("endpoints").index(idx + 1);
                            if !field.is_empty() {
                                setting = setting.field(field);
                            }
                            let mut diag = DetailedDiagnostic::warning(
                                "unsupported-endpoint-option",
                                self.source.clone(),
                                setting,
                                crate::diagnostic::SafeValue::Redacted,
                                message,
                            );
                            diag.severity = crate::diagnostic::Severity::Error;
                            diag.terminal = true;
                            self.diagnostics.push(diag);
                            return Err(serde::de::Error::custom(message));
                        }
                    };
                }
                Field::Providers => {
                    let providers: Vec<crate::subscription::Subscription> = map.next_value()?;
                    config.subscriptions.extend(providers);
                }
                Field::Route => {
                    let routing: crate::routing::RoutingConfig = map.next_value()?;
                    record_dropped_action_only_rules(&routing, self.diagnostics, &self.source);
                    if routing
                        .default_domain_match_strategy
                        .as_deref()
                        .is_some_and(|s| !s.trim().is_empty())
                    {
                        self.diagnostics.push(DetailedDiagnostic::warning(
                            "ignored-route-field",
                            self.source.clone(),
                            SettingPath::new("route").field("default_domain_match_strategy"),
                            crate::diagnostic::SafeValue::Redacted,
                            "route.default_domain_match_strategy is not implemented by honk-router yet; this key is ignored",
                        ));
                    }
                    auto_detect_interface = routing.auto_detect_interface;
                    default_interface = routing.default_interface.clone();
                    config.routing = routing;
                }
                Field::Dns => {
                    let mut dns = map.next_value_seed(DnsSeed {
                        diagnostics: self.diagnostics,
                        source: &self.source,
                    })?;
                    dns.normalize();
                    if dns.reverse_mapping {
                        self.diagnostics.push(DetailedDiagnostic::warning(
                            "ignored-dns-field",
                            self.source.clone(),
                            SettingPath::new("dns").field("reverse_mapping"),
                            crate::diagnostic::SafeValue::Redacted,
                            "dns.reverse_mapping is not implemented by honk-box; this key is ignored",
                        ));
                    }
                    if dns.independent_cache {
                        self.diagnostics.push(DetailedDiagnostic::warning(
                            "ignored-dns-field",
                            self.source.clone(),
                            SettingPath::new("dns").field("independent_cache"),
                            crate::diagnostic::SafeValue::Redacted,
                            "dns.independent_cache is deprecated and has no effect; honk-box always caches per DNS server",
                        ));
                    }
                    config.dns = dns;
                }
                Field::Services => {
                    let (api, sys_services) = map.next_value_seed(ServicesSeed)?;
                    if api.is_some() {
                        service_native_api = api;
                    }
                    config.services.extend(sys_services);
                }
                Field::Experimental => {
                    config.experimental = map.next_value_seed(ExperimentalSeed {
                        diagnostics: self.diagnostics,
                        source: &self.source,
                    })?;
                    record_experimental_warnings(
                        &config.experimental,
                        self.diagnostics,
                        &self.source,
                    );
                }
                Field::Ignore => unreachable!(),
            }
        }
        if let Some(api) = service_native_api {
            if config.experimental.native_api.enabled {
                self.diagnostics.push(DetailedDiagnostic::warning(
                    "ignored-api-service",
                    self.source.clone(),
                    SettingPath::new("services"),
                    crate::diagnostic::SafeValue::Redacted,
                    "services api entry is ignored because experimental.native_api is enabled and takes precedence",
                ));
            } else {
                config.experimental.native_api = api;
            }
        }
        apply_log_and_route_hints(
            &mut config,
            log_input,
            auto_detect_interface,
            default_interface,
        )
        .map_err(A::Error::custom)?;
        if !config.routing.final_explicit
            && let Some(first_tag) = first_outbound_tag
        {
            let resolved_first = builtin_tags
                .get(first_tag.as_str())
                .copied()
                .unwrap_or(first_tag.as_str());
            if !resolved_first.eq_ignore_ascii_case("direct") {
                config.routing.default_outbound = first_tag.clone();
                self.diagnostics.push(DetailedDiagnostic::warning(
                    "implicit-route-final",
                    self.source.clone(),
                    SettingPath::new("route").field("final"),
                    crate::diagnostic::SafeValue::Redacted,
                    "route.final is omitted and now defaults to the first declared outbound (sing-box semantics; previously defaulted to 'direct'). Set route.final explicitly to silence this warning.",
                ));
            }
        }
        resolve_builtin_tags(&mut config, builtin_tags);
        record_inactive_sniff_rules(&config, self.diagnostics, &self.source);
        Ok(config)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Config, A::Error> {
        let log_input: Option<crate::config::LogConfig> = seq.next_element()?.unwrap_or(None);
        let inbounds: Vec<crate::inbound::InboundConfig> = seq.next_element()?.unwrap_or_default();
        let mut builtin_tags = HashMap::new();
        let mut first_outbound_tag = None;
        let outbounds = seq
            .next_element_seed(OutboundsSeed {
                diagnostics: self.diagnostics,
                source: self.source.clone(),
                builtin_tags: &mut builtin_tags,
                first_outbound_tag: &mut first_outbound_tag,
            })?
            .unwrap_or_default();
        let endpoints = seq.next_element()?.unwrap_or_default();
        let routing: crate::routing::RoutingConfig = seq.next_element()?.unwrap_or_default();
        record_dropped_action_only_rules(&routing, self.diagnostics, &self.source);
        let auto_detect_interface = routing.auto_detect_interface;
        let default_interface = routing.default_interface.clone();
        let mut dns: crate::dns::DnsConfig = seq.next_element()?.unwrap_or_default();
        dns.normalize();
        let subscriptions: Vec<crate::subscription::Subscription> =
            seq.next_element()?.unwrap_or_default();
        let experimental: crate::experimental::ExperimentalConfig =
            seq.next_element()?.unwrap_or_default();
        record_experimental_warnings(&experimental, self.diagnostics, &self.source);
        let mut config = Config {
            log: crate::config::LogConfig::default(),
            inbounds,
            outbounds,
            endpoints,
            subscriptions,
            routing,
            dns,
            experimental,
            http_clients: Vec::new(),
            services: Vec::new(),
            certificate_providers: Vec::new(),
        };
        apply_log_and_route_hints(
            &mut config,
            log_input,
            auto_detect_interface,
            default_interface,
        )
        .map_err(A::Error::custom)?;
        resolve_builtin_tags(&mut config, builtin_tags);
        record_inactive_sniff_rules(&config, self.diagnostics, &self.source);
        Ok(config)
    }
}

fn record_inactive_sniff_rules(
    config: &Config,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) {
    // `honk-box run --tun` on Windows has an adapter that is not in the configuration.
    let sniffs_in_userspace = cfg!(windows)
        || config.inbounds.iter().any(|inbound| {
            matches!(
                inbound.kind(),
                InboundType::Tun | InboundType::TProxy | InboundType::Redirect
            )
        });
    let message = if config.routing.sniff_rules.is_empty() || sniffs_in_userspace {
        return;
    } else if !config.has_ebpf_inbound() {
        "route rule action 'sniff' has no effect here: honk-box sniffs only traffic of an \
         ebpf, tun, tproxy or redirect inbound, and this configuration has no such inbound"
    } else if config.ebpf_inbound().dial_mode == "ip" {
        "route rule action 'sniff' has no effect: the ebpf inbound's dial_mode 'ip' turns \
         sniffing off"
    } else {
        return;
    };
    diagnostics.push(DetailedDiagnostic::warning(
        "inactive-sniff-rule",
        source.clone(),
        SettingPath::new("route").field("rules"),
        crate::diagnostic::SafeValue::Redacted,
        message,
    ));
}

fn record_dropped_action_only_rules(
    routing: &crate::routing::RoutingConfig,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) {
    for (index, action) in &routing.dropped_action_only_rules {
        let message = match *action {
            "resolve" => {
                "route rule action 'resolve' is ignored: honk-box does not resolve the \
                 destination domain before later rules, so IP rules after it match the \
                 original destination address only"
            }
            "hijack-dns" => {
                "route rule action 'hijack-dns' is ignored: DNS interception is controlled \
                 by the gateway/TUN DNS settings, not route rules; DNS traffic this rule \
                 would have hijacked follows normal routing unless intercepted there"
            }
            _ => {
                "route rule action 'route-options' is ignored: honk-box has no per-rule \
                 route options, and option fields on the rule are rejected at load"
            }
        };
        diagnostics.push(DetailedDiagnostic::warning(
            "ignored-action-only-rule",
            source.clone(),
            SettingPath::new("route").field("rules").index(*index),
            crate::diagnostic::SafeValue::Redacted,
            message,
        ));
    }
}

fn record_experimental_warnings(
    experimental: &crate::experimental::ExperimentalConfig,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) {
    if let Some(diagnostic) = experimental.clash_api.exposure_diagnostic(source.clone()) {
        diagnostics.push(diagnostic);
    }
}

struct DnsSeed<'a> {
    diagnostics: &'a mut Vec<DetailedDiagnostic>,
    source: &'a SourceRef,
}

impl<'de> DeserializeSeed<'de> for DnsSeed<'_> {
    type Value = crate::dns::DnsConfig;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        let mut dns_val = serde_json::Value::deserialize(deserializer)?;
        if dns_val["servers"]
            .as_array()
            .is_some_and(|servers| servers.iter().any(|server| server["type"] == "fakeip"))
        {
            return Err(D::Error::custom(crate::dns::FAKEIP_UNSUPPORTED));
        }
        strip_compat_dns_fields(&mut dns_val, self.diagnostics, self.source);
        serde_json::from_value(dns_val).map_err(D::Error::custom)
    }
}

struct ExperimentalSeed<'a> {
    diagnostics: &'a mut Vec<DetailedDiagnostic>,
    source: &'a SourceRef,
}

impl<'de> DeserializeSeed<'de> for ExperimentalSeed<'_> {
    type Value = crate::experimental::ExperimentalConfig;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        let mut exp_val = serde_json::Value::deserialize(deserializer)?;
        if exp_val
            .as_object()
            .is_some_and(|obj| obj.contains_key("native_api"))
        {
            tracing::warn!(
                "experimental.native_api is deprecated; configure it under services with \"type\": \"api\" instead"
            );
        }
        strip_compat_experimental_fields(&mut exp_val, self.diagnostics, self.source);
        serde_json::from_value(exp_val).map_err(D::Error::custom)
    }
}

fn strip_compat_experimental_fields(
    value: &mut serde_json::Value,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) {
    let Some(obj) = value.as_object_mut() else {
        return;
    };
    for key in ["v2ray_api", "debug"] {
        if obj.remove(key).is_some() {
            diagnostics.push(DetailedDiagnostic::warning(
                "ignored-experimental-field",
                source.clone(),
                SettingPath::new("experimental").field(key),
                crate::diagnostic::SafeValue::Redacted,
                "sing-box experimental setting is accepted for compatibility but not implemented by honk-box; it has no effect",
            ));
        }
    }
    if let Some(runtime) = obj.get("runtime").and_then(serde_json::Value::as_object) {
        if runtime.contains_key("fallback_resolver") {
            diagnostics.push(DetailedDiagnostic::warning(
                "ignored-experimental-field",
                source.clone(),
                SettingPath::new("experimental")
                    .field("runtime")
                    .field("fallback_resolver"),
                crate::diagnostic::SafeValue::Redacted,
                "experimental.runtime.fallback_resolver is currently unused and has no runtime effect",
            ));
        }
        if runtime.contains_key("relay_idle_timeout_secs") {
            diagnostics.push(DetailedDiagnostic::warning(
                "ignored-experimental-field",
                source.clone(),
                SettingPath::new("experimental")
                    .field("runtime")
                    .field("relay_idle_timeout_secs"),
                crate::diagnostic::SafeValue::Redacted,
                "experimental.runtime.relay_idle_timeout_secs is currently unused and has no runtime effect",
            ));
        }
    }
}

fn strip_compat_dns_fields(
    value: &mut serde_json::Value,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) {
    let Some(servers) = value
        .get_mut("servers")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    for (idx, server) in servers.iter_mut().enumerate() {
        let Some(server_obj) = server.as_object_mut() else {
            continue;
        };
        let index = idx + 1;
        for key in [
            "domain_resolver",
            "inet4_bind_address",
            "inet6_bind_address",
            "bind_interface",
            "routing_mark",
            "connect_timeout",
        ] {
            if server_obj.remove(key).is_some() {
                diagnostics.push(DetailedDiagnostic::warning(
                    "ignored-dns-server-field",
                    source.clone(),
                    SettingPath::new("dns")
                        .field("servers")
                        .index(index)
                        .field(key),
                    crate::diagnostic::SafeValue::Redacted,
                    "sing-box dns server setting is accepted for compatibility but not implemented by honk-box; it has no effect",
                ));
            }
        }
        if let Some(tls_obj) = server_obj
            .get_mut("tls")
            .and_then(serde_json::Value::as_object_mut)
            && tls_obj.remove("utls").is_some()
        {
            diagnostics.push(DetailedDiagnostic::warning(
                "ignored-dns-server-field",
                source.clone(),
                SettingPath::new("dns")
                    .field("servers")
                    .index(index)
                    .field("tls")
                    .field("utls"),
                crate::diagnostic::SafeValue::Redacted,
                "sing-box dns server tls setting is accepted for compatibility but not implemented by honk-box; it has no effect",
            ));
        }
    }
}

fn apply_log_and_route_hints(
    config: &mut Config,
    log: Option<crate::config::LogConfig>,
    auto_detect_interface: bool,
    default_interface: Option<String>,
) -> Result<(), String> {
    if let Some(mut log) = log {
        log.level = normalize_log_level(&log.level)?;
        config.log = log;
    }
    if let Some(ebpf) = config.inbounds.iter_mut().find_map(|ib| ib.as_ebpf_mut()) {
        if let Some(iface) = default_interface
            && !iface.trim().is_empty()
            && ebpf.wan_interface.is_empty()
        {
            ebpf.wan_interface = vec![iface.trim().to_owned()];
        } else if auto_detect_interface && ebpf.wan_interface.is_empty() {
            ebpf.wan_interface = vec!["auto".to_owned()];
        }
    }
    Ok(())
}

/// The loader keeps no entry for a `direct` or `block` outbound, so a reference
/// to one by its own tag is rewritten to the built-in name.
fn resolve_builtin_tags(config: &mut Config, mut tags: HashMap<String, &'static str>) {
    // A node or group keeps its own name.
    tags.retain(|tag, _| {
        !config.nodes().any(|node| node.name == *tag)
            && !config.groups().any(|group| group.name == *tag)
    });
    // A tag spelled `direct` or `block` must not redefine the built-in.
    for (tag, builtin) in &mut tags {
        if let Some(own) = ["direct", "block"]
            .into_iter()
            .find(|name| tag.eq_ignore_ascii_case(name))
        {
            *builtin = own;
        }
    }
    let resolve = |name: &mut String| {
        if let Some(builtin) = tags.get(name.as_str()) {
            *name = (*builtin).to_owned();
        }
    };
    for rule in &mut config.routing.rules {
        let crate::routing::RoutingOutbound::Simple(name) = &mut rule.outbound;
        resolve(name);
    }
    resolve(&mut config.routing.default_outbound);
    for server in &mut config.dns.servers {
        if let Some(detour) = server.detour_mut() {
            resolve(detour);
        }
    }
    for group in config.groups_mut() {
        group
            .outbounds
            .iter_mut()
            .chain(&mut group.default)
            .chain(&mut group.final_outbound)
            .for_each(resolve);
    }
}

pub(super) fn is_group_type(kind: &str) -> bool {
    matches!(
        kind,
        "selector" | "urltest" | "loadbalance" | "roundrobin" | "fallback" | "score"
    )
}

enum RawOutboundItem {
    Node(Box<Node>),
    Group(Box<Group>, Vec<String>, usize),
}

struct OutboundsSeed<'a> {
    diagnostics: &'a mut Vec<DetailedDiagnostic>,
    source: SourceRef,
    builtin_tags: &'a mut HashMap<String, &'static str>,
    first_outbound_tag: &'a mut Option<String>,
}

impl<'de> DeserializeSeed<'de> for OutboundsSeed<'_> {
    type Value = Vec<OutboundItem>;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for OutboundsSeed<'_> {
    type Value = Vec<OutboundItem>;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an outbounds sequence")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut raw_items: Vec<RawOutboundItem> = Vec::new();
        let mut idx = 0usize;
        while let Some(mut item) = seq.next_element::<serde_json::Value>()? {
            idx += 1;
            let Some(obj) = item.as_object_mut() else {
                return Err(A::Error::custom("outbound entry must be a JSON object"));
            };
            let kind = obj
                .get("type")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .ok_or_else(|| A::Error::custom("outbound type is missing or not a string"))?;
            let builtin = match kind.as_str() {
                "direct" => Some("direct"),
                "block" => Some("block"),
                _ => None,
            };
            if self.first_outbound_tag.is_none() && (builtin.is_some() || is_group_type(&kind)) {
                if let Some(tag) = obj
                    .get("tag")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                {
                    *self.first_outbound_tag = Some(tag.to_owned());
                } else if let Some(builtin) = builtin {
                    *self.first_outbound_tag = Some(builtin.to_owned());
                }
            }
            if let Some(builtin) = builtin
                && let Some(tag) = obj.get("tag").and_then(|v| v.as_str())
            {
                self.builtin_tags.insert(tag.to_owned(), builtin);
            }
            if builtin.is_some() || kind == "dns" {
                for key in obj.keys() {
                    if key != "type" && key != "tag" && !key.starts_with('_') {
                        return Err(A::Error::custom(format!(
                            "outbounds[{idx}]: unsupported field `{key}` on `{kind}` outbound"
                        )));
                    }
                }
                continue;
            }
            if is_group_type(&kind) {
                let explicit_outbounds = obj.contains_key("outbounds");
                let raw_outbounds = obj
                    .remove("outbounds")
                    .map(serde_json::from_value::<Vec<String>>)
                    .transpose()
                    .map_err(|_| A::Error::custom("group outbounds must be string array"))?
                    .unwrap_or_default();
                let group = Group::deserialize(item)
                    .map_err(|e| A::Error::custom(format!("invalid outbound group: {e}")))?;
                if group.check_interval.is_some() {
                    self.diagnostics.push(DetailedDiagnostic::warning(
                        "ignored-group-field",
                        self.source.clone(),
                        SettingPath::new("outbounds").index(idx).field("interval"),
                        crate::diagnostic::SafeValue::Redacted,
                        "per-group interval is not implemented yet; health checks use the global check_interval_secs",
                    ));
                }
                if raw_outbounds.is_empty()
                    && group.groups.is_empty()
                    && group.filter.is_none()
                    && group.exclude_filter.is_none()
                    && group.providers.is_empty()
                    && !group.use_all_providers
                    && group.final_outbound.is_none()
                    && group.exit.is_none()
                {
                    if explicit_outbounds {
                        return Err(A::Error::custom(
                            "outbound group 'outbounds' must not be empty; add outbound tags, 'providers', or 'filter': '.*'",
                        ));
                    }
                    if group.nodes.is_empty() {
                        self.diagnostics.push(DetailedDiagnostic::warning(
                            "group-without-members",
                            self.source.clone(),
                            SettingPath::new("outbounds").index(idx),
                            crate::diagnostic::SafeValue::Redacted,
                            "outbound group selects no members, so traffic sent to it is dropped; add 'outbounds', 'providers', or 'filter': '.*'",
                        ));
                    }
                }
                raw_items.push(RawOutboundItem::Group(Box::new(group), raw_outbounds, idx));
            } else {
                let node = RawNodeSeed {
                    diagnostics: self.diagnostics,
                    source: self.source.clone(),
                    setting: SettingPath::new("outbounds").index(idx),
                    record_semantic: true,
                }
                .deserialize(item)
                .map_err(A::Error::custom)?;
                raw_items.push(RawOutboundItem::Node(Box::new(node)));
            }
        }
        let group_tags: HashSet<String> = raw_items
            .iter()
            .filter_map(|item| match item {
                RawOutboundItem::Group(g, _, _) => Some(g.name.clone()),
                RawOutboundItem::Node(_) => None,
            })
            .collect();
        let outbounds = raw_items
            .into_iter()
            .map(|item| match item {
                RawOutboundItem::Node(node) => OutboundItem::Node(node),
                RawOutboundItem::Group(mut group, raw_outbounds, item_idx) => {
                    for member in raw_outbounds {
                        if group_tags.contains(&member) {
                            if group.groups.contains(&member) {
                                self.diagnostics.push(DetailedDiagnostic::warning(
                                    "duplicate-group-member",
                                    self.source.clone(),
                                    SettingPath::new("outbounds")
                                        .index(item_idx)
                                        .field("outbounds"),
                                    crate::diagnostic::SafeValue::Redacted,
                                    "duplicate outbound tag in group 'outbounds' is ignored",
                                ));
                            } else {
                                group.groups.push(member);
                            }
                        } else if group.outbounds.contains(&member) {
                            self.diagnostics.push(DetailedDiagnostic::warning(
                                "duplicate-group-member",
                                self.source.clone(),
                                SettingPath::new("outbounds")
                                    .index(item_idx)
                                    .field("outbounds"),
                                crate::diagnostic::SafeValue::Redacted,
                                "duplicate outbound tag in group 'outbounds' is ignored",
                            ));
                        } else {
                            group.outbounds.push(member);
                        }
                    }
                    OutboundItem::Group(group)
                }
            })
            .collect();
        Ok(outbounds)
    }
}

struct InboundsSeed<'a> {
    diagnostics: &'a mut Vec<DetailedDiagnostic>,
    source: SourceRef,
}

impl<'de> DeserializeSeed<'de> for InboundsSeed<'_> {
    type Value = Vec<crate::inbound::InboundConfig>;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for InboundsSeed<'_> {
    type Value = Vec<crate::inbound::InboundConfig>;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an inbounds sequence")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut inbounds: Vec<crate::inbound::InboundConfig> = Vec::new();
        let mut ebpf_pos: Option<usize> = None;
        let mut index = 0usize;
        while let Some(mut item) = seq.next_element::<serde_json::Value>()? {
            index += 1;
            let kind = item
                .get("type")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            if kind.as_deref() == Some("ebpf") {
                let mut local_vpn_bypass: Option<crate::config::VpnServerBypassConfig> = None;
                let mut shared_interfaces: Vec<String> = Vec::new();
                let mut tag = String::new();
                if let Some(obj) = item.as_object_mut() {
                    if let Some(t) = obj.remove("tag").and_then(|v| match v {
                        serde_json::Value::String(s) => Some(s),
                        _ => None,
                    }) {
                        tag = t.trim().to_owned();
                    }
                    obj.remove("type");
                    obj.retain(|k, _| !k.starts_with('_'));
                    for removed in [
                        "vpn_server_ip",
                        "vpn_server_port",
                        "vpn_server_l4proto",
                        "vpn_interface_address",
                    ] {
                        if obj.contains_key(removed) {
                            return Err(A::Error::custom(format!(
                                "invalid ebpf inbound: '{removed}' was removed; use nested 'vpn_server_bypass' object"
                            )));
                        }
                    }
                    // Extract `sing-box` `local.vpn_server_bypass` (`EBPFLocalOptions.VPNServerBypass`).
                    let has_top_level_bypass = obj.contains_key("vpn_server_bypass");
                    if let Some(mut local_val) = obj.remove("local")
                        && let Some(local_obj) = local_val.as_object_mut()
                    {
                        if let Some(bypass_val) = local_obj.remove("vpn_server_bypass") {
                            if has_top_level_bypass {
                                return Err(A::Error::custom(
                                    "invalid ebpf inbound: specify 'vpn_server_bypass' either at top level or under 'local', not both",
                                ));
                            }
                            let parsed: crate::config::VpnServerBypassConfig =
                                serde_json::from_value(bypass_val).map_err(|e| {
                                    A::Error::custom(format!(
                                        "invalid ebpf inbound local.vpn_server_bypass: {e}"
                                    ))
                                })?;
                            local_vpn_bypass = Some(parsed);
                        }
                        let has_unsupported_local = local_obj.keys().any(|k| k != "enabled");
                        if has_unsupported_local {
                            self.diagnostics.push(DetailedDiagnostic::warning(
                                "ignored-ebpf-inbound-field",
                                self.source.clone(),
                                SettingPath::new("inbounds").index(index).field("local"),
                                crate::diagnostic::SafeValue::Redacted,
                                "unsupported sing-box ebpf local setting is ignored; only local.vpn_server_bypass is mapped",
                            ));
                        }
                    }
                    // Extract `sing-box` `shared.interface` into `lan_interface` when unset.
                    if let Some(mut shared_val) = obj.remove("shared")
                        && let Some(shared_obj) = shared_val.as_object_mut()
                    {
                        if let Some(iface_val) = shared_obj.remove("interface") {
                            match iface_val {
                                serde_json::Value::String(s) if !s.trim().is_empty() => {
                                    shared_interfaces.push(s);
                                }
                                serde_json::Value::Array(items) => {
                                    for v in items {
                                        if let Some(s) = v.as_str()
                                            && !s.trim().is_empty()
                                        {
                                            shared_interfaces.push(s.to_owned());
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        let has_unsupported_shared = shared_obj.keys().any(|k| k != "enabled");
                        if has_unsupported_shared {
                            self.diagnostics.push(DetailedDiagnostic::warning(
                                "ignored-ebpf-inbound-field",
                                self.source.clone(),
                                SettingPath::new("inbounds").index(index).field("shared"),
                                crate::diagnostic::SafeValue::Redacted,
                                "unsupported sing-box ebpf shared setting is ignored; only shared.interface is mapped",
                            ));
                        }
                    }
                    // sing-box ebpf capture settings have no honk-box
                    // equivalent: the entry only carries global settings.
                    for key in [
                        "cgroup_enabled",
                        "cgroup_path",
                        "data_plane",
                        "include_uid",
                        "exclude_uid",
                        "include_package",
                        "exclude_package",
                    ] {
                        if obj.remove(key).is_some() {
                            self.diagnostics.push(DetailedDiagnostic::warning(
                                "ignored-ebpf-inbound-field",
                                self.source.clone(),
                                SettingPath::new("inbounds").index(index).field(key),
                                crate::diagnostic::SafeValue::Redacted,
                                "sing-box ebpf inbound setting is not supported by honk-box; this key is ignored",
                            ));
                        }
                    }
                }
                let mut ebpf = crate::inbound::EbpfInboundConfig::deserialize(item)
                    .map_err(|e| A::Error::custom(format!("invalid ebpf inbound: {e}")))?;
                if let Some(bypass) = local_vpn_bypass {
                    ebpf.vpn_server_bypass = bypass;
                }
                if ebpf.lan_interface.is_empty() && !shared_interfaces.is_empty() {
                    ebpf.lan_interface = shared_interfaces;
                }
                let inbound = crate::inbound::InboundConfig::from_ebpf(tag, ebpf);
                if let Some(pos) = ebpf_pos {
                    self.diagnostics.push(DetailedDiagnostic::warning(
                        "ignored-ebpf-inbound",
                        self.source.clone(),
                        SettingPath::new("inbounds").index(index),
                        crate::diagnostic::SafeValue::Redacted,
                        "multiple ebpf inbound entries: this entry replaces the earlier one",
                    ));
                    inbounds[pos] = inbound;
                } else {
                    ebpf_pos = Some(inbounds.len());
                    inbounds.push(inbound);
                }
            } else {
                // sing-box allows untagged inbounds; derive a stable tag.
                if let (Some(kind), Some(obj)) = (kind.as_deref(), item.as_object_mut())
                    && obj
                        .get("tag")
                        .and_then(|v| v.as_str())
                        .is_none_or(|t| t.trim().is_empty())
                {
                    obj.insert("tag".into(), format!("{kind}-in-{index}").into());
                }
                let mut inbound = crate::inbound::InboundConfig::deserialize(item)
                    .map_err(|e| A::Error::custom(format!("invalid inbound: {e}")))?;
                inbound.normalize();
                if inbound
                    .as_tun()
                    .is_some_and(|tun| !tun.dns_hijack.is_empty())
                {
                    self.diagnostics.push(DetailedDiagnostic::warning(
                        "ignored-tun-inbound-field",
                        self.source.clone(),
                        SettingPath::new("inbounds")
                            .index(index)
                            .field("dns_hijack"),
                        crate::diagnostic::SafeValue::Redacted,
                        "tun dns_hijack is not implemented by honk-box; this key is ignored",
                    ));
                }
                inbounds.push(inbound);
            }
        }
        Ok(inbounds)
    }
}

struct ServicesSeed;

type ParsedServices = (
    Option<crate::experimental::NativeApiConfig>,
    Vec<crate::experimental::SystemServiceConfig>,
);

impl<'de> DeserializeSeed<'de> for ServicesSeed {
    type Value = ParsedServices;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for ServicesSeed {
    type Value = ParsedServices;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a services sequence")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut native_api = None;
        let mut system_services = Vec::new();
        let mut index = 0usize;
        while let Some(mut item) = seq.next_element::<serde_json::Value>()? {
            index += 1;
            let kind = item
                .get("type")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            match kind.as_deref() {
                Some("api" | "native_api") => {
                    if let Some(obj) = item.as_object_mut() {
                        obj.remove("type");
                        obj.remove("tag");
                        if let Some(origin) = obj.remove("access_control_allow_origin")
                            && !obj.contains_key("allow_origins")
                        {
                            obj.insert("allow_origins".to_owned(), origin);
                        }
                        obj.remove("access_control_allow_private_network");
                        if let Some(dashboard) = obj.remove("dashboard")
                            && !obj.contains_key("ui")
                        {
                            obj.insert("ui".to_owned(), dashboard);
                        }
                        normalize_api_listen(obj)
                            .map_err(|e| A::Error::custom(format!("invalid api service: {e}")))?;
                    }
                    let explicit_enabled = item.get("enabled").is_some();
                    let mut api = crate::experimental::NativeApiConfig::deserialize(item)
                        .map_err(|e| A::Error::custom(format!("invalid api service: {e}")))?;
                    if !explicit_enabled {
                        api.enabled = true;
                    }
                    native_api = Some(api);
                }
                Some("mcp") => {
                    if let Some(obj) = item.as_object_mut() {
                        obj.remove("type");
                    }
                    let explicit_enabled = item.get("enabled").is_some();
                    let mut mcp = crate::experimental::McpServiceConfig::deserialize(item)
                        .map_err(|e| A::Error::custom(format!("invalid mcp service: {e}")))?;
                    if !explicit_enabled {
                        mcp.enabled = true;
                    }
                    if let Some(existing) = system_services.iter_mut().find_map(|svc| match svc {
                        crate::experimental::SystemServiceConfig::Mcp(existing) => Some(existing),
                        _ => None,
                    }) {
                        *existing = mcp;
                    } else {
                        system_services.push(crate::experimental::SystemServiceConfig::Mcp(mcp));
                    }
                }
                Some(
                    "oomkiller" | "oom_killer" | "oom-killer" | "ssmapi" | "ssm_api" | "ssm-api"
                    | "derp" | "resolved",
                ) => {
                    if let Some(obj) = item.as_object_mut() {
                        let canonical = match kind.as_deref() {
                            Some("oomkiller" | "oom_killer" | "oom-killer") => "oom_killer",
                            Some("ssmapi" | "ssm_api" | "ssm-api") => "ssm_api",
                            Some("derp") => "derp",
                            Some("resolved") => "resolved",
                            _ => unreachable!(),
                        };
                        obj.insert(
                            "type".to_owned(),
                            serde_json::Value::String(canonical.to_owned()),
                        );
                    }
                    let svc = crate::experimental::SystemServiceConfig::deserialize(item)
                        .map_err(|e| A::Error::custom(format!("invalid system service: {e}")))?;
                    system_services.push(svc);
                }
                Some(removed @ ("ccm" | "ocm")) => {
                    return Err(A::Error::custom(format!(
                        "services[{index}]: service type '{removed}' was removed; remove it from 'services'"
                    )));
                }
                Some(other) => {
                    return Err(A::Error::custom(format!(
                        "services[{index}]: unsupported service type '{other}'; supported types are api, mcp, oom-killer, ssm-api, derp, resolved"
                    )));
                }
                None => {
                    return Err(A::Error::custom(format!(
                        "services[{index}]: missing required 'type' field"
                    )));
                }
            }
        }
        Ok((native_api, system_services))
    }
}

/// Accept the sing-box `listen` + `listen_port` split form in a
/// `services` api entry and normalize it to the combined `ip:port`
/// string `NativeApiConfig` stores, mirroring inbound `resolve_listen`.
fn normalize_api_listen(
    obj: &mut serde_json::Map<String, serde_json::Value>,
) -> Result<(), String> {
    let Some(raw_port) = obj.remove("listen_port") else {
        return Ok(());
    };
    let port = raw_port
        .as_u64()
        .filter(|port| (1..=65535).contains(port))
        .ok_or_else(|| "listen_port must be an integer in 1..=65535".to_owned())?
        as u16;
    match obj.get("listen") {
        None => {
            obj.insert(
                "listen".to_owned(),
                serde_json::Value::String(format!("127.0.0.1:{port}")),
            );
        }
        Some(serde_json::Value::String(listen)) => {
            let listen = listen.trim();
            if listen.is_empty() {
                obj.insert(
                    "listen".to_owned(),
                    serde_json::Value::String(format!("127.0.0.1:{port}")),
                );
            } else if let Ok(addr) = listen.parse::<std::net::SocketAddr>() {
                if addr.port() != port {
                    return Err(format!(
                        "listen port {} conflicts with listen_port {port}",
                        addr.port()
                    ));
                }
            } else {
                let merged = if listen.contains(':') && !listen.starts_with('[') {
                    format!("[{listen}]:{port}")
                } else {
                    format!("{listen}:{port}")
                };
                obj.insert("listen".to_owned(), serde_json::Value::String(merged));
            }
        }
        Some(_) => return Err("listen must be a string".to_owned()),
    }
    Ok(())
}

impl<'de> Deserialize<'de> for Config {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut diagnostics = Vec::new();
        let result = ConfigSeed {
            diagnostics: &mut diagnostics,
            source: DiagnosticSources::new(None).root(),
        }
        .deserialize(deserializer);
        report_detailed_diagnostics(&diagnostics);
        result
    }
}

fn parse_endpoints_with_diagnostics(
    raw_endpoints: Vec<serde_json::Value>,
) -> Result<Vec<crate::endpoint::EndpointConfig>, (usize, &'static str, &'static str)> {
    let mut out = Vec::with_capacity(raw_endpoints.len());
    for (idx, mut item) in raw_endpoints.into_iter().enumerate() {
        let Some(obj) = item.as_object_mut() else {
            return Err((idx, "", "endpoint entry must be a JSON object"));
        };
        let ep_type = obj
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        match ep_type.as_str() {
            "masque-client" => {
                return Err((
                    idx,
                    "type",
                    "MASQUE client is configured under 'outbounds' with '\"type\": \"masque\"', not under 'endpoints'",
                ));
            }
            "ikev2-client" | "ikev2-server" | "sstp-client" | "sstp-server" | "openconnect"
            | "openvpn-client" | "openvpn-server" => {
                return Err((
                    idx,
                    "type",
                    "endpoint type is not supported by honk (supported endpoint types: wireguard, masque, tailscale)",
                ));
            }
            "wireguard" | "wg" => {
                const UNSUPPORTED_WG: &[(&str, &str)] = &[
                    (
                        "system",
                        "unsupported sing-box WireGuard option 'system'; honk runs userspace gotatun WireGuard — remove 'system'",
                    ),
                    (
                        "name",
                        "unsupported sing-box WireGuard option 'name'; honk does not create a named host WG interface — remove 'name'",
                    ),
                    (
                        "tcp_congestion_control",
                        "unsupported sing-box WireGuard option 'tcp_congestion_control'; remove 'tcp_congestion_control'",
                    ),
                    (
                        "udp_timeout",
                        "unsupported sing-box WireGuard option 'udp_timeout'; remove 'udp_timeout'",
                    ),
                    (
                        "udp_mapping",
                        "unsupported sing-box WireGuard option 'udp_mapping'; remove 'udp_mapping'",
                    ),
                    (
                        "udp_filtering",
                        "unsupported sing-box WireGuard option 'udp_filtering'; remove 'udp_filtering'",
                    ),
                    (
                        "udp_nat_max",
                        "unsupported sing-box WireGuard option 'udp_nat_max'; remove 'udp_nat_max'",
                    ),
                    (
                        "workers",
                        "unsupported sing-box WireGuard option 'workers'; worker count is managed automatically — remove 'workers'",
                    ),
                    (
                        "on_demand",
                        "unsupported sing-box WireGuard option 'on_demand'; on-demand dialing is not supported — remove 'on_demand'",
                    ),
                ];
                for &(field, msg) in UNSUPPORTED_WG {
                    if obj.contains_key(field) {
                        return Err((idx, field, msg));
                    }
                }
                if let Some(peers) = obj.get("peers").and_then(serde_json::Value::as_array) {
                    for peer in peers {
                        if peer.get("reserved").is_some() {
                            return Err((
                                idx,
                                "peers",
                                "WireGuard peer 'reserved' bytes are not supported on endpoints yet; remove 'reserved' or use a wireguard/masque outbound",
                            ));
                        }
                    }
                }
            }
            "tailscale" | "ts" => {
                if let Some(ssh_val) = obj.remove("ssh_server") {
                    match ssh_val {
                        serde_json::Value::Bool(enabled) => {
                            obj.insert("ssh".to_owned(), serde_json::Value::Bool(enabled));
                        }
                        serde_json::Value::Object(ref map) => {
                            const SSH_FLAGS: &[(&str, &str)] = &[
                                (
                                    "disable_pty",
                                    "Tailscale ssh_server.disable_pty=true is not implemented yet; set 'ssh': false to fail closed or remove 'disable_pty'",
                                ),
                                (
                                    "disable_sftp",
                                    "Tailscale ssh_server.disable_sftp=true is not implemented yet; set 'ssh': false to fail closed or remove 'disable_sftp'",
                                ),
                                (
                                    "disable_forwarding",
                                    "Tailscale ssh_server.disable_forwarding=true is not implemented yet; set 'ssh': false to fail closed or remove 'disable_forwarding'",
                                ),
                            ];
                            for &(flag, msg) in SSH_FLAGS {
                                if map.get(flag).and_then(serde_json::Value::as_bool) == Some(true)
                                {
                                    return Err((idx, "ssh_server", msg));
                                }
                            }
                            let enabled = map
                                .get("enabled")
                                .and_then(serde_json::Value::as_bool)
                                .unwrap_or(false);
                            obj.insert("ssh".to_owned(), serde_json::Value::Bool(enabled));
                        }
                        _ => {
                            return Err((
                                idx,
                                "ssh_server",
                                "Tailscale 'ssh_server' must be a boolean or object {enabled}",
                            ));
                        }
                    }
                }
                const UNSUPPORTED_TS: &[(&str, &str)] = &[
                    (
                        "state_directory",
                        "unsupported sing-box Tailscale option 'state_directory'; Tailscale state is persisted automatically under <data_dir>/state/ — remove 'state_directory'",
                    ),
                    (
                        "exit_node_allow_lan_access",
                        "unsupported sing-box Tailscale option 'exit_node_allow_lan_access'; LAN bypass with exit_node is controlled by routing rules — remove 'exit_node_allow_lan_access'",
                    ),
                    (
                        "listen_port",
                        "unsupported sing-box Tailscale option 'listen_port'; Tailscale UDP bind port is chosen automatically — remove 'listen_port'",
                    ),
                    (
                        "relay_server_static_endpoints",
                        "unsupported sing-box Tailscale option 'relay_server_static_endpoints'; only 'relay_server_port' is supported — remove 'relay_server_static_endpoints'",
                    ),
                    (
                        "system_interface_mtu",
                        "unsupported sing-box Tailscale option 'system_interface_mtu'; MTU is managed by honk-tailscale — remove 'system_interface_mtu'",
                    ),
                    (
                        "udp_timeout",
                        "unsupported sing-box Tailscale option 'udp_timeout'; UDP timeout is managed by honk-tailscale — remove 'udp_timeout'",
                    ),
                    (
                        "tcp_congestion_control",
                        "unsupported sing-box Tailscale option 'tcp_congestion_control'; remove 'tcp_congestion_control'",
                    ),
                    (
                        "on_demand",
                        "unsupported sing-box Tailscale option 'on_demand'; on-demand mode is not supported — remove 'on_demand'",
                    ),
                ];
                for &(field, msg) in UNSUPPORTED_TS {
                    if obj.contains_key(field) {
                        return Err((idx, field, msg));
                    }
                }
            }
            "masque" | "masque-server" => {
                const UNSUPPORTED_MQ: &[(&str, &str)] = &[
                    (
                        "version",
                        "unsupported sing-box MASQUE server option 'version'; honk MASQUE server uses RFC 9484 HTTP/3 — remove 'version'",
                    ),
                    (
                        "h3_congestion_control",
                        "unsupported sing-box MASQUE server option 'h3_congestion_control'; remove 'h3_congestion_control'",
                    ),
                    (
                        "tcp_congestion_control",
                        "unsupported sing-box MASQUE server option 'tcp_congestion_control'; remove 'tcp_congestion_control'",
                    ),
                    (
                        "system",
                        "unsupported sing-box MASQUE server option 'system'; honk runs userspace MASQUE server — remove 'system'",
                    ),
                    (
                        "name",
                        "unsupported sing-box MASQUE server option 'name'; remove 'name'",
                    ),
                    (
                        "udp_mapping",
                        "unsupported sing-box MASQUE server option 'udp_mapping'; remove 'udp_mapping'",
                    ),
                    (
                        "udp_filtering",
                        "unsupported sing-box MASQUE server option 'udp_filtering'; remove 'udp_filtering'",
                    ),
                    (
                        "udp_nat_max",
                        "unsupported sing-box MASQUE server option 'udp_nat_max'; remove 'udp_nat_max'",
                    ),
                ];
                for &(field, msg) in UNSUPPORTED_MQ {
                    if obj.contains_key(field) {
                        return Err((idx, field, msg));
                    }
                }
            }
            _ => {}
        }
        let parsed: crate::endpoint::EndpointConfig = serde_json::from_value(item)
            .map_err(|_| (idx, "", "invalid endpoint configuration fields"))?;
        out.push(parsed);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn sing_box_compat_experimental_and_dns_server_fields_warn_not_fail() {
        let input = r#"{
            "dns": {
                "servers": [
                    {
                        "type": "https",
                        "tag": "doh",
                        "server": "dns.example",
                        "domain_resolver": "local",
                        "inet4_bind_address": "127.0.0.1",
                        "inet6_bind_address": "::1",
                        "bind_interface": "eth0",
                        "routing_mark": 255,
                        "connect_timeout": "5s",
                        "tls": {
                            "enabled": true,
                            "server_name": "dns.example",
                            "insecure": true,
                            "alpn": ["h2"],
                            "utls": { "enabled": true, "fingerprint": "chrome" }
                        }
                    },
                    {
                        "type": "local",
                        "tag": "local"
                    }
                ]
            },
            "experimental": {
                "v2ray_api": { "listen": "127.0.0.1:8080" },
                "debug": { "listen": "127.0.0.1:6060" }
            }
        }"#;
        let mut diagnostics = Vec::new();
        let config = Config::from_json_str_with_detailed_diagnostics(input, &mut diagnostics)
            .expect("sing-box compat fields should parse with warnings");
        let doh = &config.dns.upstreams()[0];
        assert!(doh.tls_insecure);
        assert_eq!(doh.tls_alpn, ["h2"]);

        let by_code = |code: &str| {
            diagnostics
                .iter()
                .filter(|d| d.code == code)
                .map(|d| d.setting.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            by_code("ignored-experimental-field"),
            ["experimental.v2ray_api", "experimental.debug"]
        );
        assert_eq!(
            by_code("ignored-dns-server-field"),
            [
                "dns.servers[1].domain_resolver",
                "dns.servers[1].inet4_bind_address",
                "dns.servers[1].inet6_bind_address",
                "dns.servers[1].bind_interface",
                "dns.servers[1].routing_mark",
                "dns.servers[1].connect_timeout",
                "dns.servers[1].tls.utls",
            ]
        );
    }

    #[test]
    fn dns_settings_honk_lacks_are_named() {
        let mut diagnostics = Vec::new();
        Config::from_json_str_with_detailed_diagnostics(
            r#"{"dns":{"independent_cache":true,"reverse_mapping":true,"timeout":"3s"}}"#,
            &mut diagnostics,
        )
        .unwrap();
        let mut named: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.code == "ignored-dns-field")
            .map(|d| d.setting.to_string())
            .collect();
        named.sort();
        assert_eq!(named, ["dns.independent_cache", "dns.reverse_mapping"]);

        let error = Config::from_json_str(
            r#"{"dns":{"servers":[{"tag":"f","type":"fakeip","inet4_range":"198.18.0.0/15"}]}}"#,
        )
        .unwrap_err();
        assert!(
            error.to_string().contains(crate::dns::FAKEIP_UNSUPPORTED),
            "{error}"
        );
    }

    #[test]
    fn typos_in_experimental_and_dns_server_still_fail_closed() {
        for raw in [
            r#"{"experimental":{"clash_api_typo":{}}}"#,
            r#"{"dns":{"servers":[{"type":"udp","tag":"u","server":"1.1.1.1","domain_resolvre":"local"}]}}"#,
            r#"{"dns":{"servers":[{"type":"tls","tag":"t","server":"1.1.1.1","tls":{"enabled":true,"insecrue":true}}]}}"#,
        ] {
            assert!(
                Config::from_json_str_with_detailed_diagnostics(raw, &mut Vec::new()).is_err(),
                "expected typo config to fail closed: {raw}"
            );
        }
    }

    #[test]
    fn experimental_native_api_parses_without_extra_diagnostics() {
        for raw in [
            r#"{"experimental":{"native_api":{"enabled":true,"listen":"127.0.0.1:9091"}}}"#,
            r#"{"experimental":{"native_api":{"enabled":true,"listen":"127.0.0.1:9091"}},"services":[{"type":"api","listen":"127.0.0.1:9092"}]}"#,
            r#"{"experimental":{"native_api":{"enabled":false}}}"#,
        ] {
            let mut diagnostics = Vec::new();
            Config::from_json_str_with_detailed_diagnostics(raw, &mut diagnostics)
                .expect("deprecated experimental.native_api should still parse");
            assert!(
                diagnostics
                    .iter()
                    .all(|d| d.code != "deprecated-native-api"),
                "unexpected deprecated-native-api diagnostic for {raw}, got: {diagnostics:?}"
            );
        }
    }
}
