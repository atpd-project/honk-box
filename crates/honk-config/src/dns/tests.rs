use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use super::*;
use crate::types::DnsProtocol;

fn assert_bind_endpoint(value: &str, tcp: bool, udp: bool, host: &str, port: u16) {
    let endpoint = DnsBindEndpoint::parse(value).unwrap();
    assert_eq!(endpoint.tcp_enabled(), tcp, "tcp flag for {value}");
    assert_eq!(endpoint.udp_enabled(), udp, "udp flag for {value}");
    assert_eq!(endpoint.host(), host, "host for {value}");
    assert_eq!(endpoint.port(), port, "port for {value}");
}

#[test]
fn dns_bind_supported_forms_select_exact_transports() {
    assert_bind_endpoint("127.0.0.1:53", false, true, "127.0.0.1", 53);
    assert_bind_endpoint("[2001:db8::1]:0", false, true, "2001:db8::1", 0);
    assert_bind_endpoint("uDp://DNS.Example:0053", false, true, "dns.example", 53);
    assert_bind_endpoint("TCP://127.0.0.1:853", true, false, "127.0.0.1", 853);
    assert_bind_endpoint(
        "TcP+UdP://[2001:0DB8:0:0::1]:53",
        true,
        true,
        "2001:db8::1",
        53,
    );
    assert_bind_endpoint("udp://:0", false, true, "", 0);
}

#[test]
fn dns_bind_bare_numeric_is_udp_and_semantically_canonical() {
    let bare_v4 = DnsBindEndpoint::parse("127.0.0.1:53").unwrap();
    let udp_v4 = DnsBindEndpoint::parse("UDP://127.0.0.1:0053").unwrap();
    assert_eq!(bare_v4, udp_v4);
    assert!(bare_v4.udp_enabled());
    assert!(!bare_v4.tcp_enabled());

    let bare_v6 = DnsBindEndpoint::parse("[2001:db8::1]:53").unwrap();
    let udp_v6 = DnsBindEndpoint::parse("udp://[2001:0db8:0:0::1]:53").unwrap();
    assert_eq!(bare_v6, udp_v6);
}

#[test]
fn dns_bind_rejects_undocumented_or_malformed_forms() {
    for value in [
        "",
        "localhost:53",
        "udp://localhost",
        "udp://user@localhost:53",
        "udp://localhost:53/path",
        "udp://localhost:53?option=true",
        "udp://localhost:53#fragment",
        "tls://localhost:853",
        "udp+tcp://localhost:53",
        "tcp+udp+tcp://localhost:53",
        "udp://tcp://localhost:53",
        "udp://[::1:53",
        "udp://::1:53",
        "udp://[::1]53",
        "udp://[::1]:",
        "udp://localhost:http",
        "udp://localhost:+53",
        "udp://localhost:65536",
        "udp://[fe80::1%25lo]:53",
        " udp://localhost:53",
    ] {
        let error = DnsBindEndpoint::parse(value).unwrap_err();
        assert!(
            error.to_string().contains("dns.bind"),
            "error must identify dns.bind for {value:?}: {error}"
        );
    }
}

