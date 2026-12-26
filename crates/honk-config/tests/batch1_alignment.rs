use honk_config::Config;
use honk_config::types::{parse_duration_ms, parse_duration_secs};

#[test]
fn route_final_omitted_defaults_to_first_outbound_with_warning() {
    let mut diagnostics = Vec::new();
    let cfg = Config::check_sing_box_strict_with_diagnostics(
        r#"{
            "outbounds": [
                { "type": "selector", "tag": "proxy", "outbounds": ["node-a"] },
                { "type": "socks", "tag": "node-a", "server": "127.0.0.1", "server_port": 1080 },
                { "type": "direct", "tag": "direct" }
            ],
            "route": {}
        }"#,
        &mut diagnostics,
    )
    .expect("valid config with omitted route.final");
    assert_eq!(cfg.routing.default_outbound, "proxy");
    assert!(
        diagnostics.iter().any(|d| d.code == "implicit-route-final"),
        "omitted route.final with non-direct first outbound must emit implicit-route-final warning"
    );
}

#[test]
fn services_accept_hyphenated_names_and_reject_removed_or_unknown() {
    let ok = Config::from_json_str(
        r#"{
            "services": [
                { "type": "oom-killer", "tag": "oom" },
                { "type": "ssm-api", "tag": "ssm", "listen": "127.0.0.1:9100" }
            ]
        }"#,
    );
    assert!(
        ok.is_ok(),
        "hyphenated ssm-api and oom-killer must be accepted: {ok:?}"
    );

    let removed = Config::from_json_str(r#"{"services":[{"type":"ccm","tag":"c"}]}"#);
    assert!(
        removed.is_err(),
        "removed service type ccm must be rejected"
    );

    let unknown = Config::from_json_str(r#"{"services":[{"type":"bogus-svc","tag":"x"}]}"#);
    assert!(unknown.is_err(), "unknown service type must be rejected");
}

#[test]
fn compound_durations_match_go_sing_box_syntax() {
    assert_eq!(parse_duration_secs("1m30s"), Some(90));
    assert_eq!(parse_duration_secs("1.5s"), Some(2));
    assert_eq!(parse_duration_secs("1d"), Some(86_400));
    assert_eq!(parse_duration_secs("100us"), Some(1));
    assert_eq!(parse_duration_ms("1.5s"), Some(1500));
    assert_eq!(parse_duration_ms("100us"), Some(1));
    assert_eq!(parse_duration_secs("-5s"), None);
    assert_eq!(parse_duration_secs("abc"), None);
}

#[test]
fn invalid_log_level_is_rejected() {
    assert!(Config::from_json_str(r#"{"log":{"level":"verbose"}}"#).is_err());
}

#[test]
fn dns_duplicate_tags_unknown_rcode_and_predefined_without_rcode_are_checked() {
    assert!(
        Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [
                        { "type": "udp", "tag": "dup", "server": "1.1.1.1" },
                        { "type": "udp", "tag": "dup", "server": "8.8.8.8" }
                    ]
                }
            }"#
        )
        .and_then(|c| c.validate().map(|_| c))
        .is_err(),
        "duplicate DNS server tags must be rejected"
    );
    assert!(
        Config::from_json_str(
            r#"{
                "dns": {
                    "servers": [{ "type": "rcode", "tag": "r", "code": "BADVERS" }]
                }
            }"#
        )
        .and_then(|c| c.validate().map(|_| c))
        .is_err(),
        "an rcode DNS server needs a code honk can answer"
    );
    assert!(
        Config::from_json_str(
            r#"{
                "dns": {
                    "rules": [{
                        "domain": "ads.test", "action": "predefined",
                        "answer": ["ads.test. IN A 192.0.2.1"]
                    }]
                }
            }"#
        )
        .is_err(),
        "records of a 'predefined' action must not be silently dropped"
    );
}

