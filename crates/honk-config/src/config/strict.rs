//! Strict native `sing-box` schema checks behind `honk-box check`.
//!
//! The lenient loader keeps accepting legacy honk spellings so existing
//! deployments still start; the strict path fails closed on legacy dae
//! sections and on keys outside the modelled `sing-box` schema, including
//! nested keys in blocks whose serde types tolerate unknown fields.

use serde_json::Value;

use super::{Config, config_validation_error};
use crate::diagnostic::{DetailedDiagnostic, DiagnosticSources, SettingPath};
use crate::error::{DetailedConfigError, ErrorCategory};

const TOP_LEVEL: &[&str] = &[
    "$schema",
    "log",
    "dns",
    "ntp",
    "certificate",
    "certificate_providers",
    "http_clients",
    "network_namespaces",
    "endpoints",
    "inbounds",
    "outbounds",
    "providers",
    "route",
    "services",
    "experimental",
];

const LEGACY_SECTIONS: &[(&str, &str)] = &[
    (
        "global",
        "top-level 'global' is legacy dae format; move eBPF settings into inbounds[type=\"ebpf\"] and runtime settings into experimental.runtime",
    ),
    (
        "subscriptions",
        "top-level 'subscriptions' is legacy dae format; use 'providers'",
    ),
    (
        "assets",
        "top-level 'assets' is removed; use 'route.rule_set' (.srs) instead",
    ),
    (
        "include",
        "top-level 'include' is not sing-box; pass fragments with -c or -C instead",
    ),
];

const LOG: &[&str] = &[
    "disabled",
    "level",
    "output",
    "timestamp",
    "syslog_addr",
    "syslog_dns_enabled",
    "syslog_cee_enabled",
    "syslog_hostname",
    "syslog_app_name",
];

const DNS: &[&str] = &[
    "servers",
    "rules",
    "final",
    "reverse_mapping",
    "strategy",
    "timeout",
    "disable_cache",
    "disable_expire",
    "independent_cache",
    "cache_capacity",
    "optimistic",
    "client_subnet",
    // honk extensions
    "bind",
    "use_host",
    "hosts",
    "response",
    "cache",
    "fixed_domain_ttl",
    "default_reject_rcode",
];

/// Actions belong to the whole rule, not to a child of a logical rule.
const DNS_REQUEST_ACTION: &[&str] = &[
    "server",
    "action",
    "conditions",
    "method",
    "rcode",
    "answer",
    "ns",
    "extra",
];

const DNS_REQUEST_MATCHERS: &[&str] = &[
    "domain",
    "domain_suffix",
    "domain_keyword",
    "domain_regex",
    "source_ip_cidr",
    "clash_mode",
    "rule_set",
    "rule_set_ip_cidr_accept_empty",
    "rule_set_ipcidr_accept_empty",
    "query_type",
    "ip_version",
    "network",
    "port",
    "preferred_by",
    "type",
    "mode",
    "rules",
    "invert",
];

const DNS_RESPONSE_RULE: &[&str] = &["conditions", "action"];

const ROUTE: &[&str] = &[
    "rules",
    "rule_set",
    "final",
    "find_process",
    "find_neighbor",
    "dhcp_lease_files",
    "auto_detect_interface",
    "override_android_vpn",
    "default_interface",
    "default_mark",
    "default_domain_resolver",
    "default_network_strategy",
    "default_network_type",
    "default_fallback_network_type",
    "default_fallback_delay",
    "default_http_client",
    "default_domain_match_strategy",
    // honk extension
    "default_must",
];

const PROVIDER: &[&str] = &[
    "type",
    "tag",
    "url",
    "user_agent",
    "update_interval",
    "download_detour",
    "http_client",
    "path",
    "initial_path",
    "override_dialer",
    // honk extensions (persisted subscription state)
    "id",
    "name",
    "sub_type",
    "headers",
    "enabled",
    "cache",
    "last_updated",
    "node_count",
    "created_at",
];

const OVERRIDE_DIALER: &[&str] = &[
    "detour",
    "bind_interface",
    "inet4_bind_address",
    "inet6_bind_address",
    "routing_mark",
    "connect_timeout",
    "tcp_fast_open",
    "tcp_multi_path",
    "udp_fragment",
    "domain_resolver",
];

const DOMAIN_RESOLVER: &[&str] = &[
    "server",
    "strategy",
    "disable_cache",
    "rewrite_ttl",
    "client_subnet",
];