#[test]
fn dns_bind_is_serde_defaulted_and_empty_disables_it() {
    let default = DnsConfig::default();
    assert!(default.bind.is_empty());
    assert_eq!(default.bind_endpoint().unwrap(), None);

    let missing: DnsConfig = serde_json::from_str("{}").unwrap();
    assert!(missing.bind.is_empty());
    assert_eq!(missing.bind_endpoint().unwrap(), None);

    let configured: DnsConfig =
        serde_json::from_str(r#"{"bind":"tcp+udp://localhost:53"}"#).unwrap();
    let endpoint = configured.bind_endpoint().unwrap().unwrap();
    assert!(endpoint.tcp_enabled());
    assert!(endpoint.udp_enabled());
    assert_eq!(endpoint.host(), "localhost");
    assert_eq!(endpoint.port(), 53);
}

#[test]
fn dns_client_subnet_parses_fixed_and_auto_modes() {
    let mut config = DnsConfig::default();
    assert_eq!(config.client_subnet_mode().unwrap(), None);

    config.client_subnet = "203.0.113.9".into();
    assert_eq!(
        config.client_subnet_mode().unwrap(),
        Some(DnsClientSubnet::Preset("203.0.113.9/32".parse().unwrap()))
    );
    config.client_subnet = "198.51.100.9/24".into();
    assert_eq!(
        config.client_subnet_mode().unwrap(),
        Some(DnsClientSubnet::Preset("198.51.100.0/24".parse().unwrap()))
    );
    config.client_subnet = "2001:db8::1".into();
    assert_eq!(
        config.client_subnet_mode().unwrap(),
        Some(DnsClientSubnet::Preset("2001:db8::1/128".parse().unwrap()))
    );
    config.client_subnet = "2001:db8:1234::9/48".into();
    assert_eq!(
        config.client_subnet_mode().unwrap(),
        Some(DnsClientSubnet::Preset(
            "2001:db8:1234::/48".parse().unwrap()
        ))
    );
    config.client_subnet = "auto".into();
    assert_eq!(
        config.client_subnet_mode().unwrap(),
        Some(DnsClientSubnet::Auto {
            target: DEFAULT_CLIENT_SUBNET_PROBE_TARGET
        })
    );
    config.client_subnet = "auto(9.9.9.9)".into();
    assert_eq!(
        config.client_subnet_mode().unwrap(),
        Some(DnsClientSubnet::Auto {
            target: Ipv4Addr::new(9, 9, 9, 9)
        })
    );
}

#[test]
fn dns_client_subnet_rejects_ambiguous_values() {
    let mut config = DnsConfig::default();
    for value in [
        "auto()",
        "auto(dns.google)",
        "2001:db8::1/129",
        "192.0.2.1/33",
    ] {
        config.client_subnet = value.into();
        assert!(config.client_subnet_mode().is_err(), "accepted {value}");
    }
}

#[test]
fn resolved_client_subnet_is_runtime_only() {
    let config = DnsConfig {
        client_subnet: "auto".into(),
        resolved_client_subnet: Some("198.51.100.0/24".parse().unwrap()),
        ..Default::default()
    };

    let serialized = serde_json::to_value(&config).unwrap();
    assert!(serialized.get("resolved_client_subnet").is_none());
    let restored: DnsConfig = serde_json::from_value(serialized).unwrap();
    assert_eq!(restored.resolved_client_subnet, None);
    assert_eq!(restored.client_subnet, "auto");
}

#[test]
fn hosts_sources_are_serde_defaulted_and_accept_legacy_true() {
    assert!(DnsConfig::default().hosts.is_empty());

    let enabled = serde_json::from_str::<DnsConfig>(r#"{"use_host":true}"#).unwrap();
    assert_eq!(enabled.hosts, [SYSTEM_HOSTS_PATH]);

    let sources =
        serde_json::from_str::<DnsConfig>(r#"{"use_host":["/etc/hosts","rules.txt","rules.txt"]}"#)
            .unwrap();
    assert_eq!(sources.hosts, ["/etc/hosts", "rules.txt"]);
}

/// Regression: a `[dns]` section without `cache` must still get the
/// documented defaults (max_size=10000, answer lifetimes, no stale answers). The derived `Default` used to
/// produce max_size=0 which broke cache construction at runtime.
#[test]
fn missing_cache_section_uses_nonzero_defaults() {
    let cfg: DnsConfig = serde_json::from_str(
        r#"{"upstream":[{"name":"a","address":"223.5.5.5:53","protocol":"udp"}]}"#,
    )
    .unwrap();
    assert_eq!(cfg.cache.max_size, 10000);
    assert_eq!(cfg.cache.ttl, 0);
    assert_eq!(cfg.cache.stale_reply_ttl, 0);
    assert!(cfg.cache.enabled);
}

#[test]
fn test_default_dns_config_works() {
    let cfg = DnsConfig::default();
    assert_eq!(cfg.upstreams().len(), 1);
    assert_eq!(cfg.upstreams()[0].name, "default");
    #[cfg(not(target_os = "android"))]
    assert_eq!(cfg.upstreams()[0].protocol, DnsProtocol::Local);
    let rules_only: DnsConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(rules_only.servers, cfg.servers);
    assert!(cfg.routing.request.rules.is_empty());
    assert!(cfg.routing.response.rules.is_empty());
    assert!(matches!(cfg.strategy, DnsStrategy::Both));
}

#[test]
fn missing_strategy_uses_both_for_serde_configs() {
    let cfg: DnsConfig = serde_json::from_str(
        r#"{"upstream":[{"name":"a","address":"223.5.5.5:53","protocol":"udp"}]}"#,
    )
    .unwrap();
    assert!(matches!(cfg.strategy, DnsStrategy::Both));
}

#[test]
fn test_parse_qtype_token() {
    assert_eq!(parse_qtype_token("A"), Some(1));
    assert_eq!(parse_qtype_token("aaaa"), Some(28));
    assert_eq!(parse_qtype_token("HTTPS"), Some(65));
    assert_eq!(parse_qtype_token("svcb"), Some(64));
    assert_eq!(parse_qtype_token("65"), Some(65));
    assert_eq!(parse_qtype_token("999"), Some(999));
    assert_eq!(parse_qtype_token("unknown"), None);
}

#[test]
fn test_dns_request_action_parse() {
    assert_eq!(DnsRequestAction::parse("reject"), DnsRequestAction::Reject);
    assert_eq!(DnsRequestAction::parse("asis"), DnsRequestAction::AsIs);
    assert_eq!(
        DnsRequestAction::parse("alidns"),
        DnsRequestAction::Upstream("alidns".to_string())
    );
}

#[test]
fn test_dns_response_action_parse() {
    assert_eq!(
        DnsResponseAction::parse("accept"),
        DnsResponseAction::Accept
    );
    assert_eq!(
        DnsResponseAction::parse("reject"),
        DnsResponseAction::Reject
    );
    assert_eq!(
        DnsResponseAction::parse("alidns"),
        DnsResponseAction::Upstream("alidns".to_string())
    );
}

#[test]
fn zero_cache_size_remains_accepted_for_runtime_clamping() {
    let cfg: DnsConfig =
        serde_json::from_str(r#"{"cache":{"enabled":true,"ttl":0,"max_size":0}}"#).unwrap();
    assert_eq!(cfg.cache.max_size, 0);
    assert_eq!(cfg.cache.ttl, 0);
}

#[test]
fn test_fixed_domain_ttl_serde() {
    let json = r#"{"upstream":[{"name":"a","address":"223.5.5.5:53","protocol":"udp"}],"fixed_domain_ttl":{"a.test":0,"b.test":300}}"#;
    let cfg: DnsConfig = serde_json::from_str(json).unwrap();
    assert_eq!(cfg.fixed_domain_ttl.get("a.test"), Some(&0u32));
    assert_eq!(cfg.fixed_domain_ttl.get("b.test"), Some(&300u32));
}

#[test]
fn dns_server_typed_and_reject_unknown_fields() {
    let typed: DnsConfig = serde_json::from_str(
        r#"{"servers":[{"tag":"cf","type":"https","server":"1.1.1.1","detour":"direct"},{"tag":"loc","type":"local"},{"tag":"rc","type":"rcode","code":"NOERROR"}]}"#,
    )
    .unwrap();
    let typed_upstreams = typed.upstreams();
    assert_eq!(typed_upstreams.len(), 3);
    assert_eq!(typed_upstreams[0].protocol, DnsProtocol::Https);
    assert_eq!(typed_upstreams[1].protocol, DnsProtocol::Local);
    assert_eq!(typed_upstreams[2].protocol, DnsProtocol::Rcode);

    let cfg = crate::Config::from_json_str(
        r#"{"dns":{"servers":[
            {"tag":"sys","type":"local"},
            {"tag":"sd","type":"resolved","service":"systemd-resolved"},
            {"tag":"lan","type":"dhcp","interface":"eth0"},
            {"tag":"bonjour","type":"mdns"},
            {"tag":"grp","type":"group","servers":["sys","lan"],"strategy":"parallel"}
        ]}}"#,
    )
    .unwrap();
    let cfg_upstreams = cfg.dns.upstreams();
    assert_eq!(cfg_upstreams.len(), 5);
    assert_eq!(cfg_upstreams[0].protocol, DnsProtocol::Local);
    assert_eq!(cfg_upstreams[1].protocol, DnsProtocol::Resolved);
    assert_eq!(cfg_upstreams[2].protocol, DnsProtocol::Dhcp);
    assert_eq!(cfg_upstreams[2].address, "eth0");
    assert_eq!(cfg_upstreams[3].protocol, DnsProtocol::Mdns);
    assert_eq!(cfg_upstreams[4].protocol, DnsProtocol::Group);
    assert_eq!(
        cfg_upstreams[4].group_spec(),
        ("parallel", vec!["sys", "lan"])
    );
    assert_eq!(typed_upstreams[0].outbound.as_deref(), Some("direct"));

    for bad in [
        r#"{"servers":[{"tag":"cf","address":"https://1.1.1.1/dns-query","detour":"direct"}]}"#,
        r#"{"servers":[{"tag":"u","type":"udp","server":"1.1.1.1","tls":{"server_name":"a"}}]}"#,
        r#"{"servers":[{"tag":"t","type":"tls","server":"1.1.1.1","path":"/dns-query"}]}"#,
        r#"{"servers":[{"tag":"ts","type":"tailscale","server":"ts0","server_port":53}]}"#,
    ] {
        assert!(
            serde_json::from_str::<DnsConfig>(bad).is_err(),
            "expected rejection for {bad}"
        );
    }
}

#[test]
fn hosts_server_roundtrip_and_deserialization() {
    let json = r#"{
        "servers": [
            {
                "tag": "hosts",
                "type": "hosts",
                "path": ["/etc/hosts", "/etc/hosts.local"],
                "predefined": {
                    "single.example": "127.0.0.1",
                    "multi.example": ["127.0.0.1", "::1"],
                    "alias.example": "target.example"
                }
            }
        ]
    }"#;
    let cfg: DnsConfig = serde_json::from_str(json).expect("parse hosts dns config");
    assert!(cfg.has_upstreams());
    let upstream = &cfg.upstreams()[0];
    assert_eq!(upstream.protocol, DnsProtocol::Hosts);
    assert_eq!(DnsServer::from_upstream(upstream), cfg.servers[0]);
    let rt: DnsConfig = serde_json::from_value(serde_json::to_value(&cfg).unwrap()).unwrap();
    assert_eq!(rt, cfg);

    let single_path: DnsServer =
        serde_json::from_str(r#"{"tag":"h","type":"hosts","path":"/etc/hosts"}"#)
            .expect("parse single path");
    assert_eq!(
        single_path,
        DnsServer::Hosts(HostsDnsServer {
            tag: "h".to_owned(),
            path: vec!["/etc/hosts".to_owned()],
            predefined: BTreeMap::new(),
        })
    );

    assert!(
        serde_json::from_str::<DnsServer>(r#"{"tag":"h","type":"hosts","unknown":true}"#).is_err()
    );
}

#[test]
fn dns_group_without_strategy_is_parallel() {
    let config = |strategy: &str| {
        let json = format!(
            r#"{{"dns":{{"servers":[{{"tag":"a","type":"local"}},
                {{"tag":"g","type":"group","servers":["a"]{strategy}}}]}}}}"#
        );
        crate::Config::from_json_str(&json).unwrap().dns
    };
    let implicit = config("").upstreams();
    assert_eq!(implicit[1].group_spec(), ("parallel", vec!["a"]));
    let explicit = config(r#","strategy":"fallback""#).upstreams();
    assert_eq!(explicit[1].group_spec(), ("fallback", vec!["a"]));

    let mut round_trip = DnsConfig::default();
    round_trip.set_upstreams(explicit);
    assert_eq!(
        round_trip.upstreams()[1].group_spec(),
        ("fallback", vec!["a"])
    );
}