#[test]
fn outbound_hy2_obfs_missing_type_vmess_udp_and_mandatory_tls_disabled() {
    assert!(
        Config::from_json_str(
            r#"{
                "outbounds": [{
                    "type": "hysteria2",
                    "tag": "hy2",
                    "server": "example.com",
                    "server_port": 443,
                    "password": "pw",
                    "obfs": { "password": "secret" }
                }]
            }"#
        )
        .is_err(),
        "hy2 obfs without type must fail closed"
    );

    assert!(
        Config::from_json_str(
            r#"{
                "outbounds": [{
                    "type": "anytls",
                    "tag": "a1",
                    "server": "example.com",
                    "server_port": 443,
                    "password": "pw",
                    "tls": { "enabled": false }
                }]
            }"#
        )
        .is_err(),
        "mandatory-TLS protocol with tls.enabled=false must fail closed"
    );
}

#[test]
fn empty_group_and_dangling_member_fail_closed() {
    assert!(
        Config::from_json_str(
            r#"{
                "outbounds": [
                    { "type": "selector", "tag": "empty-g", "outbounds": [] },
                    { "type": "socks", "tag": "n1", "server": "127.0.0.1", "server_port": 1080 }
                ],
                "route": { "final": "direct" }
            }"#
        )
        .is_err(),
        "empty group with explicit outbounds: [] must be rejected instead of expanding to all nodes"
    );

    assert!(
        Config::from_json_str(
            r#"{
                "outbounds": [
                    { "type": "selector", "tag": "bad-g", "outbounds": ["does-not-exist"] }
                ],
                "route": { "final": "direct" }
            }"#
        )
        .unwrap()
        .assemble(honk_config::resolve_group_filters)
        .is_err(),
        "group referencing non-existent outbound must be rejected"
    );

    let assembled = Config::from_json_str(
        r#"{
            "outbounds": [
                { "type": "selector", "tag": "omitted-outbounds" },
                { "type": "fallback", "tag": "quarantine", "final": "block" },
                { "type": "socks", "tag": "n1", "server": "127.0.0.1", "server_port": 1080 }
            ],
            "route": { "final": "direct" }
        }"#,
    )
    .unwrap()
    .assemble(honk_config::resolve_group_filters)
    .unwrap();
    for tag in ["omitted-outbounds", "quarantine"] {
        let group = assembled.groups().find(|g| g.name == tag).unwrap();
        assert!(
            group.nodes.is_empty(),
            "empty explicit group '{tag}' must resolve to zero members, never all-nodes"
        );
    }
}

#[test]
fn group_without_members_warns_unless_final_covers_it() {
    let mut diagnostics = Vec::new();
    Config::from_json_str_with_detailed_diagnostics(
        r#"{"outbounds": [
            { "type": "selector", "tag": "misspelled", "filters": [".*"] },
            { "type": "selector", "tag": "all", "filter": ".*" },
            { "type": "fallback", "tag": "quarantine", "final": "block" }
        ]}"#,
        &mut diagnostics,
    )
    .unwrap();
    let warned: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == "group-without-members")
        .map(|d| d.setting.to_string())
        .collect();
    assert_eq!(warned, ["outbounds[1]"]);
}