const HTTP_CLIENT: &[&str] = &[
    "tag",
    "detour",
    // honk extensions
    "disable_http3",
    "timeout_ms",
    "idle_timeout_ms",
];

const GROUP: &[&str] = &[
    "id",
    "tag",
    "icon",
    "type",
    "strategy",
    "nodes",
    "outbounds",
    "filter",
    "include",
    "exclude_filter",
    "exclude",
    "providers",
    "use_all_providers",
    "groups",
    "default",
    "final",
    "exit",
    "url",
    "interval",
    "tolerance",
    "idle_timeout",
    "interrupt_exist_connections",
    "created_at",
];

/// Every key the strict schema rejects, as `block.key` or `block[n].key`
/// paths (one-based). Legacy dae sections are reported by their top-level
/// name. Keys starting with `_` are comments and always allowed.
pub fn unknown_sing_box_keys(root: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(map) = root.as_object() else {
        return out;
    };
    for (key, value) in map {
        if key.starts_with('_') {
            continue;
        }
        match key.as_str() {
            "log" => object_keys(&mut out, "log", value, LOG),
            "dns" => {
                object_keys(&mut out, "dns", value, DNS);
                let allowed = [DNS_REQUEST_ACTION, DNS_REQUEST_MATCHERS].concat();
                let rules = &value["rules"];
                dns_rule_keys(&mut out, "dns.rules", rules, &allowed);
                for (index, rule) in rules.as_array().into_iter().flatten().enumerate() {
                    dns_logical_keys(&mut out, &format!("dns.rules[{}]", index + 1), rule);
                }
                let response = &value["response"]["rules"];
                dns_rule_keys(&mut out, "dns.response.rules", response, DNS_RESPONSE_RULE);
            }
            "route" => {
                object_keys(&mut out, "route", value, ROUTE);
                for (index, rule) in value["rules"].as_array().into_iter().flatten().enumerate() {
                    let unknown = crate::routing::unknown_rule_keys(rule);
                    let number = index + 1;
                    out.extend(
                        unknown
                            .iter()
                            .map(|key| format!("route.rules[{number}].{key}")),
                    );
                }
            }
            "providers" => {
                array_keys(&mut out, "providers", value, PROVIDER);
                for (index, provider) in value.as_array().into_iter().flatten().enumerate() {
                    let path = format!("providers[{}].override_dialer", index + 1);
                    let dialer = &provider["override_dialer"];
                    object_keys(&mut out, &path, dialer, OVERRIDE_DIALER);
                    object_keys(
                        &mut out,
                        &format!("{path}.domain_resolver"),
                        &dialer["domain_resolver"],
                        DOMAIN_RESOLVER,
                    );
                }
            }
            "http_clients" => array_keys(&mut out, "http_clients", value, HTTP_CLIENT),
            "outbounds" => group_keys(&mut out, value),
            other if !TOP_LEVEL.contains(&other) => out.push(other.to_owned()),
            _ => {}
        }
    }
    out
}

fn object_keys(out: &mut Vec<String>, path: &str, value: &Value, allowed: &[&str]) {
    if let Some(map) = value.as_object() {
        out.extend(
            map.keys()
                .filter(|key| !key.starts_with('_') && !allowed.contains(&key.as_str()))
                .map(|key| format!("{path}.{key}")),
        );
    }
}

fn dns_rule_keys(out: &mut Vec<String>, path: &str, rules: &Value, allowed: &[&str]) {
    array_keys(out, path, rules, allowed);
    for (index, rule) in rules.as_array().into_iter().flatten().enumerate() {
        let path = format!("{path}[{}].conditions", index + 1);
        array_keys(
            out,
            &path,
            &rule["conditions"],
            crate::dns::DNS_CONDITION_KEYS,
        );
    }
}

fn dns_logical_keys(out: &mut Vec<String>, path: &str, rule: &Value) {
    let path = format!("{path}.rules");
    for (index, child) in rule["rules"].as_array().into_iter().flatten().enumerate() {
        let path = format!("{path}[{}]", index + 1);
        object_keys(out, &path, child, DNS_REQUEST_MATCHERS);
        dns_logical_keys(out, &path, child);
    }
}

fn group_keys(out: &mut Vec<String>, value: &Value) {
    if let Some(items) = value.as_array() {
        for (index, item) in items.iter().enumerate() {
            let is_group = item
                .get("type")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_lowercase())
                .is_some_and(|kind| super::seed::is_group_type(&kind));
            if is_group {
                object_keys(out, &format!("outbounds[{}]", index + 1), item, GROUP);
            }
        }
    }
}

