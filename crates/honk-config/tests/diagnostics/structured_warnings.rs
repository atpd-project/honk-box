use honk_config::{
    Config,
    config::ConfigSeed,
    diagnostic::{DiagnosticSources, SafeValue},
};
use serde::de::DeserializeSeed;

#[test]
fn api_exposure_warning_covers_custom_binds_without_values() {
    for (bind, secret, expected) in [
        ("", "", false),
        ("127.0.0.1:9090", "", false),
        ("[::1]:9090", "", false),
        (":9090", "", true),
        ("192.0.2.221:9090", "", true),
        ("[2001:db8::221]:9090", "", true),
        ("0.0.0.0:9090", "PRIVATE_SECRET", false),
    ] {
        let body = serde_json::json!({"experimental": {"clash_api": {"external_controller": bind, "secret": secret}}}).to_string();
        let mut diagnostics = Vec::new();
        ConfigSeed {
            diagnostics: &mut diagnostics,
            source: DiagnosticSources::new(None).root(),
        }
        .deserialize(&mut serde_json::Deserializer::from_str(&body))
        .unwrap();
        // The warning describes the listener; validation refuses to start with it.
        let refused = Config::from_json_str(&body)
            .unwrap()
            .validate_detailed()
            .is_err_and(|error| error.diagnostic.code == "unsafe-api-bind");
        assert_eq!(refused, expected, "{bind}");
        assert_eq!(
            diagnostics
                .iter()
                .filter(|d| d.code == "unsafe-api-bind")
                .count(),
            usize::from(expected)
        );
        if expected {
            assert_eq!(
                diagnostics[0].setting.to_string(),
                "experimental.clash_api.external_controller"
            );
        }
        let text = format!("{diagnostics:?}");
        assert!(
            !text.contains("PRIVATE_SECRET")
                && !text.contains("9090")
                && !text.contains("192.0.2")
                && !text.contains("2001:db8")
        );
    }
}

#[test]
fn included_api_warning_keeps_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root.json");
    let child = dir.path().join("api.json");
    std::fs::write(
        &root,
        r#"{"include":["api.json"],"experimental":{"cache_file":{"enabled":false}}}"#,
    )
    .unwrap();
    std::fs::write(
        &child,
        r#"{"experimental":{"clash_api":{"external_controller":"192.0.2.221:9090"}}}"#,
    )
    .unwrap();
    let mut diagnostics = Vec::new();
    let loaded = Config::from_json_file_with_sources(
        &root,
        &std::collections::HashMap::new(),
        honk_config::sources::SourceLimits::DEFAULT,
        &mut diagnostics,
    )
    .unwrap();
    assert_eq!(loaded.sources.len(), 2);
    let warning = diagnostics
        .iter()
        .find(|d| d.code == "unsafe-api-bind")
        .unwrap();
    assert_eq!(
        warning.setting.to_string(),
        "experimental.clash_api.external_controller"
    );
}

fn assert_warning_precedes_terminal(
    diagnostics: &[honk_config::diagnostic::DetailedDiagnostic],
    code: &str,
) {
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.terminal)
            .count(),
        1
    );
    assert_eq!(diagnostics[0].code, code);
    assert!(!diagnostics[0].terminal);
    assert!(matches!(&diagnostics[0].value, SafeValue::Redacted));
    assert!(diagnostics[1].terminal);
}

#[test]
fn api_warning_survives_later_structured_node_failure() {
    let input = r#"{
    "experimental": {
        "clash_api": {
            "external_controller": "0.0.0.0:9090"
        }
    },
    "outbounds": [{}]
}"#;
    let mut diagnostics = Vec::new();
    assert!(Config::from_json_str_with_detailed_diagnostics(input, &mut diagnostics).is_err());
    assert_warning_precedes_terminal(&diagnostics, "unsafe-api-bind");
    assert_eq!(
        diagnostics[0].setting.to_string(),
        "experimental.clash_api.external_controller"
    );
    let rendered = format!("{diagnostics:?}");
    assert!(!rendered.contains("0.0.0.0:9090"));
}