#[test]
fn a_server_name_is_looked_up_by_a_server_that_does_not_need_it() {
    let load = |servers: &str| {
        let json = format!(
            r#"{{"dns":{{"servers":[{servers},
                {{"tag":"local","type":"local"}},
                {{"tag":"back","type":"udp","server":"back.example","domain_resolver":"main"}},
                {{"tag":"group","type":"group","servers":["local","back"]}}]}}}}"#
        );
        let mut diagnostics = Vec::new();
        let config =
            crate::Config::from_json_str_with_detailed_diagnostics(&json, &mut diagnostics)
                .unwrap();
        config.validate().map_err(|error| error.to_string())?;
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        Ok::<_, String>(config.dns)
    };
    let main = |resolver: &str| {
        load(&format!(
            r#"{{"tag":"main","type":"https","server":"dns.example","domain_resolver":{resolver}}}"#
        ))
    };
    for resolver in [r#""local""#, r#"{"server":"local","strategy":"ipv4_only"}"#] {
        let dns = main(resolver).unwrap();
        let upstream = &dns.upstreams()[0];
        assert_eq!(upstream.domain_resolver.as_ref().unwrap().server(), "local");
        assert_eq!(DnsServer::from_upstream(upstream), dns.servers[0]);
    }
    assert_eq!(main(r#""""#).unwrap().upstreams()[0].domain_resolver, None);
    for refused in [
        r#""missing""#,
        r#""main""#,
        r#""back""#,
        r#""group""#,
        r#"{"server":"local","strategy":"ipv5"}"#,
        r#"{"server":"local","rewrite_ttl":5}"#,
    ] {
        let error = main(refused).unwrap_err();
        assert!(error.contains("domain_resolver"), "{refused}: {error}");
    }
}

#[test]
fn a_node_name_is_looked_up_by_a_server_that_keeps_its_detour() {
    let config = crate::Config::from_json_str(
        r#"{"dns":{"servers":[
            {"tag":"proxied","type":"udp","server":"192.0.2.1","detour":"proxy"},
            {"tag":"local","type":"local"},
            {"tag":"behind","type":"udp","server":"behind.example","domain_resolver":"proxied"},
            {"tag":"table","type":"hosts"},
            {"tag":"good","type":"udp","server":"good.example","domain_resolver":"local"}]}}"#,
    )
    .unwrap();
    let dns = &config.dns;
    for tag in ["table", "missing"] {
        assert_eq!(dns.node_resolver(tag), None, "{tag}");
    }
    for (tag, name, outbound) in [
        ("proxied", "proxied", "proxy"),
        ("behind", "behind (direct)", "direct"),
        ("good", "good (direct)", "direct"),
    ] {
        let used = dns.node_resolver(tag).unwrap();
        assert_eq!(
            (used.name.as_str(), used.outbound.as_deref()),
            (name, Some(outbound))
        );
    }
}