fn array_keys(out: &mut Vec<String>, path: &str, value: &Value, allowed: &[&str]) {
    if let Some(items) = value.as_array() {
        for (index, item) in items.iter().enumerate() {
            object_keys(out, &format!("{path}[{}]", index + 1), item, allowed);
        }
    }
}

/// Static block name for a key path, so diagnostics never echo operator input.
fn block_of(path: &str) -> &'static str {
    TOP_LEVEL
        .iter()
        .copied()
        .find(|block| {
            path.strip_prefix(block)
                .is_some_and(|rest| rest.starts_with(['.', '[']))
        })
        .unwrap_or("config")
}

impl Config {
    /// Strict native `sing-box` JSON/JSONC parser and validator.
    pub fn check_sing_box_strict(raw: &str) -> Result<Self, DetailedConfigError> {
        Self::check_sing_box_strict_with_diagnostics(raw, &mut Vec::new())
    }

    /// [`Config::check_sing_box_strict`] keeping non-terminal parse diagnostics.
    ///
    /// Rejects legacy dae sections and unknown keys fail-closed, then parses
    /// once, runs full semantic validation and resolves outbound references as
    /// startup does.
    pub fn check_sing_box_strict_with_diagnostics(
        raw: &str,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Self, DetailedConfigError> {
        let stripped = crate::jsonc::strip_jsonc(raw);
        let source = DiagnosticSources::new(None).root();
        let value: Value = serde_json::from_str(&stripped).map_err(|_| {
            DetailedConfigError::new(
                ErrorCategory::Parse,
                "invalid-json",
                source.clone(),
                SettingPath::new("config"),
                "configuration is not valid JSON/JSONC",
            )
        })?;
        if let Some(map) = value.as_object() {
            for &(key, message) in LEGACY_SECTIONS {
                if map.contains_key(key) {
                    return Err(config_validation_error(
                        &source,
                        SettingPath::new(key),
                        "removed-dae-section",
                        message,
                    ));
                }
            }
        }
        if let Some(first) = unknown_sing_box_keys(&value).first() {
            return Err(config_validation_error(
                &source,
                SettingPath::new(block_of(first)),
                "unknown-config-field",
                "unknown configuration field; `honk-box check` lists the exact key",
            ));
        }
        drop(value);
        let mut config = super::parse_json_str_detailed(&stripped, diagnostics, source.clone())?;
        config.derive_physical_node_ids(&source)?;
        diagnostics.extend(config.check_references()?);
        Ok(config)
    }

    /// Validates the settings and resolves outbound references as startup does. A
    /// name that a subscription may still provide gives a warning instead of an error.
    pub fn check_references(&self) -> Result<Option<DetailedDiagnostic>, DetailedConfigError> {
        self.validate_detailed()?;
        let Err(error) = self.clone().assemble(crate::resolve_group_filters) else {
            let mut warnings = Vec::new();
            let source = DiagnosticSources::new(None).root();
            self.append_unresolved_routing_target_warnings(&source, true, &mut warnings);
            return Ok(warnings.into_iter().next());
        };
        // Fetched nodes join by name at runtime, so only a configuration
        // without subscriptions proves that a name has no target.
        let unresolved = matches!(
            error.diagnostic.code,
            "invalid-detour-reference"
                | "invalid-group-outbound-reference"
                | "invalid-group-final-target"
                | "invalid-group-exit-target"
                | "invalid-dns-detour-target"
        );
        if !unresolved || !self.subscriptions.iter().any(|sub| sub.enabled) {
            return Err(error);
        }
        let found = *error.diagnostic;
        Ok(Some(DetailedDiagnostic::warning(
            "unverified-outbound-reference",
            DiagnosticSources::new(None).root(),
            found.setting,
            found.value,
            "no outbound in this configuration resolves this setting; startup fails unless a subscription provides it",
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_nested_and_top_level_unknown_keys_with_paths() {
        let value = serde_json::json!({
            "_comment": "ok",
            "log": {"levl": "info", "_x": 1},
            "dns": {"disabel_cache": true, "servers": []},
            "route": {"auto_detect_interfce": true},
            "providers": [{"tag": "a", "url": "u"}, {"tag": "b", "bogus": 1}],
            "http_clients": [{"tag": "h", "detour": "direct", "nope": 1}],
            "outbounds": [
                {"type": "selector", "tag": "g1", "filters": ["hk"], "_note": "ok"},
                {"type": "direct", "tag": "direct", "extra": true}
            ],
            "mystery": {}
        });
        let mut keys = unknown_sing_box_keys(&value);
        keys.sort();
        assert_eq!(
            keys,
            [
                "dns.disabel_cache",
                "http_clients[1].nope",
                "log.levl",
                "mystery",
                "outbounds[1].filters",
                "providers[2].bogus",
                "route.auto_detect_interfce",
            ]
        );
        assert_eq!(block_of("log.levl"), "log");
        assert_eq!(block_of("outbounds[1].filters"), "outbounds");
        assert_eq!(block_of("providers[2].bogus"), "providers");
        assert_eq!(block_of("mystery"), "config");
    }

    #[test]
    fn strict_check_rejects_nested_typos_and_legacy_sections() {
        for raw in [
            r#"{"log":{"levl":"info"}}"#,
            r#"{"dns":{"disabel_cache":true}}"#,
            r#"{"route":{"auto_detect_interfce":true}}"#,
            r#"{"outbounds":[{"type":"selector","tag":"g1","filters":["hk"]}]}"#,
            r#"{"include":["a.json"]}"#,
            r#"{"assets":{}}"#,
        ] {
            assert!(Config::check_sing_box_strict(raw).is_err(), "{raw}");
        }
        assert!(Config::check_sing_box_strict(r#"{"log":{"level":"info"}}"#).is_ok());
        assert!(
            Config::check_sing_box_strict(
                r#"{"outbounds":[{"type":"selector","tag":"g1","filter":"hk","_note":"ok"}]}"#
            )
            .is_ok()
        );
    }

    #[test]
    fn strict_check_rejects_dangling_outbound_references() {
        let cases = [
            (
                r#""dns":{"servers":[{"tag":"d","type":"udp","server":"192.0.2.1","detour":"TARGET"}]}"#,
                "invalid-dns-detour-target",
            ),
            (
                r#""outbounds":[{"type":"selector","tag":"g","outbounds":["TARGET"]}]"#,
                "invalid-group-outbound-reference",
            ),
            (
                r#""outbounds":[{"type":"socks","tag":"s","server":"192.0.2.1","server_port":1080,"detour":"TARGET"}]"#,
                "invalid-detour-reference",
            ),
        ];
        for (section, code) in cases {
            let dangling = section.replace("TARGET", "missing");
            let error = Config::check_sing_box_strict(&format!("{{{dangling}}}")).unwrap_err();
            assert_eq!(error.diagnostic.code, code, "{section}");

            // A subscription may still deliver the name.
            let mut diagnostics = Vec::new();
            Config::check_sing_box_strict_with_diagnostics(
                &format!(
                    r#"{{"providers":[{{"tag":"p","type":"remote","url":"https://example.com/s"}}],{dangling}}}"#
                ),
                &mut diagnostics,
            )
            .unwrap();
            assert!(
                diagnostics
                    .iter()
                    .any(|d| d.code == "unverified-outbound-reference"),
                "{section}: {diagnostics:?}"
            );
        }
        // No subscription can repair a node that dials through itself.
        let error = Config::check_sing_box_strict(
            r#"{
                "providers": [{"tag": "p", "type": "remote", "url": "https://example.com/s"}],
                "outbounds": [
                    {"type": "socks", "tag": "s", "server": "192.0.2.1", "server_port": 1080, "detour": "s"}
                ]
            }"#,
        )
        .unwrap_err();
        assert_eq!(error.diagnostic.code, "detour-cycle");
        Config::check_sing_box_strict(
            r#"{
                "dns": {"servers": [{"tag": "d", "type": "udp", "server": "192.0.2.1", "detour": "g"}]},
                "outbounds": [
                    {"type": "selector", "tag": "g", "outbounds": ["s", "direct"]},
                    {"type": "socks", "tag": "front", "server": "192.0.2.1", "server_port": 1080},
                    {"type": "socks", "tag": "s", "server": "192.0.2.2", "server_port": 1080, "detour": "front"}
                ]
            }"#,
        )
        .unwrap();
    }

    #[test]
    fn unsupported_rule_keys_fail_to_load_and_check_names_them() {
        let cases: [(&str, &str, &[&str]); 9] = [
            (
                r#"{"route":{"rules":[{"port":[1],"outbound":"direct"},{"geosite":["cn"],"port":[443],"outbound":"block"}]}}"#,
                crate::routing::UNKNOWN_ROUTE_RULE_KEY,
                &["route.rules[2].geosite"],
            ),
            (
                r#"{"route":{"rules":[{"port":[443],"not":{"domian":["a.example"]},"outbound":"block"}]}}"#,
                crate::routing::UNKNOWN_ROUTE_RULE_KEY,
                &["route.rules[1].not.domian"],
            ),
            (
                r#"{"dns":{"rules":[{"outbound":"any","action":"reject"}]}}"#,
                crate::dns::UNKNOWN_DNS_RULE_KEY,
                &["dns.rules[1].outbound"],
            ),
            (
                r#"{"dns":{"rules":[{"conditions":[{"type":"sip","cidrs":["10.0.0.0/8"],"nott":true}],"action":"reject"}]}}"#,
                crate::dns::UNKNOWN_DNS_RULE_KEY,
                &["dns.rules[1].conditions[1].nott"],
            ),
            (
                r#"{"dns":{"response":{"rules":[{"conditions":[{"type":"ip","geoip":["private"]}],"invert":true,"action":"reject"}]}}}"#,
                crate::dns::UNKNOWN_DNS_RULE_KEY,
                &[
                    "dns.response.rules[1].invert",
                    "dns.response.rules[1].conditions[1].geoip",
                ],
            ),
            (
                r#"{"dns":{"rules":[{"type":"logical","mode":"or","rules":[{"domain":"a"},{"domian":"b"}],"action":"reject"}]}}"#,
                crate::dns::UNKNOWN_DNS_RULE_KEY,
                &["dns.rules[1].rules[2].domian"],
            ),
            (
                r#"{"dns":{"rules":[{"action":"reject"}]}}"#,
                crate::dns::EMPTY_DNS_RULE,
                &[],
            ),
            (
                r#"{"dns":{"rules":[{"domain":[],"action":"reject"}]}}"#,
                crate::dns::EMPTY_DNS_RULE,
                &[],
            ),
            (
                r#"{"dns":{"rules":[{"domain":["a.example"],"conditions":[{"type":"qtype","types":[1]}],"action":"reject"}]}}"#,
                crate::dns::MIXED_DNS_RULE,
                &[],
            ),
        ];
        for (raw, reason, keys) in cases {
            let error = Config::from_json_str(raw).unwrap_err().to_string();
            assert!(error.contains(reason), "{raw}: {error}");
            let value = serde_json::from_str(raw).unwrap();
            assert_eq!(unknown_sing_box_keys(&value), keys, "{raw}");
        }
    }

    #[test]
    fn supported_rule_keys_and_comments_load_and_pass_check() {
        let raw = r#"{
            "dns": {
                "servers": [{"tag": "d", "type": "udp", "server": "192.0.2.1"}],
                "rules": [
                    {
                        "_note": 1, "preferred_by": "h", "domain": "a", "domain_suffix": "b", "domain_keyword": "c",
                        "domain_regex": "d", "source_ip_cidr": "10.0.0.0/8", "clash_mode": "Rule",
                        "rule_set": "s", "rule_set_ip_cidr_accept_empty": true, "query_type": "A",
                        "ip_version": 4, "network": "udp", "port": 53,
                        "invert": true, "server": "d"
                    },
                    {
                        "conditions": [{"type": "qtype", "types": [1], "not": true, "_note": 1}],
                        "server": "d"
                    }
                ],
                "response": {
                    "rules": [
                        {
                            "_note": 1, "action": "accept",
                            "conditions": [
                                {"type": "ip", "cidrs": ["10.0.0.0/8"]},
                                {"type": "upstream", "names": ["d"]},
                                {"type": "rule_set", "tags": ["s"], "ip_cidr_accept_empty": true},
                                {"type": "qname", "matchers": [{"full": "a"}]}
                            ]
                        }
                    ]
                },
                "final": "d"
            },
            "route": {
                "rules": [
                    {"_note": 1, "port": 53, "action": "hijack-dns"},
                    {
                        "_note": 1, "name": "r", "ip_is_private": true, "port_range": "1:2",
                        "not": {"_note": 1, "network": "udp"}, "action": "reject"
                    }
                ]
            }
        }"#;
        let config = Config::from_json_str(raw).unwrap();
        assert_eq!(config.routing.rules.len(), 1);
        assert_eq!(config.routing.rules[0].condition.not.protocol, ["udp"]);
        assert_eq!(config.dns.routing.request.rules.len(), 2);
        assert_eq!(config.dns.routing.response.rules[0].conditions.len(), 4);
        let value = serde_json::from_str(raw).unwrap();
        assert!(unknown_sing_box_keys(&value).is_empty());
    }
}