#[test]
fn ignored_sing_box_settings_warn_instead_of_dropping_silently() {
    let input = r#"{
        "ntp": { "enabled": false, "server": "time.apple.com" },
        "network_namespaces": [{ "type": "default", "tag": "ns", "path": "ns" }],
        "totally_unknown_key": { "nested": true },
        "inbounds": [
            { "type": "ebpf", "tag": "ebpf-in",
              "local": { "enabled": true, "cgroup_path": "/sys/fs/cgroup" },
              "shared": { "enabled": false } },
            { "type": "tun", "tag": "tun-in", "address": ["172.19.0.1/30"],
              "dns_hijack": ["192.0.2.53:53"] },
            { "type": "tun", "tag": "tun-2", "address": ["172.19.1.1/30"] }
        ],
        "route": {
            "rules": [
                { "action": "sniff" },
                { "port": 53, "action": "hijack-dns" },
                { "domain_suffix": "example.com", "outbound": "direct" }
            ],
            "final": "direct"
        }
    }"#;
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(input, &mut diagnostics)
        .expect("ignored settings still parse");
    assert_eq!(config.routing.rules.len(), 1);

    let by_code = |code: &str| {
        diagnostics
            .iter()
            .filter(|d| d.code == code)
            .map(|d| d.setting.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(by_code("ignored-config-section"), ["ntp"]);
    assert_eq!(by_code("unknown-config-field").len(), 1);
    assert_eq!(by_code("ignored-ebpf-inbound-field"), ["inbounds[1].local"]);
    assert!(by_code("ignored-action-only-rule").is_empty());
    let hijacks: Vec<_> = config
        .inbounds
        .iter()
        .filter_map(|inbound| inbound.as_tun())
        .map(|tun| tun.dns_hijack.as_slice())
        .collect();
    assert_eq!(hijacks, [vec!["192.0.2.53:53", "any:53"], vec!["any:53"]]);
    assert!(diagnostics.iter().all(|d| !d.terminal));
    // Operator-supplied names and values stay out of diagnostics.
    let rendered = format!("{diagnostics:?}");
    assert!(!rendered.contains("totally_unknown_key"));
    assert!(!rendered.contains("time.apple.com"));
    assert!(!rendered.contains("192.0.2.53"));
    assert!(!rendered.contains("some-future-service"));
}

#[test]
fn native_api_service_shadowed_by_explicit_section_warns() {
    let input = r#"{
        "inbounds": [
            { "type": "ebpf", "tag": "ebpf-1", "wan_interface": ["eth0"] }
        ],
        "services": [{ "type": "native_api", "listen": "127.0.0.1", "listen_port": 9091 }],
        "experimental": {
            "native_api": { "enabled": true, "listen": "127.0.0.1:9080" }
        }
    }"#;
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(input, &mut diagnostics)
        .expect("shadowed service entry still parses");
    assert_eq!(config.ebpf_inbound().wan_interface, ["eth0"]);
    assert_eq!(config.experimental.native_api.listen, "127.0.0.1:9080");
    let codes = diagnostics.iter().map(|d| d.code).collect::<Vec<_>>();
    assert!(codes.contains(&"ignored-api-service"), "{codes:?}");
}

#[test]
fn duplicate_ebpf_inbounds_are_rejected() {
    let input = r#"{
        "inbounds": [
            { "type": "ebpf", "tag": "ebpf-1", "wan_interface": ["eth0"] },
            { "type": "ebpf", "tag": "ebpf-2", "wan_interface": ["eth1"] }
        ]
    }"#;
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(input, &mut diagnostics)
        .expect("duplicate ebpf inbounds parse without silent overwrite");
    assert_eq!(config.inbounds.len(), 2);
    assert!(
        !diagnostics.iter().any(|d| d.code == "ignored-ebpf-inbound"),
        "{diagnostics:?}"
    );
    let err = config
        .validate_detailed()
        .expect_err("duplicate ebpf inbounds must fail validation");
    assert_eq!(err.diagnostic.code, "duplicate-ebpf-inbound");
    assert_eq!(err.diagnostic.setting.to_string(), "inbounds[2]");
    assert!(
        err.diagnostic
            .message
            .contains("only one ebpf inbound is supported"),
        "{}",
        err.diagnostic.message
    );
}