#[test]
fn small_cache_capacity_is_raised_to_the_sing_box_floor() {
    for (capacity, expected) in [(100, 1024), (4096, 4096)] {
        let config =
            crate::Config::from_json_str(&format!(r#"{{"dns":{{"cache_capacity":{capacity}}}}}"#))
                .unwrap();
        assert_eq!(config.dns.cache.max_size, expected);
    }
}

#[test]
fn dns_optimistic_enables_stale_reply_and_rejects_cache_disable_conflicts() {
    let cfg = crate::Config::from_json_str(
        r#"{"dns":{"optimistic":true,"cache":{"stale_reply_ttl":0},"servers":[{"tag":"u","type":"udp","server":"1.1.1.1"}]}}"#,
    )
    .expect("optimistic dns config should be valid");
    assert!(cfg.dns.optimistic);
    assert_eq!(cfg.dns.cache.stale_reply_ttl, 30);

    assert!(
        crate::Config::from_json_str(
            r#"{"dns":{"optimistic":true,"disable_cache":true,"servers":[{"tag":"u","type":"udp","server":"1.1.1.1"}]}}"#,
        )
        .unwrap()
        .validate()
        .is_err()
    );
    assert!(
        crate::Config::from_json_str(
            r#"{"dns":{"optimistic":true,"disable_expire":true,"servers":[{"tag":"u","type":"udp","server":"1.1.1.1"}]}}"#,
        )
        .unwrap()
        .validate()
        .is_err()
    );
}

#[test]
fn dns_server_tls_insecure_and_alpn_roundtrip_to_upstream() {
    let cfg: DnsConfig = serde_json::from_str(
        r#"{"servers":[{"tag":"dot","type":"tls","server":"1.1.1.1","tls":{"enabled":true,"server_name":"one.one.one.one","insecure":true,"alpn":["dot","h2"]}}]}"#,
    )
    .expect("parse dns server tls options");
    let upstreams = cfg.upstreams();
    assert_eq!(upstreams.len(), 1);
    assert_eq!(
        upstreams[0].tls_server_name.as_deref(),
        Some("one.one.one.one")
    );
    assert!(upstreams[0].tls_insecure);
    assert_eq!(upstreams[0].tls_alpn, vec!["dot", "h2"]);
    let rebuilt = DnsServer::from_upstream(&upstreams[0]);
    assert_eq!(rebuilt.to_upstream(), Some(upstreams[0].clone()));
}

fn request_rule(json: serde_json::Value) -> Result<DnsRequestRule, String> {
    serde_json::from_value(json).map_err(|error| error.to_string())
}

#[test]
fn dns_rule_matchers_and_actions_parse_and_round_trip() {
    use serde_json::json;
    let port = |not, port| DnsCond::Port {
        not,
        ports: vec![port],
    };
    let udp = || DnsCond::Network {
        not: false,
        networks: vec![DnsNetwork::Udp],
    };
    let tcp = || DnsCond::Network {
        not: false,
        networks: vec![DnsNetwork::Tcp],
    };
    let aaaa = || DnsCond::Qtype {
        not: false,
        types: vec![28],
    };
    for (matchers, conditions) in [
        (json!({ "ip_version": 6 }), vec![aaaa()]),
        (json!({ "network": "udp" }), vec![udp()]),
        (json!({ "port": 53, "invert": true }), vec![port(true, 53)]),
        (
            json!({ "preferred_by": "ts", "invert": true }),
            vec![DnsCond::PreferredBy {
                not: true,
                names: vec!["ts".into()],
            }],
        ),
        (
            json!({ "network": ["tcp"], "port": [53], "invert": true }),
            vec![DnsCond::NotAll {
                conditions: vec![tcp(), port(false, 53)],
            }],
        ),
        (
            json!({ "type": "logical", "mode": "and",
                    "rules": [{ "network": "udp" }, { "ip_version": 6 }] }),
            vec![udp(), aaaa()],
        ),
        (
            json!({ "type": "logical", "mode": "or", "invert": true, "rules": [
                { "network": "udp", "port": 53 },
                { "type": "logical", "mode": "or", "rules": [{ "ip_version": 6 }] }
            ] }),
            vec![DnsCond::NotAll {
                conditions: vec![DnsCond::AnyOf {
                    rules: vec![
                        vec![udp(), port(false, 53)],
                        vec![DnsCond::AnyOf {
                            rules: vec![vec![aaaa()]],
                        }],
                    ],
                }],
            }],
        ),
    ] {
        let mut wire = matchers.clone();
        wire["server"] = json!("up");
        let rule = request_rule(wire).unwrap();
        assert_eq!(rule.conditions, conditions, "{matchers}");
        let encoded = serde_json::to_value(&rule).unwrap();
        assert_eq!(request_rule(encoded).unwrap(), rule, "{matchers}");
    }

    let nxdomain: DnsRcode = serde_json::from_value(json!("nxdomain")).unwrap();
    assert_eq!(nxdomain.code(), 3);
    for (wire, action) in [
        (json!({ "action": "reject" }), DnsRequestAction::Reject),
        (
            json!({ "action": "reject", "method": "default" }),
            DnsRequestAction::Reject,
        ),
        (
            json!({ "action": "reject", "method": "drop" }),
            DnsRequestAction::Drop,
        ),
        (
            json!({ "action": "reject", "rcode": "NXDOMAIN" }),
            DnsRequestAction::Answer(nxdomain),
        ),
        (
            json!({ "action": "predefined" }),
            DnsRequestAction::Answer(DnsRcode::NOERROR),
        ),
        (
            json!({ "action": "predefined", "rcode": "REFUSED", "answer": [] }),
            DnsRequestAction::Answer(DnsRcode::REFUSED),
        ),
    ] {
        for matcher in [json!({ "domain": "a.test" }), json!({ "port": 53 })] {
            let mut rule = wire.clone();
            rule.as_object_mut()
                .unwrap()
                .extend(matcher.as_object().unwrap().clone());
            let rule = request_rule(rule).unwrap();
            assert_eq!(rule.action, action, "{wire}");
            let encoded = serde_json::to_value(&rule).unwrap();
            assert_eq!(request_rule(encoded).unwrap(), rule, "{wire}");
        }
    }
}

#[test]
fn a_dns_rule_honk_cannot_honour_fails_with_its_reason() {
    use super::routing::*;
    use serde_json::json;
    for (rule, reason) in [
        (json!({ "ip_version": 5 }), DNS_RULE_IP_VERSION),
        (json!({ "inbound": "tun" }), DNS_RULE_NO_FACT),
        (json!({ "process_name": "curl" }), DNS_RULE_NO_FACT),
        (
            json!({ "type": "logical", "rules": [{ "port": 1 }] }),
            DNS_RULE_LOGICAL,
        ),
        (
            json!({ "type": "logical", "mode": "or", "rules": [] }),
            DNS_RULE_LOGICAL,
        ),
        (
            json!({ "type": "logical", "mode": "or", "port": 1, "rules": [{ "port": 1 }] }),
            DNS_RULE_LOGICAL,
        ),
        (json!({ "mode": "or", "port": 1 }), DNS_RULE_LOGICAL),
        (
            json!({ "type": "logical", "mode": "or", "rules": [{}] }),
            EMPTY_DNS_RULE,
        ),
        (
            json!({ "port": 1, "method": "teapot" }),
            DNS_RULE_REJECT_METHOD,
        ),
        (
            json!({ "port": 1, "method": "drop", "rcode": "REFUSED" }),
            DNS_RULE_REJECT_METHOD,
        ),
        (json!({ "port": 1, "rcode": "BADVERS" }), UNKNOWN_DNS_RCODE),
        (
            json!({ "port": 1, "action": "predefined", "answer": ["a.test. IN A 192.0.2.1"] }),
            DNS_RULE_PREDEFINED_RECORDS,
        ),
        (
            json!({ "port": 1, "action": "as_is", "rcode": "REFUSED" }),
            DNS_RULE_ACTION_OPTION,
        ),
    ] {
        let mut wire = json!({ "action": "reject" });
        wire.as_object_mut()
            .unwrap()
            .extend(rule.as_object().unwrap().clone());
        let config = json!({ "dns": { "rules": [wire] } }).to_string();
        let error = crate::Config::from_json_str(&config).expect_err(reason);
        assert!(error.to_string().contains(reason), "{rule}: {error}");
    }
}