#[test]
fn certificate_section_is_read_and_checked() {
    let config = |text: &str| Config::from_json_str(text).map(|config| config.certificate);
    assert_eq!(config("{}").unwrap(), None);
    assert_eq!(config(r#"{"certificate":{}}"#).unwrap(), None);
    assert_eq!(
        config(r#"{"certificate":{"certificate_path":"ca.pem"}}"#).unwrap(),
        Some(honk_config::config::CertificateConfig {
            certificate_path: vec!["ca.pem".into()],
            ..Default::default()
        })
    );
    for refused in [r#"{"store":"chrome"}"#, r#"{"stores":"none"}"#, "[]"] {
        let text = format!(r#"{{"certificate":{refused}}}"#);
        assert!(config(&text).is_err(), "{refused}");
    }
}

#[test]
fn an_enabled_ntp_section_is_read_and_checked() {
    let ntp = |section: &str| {
        Config::from_json_str(&format!(r#"{{"ntp":{section}}}"#)).map(|config| config.ntp)
    };
    assert_eq!(
        ntp(r#"{"enabled":false,"server":"x","detour":"gone"}"#).unwrap(),
        None
    );
    let defaults = ntp(r#"{"enabled":true}"#).unwrap().unwrap();
    assert_eq!(defaults.target(), ("time.apple.com", 123));
    assert_eq!(
        (defaults.interval_secs(), defaults.detour()),
        (1800, "direct")
    );
    let loaded = Config::from_json_str(r#"{"ntp":{"enabled":true}}"#).unwrap();
    loaded.validate().unwrap();
    let own = ntp(
        r#"{"enabled":true,"server":"192.0.2.1","server_port":1123,"interval":"5m","write_to_system":true}"#,
    )
    .unwrap()
    .unwrap();
    assert_eq!(own.target(), ("192.0.2.1", 1123));
    assert!(own.interval_secs() == 300 && own.write_to_system);
    let renamed = Config::from_json_str(
        r#"{"outbounds":[{"type":"direct","tag":"out"}],"ntp":{"enabled":true,"detour":"out"}}"#,
    );
    assert_eq!(renamed.unwrap().ntp.unwrap().detour(), "direct");
    for refused in [
        r#"{"enabled":true,"detour":"gone"}"#,
        r#"{"enabled":true,"domain_resolver":"gone"}"#,
        r#"{"enabled":true,"servers":"x"}"#,
        r#"{"enabled":true,"interval":"soon"}"#,
    ] {
        let loaded = Config::from_json_str(&format!(r#"{{"ntp":{refused}}}"#));
        assert!(
            loaded.is_err() || loaded.is_ok_and(|config| config.validate().is_err()),
            "{refused}"
        );
    }
}

#[test]
fn network_namespaces_are_named_by_outbounds_and_inbounds() {
    let input = |namespaces: serde_json::Value, netns: &str| {
        serde_json::json!({
            "network_namespaces": namespaces,
            "inbounds": [{ "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": 1080, "netns": netns }],
            "outbounds": [{ "type": "socks", "tag": "out", "server": "192.0.2.1", "server_port": 1080, "netns": netns }],
            "route": { "final": "out" }
        })
        .to_string()
    };
    let both = serde_json::json!([
        { "tag": "lab", "path": "lab" },
        { "type": "unshare", "tag": "own", "pid_file": "own.pid" }
    ]);
    let mut diagnostics = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(
        &input(both.clone(), "lab"),
        &mut diagnostics,
    )
    .unwrap();
    assert!(
        diagnostics
            .iter()
            .all(|d| d.code != "ignored-config-section"),
        "{diagnostics:?}"
    );
    assert_eq!(config.network_namespaces.len(), 2);
    assert_eq!(config.inbounds[0].netns(), Some("lab"));
    let node = config.nodes().find(|node| node.name == "out").unwrap();
    assert_eq!(node.dialer.netns.as_deref(), Some("lab"));

    let written = serde_json::to_string(&config).unwrap();
    let again = Config::from_json_str(&written).unwrap();
    assert_eq!(again.network_namespaces, config.network_namespaces);
    assert_eq!(again.inbounds, config.inbounds);
    let same = again.nodes().find(|node| node.name == "out").unwrap();
    assert_eq!(same.dialer.netns, node.dialer.netns);

    // A node elsewhere is another node; an empty value sets nothing.
    let id = |netns| {
        let config = Config::from_json_str(&input(both.clone(), netns)).unwrap();
        config
            .nodes()
            .find(|node| node.name == "out")
            .unwrap()
            .derive_id()
    };
    assert_ne!(id("lab"), id("own"));
    assert_ne!(id("lab"), id(""));

    for bad in [
        serde_json::json!([{ "tag": "lab" }]),
        serde_json::json!([{ "path": "lab" }]),
        serde_json::json!([{ "tag": "", "path": "lab" }]),
        serde_json::json!([{ "tag": "lab", "path": "a" }, { "tag": "lab", "path": "b" }]),
        serde_json::json!([{ "tag": "lab", "path": "a", "pid_file": "p" }]),
        serde_json::json!([{ "type": "unshare", "tag": "lab", "path": "a" }]),
        serde_json::json!([{ "type": "other", "tag": "lab" }]),
    ] {
        assert!(
            Config::from_json_str(&input(bad.clone(), "")).is_err(),
            "{bad}"
        );
    }
}