#[test]
fn programmatic_duplicate_ebpf_inbounds_fail_validation() {
    let mut config = Config::default();
    config
        .inbounds
        .push(honk_config::inbound::InboundConfig::from_ebpf(
            "ebpf-1".to_owned(),
            honk_config::inbound::EbpfInboundConfig::default(),
        ));
    config
        .inbounds
        .push(honk_config::inbound::InboundConfig::from_ebpf(
            "ebpf-2".to_owned(),
            honk_config::inbound::EbpfInboundConfig::default(),
        ));
    assert!(config.validate().is_err());
    let err = config
        .validate_detailed()
        .expect_err("programmatic duplicate ebpf inbounds must fail validate_detailed");
    assert_eq!(err.diagnostic.code, "duplicate-ebpf-inbound");
    assert_eq!(err.diagnostic.setting.to_string(), "inbounds[2]");
}

#[test]
fn include_key_is_not_an_unknown_field() {
    // `include` is expanded by the source loader; a seed that still sees
    // it (candidate validation, export reload) must not warn.
    let mut diagnostics = Vec::new();
    Config::from_json_str_with_detailed_diagnostics(
        r#"{"include":["extra.json"],"route":{"final":"direct"}}"#,
        &mut diagnostics,
    )
    .expect("include key parses");
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn disable_expire_is_implemented_and_does_not_warn_as_ignored() {
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(
        r#"{"dns":{"disable_expire":true,"servers":[{"tag":"u","type":"udp","server":"1.1.1.1"}]}}"#,
        &mut diagnostics,
    )
    .expect("disable_expire parses");
    assert!(config.dns.disable_expire);
    assert!(
        !diagnostics
            .iter()
            .any(|d| d.setting.to_string() == "dns.disable_expire"),
        "stale ignored-field warning must stay deleted: {diagnostics:?}"
    );
}

#[test]
fn action_only_rules_warn_bare_but_fail_closed_with_options_or_outbound() {
    // Bare action-only rules warn with the concrete consequence; the rest of
    // the config still loads.
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(
        r#"{"route":{"rules":[
            {"action":"sniff"},
            {"action":"resolve","_note":"kept"},
            {"port":53,"action":"hijack-dns"},
            {"action":"route-options"},
            {"action":"route","outbound":"direct"}
        ],"final":"direct"}}"#,
        &mut diagnostics,
    )
    .expect("bare action-only rules still parse");
    assert_eq!(config.routing.rules.len(), 1);
    assert_eq!(config.routing.sniff_rules.len(), 2);
    let messages: Vec<&str> = diagnostics
        .iter()
        .filter(|d| d.code == "ignored-action-only-rule")
        .map(|d| d.message.as_ref())
        .collect();
    assert_eq!(messages.len(), 2, "{diagnostics:?}");
    assert!(messages[0].contains("no per-rule route options"));
    assert!(messages[1].contains("gateway/TUN DNS settings"));

    // Action options and action/outbound combinations change behaviour
    // beyond a bare no-op, so they fail closed. Load errors are static text
    // naming the action; `honk-box check` names the exact option key.
    for (rule, message, named_key) in [
        (
            r#"{"action":"sniff","strategy":"ipv4_only"}"#,
            "action 'sniff' has an unsupported option",
            Some("route.rules[1].strategy"),
        ),
        (
            r#"{"action":"sniff","sniff_override_destination":true}"#,
            "action 'sniff' cannot override the destination",
            Some("route.rules[1].sniff_override_destination"),
        ),
        (
            r#"{"action":"sniff","override_destination":true}"#,
            "action 'sniff' cannot override the destination",
            Some("route.rules[1].override_destination"),
        ),
        (
            r#"{"action":"sniff","sniffer":["tls","frobnicate"]}"#,
            "action 'sniff' has an unknown sniffer",
            None,
        ),
        (
            r#"{"action":"sniff","timeout":"0s"}"#,
            "action 'sniff' needs a timeout between",
            None,
        ),
        (
            r#"{"action":"sniff","timeout":"11s"}"#,
            "action 'sniff' needs a timeout between",
            None,
        ),
        (
            r#"{"action":"sniff","must":true}"#,
            "action 'sniff' cannot be combined with must or mark",
            None,
        ),
        (
            r#"{"action":"sniff","bogus":1}"#,
            "unsupported",
            Some("route.rules[1].bogus"),
        ),
        (
            r#"{"action":"resolve","timeout":"300ms"}"#,
            "action 'resolve' has an unsupported option",
            Some("route.rules[1].timeout"),
        ),
        (
            r#"{"action":"route","outbound":"direct","sniffer":"tls"}"#,
            "action 'route' has an unsupported option",
            Some("route.rules[1].sniffer"),
        ),
        (
            r#"{"action":"resolve","strategy":"ipv4_only"}"#,
            "action 'resolve' has an unsupported option",
            Some("route.rules[1].strategy"),
        ),
        (
            r#"{"action":"resolve","disable_cache":true}"#,
            "action 'resolve' has an unsupported option",
            Some("route.rules[1].disable_cache"),
        ),
        (
            r#"{"action":"resolve","bogus":1}"#,
            "action 'resolve' has an unsupported option",
            Some("route.rules[1].bogus"),
        ),
        (
            r#"{"action":"sniff","route_only":true}"#,
            "action 'sniff' has an unsupported option",
            Some("route.rules[1].route_only"),
        ),
        (
            r#"{"action":"route","outbound":"direct","match_only":false}"#,
            "action 'route' has an unsupported option",
            Some("route.rules[1].match_only"),
        ),
        (
            r#"{"action":"route-options","tls_fragment":true}"#,
            "action 'route-options' has an unsupported option",
            Some("route.rules[1].tls_fragment"),
        ),
        (
            r#"{"action":"route-options","server":"local"}"#,
            "action 'route-options' has an unsupported option",
            Some("route.rules[1].server"),
        ),
        (
            r#"{"action":"hijack-dns","port":53,"bogus":1}"#,
            "action 'hijack-dns' has an unsupported option",
            Some("route.rules[1].bogus"),
        ),
        (
            r#"{"action":"hijack-dns","type":"logical","mode":"or","rules":[{"port":53,"bogus":1}]}"#,
            "action 'hijack-dns' has an unsupported option",
            Some("route.rules[1].rules[0].bogus"),
        ),
        (
            r#"{"action":"route-options","mark":5}"#,
            "action 'route-options' has an unsupported option",
            Some("route.rules[1].mark"),
        ),
        (
            r#"{"action":"hijack-dns","port":53,"must":true}"#,
            "action 'hijack-dns' has an unsupported option",
            Some("route.rules[1].must"),
        ),
        (
            r#"{"action":"resolve","must":true}"#,
            "action 'resolve' cannot be combined with must or mark",
            None,
        ),
        (
            r#"{"outbound":"direct","route_only":true}"#,
            "unsupported",
            Some("route.rules[1].route_only"),
        ),
        (
            r#"{"action":"route-options","override_port":8443}"#,
            "action 'route-options' has an unsupported option",
            Some("route.rules[1].override_port"),
        ),
        (
            r#"{"action":"route","outbound":"direct","udp_connect":true}"#,
            "action 'route' has an unsupported option",
            Some("route.rules[1].udp_connect"),
        ),
        (
            r#"{"action":"reject","method":"drop"}"#,
            "action 'reject' has an unsupported option",
            Some("route.rules[1].method"),
        ),
        (
            r#"{"action":"sniff","outbound":"direct"}"#,
            "action 'sniff' cannot be combined with outbound",
            None,
        ),
        (
            r#"{"action":"hijack-dns","outbound":"direct"}"#,
            "action 'hijack-dns' cannot be combined with outbound",
            None,
        ),
        (
            r#"{"action":"reject","outbound":"direct"}"#,
            "action 'reject' cannot be combined with outbound",
            None,
        ),
        (
            r#"{"action":"route"}"#,
            "action 'route' requires outbound",
            None,
        ),
        (
            r#"{"action":"frobnicate"}"#,
            "unsupported route rule action",
            None,
        ),
        (
            r#"{"action":"frobnicate","outbound":"direct"}"#,
            "unsupported route rule action",
            None,
        ),
    ] {
        let input = format!(r#"{{"route":{{"rules":[{rule}],"final":"direct"}}}}"#);
        let error = Config::from_json_str(&input)
            .expect_err("action rule must fail closed")
            .to_string();
        assert!(error.contains(message), "{rule}: {error}");
        assert!(!error.contains("frobnicate"), "{rule}: {error}");
        if let Some(named_key) = named_key {
            let value: serde_json::Value = serde_json::from_str(&input).unwrap();
            let keys = honk_config::config::unknown_sing_box_keys(&value);
            assert!(
                keys.iter().any(|key| key == named_key),
                "{rule}: check must name {named_key}, got {keys:?}"
            );
        }
    }
}

#[test]
fn sniff_rules_warn_only_where_nothing_sniffs() {
    let warned = |inbounds: &str| {
        let mut diagnostics = Vec::new();
        Config::from_json_str_with_detailed_diagnostics(
            &format!(
                r#"{{"inbounds":[{inbounds}],"route":{{"rules":[{{"action":"sniff"}}],"final":"direct"}}}}"#
            ),
            &mut diagnostics,
        )
        .expect("sniff rule loads");
        diagnostics
            .iter()
            .filter(|d| d.code == "inactive-sniff-rule")
            .map(|d| d.message.clone())
            .collect::<Vec<_>>()
    };
    assert!(warned(r#"{"type":"ebpf","tag":"gw"}"#).is_empty());
    assert!(warned(r#"{"type":"tun","tag":"tun","address":["172.19.0.1/30"]}"#).is_empty());
    let off = warned(r#"{"type":"ebpf","tag":"gw","dial_mode":"ip"}"#);
    assert!(
        off.len() == 1 && off[0].contains("dial_mode 'ip'"),
        "{off:?}"
    );
    for proxy in ["mixed", "socks", "http"] {
        let inbound = format!(r#"{{"type":"{proxy}","tag":"in","listen_port":1080}}"#);
        assert!(warned(&inbound).is_empty(), "{proxy}");
    }
    let forward = warned(r#"{"type":"direct","tag":"in","listen_port":1080}"#);
    assert!(
        forward.len() == 1 && forward[0].contains("no such inbound"),
        "{forward:?}"
    );
}

#[test]
fn sniff_rules_are_validated_like_other_rules() {
    for (field, code) in [
        (r#""rule_set":"missing""#, "unknown-rule-set"),
        (r#""clash_mode":"missing""#, "unknown-clash-mode"),
    ] {
        let config = Config::from_json_str(&format!(
            r#"{{"experimental":{{"clash_api":{{"mode_list":["Work"]}}}},"route":{{"rules":[{{"port":1,"outbound":"direct"}},{{"action":"sniff",{field}}}],"final":"direct"}}}}"#
        ))
        .expect("references are checked by validation");
        let error = config.validate_detailed().unwrap_err();
        assert_eq!(error.diagnostic.code, code);
        let setting = error.diagnostic.setting.to_string();
        assert!(setting.contains("rules[2]"), "{setting}");
    }
}

#[test]
fn a_resolve_rule_must_name_a_declared_dns_server() {
    let check = |server: &str| {
        Config::from_json_str(&format!(
            r#"{{"dns":{{"servers":[{{"tag":"local","type":"udp","server":"192.0.2.1"}}]}},"route":{{"rules":[{{"port":1,"outbound":"direct"}},{{"action":"resolve","server":"{server}"}}],"final":"direct"}}}}"#
        ))
        .expect("references are checked by validation")
        .validate_detailed()
    };
    check("local").unwrap();
    let error = check("missing").unwrap_err();
    assert_eq!(error.diagnostic.code, "unknown-resolve-server");
    let setting = error.diagnostic.setting.to_string();
    assert_eq!(setting, "route.rules[2].server");
}

#[test]
fn malformed_transport_host_names_the_entry() {
    let mut diagnostics = Vec::new();
    let result = Config::from_json_str_with_detailed_diagnostics(
        r#"{"outbounds":[{
            "tag":"vless-host","type":"vless","server":"127.0.0.1","server_port":80,
            "uuid":"00000000-0000-4000-8000-000000000001",
            "transport":{"type":"http","host":["a.example.com",42]}
        }],"route":{"final":"direct"}}"#,
        &mut diagnostics,
    );
    assert!(result.is_err(), "malformed host entry must fail load");
    let diagnostic = diagnostics
        .iter()
        .find(|d| d.message.contains("transport host array entries"))
        .expect("named transport host diagnostic");
    // Setting paths use one-based ordinals: first outbound, second host.
    assert_eq!(
        diagnostic.setting.to_string(),
        "outbounds[1].transport.host[2]"
    );
    assert!(diagnostic.terminal);
}

#[test]
fn sing_box_options_without_effect_load_with_a_warning() {
    for (body, code, setting) in [
        (
            r#"{"experimental":{"cache_file":{"store_fakeip":true}}}"#,
            "legacy-cache-file",
            "experimental.cache_file.store_fakeip",
        ),
        (
            r#"{"experimental":{"cache_file":{"path":"cache.db"}}}"#,
            "legacy-cache-file",
            "experimental.cache_file.path",
        ),
        (
            r#"{"inbounds":[{"type":"tun","address":["172.19.0.1/30"],"endpoint_independent_nat":true}]}"#,
            "ignored-tun-inbound-field",
            "inbounds[1].endpoint_independent_nat",
        ),
        (
            r#"{"dns":{"optimistic":{"enabled":true,"timeout":"1d"}}}"#,
            "ignored-dns-field",
            "dns.optimistic.timeout",
        ),
    ] {
        let mut diagnostics = Vec::new();
        Config::from_json_str_with_detailed_diagnostics(body, &mut diagnostics)
            .unwrap_or_else(|error| panic!("{body}: {error:?}"));
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == code && d.setting.to_string() == setting && !d.terminal),
            "{body}: {diagnostics:?}"
        );
    }
}

#[test]
fn dns_optimistic_object_matches_the_boolean_form() {
    let load = |value: &str| {
        let mut diagnostics = Vec::new();
        Config::from_json_str_with_detailed_diagnostics(
            &format!(r#"{{"dns":{{"optimistic":{value}}}}}"#),
            &mut diagnostics,
        )
        .map(|config| (config.dns, diagnostics))
    };
    for (object, boolean) in [
        (r#"{"enabled":true}"#, "true"),
        (r#"{"enabled":false}"#, "false"),
        ("{}", "false"),
    ] {
        let (dns, diagnostics) = load(object).unwrap();
        assert_eq!(dns, load(boolean).unwrap().0, "{object}");
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }
    assert!(load(r#"{"enable":true}"#).is_err());
}

#[test]
fn a_tailscale_dns_server_loads_as_sing_box_writes_it() {
    let load = |options: &str| {
        let mut diagnostics = Vec::new();
        let config = Config::from_json_str_with_detailed_diagnostics(
            &format!(
                r#"{{"endpoints":[{{"type":"tailscale","tag":"ts"}}],
                "dns":{{"servers":[{{"type":"tailscale","tag":"d",{options}}}],"final":"d"}}}}"#
            ),
            &mut diagnostics,
        )?;
        config.validate_detailed()?;
        let settings: Vec<_> = diagnostics.iter().map(|d| d.setting.to_string()).collect();
        Ok::<_, honk_config::error::DetailedConfigError>((config.dns, settings))
    };
    let (own, _) = load(r#""server":"ts""#).unwrap();
    let (dns, settings) =
        load(r#""endpoint":"ts","accept_search_domain":true,"accept_default_resolvers":false"#)
            .unwrap();
    assert_eq!(dns, own);
    assert!(settings.is_empty(), "{settings:?}");
    let (dns, settings) =
        load(r#""endpoint":"ts","accept_search_domain":false,"accept_default_resolvers":true"#)
            .unwrap();
    assert_eq!(dns, own);
    assert_eq!(
        settings,
        [
            "dns.servers[1].accept_search_domain",
            "dns.servers[1].accept_default_resolvers"
        ]
    );
    for bad in [
        r#""endpoint":"other""#,
        r#""endpoint":"ts","server":"ts""#,
        r#""endpoint":"ts","accept_search_domain":"yes""#,
    ] {
        assert!(load(bad).is_err(), "{bad}");
    }
}

fn warned_settings(json: &str) -> Result<(Config, Vec<String>), String> {
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(json, &mut diagnostics)
        .map_err(|error| error.to_string())?;
    config.validate().map_err(|error| error.to_string())?;
    let settings = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.setting.to_string())
        .collect();
    Ok((config, settings))
}

#[test]
fn an_api_service_loads_as_sing_box_writes_it() {
    let load = |options: &str| {
        let (config, warnings) = warned_settings(&format!(
            r#"{{"http_clients":[{{"tag":"via","detour":"group"}}],
            "outbounds":[{{"type":"direct","tag":"node"}},{{"type":"selector","tag":"group","outbounds":["node"]}}],
            "services":[{{"type":"api","listen_port":9080{options}}}]}}"#
        ))?;
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(!config.experimental.native_api.enabled);
        let written = config.to_json_string().map_err(|error| error.to_string())?;
        let again = Config::from_json_str(&written).map_err(|error| error.to_string())?;
        assert_eq!(again.services, config.services);
        let api = config.api_services().next().unwrap().clone();
        Ok::<_, String>(api)
    };
    let api = load("").unwrap();
    assert_eq!((&*api.listen, &*api.tag), ("127.0.0.1:9080", "api"));
    assert_eq!(api.dashboard, None);
    let api = load(
        r#","access_control_allow_origin":"https://panel.example","access_control_allow_private_network":true"#,
    )
    .unwrap();
    assert_eq!(api.access_control_allow_origin, ["https://panel.example"]);
    assert!(api.access_control_allow_private_network);

    let dashboard = |value: &str| {
        let api = load(&format!(r#","dashboard":{value}"#));
        api.map(|api| api.dashboard.unwrap())
    };
    assert!(dashboard("true").unwrap().enabled);
    assert!(!dashboard("false").unwrap().enabled);
    let folder = dashboard(r#""/srv/ui""#).unwrap();
    assert_eq!((folder.enabled, &*folder.path), (true, "/srv/ui"));
    let full = dashboard(
        r#"{"enabled":true,"path":"ui","download_url":"https://192.0.2.1/ui.zip","http_client":"via","update_interval":"12h"}"#,
    )
    .unwrap();
    assert_eq!(full.update_interval, 43_200);
    assert_eq!(
        full.http_client,
        Some(honk_config::subscription::HttpClientRef::Inline {
            detour: "group".to_owned()
        })
    );

    for bad in [
        r#","listen":"0.0.0.0""#,
        r#","listen":"0.0.0.0","secret":"short""#,
        r#","tls":{"enabled":true}"#,
        r#","dashboard":{"enable":true}"#,
        r#","dashboard":{"enabled":"true"}"#,
        r#","dashboard":1"#,
        r#","dashboard":{"enabled":true,"download_url":"ftp://192.0.2.1/ui.zip"}"#,
        r#","dashboard":{"enabled":true,"http_client":"unknown"}"#,
        r#","dashboard":{"enabled":true,"http_client":{"detour":"unknown"}}"#,
    ] {
        assert!(load(bad).is_err(), "{bad}");
    }
    assert!(load(r#","listen":"0.0.0.0","secret":"0123456789abcdef""#).is_ok());
}

#[test]
fn a_bridge_outbound_is_named_where_direct_can_be() {
    let load = |options: &str| {
        warned_settings(&format!(
            r#"{{"outbounds":[
                {{"type":"bridge","tag":"lan","bridge_name":"br0","iproute2_table_index":2,"iproute2_rule_index":0{options}}},
                {{"type":"bridge","tag":"lan2"}},
                {{"type":"selector","tag":"pick","outbounds":["lan","lan2"]}},
                {{"type":"selector","tag":"all","filter":".*"}}],
            "http_clients":[{{"tag":"via","detour":"lan"}}],
            "dns":{{"servers":[{{"tag":"d","type":"udp","server":"192.0.2.1","detour":"lan"}}]}},
            "providers":[{{"type":"remote","tag":"P","url":"https://sub.invalid/","download_detour":"lan"}}],
            "route":{{"rules":[{{"port":"22","outbound":"lan"}}]}}}}"#
        ))
    };
    let dns_detour = |config: &Config| config.dns.servers[0].to_upstream().unwrap().outbound;
    let (plain, warnings) = load("").unwrap();
    if cfg!(any(target_os = "linux", target_os = "android")) {
        // Only the missing `route.final` is reported, not the bridges.
        assert_eq!(warnings, ["route.final"]);
    }
    assert_eq!(dns_detour(&plain).as_deref(), Some("direct"));
    let (config, _) = load(r#","interface":"Ethernet 2""#).unwrap();
    assert_eq!(dns_detour(&config).as_deref(), Some("lan"));
    assert_eq!(config.routing.rules[0].outbound.as_str(), "lan");
    assert_eq!(config.routing.default_outbound, "lan");
    let members = |name: &str| {
        let mut groups = config.groups_vec();
        honk_config::resolve_group_filters(&mut groups, &config.nodes_vec(), &[]);
        let group = groups.iter().find(|group| group.name == name).unwrap();
        group.nodes.len()
    };
    assert_eq!((members("pick"), members("all")), (2, 0));

    let written = Config::from_json_str(&config.to_json_string().unwrap()).unwrap();
    let interfaces = |config: &Config| -> Vec<_> {
        let bridges = config
            .nodes()
            .filter(|node| node.protocol() == honk_config::types::NodeProtocol::Bridge);
        bridges
            .map(|node| {
                let interface = node.dialer.bind_interface.clone();
                (node.id, interface, node.outbound.clone())
            })
            .collect()
    };
    let bridges = interfaces(&config);
    assert_eq!(bridges[0].1.as_deref(), Some("Ethernet 2"));
    assert_eq!(bridges[1].1, None);
    let kept = honk_config::node::BridgeConfig {
        bridge_name: Some("br0".into()),
        iproute2_table_index: Some(2),
        iproute2_rule_index: None,
    };
    assert_eq!(
        bridges[0].2,
        honk_config::node::OutboundConfig::Bridge(kept)
    );
    assert_eq!(interfaces(&written), bridges);

    for bad in [
        r#","server":"192.0.2.1""#,
        r#","detour":"lan2""#,
        r#","mtu":1500"#,
    ] {
        assert!(load(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_bridge_outbound_refuses_what_the_kernel_would() {
    for (option, good) in [
        (r#""bridge_name":"honk-br.0""#, true),
        (r#""bridge_name":"a-name-too-long-""#, false),
        (r#""bridge_name":"a/b""#, false),
        (r#""iproute2_table_index":2300"#, true),
        (r#""iproute2_table_index":254"#, false),
        (r#""iproute2_rule_index":32765"#, true),
        (r#""iproute2_rule_index":32766"#, false),
    ] {
        let config = format!(r#"{{"outbounds":[{{"type":"bridge","tag":"lan",{option}}}]}}"#);
        assert_eq!(warned_settings(&config).is_ok(), good, "{option}");
    }
}
