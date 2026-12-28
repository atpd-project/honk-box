use super::domain::glob_to_regex;
use super::*;
use honk_config::routing::{RoutingCondition, RoutingOutbound};

#[test]
fn test_trie_empty() {
    let trie = BinaryLpmTrie::from_nets(&[]);
    assert!(!trie.matches(&"1.2.3.4".parse().unwrap()));
    assert!(!trie.matches(&"::1".parse().unwrap()));
}

#[test]
fn test_trie_ipv4_exact() {
    let nets: Vec<ipnet::IpNet> = vec!["10.0.0.1/32".parse().unwrap()];
    let trie = BinaryLpmTrie::from_nets(&nets);
    assert!(trie.matches(&"10.0.0.1".parse().unwrap()));
    assert!(!trie.matches(&"10.0.0.2".parse().unwrap()));
}

#[test]
fn test_trie_ipv4_prefix() {
    let nets: Vec<ipnet::IpNet> = vec!["10.0.0.0/8".parse().unwrap()];
    let trie = BinaryLpmTrie::from_nets(&nets);
    assert!(trie.matches(&"10.1.2.3".parse().unwrap()));
    assert!(trie.matches(&"10.255.255.255".parse().unwrap()));
    assert!(!trie.matches(&"192.168.1.1".parse().unwrap()));
}

#[test]
fn test_trie_ipv4_multi_prefix() {
    let nets: Vec<ipnet::IpNet> = vec![
        "10.0.0.0/8".parse().unwrap(),
        "192.168.0.0/16".parse().unwrap(),
        "172.16.0.0/12".parse().unwrap(),
    ];
    let trie = BinaryLpmTrie::from_nets(&nets);
    assert!(trie.matches(&"10.1.2.3".parse().unwrap()));
    assert!(trie.matches(&"192.168.1.1".parse().unwrap()));
    assert!(trie.matches(&"172.16.0.1".parse().unwrap()));
    assert!(trie.matches(&"172.31.255.255".parse().unwrap()));
    assert!(!trie.matches(&"8.8.8.8".parse().unwrap()));
    assert!(!trie.matches(&"100.64.0.1".parse().unwrap()));
}

#[test]
fn test_trie_ipv6_exact() {
    let nets: Vec<ipnet::IpNet> = vec!["2001:db8::1/128".parse().unwrap()];
    let trie = BinaryLpmTrie::from_nets(&nets);
    assert!(trie.matches(&"2001:db8::1".parse().unwrap()));
    assert!(!trie.matches(&"2001:db8::2".parse().unwrap()));
}

#[test]
fn test_trie_ipv6_prefix() {
    let nets: Vec<ipnet::IpNet> = vec!["2001:db8::/32".parse().unwrap()];
    let trie = BinaryLpmTrie::from_nets(&nets);
    assert!(trie.matches(&"2001:db8::1".parse().unwrap()));
    assert!(trie.matches(&"2001:db8:ffff::1".parse().unwrap()));
    assert!(!trie.matches(&"2001:db9::1".parse().unwrap()));
}

#[test]
fn test_trie_ipv4_wrong_family_rejected() {
    let trie = BinaryLpmTrie::from_nets(&["10.0.0.0/8".parse().unwrap()]);
    // IPv6 address should not match an IPv4-only trie
    assert!(!trie.matches(&"::ffff:10.0.0.1".parse().unwrap()));
}
#[test]
fn test_trie_mixed_families() {
    let nets: Vec<ipnet::IpNet> = vec![
        "10.0.0.0/8".parse().unwrap(),
        "2001:db8::/32".parse().unwrap(),
    ];
    let trie = BinaryLpmTrie::from_nets(&nets);
    assert!(trie.matches(&"10.1.2.3".parse().unwrap()));
    assert!(trie.matches(&"2001:db8::1".parse().unwrap()));
    assert!(!trie.matches(&"2001:db9::1".parse().unwrap()));
}

#[test]
fn test_empty_router() {
    let router = Router::new(&[], "direct").unwrap();
    assert_eq!(router.route_count(), 0);

    let conn = ConnectionInfo {
        domain: Some("google.com".into()),
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn invalid_inline_regex_names_the_pattern() {
    let rules = vec![RoutingRule {
        name: "bad-regex".into(),
        condition: RoutingCondition {
            domain_regex: vec![r"^ok\.example$".into(), "(unclosed".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let error = format!("{:#}", Router::new(&rules, "direct").unwrap_err());
    assert!(error.contains("Invalid regex '(unclosed'"), "{error}");
}

#[test]
fn invalid_values_are_rejected_instead_of_widening_an_inverted_rule() {
    let build = |condition: serde_json::Value| {
        let mut rule = condition;
        rule["outbound"] = "block".into();
        let routing: honk_config::routing::RoutingConfig =
            serde_json::from_value(serde_json::json!({ "rules": [rule], "final": "direct" }))
                .unwrap();
        Router::from_config(&routing)
    };
    for (field, bad) in [
        ("ip_cidr", "10.0.0.0/33"),
        ("source_ip_cidr", "10.0.0"),
        ("mac", "02:00:00:00:00"),
        ("mac", "aaaaaaaaa\u{20ac}"),
        ("ip_version", "5"),
        ("dscp", "300"),
    ] {
        for invert in [false, true] {
            let error = build(serde_json::json!({ field: [bad], "invert": invert }))
                .expect_err(field)
                .to_string();
            assert!(error.contains(bad), "{error}");
        }
    }
    let router = build(serde_json::json!({ "ip_cidr": ["10.0.0.0/8"], "invert": true })).unwrap();
    let to = |ip: &str| ConnectionInfo {
        dst_ip: ip.parse().unwrap(),
        ..make_conn(None, None)
    };
    assert_eq!(router.route(&to("10.1.1.1")), "direct");
    assert_eq!(router.route(&to("192.0.2.1")), "block");
}

#[test]
fn invert_without_conditions_is_rejected() {
    let rule = |condition| RoutingRule {
        name: "empty".into(),
        condition,
        outbound: RoutingOutbound::Simple("block".into()),
        priority: 0,
        must: false,
        mark: 0,
    };
    let empty = RoutingCondition {
        invert: true,
        ..Default::default()
    };
    let logical = RoutingCondition {
        logical_mode: Some(honk_config::routing::LogicalMode::Or),
        logical_rules: vec![empty.clone()],
        ..Default::default()
    };
    assert!(Router::new(&[rule(empty)], "direct").is_err());
    assert!(Router::new(&[rule(logical)], "direct").is_err());
}

#[test]
fn test_domain_suffix_route() {
    let rules = vec![RoutingRule {
        name: "google-proxy".into(),
        condition: RoutingCondition {
            domain_suffix: vec!["google.com".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    assert_eq!(router.route_count(), 1);

    let conn = ConnectionInfo {
        domain: Some("www.google.com".into()),
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    assert_eq!(router.route(&conn), "proxy");
}

#[test]
fn test_sniffed_domain_miss_falls_through_to_ip_rule() {
    let rules = vec![
        RoutingRule {
            name: "known-domain".into(),
            condition: RoutingCondition {
                domain_suffix: vec!["known.example".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
        RoutingRule {
            name: "https-by-port".into(),
            condition: RoutingCondition {
                port: vec!["443".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("direct".into()),
            priority: 1,
            must: false,
            mark: 0,
        },
    ];
    let router = Router::new(&rules, "block").unwrap();
    let conn = ConnectionInfo {
        domain: Some("other.example".into()),
        dst_ip: "203.0.113.10".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.0.2.10".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_geosite_geoip_srs_pair_replaces_dat_assets() {
    // Replacement for the retired routing::tests::test_geosite_* .dat
    // coverage, using real upstream .srs fixtures (not self-generated):
    // - geosite-baidu.srs from SagerNet/sing-geosite rule-set branch
    //   commit f6bc1e84dede3f9fad94c25d1de3e841715696c6,
    //   sha256 4bc3af65f03c13ad33ae7fc40c4bd7b28717e1cc24cc6e7b05337d9b76fa808f
    // - geoip-cn.srs from SagerNet/sing-geoip rule-set branch
    //   commit c948ee42f8a031c96bda72b172dc97a9906083d5,
    //   sha256 d6e50145ad38551756968453daa4477a4b8446870db93d4720fe1a2e5a390592
    use sha2::{Digest, Sha256};
    const GEOSITE_BAIDU_SRS: &[u8] = include_bytes!("srs_testdata/geosite-baidu.srs");
    const GEOIP_CN_SRS: &[u8] = include_bytes!("srs_testdata/geoip-cn.srs");
    let hex = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    assert_eq!(
        hex(GEOSITE_BAIDU_SRS),
        "4bc3af65f03c13ad33ae7fc40c4bd7b28717e1cc24cc6e7b05337d9b76fa808f"
    );
    assert_eq!(
        hex(GEOIP_CN_SRS),
        "d6e50145ad38551756968453daa4477a4b8446870db93d4720fe1a2e5a390592"
    );

    let dir = tempfile::tempdir().unwrap();
    let geosite_path = dir.path().join("geosite-baidu.srs");
    let geoip_path = dir.path().join("geoip-cn.srs");
    std::fs::write(&geosite_path, GEOSITE_BAIDU_SRS).unwrap();
    std::fs::write(&geoip_path, GEOIP_CN_SRS).unwrap();

    let routing: honk_config::routing::RoutingConfig =
        serde_json::from_value(serde_json::json!({
            "rule_set": [
                { "tag": "geosite-baidu", "type": "local", "format": "binary", "path": geosite_path.to_str().unwrap() },
                { "tag": "geoip-cn", "type": "local", "format": "binary", "path": geoip_path.to_str().unwrap() }
            ],
            "rules": [
                { "rule_set": ["geosite-baidu", "geoip-cn"], "outbound": "direct" }
            ],
            "final": "proxy"
        }))
        .unwrap();
    let router = Router::from_config(&routing).unwrap();
    let route = |domain: Option<&str>, dst_ip: &str| {
        router.route(&ConnectionInfo {
            domain: domain.map(str::to_owned),
            dst_ip: dst_ip.parse().unwrap(),
            dst_port: 443,
            ..Default::default()
        })
    };
    // Real geosite fixture: baidu.com suffix hit, foreign IP.
    assert_eq!(route(Some("www.baidu.com"), "1.1.1.1"), "direct");
    assert_eq!(route(Some("baidu.com"), "1.1.1.1"), "direct");
    // Suffix must not widen to a lookalike domain.
    assert_eq!(route(Some("notbaidu.com"), "1.1.1.1"), "proxy");
    // Real geoip fixture: CN IP hit, foreign domain.
    assert_eq!(route(Some("example.com"), "114.114.114.114"), "direct");
    // Neither set matches.
    assert_eq!(route(Some("github.com"), "140.82.121.4"), "proxy");

    // A corrupted .srs must fail closed at router compile time, not
    // silently route everything to final.
    std::fs::write(&geoip_path, b"SRS\x03not-zlib").unwrap();
    assert!(Router::from_config(&routing).is_err());
}

#[test]
fn test_ip_cidr_route() {
    let rules = vec![RoutingRule {
        name: "private-direct".into(),
        condition: RoutingCondition {
            ip: vec!["10.0.0.0/8".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("direct".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "proxy").unwrap();

    let private_conn = ConnectionInfo {
        domain: None,
        dst_ip: "10.1.2.3".parse().unwrap(),
        dst_port: 80,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    let public_conn = ConnectionInfo {
        domain: Some("google.com".into()),
        dst_ip: "8.8.8.8".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12346,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    assert_eq!(router.route(&private_conn), "direct");
    assert_eq!(router.route(&public_conn), "proxy");
}

#[test]
fn test_port_route() {
    let rules = vec![RoutingRule {
        name: "web-traffic".into(),
        condition: RoutingCondition {
            port: vec!["80".into(), "443".into(), "8080-8090".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();

    let web_conn = ConnectionInfo {
        domain: None,
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    let ssh_conn = ConnectionInfo {
        domain: None,
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 22,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12346,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    assert_eq!(router.route(&web_conn), "proxy");
    assert_eq!(router.route(&ssh_conn), "direct");
}

#[test]
fn test_priority_ordering() {
    let rules = vec![
        RoutingRule {
            name: "low-priority".into(),
            condition: RoutingCondition {
                domain_suffix: vec![".com".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy1".into()),
            priority: 100,
            must: false,
            mark: 0,
        },
        RoutingRule {
            name: "high-priority".into(),
            condition: RoutingCondition {
                domain_suffix: vec!["google.com".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy2".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
    ];

    let router = Router::new(&rules, "direct").unwrap();

    let conn = ConnectionInfo {
        domain: Some("www.google.com".into()),
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: None,
        mac: None,
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    };

    // Should match the higher-priority rule (priority 0)
    assert_eq!(router.route(&conn), "proxy2");
}

#[test]
fn test_glob_to_regex() {
    assert_eq!(glob_to_regex("*.google.com"), r"^.*\.google\.com$");
    assert_eq!(glob_to_regex("test?.com"), r"^test.\.com$");
    assert_eq!(glob_to_regex("exact.com"), r"^exact\.com$");
}

#[test]
fn test_port_range() {
    let r = PortRange {
        start: 8000,
        end: 9000,
    };
    assert!(r.contains(8000));
    assert!(r.contains(8500));
    assert!(r.contains(9000));
    assert!(!r.contains(7999));
    assert!(!r.contains(9001));
}

fn make_conn(process_name: Option<&str>, mac: Option<&str>) -> ConnectionInfo {
    ConnectionInfo {
        domain: None,
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        src_ip: "192.168.1.1".parse().unwrap(),
        src_port: 12345,
        protocol: "tcp",
        process_name: process_name.map(|s| s.to_string()),
        mac: mac.map(|s| s.to_string()),
        dscp: None,
        clash_mode: 0,
        ..Default::default()
    }
}

#[test]
fn test_mac_route_matching() {
    let rules = vec![RoutingRule {
        name: "mac-proxy".into(),
        condition: RoutingCondition {
            mac: vec!["aa:bb:cc:dd:ee:ff".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();

    assert_eq!(
        router.route(&make_conn(None, Some("aa:bb:cc:dd:ee:ff"))),
        "proxy"
    );
    assert_eq!(
        router.route(&make_conn(None, Some("AA-BB-CC-DD-EE-FF"))),
        "proxy"
    );
    assert_eq!(
        router.route(&make_conn(None, Some("aabb.ccdd.eeff"))),
        "proxy"
    );
    assert_eq!(
        router.route(&make_conn(None, Some("aabbccddeeff"))),
        "proxy"
    );
    assert_eq!(
        router.route(&make_conn(None, Some("00:11:22:33:44:55"))),
        "direct"
    );
    assert_eq!(router.route(&make_conn(None, None)), "direct");
}

#[test]
fn test_process_name_route_matching() {
    let rules = vec![RoutingRule {
        name: "curl-proxy".into(),
        condition: RoutingCondition {
            process_name: vec!["curl".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();

    assert_eq!(
        router.route(&make_conn(Some("/usr/bin/curl"), None)),
        "proxy"
    );
    assert_eq!(router.route(&make_conn(Some("curl"), None)), "proxy");
    assert_eq!(router.route(&make_conn(Some("wget"), None)), "direct");
    assert_eq!(router.route(&make_conn(None, None)), "direct");
}

#[test]
fn test_mac_and_process_name_combined() {
    let rules = vec![RoutingRule {
        name: "curl-on-device".into(),
        condition: RoutingCondition {
            process_name: vec!["curl".into()],
            mac: vec!["aa:bb:cc:dd:ee:ff".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();

    assert_eq!(
        router.route(&make_conn(Some("curl"), Some("aa:bb:cc:dd:ee:ff"))),
        "proxy"
    );
    assert_eq!(
        router.route(&make_conn(Some("curl"), Some("00:11:22:33:44:55"))),
        "direct"
    );
    assert_eq!(
        router.route(&make_conn(Some("wget"), Some("aa:bb:cc:dd:ee:ff"))),
        "direct"
    );
    assert_eq!(
        router.route(&make_conn(None, Some("aa:bb:cc:dd:ee:ff"))),
        "direct"
    );
}

#[test]
fn test_normalize_mac() {
    assert_eq!(
        normalize_mac("aa:bb:cc:dd:ee:ff"),
        Some("aa:bb:cc:dd:ee:ff".into())
    );
    assert_eq!(
        normalize_mac("AA-BB-CC-DD-EE-FF"),
        Some("aa:bb:cc:dd:ee:ff".into())
    );
    assert_eq!(
        normalize_mac("aabb.ccdd.eeff"),
        Some("aa:bb:cc:dd:ee:ff".into())
    );
    assert_eq!(
        normalize_mac("aabbccddeeff"),
        Some("aa:bb:cc:dd:ee:ff".into())
    );
    assert_eq!(normalize_mac("aa:bb:cc:dd:ee"), None);
    assert_eq!(normalize_mac("aa:bb:cc:dd:ee:gg"), None);
    assert_eq!(normalize_mac(""), None);
}

#[test]
fn test_domain_exact_route() {
    let rules = vec![RoutingRule {
        name: "exact-google".into(),
        condition: RoutingCondition {
            domain: vec!["google.com".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.domain = Some("google.com".into());
    assert_eq!(router.route(&conn), "proxy");

    conn.domain = Some("www.google.com".into());
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_domain_keyword_route() {
    let rules = vec![RoutingRule {
        name: "keyword-google".into(),
        condition: RoutingCondition {
            domain_keyword: vec!["google".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.domain = Some("www.google.com".into());
    assert_eq!(router.route(&conn), "proxy");

    conn.domain = Some("example.com".into());
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_domain_regex_route() {
    let rules = vec![RoutingRule {
        name: "regex-google".into(),
        condition: RoutingCondition {
            domain_regex: vec![r"^.*\.google\.com$".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.domain = Some("mail.google.com".into());
    assert_eq!(router.route(&conn), "proxy");

    conn.domain = Some("MAIL.GOOGLE.COM".into());
    assert_eq!(router.route(&conn), "proxy");

    conn.domain = Some("google.com".into());
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_domain_glob_route() {
    let rules = vec![RoutingRule {
        name: "glob-google".into(),
        condition: RoutingCondition {
            domain: vec!["*.google.com".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.domain = Some("www.google.com".into());
    assert_eq!(router.route(&conn), "proxy");

    conn.domain = Some("google.com".into());
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_source_ip_route() {
    let rules = vec![RoutingRule {
        name: "src-lan".into(),
        condition: RoutingCondition {
            source_ip: vec!["192.168.0.0/16".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.src_ip = "192.168.1.1".parse().unwrap();
    assert_eq!(router.route(&conn), "proxy");

    conn.src_ip = "10.0.0.1".parse().unwrap();
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_source_port_route() {
    let rules = vec![RoutingRule {
        name: "src-port".into(),
        condition: RoutingCondition {
            source_port: vec!["12345".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.src_port = 12345;
    assert_eq!(router.route(&conn), "proxy");

    conn.src_port = 54321;
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_protocol_route() {
    let rules = vec![RoutingRule {
        name: "udp-rule".into(),
        condition: RoutingCondition {
            protocol: vec!["udp".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.protocol = "udp";
    assert_eq!(router.route(&conn), "proxy");

    conn.protocol = "tcp";
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_ip_version_route() {
    let rules = vec![RoutingRule {
        name: "ipv6-only".into(),
        condition: RoutingCondition {
            ip_version: vec!["6".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.dst_ip = "2001:db8::1".parse().unwrap();
    assert_eq!(router.route(&conn), "proxy");

    conn.dst_ip = "1.1.1.1".parse().unwrap();
    assert_eq!(router.route(&conn), "direct");
}
#[test]
fn test_mixed_family_ip_route() {
    let rules = vec![RoutingRule {
        name: "mixed-family".into(),
        condition: RoutingCondition {
            ip: vec!["10.0.0.0/8".into(), "2001:db8::/32".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.dst_ip = "10.1.2.3".parse().unwrap();
    assert_eq!(router.route(&conn), "proxy");

    conn.dst_ip = "2001:db8::1".parse().unwrap();
    assert_eq!(router.route(&conn), "proxy");

    conn.dst_ip = "2001:db9::1".parse().unwrap();
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_dscp_route() {
    let rules = vec![RoutingRule {
        name: "dscp-ef".into(),
        condition: RoutingCondition {
            dscp: vec!["46".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.dscp = Some(46);
    assert_eq!(router.route(&conn), "proxy");

    conn.dscp = Some(0);
    assert_eq!(router.route(&conn), "direct");

    conn.dscp = None;
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn test_ip_is_private_route() {
    let routing: honk_config::routing::RoutingConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            { "ip_is_private": true, "outbound": "direct" }
        ],
        "final": "proxy"
    }))
    .unwrap();

    let router = Router::from_config(&routing).unwrap();
    let mut conn = make_conn(None, None);
    conn.dst_ip = "192.168.1.1".parse().unwrap();
    assert_eq!(router.route(&conn), "direct");

    conn.dst_ip = "10.0.0.1".parse().unwrap();
    assert_eq!(router.route(&conn), "direct");

    conn.dst_ip = "8.8.8.8".parse().unwrap();
    assert_eq!(router.route(&conn), "proxy");
}

#[test]
fn test_must_flag_on_rule() {
    let rules = vec![RoutingRule {
        name: "must-rule".into(),
        condition: RoutingCondition {
            ip: vec!["10.0.0.0/8".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("direct".into()),
        priority: 0,
        must: true,
        mark: 0,
    }];

    let router = Router::new(&rules, "proxy").unwrap();
    let mut conn = make_conn(None, None);
    conn.dst_ip = "10.0.0.1".parse().unwrap();
    let result = router.route_full(&conn).unwrap();
    assert_eq!(result.action.outbound, "direct");
    assert!(result.action.must);
}

#[test]
fn test_route_action_must() {
    let rules = vec![
        RoutingRule {
            name: "must-direct".into(),
            condition: RoutingCondition {
                ip: vec!["10.0.0.0/8".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("direct".into()),
            priority: 0,
            must: true,
            mark: 0,
        },
        RoutingRule {
            name: "plain-proxy".into(),
            condition: RoutingCondition {
                ip: vec!["192.168.0.0/16".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy".into()),
            priority: 1,
            must: false,
            mark: 0,
        },
    ];
    let router = Router::new(&rules, "proxy").unwrap();
    let mut conn = make_conn(None, None);

    // Must rule match → flag set.
    conn.dst_ip = "10.0.0.1".parse().unwrap();
    let (action, _) = router.route_action(&conn);
    assert_eq!((&*action.outbound, action.must), ("direct", true));

    // Plain rule match → flag clear.
    conn.dst_ip = "192.168.1.1".parse().unwrap();
    let (action, _) = router.route_action(&conn);
    assert_eq!((&*action.outbound, action.must), ("proxy", false));

    // Default-outbound fallback never carries must.
    conn.dst_ip = "8.8.8.8".parse().unwrap();
    let (action, _) = router.route_action(&conn);
    assert_eq!((&*action.outbound, action.must), ("proxy", false));
}

#[test]
fn test_mark_propagation() {
    let rules = vec![RoutingRule {
        name: "marked-proxy".into(),
        condition: RoutingCondition {
            port: vec!["443".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 42,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.dst_port = 443;
    let result = router.route_full(&conn).unwrap();
    assert_eq!(result.action.outbound, "proxy");
    assert_eq!(result.action.mark.map(DirectMark::get), Some(42));
}

#[test]
fn terminal_direct_mark_indexes_are_deduplicated_and_generation_owned() {
    let config = honk_config::Config::from_json_str(
        r#"{
            "route": {
                "rules": [
                    { "name": "r1", "port": ["53"], "outbound": "direct", "must": true, "mark": 1073741823 },
                    { "name": "r2", "port": ["80"], "outbound": "direct", "must": true, "mark": 512 },
                    { "name": "r3", "port": ["443"], "outbound": "direct", "must": true, "mark": 512 },
                    { "name": "r4", "port": ["22"], "outbound": "direct", "must": false, "mark": 1024 },
                    { "name": "r5", "port": ["25"], "outbound": "direct", "must": true, "mark": 0 }
                ]
            }
        }"#,
    )
    .unwrap();
    let router = Router::new(&config.routing.rules, "direct").unwrap();
    assert_eq!(router.direct_mark(0), Some(512));
    assert_eq!(router.direct_mark(1), Some(0x3fff_ffff));
    assert_eq!(router.direct_mark(2), None);
    assert_eq!(
        router.compiled_routes()[0].action.direct_mark_index,
        Some(1)
    );
    assert_eq!(
        router.compiled_routes()[1].action.direct_mark_index,
        Some(0)
    );
    assert_eq!(router.compiled_routes()[3].action.direct_mark_index, None);
    assert_eq!(router.compiled_routes()[4].action.direct_mark_index, None);
    assert!(router.has_direct_marks());
    let ordinary_only = config.routing.rules[3].clone();
    assert!(
        Router::new(&[ordinary_only], "direct")
            .unwrap()
            .has_direct_marks()
    );

    let mut changed = config.routing.rules;
    changed[0].mark = 1;
    let replacement = Router::new(&changed, "direct").unwrap();
    assert_eq!(replacement.direct_mark(0), Some(1));
    assert_eq!(router.direct_mark(0), Some(512));
    assert_eq!(router.direct_mark(1), Some(0x3fff_ffff));
}

#[test]
fn parsed_marked_fallback_routes_unmatched_ipv4_and_ipv6() {
    let config = honk_config::Config::from_json_str(
        r#"{
            "route": {
                "rules": [{ "name": "r1", "port": ["443"], "outbound": "block" }],
                "final": "direct",
                "default_must": true,
                "default_mark": 512
            }
        }"#,
    )
    .unwrap();
    let router = Router::from_config(&config.routing).unwrap();
    assert_eq!(router.fallback().direct_mark_index, Some(0));
    for address in ["192.0.2.1", "2001:db8::1"] {
        for protocol in ["tcp", "udp"] {
            let mut connection = make_conn(None, None);
            connection.dst_ip = address.parse().unwrap();
            connection.protocol = protocol;
            connection.dst_port = 80;
            let (action, matched) = router.route_action(&connection);
            assert_eq!(
                (
                    action.outbound.as_str(),
                    action.must,
                    action.mark.map(DirectMark::get)
                ),
                ("direct", true, Some(512))
            );
            assert!(matched.is_none());
            connection.dst_port = 443;
            assert_eq!(router.route_action(&connection).0.outbound, "block");
        }
    }
}

#[test]
fn test_combined_conditions_and_semantics() {
    let rules = vec![RoutingRule {
        name: "combo".into(),
        condition: RoutingCondition {
            domain_suffix: vec!["google.com".into()],
            port: vec!["443".into()],
            protocol: vec!["tcp".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];

    let router = Router::new(&rules, "direct").unwrap();
    let mut conn = make_conn(None, None);
    conn.domain = Some("www.google.com".into());
    conn.dst_port = 443;
    conn.protocol = "tcp";
    assert_eq!(router.route(&conn), "proxy");

    conn.domain = None;
    assert_eq!(router.route(&conn), "direct");

    conn.domain = Some("www.google.com".into());
    conn.dst_port = 80;
    assert_eq!(router.route(&conn), "direct");

    conn.dst_port = 443;
    conn.protocol = "udp";
    assert_eq!(router.route(&conn), "direct");
}

#[test]
fn domain_matcher_matches_literal_and_glob_domains_without_regex_for_literals() {
    let domains = vec![
        "exact.example.com".to_owned(),
        "*.glob.example".to_owned(),
        "host?.local".to_owned(),
    ];
    let (key, matcher) = DomainMatcher::new(&domains, &[], &[], &[]).unwrap();
    assert!(matcher.matches("exact.example.com"));
    assert!(!matcher.matches("sub.exact.example.com"));
    assert!(matcher.matches("EXACT.example.com"));
    assert!(matcher.matches("a.glob.example"));
    assert!(matcher.matches("host1.local"));
    assert!(!matcher.matches("host12.local"));
    assert!(key.contains(&(0, r"^exact\.example\.com$".to_owned())));
}

#[test]
fn a_trailing_dot_does_not_change_which_domain_rules_match() {
    let list = |value: &str| vec![value.to_owned()];
    let matches = |domains: &[String], suffixes: &[String], regexes: &[String], name: &str| {
        DomainMatcher::new(domains, suffixes, &[], regexes)
            .unwrap()
            .1
            .matches(name)
    };
    for name in ["www.example.com", "www.example.com."] {
        assert!(matches(&list("www.example.com"), &[], &[], name));
        assert!(matches(&list("www.example.com."), &[], &[], name));
        assert!(matches(&[], &list("example.com"), &[], name));
        assert!(matches(&[], &list(".example.com."), &[], name));
        assert!(matches(&[], &[], &list("example\\.com$"), name));
    }
}

#[test]
fn compact_domain_set_handles_duplicates_ordering_and_boundaries() {
    let set =
        CompactDomainSet::from_vec(vec!["z.example", "a.example", "a.example", "sub.example"]);
    assert!(set.contains("a.example"));
    assert!(set.contains("z.example"));
    assert!(!set.contains("m.example"));
    assert!(set.contains_dot_suffix("deep.sub.example"));
    assert!(!set.contains_dot_suffix("notsub.example"));
}

#[test]
fn test_domain_bitmap_does_not_claim_default_as_match() {
    let rules = vec![RoutingRule {
        name: "cn-suffix".into(),
        condition: RoutingCondition {
            domain_suffix: vec![".cn".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("direct".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    let router = Router::new(&rules, "🍥 final").unwrap();
    assert_eq!(router.domain_predicate_count(), 1);

    let mut conn = make_conn(None, None);
    conn.domain = Some("baidu.cn".into());
    let bitmap = router.domain_bitmap("baidu.cn").expect("domain facts");
    assert_eq!(
        router
            .route_full_with_domain_bitmap(&conn, Some(&bitmap))
            .map(|matched| matched.action.outbound.as_str()),
        Some("direct")
    );

    conn.domain = Some("example.org".into());
    let bitmap = router
        .domain_bitmap("example.org")
        .expect("known domain facts");
    assert_eq!(bitmap.bitmap[0], 0);
    assert!(
        router
            .route_full_with_domain_bitmap(&conn, Some(&bitmap))
            .is_none()
    );
    assert_eq!(router.route(&conn), "🍥 final");
}

#[test]
fn domain_bitmap_covers_full_regex_and_negative_compound_conditions() {
    let rules = vec![RoutingRule {
        name: "compound-domain".into(),
        condition: RoutingCondition {
            domain: vec!["exact.test".into(), "*.blocked.test".into()],
            domain_regex: vec![r"^regex\.test$".into()],
            not: honk_config::routing::RoutingNotCondition {
                domain_suffix: vec!["blocked.test".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    let router = Router::new(&rules, "direct").unwrap();
    assert_eq!(router.domain_predicate_count(), 2);

    let mut conn = make_conn(None, None);
    for domain in ["exact.test", "regex.test"] {
        conn.domain = Some(domain.into());
        let bitmap = router.domain_bitmap(domain).unwrap();
        assert_eq!(
            router
                .route_full_with_domain_bitmap(&conn, Some(&bitmap))
                .map(|matched| matched.action.outbound.as_str()),
            Some("proxy")
        );
    }
    conn.domain = Some("exact.blocked.test".into());
    let bitmap = router
        .domain_bitmap(conn.domain.as_deref().unwrap())
        .unwrap();
    assert!(
        router
            .route_full_with_domain_bitmap(&conn, Some(&bitmap))
            .is_none()
    );
}

mod negation {
    use super::*;
    use honk_config::routing::RoutingNotCondition;

    fn rule(name: &str, not: RoutingNotCondition, outbound: &str) -> RoutingRule {
        RoutingRule {
            name: name.into(),
            condition: RoutingCondition {
                not,
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple(outbound.into()),
            priority: 0,
            must: false,
            mark: 0,
        }
    }

    fn conn() -> ConnectionInfo {
        ConnectionInfo {
            domain: None,
            dst_ip: "1.1.1.1".parse().unwrap(),
            dst_port: 443,
            src_ip: "192.168.1.1".parse().unwrap(),
            src_port: 12345,
            protocol: "tcp",
            process_name: None,
            mac: None,
            dscp: None,
            clash_mode: 0,
            ..Default::default()
        }
    }

    fn not(pairs: &[(&str, &str)]) -> RoutingNotCondition {
        let mut n = RoutingNotCondition::default();
        for (field, value) in pairs {
            let values = vec![value.to_string()];
            match *field {
                "domain" => n.domain = values,
                "domain_suffix" => n.domain_suffix = values,
                "domain_keyword" => n.domain_keyword = values,
                "domain_regex" => n.domain_regex = values,
                "ip" => n.ip = values,
                "source_ip" => n.source_ip = values,
                "port" => n.port = values,
                "source_port" => n.source_port = values,
                "protocol" => n.protocol = values,
                "process_name" => n.process_name = values,
                "mac" => n.mac = values,
                "ip_version" => n.ip_version = values,
                "dscp" => n.dscp = values,
                other => panic!("unknown field {other}"),
            }
        }
        n
    }

    fn check(not_cond: RoutingNotCondition, matching: &ConnectionInfo, vetoed: &ConnectionInfo) {
        let router = Router::new(&[rule("neg", not_cond, "proxy")], "direct").unwrap();
        assert_eq!(router.route(matching), "proxy");
        assert_eq!(router.route(vetoed), "direct");
    }

    #[test]
    fn test_negated_dport() {
        let mut hit = conn();
        hit.dst_port = 80;
        let mut veto = conn();
        veto.dst_port = 53;
        check(not(&[("port", "53")]), &hit, &veto);
    }

    #[test]
    fn test_negated_sport() {
        let mut hit = conn();
        hit.src_port = 8080;
        let mut veto = conn();
        veto.src_port = 53;
        check(not(&[("source_port", "53")]), &hit, &veto);
    }

    #[test]
    fn test_negated_dip() {
        let mut hit = conn();
        hit.dst_ip = "8.8.8.8".parse().unwrap();
        let mut veto = conn();
        veto.dst_ip = "10.1.2.3".parse().unwrap();
        check(not(&[("ip", "10.0.0.0/8")]), &hit, &veto);
    }

    #[test]
    fn test_negated_sip() {
        let mut hit = conn();
        hit.src_ip = "10.0.0.1".parse().unwrap();
        let mut veto = conn();
        veto.src_ip = "192.168.1.5".parse().unwrap();
        check(not(&[("source_ip", "192.168.0.0/16")]), &hit, &veto);
    }

    #[test]
    fn test_negated_l4proto() {
        let mut veto = conn();
        veto.protocol = "udp";
        check(not(&[("protocol", "udp")]), &conn(), &veto);
    }

    #[test]
    fn test_negated_ipversion() {
        let mut veto = conn();
        veto.dst_ip = "2001:db8::1".parse().unwrap();
        check(not(&[("ip_version", "6")]), &conn(), &veto);
    }

    #[test]
    fn test_negated_pname() {
        let mut hit = conn();
        hit.process_name = Some("/usr/bin/curl".into());
        let mut veto = conn();
        veto.process_name = Some("wget".into());
        check(not(&[("process_name", "wget")]), &hit, &veto);
        let mut resolved = conn();
        resolved.process_name = Some("systemd-resolve".into());
        check(
            not(&[("process_name", "systemd-resolved")]),
            &hit,
            &resolved,
        );
    }

    #[test]
    fn test_negated_mac() {
        let mut hit = conn();
        hit.mac = Some("aa:bb:cc:dd:ee:ff".into());
        let mut veto = conn();
        veto.mac = Some("00:11:22:33:44:55".into());
        check(not(&[("mac", "00:11:22:33:44:55")]), &hit, &veto);
    }

    #[test]
    fn test_negated_dscp() {
        let mut hit = conn();
        hit.dscp = Some(0);
        let mut veto = conn();
        veto.dscp = Some(4);
        check(not(&[("dscp", "4")]), &hit, &veto);
    }

    #[test]
    fn test_negated_domain_suffix() {
        let mut hit = conn();
        hit.domain = Some("y.com".into());
        let mut veto = conn();
        veto.domain = Some("www.x.com".into());
        check(not(&[("domain_suffix", "x.com")]), &hit, &veto);

        // Unknown domain cannot prove the negated matcher: treated as "not x".
        let router = Router::new(
            &[rule("neg", not(&[("domain_suffix", "x.com")]), "proxy")],
            "direct",
        )
        .unwrap();
        assert_eq!(router.route(&conn()), "proxy");
    }

    #[test]
    fn test_negated_domain_full_keyword_regex() {
        let mut hit = conn();
        hit.domain = Some("good.com".into());

        let mut veto = conn();
        veto.domain = Some("evil.org".into());
        check(not(&[("domain", "evil.org")]), &hit, &veto);

        let mut veto = conn();
        veto.domain = Some("www.tracker.com".into());
        check(not(&[("domain_keyword", "tracker")]), &hit, &veto);

        let mut veto = conn();
        veto.domain = Some("bad.example.com".into());
        check(not(&[("domain_regex", r"^bad\.")]), &hit, &veto);
    }

    #[test]
    fn test_negated_private_ip_cidr() {
        let mut hit = conn();
        hit.dst_ip = "8.8.8.8".parse().unwrap();
        let mut veto = conn();
        veto.dst_ip = "192.168.1.1".parse().unwrap();
        check(not(&[("ip", "192.168.0.0/16")]), &hit, &veto);
    }

    #[test]
    fn test_production_rule_sip_and_not_dport() {
        let rules = vec![
            RoutingRule {
                name: "host24-not-dns".into(),
                condition: RoutingCondition {
                    source_ip: vec!["10.10.10.24/32".into()],
                    not: not(&[("port", "53")]),
                    ..Default::default()
                },
                outbound: RoutingOutbound::Simple("direct".into()),
                priority: 0,
                must: true,
                mark: 0,
            },
            RoutingRule {
                name: "catch-all".into(),
                condition: RoutingCondition {
                    source_ip: vec!["10.0.0.0/8".into()],
                    ..Default::default()
                },
                outbound: RoutingOutbound::Simple("proxy".into()),
                priority: 1,
                must: false,
                mark: 0,
            },
        ];
        let router = Router::new(&rules, "block").unwrap();

        let mut dns_flow = conn();
        dns_flow.src_ip = "10.10.10.24".parse().unwrap();
        dns_flow.dst_port = 53;
        let m = router.route_full(&dns_flow).unwrap();
        assert_eq!(m.rule_name, "catch-all");

        let mut web_flow = conn();
        web_flow.src_ip = "10.10.10.24".parse().unwrap();
        web_flow.dst_port = 80;
        let m = router.route_full(&web_flow).unwrap();
        assert_eq!(m.rule_name, "host24-not-dns");
        assert!(m.action.must);
    }

    #[test]
    fn test_negated_only_rule_counts_as_conditioned() {
        // A rule whose only matcher is negated must not degrade to an
        // unconditional match-all bypassing the has_conditions guard.
        let router =
            Router::new(&[rule("neg", not(&[("port", "53")]), "proxy")], "direct").unwrap();
        let mut c = conn();
        c.dst_port = 53;
        assert_eq!(router.route(&c), "direct");
        c.dst_port = 80;
        assert_eq!(router.route(&c), "proxy");
    }
}

/// dae configs write bare IPs in dip/sip; they must parse as host routes
/// rather than silently dropping the matcher.
#[test]
fn bare_ip_in_dip_sip_parses_as_host_route() {
    use honk_config::routing::{RoutingCondition, RoutingOutbound, RoutingRule};
    let rules = vec![RoutingRule {
        name: "bare".into(),
        condition: RoutingCondition {
            ip: vec!["10.9.9.9".into()],
            source_ip: vec!["192.168.222.2".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("direct".into()),
        priority: 0,
        must: true,
        mark: 0,
    }];
    let router = Router::new(&rules, "proxy").unwrap();
    let hit = |ip: &str, sip: &str| {
        let conn = ConnectionInfo {
            domain: None,
            dst_ip: ip.parse().unwrap(),
            dst_port: 80,
            src_ip: sip.parse().unwrap(),
            src_port: 1000,
            protocol: "tcp",
            process_name: None,
            mac: None,
            dscp: None,
            clash_mode: 0,
            ..Default::default()
        };
        router.route(&conn).to_string()
    };
    assert_eq!(hit("10.9.9.9", "192.168.222.2"), "direct");
    assert_eq!(hit("10.9.9.8", "192.168.222.2"), "proxy");
    assert_eq!(hit("10.9.9.9", "192.168.222.3"), "proxy");
}

#[test]
fn shared_matchers_intern_exact_ordered_lists_among_many_distinct_ones() {
    use ipnet::IpNet;

    let list = |index: u32| -> Vec<IpNet> {
        vec![
            IpNet::new(
                IpAddr::from(std::net::Ipv4Addr::from(0x0a00_0000 + index)),
                32,
            )
            .unwrap(),
            "192.0.2.0/24".parse().unwrap(),
        ]
    };
    let mut shared = SharedMatchers::default();
    let first: Vec<_> = (0..20_000).map(|index| shared.ip(list(index))).collect();
    for index in [0, 1, 9_999, 19_999] {
        assert!(Arc::ptr_eq(&first[index as usize], &shared.ip(list(index))));
    }
    let mut reversed = list(0);
    reversed.reverse();
    assert!(!Arc::ptr_eq(&first[0], &shared.ip(reversed)));

    let mut rebuilt = SharedMatchers::default();
    rebuilt.offer(&first);
    assert!(Arc::ptr_eq(&first[7], &rebuilt.ip(list(7))));
}

#[test]
fn clash_mode_ids_reach_the_policy_fingerprint_and_reject_undeclared_names() {
    let modes = ["Rule", "Global", "Direct", "Work", "Home"].map(String::from);
    let fingerprint = |name: &str| {
        let mut routing = honk_config::routing::RoutingConfig::default();
        routing.rules = vec![RoutingRule {
            name: "mode".into(),
            condition: RoutingCondition {
                clash_mode: vec![name.into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy".into()),
            priority: 0,
            must: false,
            mark: 0,
        }];
        Router::from_config_with_modes(&routing, &modes).map(|router| router.policy_fingerprint())
    };
    let work = fingerprint("Work").unwrap();
    assert_ne!(work, fingerprint("Home").unwrap());
    assert!(fingerprint("Office").is_err());
}

#[test]
fn inbound_inbound_type_and_auth_user_routing() {
    let mut routing = honk_config::routing::RoutingConfig::default();
    routing.rules = vec![
        RoutingRule {
            name: "user-alice".into(),
            condition: RoutingCondition {
                inbound: vec!["mixed-in".into()],
                inbound_type: vec!["mixed".into()],
                auth_user: vec!["alice".into()],
                not: honk_config::routing::RoutingNotCondition {
                    auth_user: vec!["blocked".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("us-proxy".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
        RoutingRule {
            name: "ss-alias".into(),
            condition: RoutingCondition {
                inbound_type: vec!["shadowsocks".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("hk-proxy".into()),
            priority: 1,
            must: false,
            mark: 0,
        },
    ];
    let router = Router::from_config(&routing).unwrap();

    let alice_conn = ConnectionInfo {
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        inbound: Some("mixed-in".into()),
        inbound_type: Some("mixed".into()),
        auth_user: Some("alice".into()),
        ..Default::default()
    };
    assert_eq!(router.route(&alice_conn), "us-proxy");

    let ss_conn = ConnectionInfo {
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        inbound: Some("ss-in".into()),
        inbound_type: Some("ss".into()),
        ..Default::default()
    };
    assert_eq!(router.route(&ss_conn), "hk-proxy");

    // Kernel traffic without inbound metadata never matches positive inbound rules.
    let kernel_conn = ConnectionInfo {
        dst_ip: "1.1.1.1".parse().unwrap(),
        dst_port: 443,
        ..Default::default()
    };
    assert_eq!(router.route(&kernel_conn), "direct");
}

#[test]
fn unsupported_protocol_matcher_fails_closed() {
    for proto in ["smtp", "gopher"] {
        let rules = vec![RoutingRule {
            name: format!("bad-{proto}"),
            condition: RoutingCondition {
                protocol: vec![proto.into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy".into()),
            priority: 0,
            must: false,
            mark: 0,
        }];
        let err = Router::new(&rules, "direct")
            .expect_err("an unknown protocol must not silently compile to mask 0");
        assert!(
            err.to_string().contains(proto),
            "error should name unsupported protocol {proto:?}: {err}"
        );
    }

    // Negated unsupported protocol must also fail closed (otherwise !false matches all traffic).
    let negated = vec![RoutingRule {
        name: "bad-negated-smtp".into(),
        condition: RoutingCondition {
            not: honk_config::routing::RoutingNotCondition {
                protocol: vec!["smtp".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    assert!(Router::new(&negated, "direct").is_err());

    // Valid L4 protocol matchers remain accepted.
    let valid = vec![RoutingRule {
        name: "valid-l4".into(),
        condition: RoutingCondition {
            protocol: vec!["TCP".into(), "udp".into()],
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    assert!(Router::new(&valid, "direct").is_ok());
}

#[test]
fn domain_suffix_uses_label_boundary_and_ascii_case_folding() {
    let rules = vec![
        RoutingRule {
            name: "suffix-example".into(),
            condition: RoutingCondition {
                domain_suffix: vec!["Example.COM".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("proxy".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
        RoutingRule {
            name: "suffix-leading-dot".into(),
            condition: RoutingCondition {
                domain_suffix: vec![".cn".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("cn".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
        RoutingRule {
            name: "exact-and-glob-case".into(),
            condition: RoutingCondition {
                domain: vec!["Exact.TEST".into(), "*.GLOB.test".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("glob".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
        RoutingRule {
            name: "keyword-case".into(),
            condition: RoutingCondition {
                domain_keyword: vec!["KeyWord".into()],
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple("kw".into()),
            priority: 0,
            must: false,
            mark: 0,
        },
    ];
    let router = Router::new(&rules, "direct").unwrap();
    let domain_conn = |d: &str| ConnectionInfo {
        domain: Some(d.to_owned()),
        ..make_conn(None, None)
    };

    // Label-boundary suffix matching.
    assert_eq!(router.route(&domain_conn("example.com")), "proxy");
    assert_eq!(router.route(&domain_conn("sub.example.com")), "proxy");
    assert_eq!(router.route(&domain_conn("SUB.EXAMPLE.COM")), "proxy");
    assert_eq!(router.route(&domain_conn("notexample.com")), "direct");

    // Leading dot suffixes remain supported with label boundaries.
    assert_eq!(router.route(&domain_conn("site.CN")), "cn");
    assert_eq!(router.route(&domain_conn("notcn")), "direct");

    // Case-insensitive exact, glob, and keyword matching.
    assert_eq!(router.route(&domain_conn("exact.test")), "glob");
    assert_eq!(router.route(&domain_conn("api.glob.TEST")), "glob");
    assert_eq!(router.route(&domain_conn("my.keyword.org")), "kw");
}

#[test]
fn multi_field_invert_negates_full_conjunction() {
    let rules = vec![RoutingRule {
        name: "invert-combo".into(),
        condition: RoutingCondition {
            domain_suffix: vec!["a.com".into()],
            port: vec!["443".into()],
            invert: true,
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    let router = Router::new(&rules, "direct").unwrap();
    assert!(router.compiled_routes()[0].invert);

    let domain_conn = |d: &str, port: u16| ConnectionInfo {
        domain: Some(d.to_owned()),
        dst_port: port,
        ..make_conn(None, None)
    };

    // NOT(a.com AND 443): only (a.com, 443) falls through to direct.
    let a_443 = domain_conn("a.com", 443);
    assert_eq!(router.route(&a_443), "direct");

    let a_80 = domain_conn("a.com", 80);
    assert_eq!(router.route(&a_80), "proxy");

    let b_443 = domain_conn("b.com", 443);
    assert_eq!(router.route(&b_443), "proxy");

    // Canonical multi-field `not` remains NOT(a) AND NOT(b).
    let canonical = vec![RoutingRule {
        name: "not-combo".into(),
        condition: RoutingCondition {
            not: honk_config::routing::RoutingNotCondition {
                domain_suffix: vec!["a.com".into()],
                port: vec!["443".into()],
                ..Default::default()
            },
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    let router = Router::new(&canonical, "direct").unwrap();
    assert!(!router.compiled_routes()[0].invert);
    assert_eq!(router.route(&a_443), "direct");
    assert_eq!(router.route(&a_80), "direct");
    assert_eq!(router.route(&b_443), "direct");
    let b_80 = domain_conn("b.com", 80);
    assert_eq!(router.route(&b_80), "proxy");

    // Single-field invert folds to condition.not so eBPF fast path stays intact.
    let single = vec![RoutingRule {
        name: "single-invert".into(),
        condition: RoutingCondition {
            port: vec!["443".into()],
            invert: true,
            ..Default::default()
        },
        outbound: RoutingOutbound::Simple("proxy".into()),
        priority: 0,
        must: false,
        mark: 0,
    }];
    let router = Router::new(&single, "direct").unwrap();
    assert!(!router.compiled_routes()[0].invert);
    assert!(router.compiled_routes()[0].conditions[0].not);
}

#[test]
fn explicit_direct_clash_mode_rule_is_mode_exempt() {
    let modes = ["Rule", "Global", "Direct"].map(String::from);
    let must = |mode: &str, outbound: &str, invert: bool| {
        let mut routing = honk_config::routing::RoutingConfig::default();
        routing.rules = vec![RoutingRule {
            name: "mode".into(),
            condition: RoutingCondition {
                clash_mode: vec![mode.into()],
                invert,
                ..Default::default()
            },
            outbound: RoutingOutbound::Simple(outbound.into()),
            priority: 0,
            must: false,
            mark: 0,
        }];
        let router = Router::from_config_with_modes(&routing, &modes).unwrap();
        router.compiled_routes()[0].action.must
    };
    assert!(must("Direct", "proxy", false));
    assert!(must("direct", "proxy", false));
    assert!(!must("Direct", "proxy", true));
    assert!(!must("Rule", "proxy", false));
    // Direct mode never changes these, and `must` would take their DNS away from honk.
    assert!(!must("Direct", "direct", false));
    assert!(!must("Direct", "block", false));
}

#[test]
fn top_level_logical_rules_evaluate_and_or_nested_and_invert() {
    let raw = r#"{
        "rules": [
            {
                "type": "logical",
                "mode": "and",
                "rules": [
                    { "domain_suffix": ["example.com"] },
                    { "port": [443] }
                ],
                "outbound": "proxy"
            },
            {
                "type": "logical",
                "mode": "or",
                "rules": [
                    { "network": "udp", "port": 53 },
                    {
                        "type": "logical",
                        "mode": "and",
                        "rules": [
                            { "domain": ["special.test"] },
                            { "port": [80], "invert": true }
                        ]
                    }
                ],
                "outbound": "block"
            },
            {
                "type": "logical",
                "mode": "or",
                "invert": true,
                "rules": [
                    { "domain_suffix": ["direct.test"] },
                    { "port": [22] }
                ],
                "outbound": "fallback_proxy"
            }
        ],
        "final": "direct"
    }"#;
    let routing: honk_config::routing::RoutingConfig = serde_json::from_str(raw).unwrap();
    let router = Router::from_config(&routing).unwrap();

    // 1. AND logical rule: both domain_suffix and port 443 required.
    let hit_and = ConnectionInfo {
        domain: Some("api.example.com".into()),
        dst_port: 443,
        ..Default::default()
    };
    assert_eq!(router.route(&hit_and), "proxy");

    // 2. OR logical rule: UDP:53 matches first branch -> block.
    let hit_udp53 = ConnectionInfo {
        protocol: "udp",
        dst_port: 53,
        ..Default::default()
    };
    assert_eq!(router.route(&hit_udp53), "block");

    // 3. Nested AND inside OR with child invert: special.test:8443 -> block,
    //    while special.test:80 misses child invert and falls through to rule 3.
    let hit_nested = ConnectionInfo {
        domain: Some("special.test".into()),
        dst_port: 8443,
        ..Default::default()
    };
    assert_eq!(router.route(&hit_nested), "block");

    let miss_nested = ConnectionInfo {
        domain: Some("special.test".into()),
        dst_port: 80,
        ..Default::default()
    };
    assert_eq!(router.route(&miss_nested), "fallback_proxy");

    // 4. Outer invert on OR rule: port 22 or direct.test fails inverted OR -> final direct.
    let hit_direct = ConnectionInfo {
        domain: Some("a.direct.test".into()),
        dst_port: 80,
        ..Default::default()
    };
    assert_eq!(router.route(&hit_direct), "direct");
}

#[test]
fn top_level_process_path_package_regex_and_domain_is_ech_rules_match() {
    let config: honk_config::routing::RoutingConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            { "process_path": ["/usr/bin/curl"], "outbound": "direct" },
            { "process_path_regex": ["^/opt/corp/.*"], "outbound": "corp" },
            { "package_name_regex": ["^com\\.example\\..+"], "outbound": "app" },
            { "domain_is_ech": true, "outbound": "ech_proxy" }
        ],
        "final": "fallback"
    }))
    .unwrap();
    let router = Router::from_config(&config).unwrap();

    assert_eq!(
        router.route(&ConnectionInfo {
            process_path: Some("/usr/bin/curl".into()),
            ..Default::default()
        }),
        "direct"
    );
    assert_eq!(
        router.route(&ConnectionInfo {
            process_path: Some("/opt/corp/agent".into()),
            ..Default::default()
        }),
        "corp"
    );
    assert_eq!(
        router.route(&ConnectionInfo {
            package_name: Some("com.example.chat".into()),
            ..Default::default()
        }),
        "app"
    );
    assert_eq!(
        router.route(&ConnectionInfo {
            domain_is_ech: true,
            ..Default::default()
        }),
        "ech_proxy"
    );
    assert_eq!(router.route(&ConnectionInfo::default()), "fallback");
}

#[test]
fn top_level_interface_name_user_and_client_rules_match() {
    let config: honk_config::routing::RoutingConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            { "interface_name": ["eth0"], "outbound": "lan_out" },
            { "user": ["alice"], "outbound": "alice_out" },
            { "client": ["chromium"], "outbound": "browser_out" }
        ],
        "final": "fallback"
    }))
    .unwrap();
    let router = Router::from_config(&config).unwrap();

    assert_eq!(
        router.route(&ConnectionInfo {
            interface_name: Some("eth0".into()),
            ..Default::default()
        }),
        "lan_out"
    );
    assert_eq!(
        router.route(&ConnectionInfo {
            user: Some("alice".into()),
            ..Default::default()
        }),
        "alice_out"
    );
    assert_eq!(
        router.route(&ConnectionInfo {
            client: Some("chromium".into()),
            ..Default::default()
        }),
        "browser_out"
    );
    assert_eq!(router.route(&ConnectionInfo::default()), "fallback");
}

#[test]
fn network_state_rules_compare_with_the_host() {
    let decide = |rule: serde_json::Value| {
        let mut rule = rule;
        rule["outbound"] = "hit".into();
        let config = serde_json::json!({ "rules": [rule], "final": "miss" });
        let config: honk_config::routing::RoutingConfig = serde_json::from_value(config).unwrap();
        let router = Router::from_config(&config).unwrap();
        router.route(&ConnectionInfo::default()) == "hit"
    };
    let ssid = |names: &[&str]| serde_json::json!({ "wifi_ssid": names });
    let address = |nets: &[&str]| serde_json::json!({ "default_interface_address": nets });

    let host = ["192.168.7.5/24", "2001:db8::5/64"].map(|net| net.parse().unwrap());
    honk_platform::network::pin(Some("Home"), &host);
    assert!(decide(ssid(&["Office", "Home"])));
    assert!(!decide(ssid(&["home"])));
    for (nets, hit) in [
        (&["192.168.0.0/16"][..], true),
        (&["192.168.7.200"], true),
        (&["192.168.8.0/24"], false),
        (&["10.0.0.0/8"], false),
        (&["192.168.7.0/24", "2001:db8::/32"], true),
        (&["192.168.7.0/24", "10.0.0.0/8"], false),
    ] {
        assert_eq!(decide(address(nets)), hit, "{nets:?}");
    }
    assert!(!decide(
        serde_json::json!({ "wifi_ssid": "Home", "invert": true })
    ));
    assert!(!decide(
        serde_json::json!({ "wifi_ssid": "Home", "default_interface_address": "10.0.0.0/8" })
    ));

    honk_platform::network::pin(None, &[]);
    assert!(!decide(ssid(&["Home"])));
    assert!(decide(
        serde_json::json!({ "not": { "wifi_ssid": "Home" } })
    ));
    assert!(!decide(address(&["0.0.0.0/0"])));
}

#[test]
fn sniffed_protocol_rules_match_all_six_udp_l7_protocols() {
    let config: honk_config::routing::RoutingConfig = serde_json::from_value(serde_json::json!({
        "rules": [
            { "network": "udp", "protocol": "quic", "outbound": "quic_out" },
            { "protocol": ["stun"], "outbound": "stun_out" },
            { "protocol": ["dtls"], "outbound": "dtls_out" },
            { "protocol": ["ntp"], "outbound": "ntp_out" },
            { "protocol": ["bittorrent"], "outbound": "bt_out" },
            { "protocol": ["dns"], "outbound": "dns_out" }
        ],
        "final": "fallback"
    }))
    .unwrap();
    let router = Router::from_config(&config).unwrap();

    for (proto, expected) in [
        ("quic", "quic_out"),
        ("stun", "stun_out"),
        ("dtls", "dtls_out"),
        ("ntp", "ntp_out"),
        ("bittorrent", "bt_out"),
        ("dns", "dns_out"),
    ] {
        assert_eq!(
            router.route(&ConnectionInfo {
                protocol: "udp",
                sniffed_protocol: Some(proto),
                ..Default::default()
            }),
            expected,
            "sniffed_protocol={proto}"
        );
    }

    // L4+L7 conjunction (`network: udp` + `protocol: quic`) must NOT match TCP.
    assert_eq!(
        router.route(&ConnectionInfo {
            protocol: "tcp",
            sniffed_protocol: Some("quic"),
            ..Default::default()
        }),
        "fallback"
    );
    // Absent sniffed_protocol falls through to fallback.
    assert_eq!(
        router.route(&ConnectionInfo {
            protocol: "udp",
            sniffed_protocol: None,
            ..Default::default()
        }),
        "fallback"
    );
}

#[test]
fn unmatchable_protocol_errors_at_router_load() {
    for unsupported in ["smtp", "bogus"] {
        let config: honk_config::routing::RoutingConfig =
            serde_json::from_value(serde_json::json!({
                "rules": [
                    { "protocol": [unsupported], "outbound": "proxy" }
                ],
                "final": "direct"
            }))
            .unwrap();
        let err = Router::from_config(&config).expect_err(&format!(
            "protocol {unsupported:?} must fail closed at load"
        ));
        assert!(
            err.to_string().contains("unsupported routing protocol"),
            "unexpected error for {unsupported:?}: {err:#}"
        );
    }
}

fn sniff_router(rules: serde_json::Value) -> Router {
    let config: honk_config::routing::RoutingConfig =
        serde_json::from_value(serde_json::json!({ "rules": rules, "final": "fallback" })).unwrap();
    Router::from_config(&config).unwrap()
}

fn sniffed_flow(dst: &str, port: u16, protocol: &'static str, domain: &str) -> ConnectionInfo {
    ConnectionInfo {
        dst_ip: dst.parse().unwrap(),
        dst_port: port,
        protocol: "tcp",
        sniffed_protocol: Some(protocol),
        domain: Some(domain.into()),
        sniffed_by_rule: true,
        ..Default::default()
    }
}

fn unsniffed(dst: &str, port: u16) -> ConnectionInfo {
    ConnectionInfo {
        dst_ip: dst.parse().unwrap(),
        dst_port: port,
        protocol: "tcp",
        ..Default::default()
    }
}

#[test]
fn sniffed_tcp_protocols_match_protocol_rules() {
    let router = sniff_router(serde_json::json!([
        { "protocol": "tls", "outbound": "tls" },
        { "protocol": "http", "outbound": "http" },
        { "protocol": "ssh", "outbound": "ssh" },
        { "protocol": "rdp", "outbound": "rdp" }
    ]));
    for protocol in ["tls", "http", "ssh", "rdp"] {
        let conn = ConnectionInfo {
            protocol: "tcp",
            sniffed_protocol: Some(protocol),
            ..Default::default()
        };
        assert_eq!(router.route(&conn), protocol);
    }
}

#[test]
fn without_sniff_rules_every_flow_is_sniffed_for_everything() {
    let router = sniff_router(serde_json::json!([{ "port": 443, "outbound": "a" }]));
    let plan = router
        .sniff_plan(&unsniffed("192.0.2.1", 443), None)
        .unwrap();
    assert_eq!(plan, SniffPlan::ALL);
    assert!(plan.wants_all() && plan.wants("tls") && !plan.wants("smtp"));
}

#[test]
fn a_policy_without_sniffable_conditions_never_sniffs_userspace_flows() {
    for (rules, expected) in [
        (serde_json::json!([]), false),
        (serde_json::json!([{ "port": 443, "outbound": "a" }]), false),
        (
            serde_json::json!([{ "domain": ["a.example"], "outbound": "a" }]),
            true,
        ),
        (
            serde_json::json!([{ "protocol": "quic", "outbound": "a" }]),
            true,
        ),
        (serde_json::json!([{ "action": "sniff" }]), true),
    ] {
        let router = sniff_router(rules.clone());
        assert_eq!(router.may_sniff_userspace(), expected, "{rules}");
    }
}

#[test]
fn a_flow_routed_above_the_sniff_rule_is_never_sniffed() {
    let router = sniff_router(serde_json::json!([
        { "ip_cidr": "10.0.0.0/8", "outbound": "lan" },
        { "domain": "a.example", "outbound": "early" },
        { "action": "sniff", "sniffer": ["tls", "http"], "timeout": "50ms" },
        { "domain": "a.example", "outbound": "late" }
    ]));
    assert_eq!(router.sniff_plan(&unsniffed("10.1.1.1", 443), None), None);

    let plan = router
        .sniff_plan(&unsniffed("192.0.2.1", 443), None)
        .unwrap();
    assert_eq!(plan.timeout, Some(std::time::Duration::from_millis(50)));
    assert!(plan.wants("tls") && plan.wants("http") && !plan.wants("quic"));
    assert!(plan.by_rule && plan.after_domain_rules && !plan.wants_all());

    // Rules above the sniff rule do not see the name; a name known without sniffing they do.
    let mut conn = sniffed_flow("192.0.2.1", 443, "tls", "a.example");
    assert_eq!(router.route(&conn), "late");
    conn.sniffed_by_rule = false;
    assert_eq!(router.route(&conn), "early");

    // Nor does the sniff rule hide the name that DNS answered the address for.
    conn = sniffed_flow("192.0.2.1", 443, "tls", "b.example");
    conn.dns_name = Some("a.example".into());
    assert_eq!(router.route(&conn), "early");
    conn.sniffed_protocol = None;
    conn.domain = conn.dns_name.clone();
    assert_eq!(router.route(&conn), "early");
}

#[test]
fn sniff_rule_conditions_decide_which_flows_are_sniffed() {
    let router = sniff_router(serde_json::json!([
        { "action": "sniff", "port": 443, "sniffer": "tls", "timeout": "50ms" },
        { "domain": "a.example", "outbound": "first" },
        { "action": "sniff", "network": "tcp", "sniffer": "http", "timeout": "80ms" },
        { "domain": "a.example", "outbound": "second" }
    ]));
    let both = router
        .sniff_plan(&unsniffed("192.0.2.1", 443), None)
        .unwrap();
    assert_eq!(both.timeout, Some(std::time::Duration::from_millis(80)));
    assert!(both.wants("tls") && both.wants("http"));
    let one = router
        .sniff_plan(&unsniffed("192.0.2.1", 80), None)
        .unwrap();
    assert!(one.wants("http") && !one.wants("tls"));
    let mut udp = unsniffed("192.0.2.1", 80);
    udp.protocol = "udp";
    assert_eq!(router.sniff_plan(&udp, None), None);

    // A fact is visible from the rule that looked for its protocol.
    let tls = sniffed_flow("192.0.2.1", 443, "tls", "a.example");
    assert_eq!(router.route(&tls), "first");
    let http = sniffed_flow("192.0.2.1", 443, "http", "a.example");
    assert_eq!(router.route(&http), "second");
}

#[test]
fn sniff_rules_follow_rule_priority() {
    let router = sniff_router(serde_json::json!([
        { "action": "sniff", "priority": 5 },
        { "ip_cidr": "10.0.0.0/8", "outbound": "late", "priority": 9 },
        { "ip_cidr": "10.0.0.0/16", "outbound": "early", "priority": 1 }
    ]));
    assert_eq!(router.sniff_plan(&unsniffed("10.0.1.1", 443), None), None);
    assert!(
        router
            .sniff_plan(&unsniffed("10.9.1.1", 443), None)
            .is_some()
    );
}

#[test]
fn sniff_rules_change_the_policy_fingerprint() {
    let fingerprint = |sniff: serde_json::Value| {
        sniff_router(serde_json::json!([{ "port": 1, "outbound": "a" }, sniff]))
            .policy_fingerprint()
    };
    let base = fingerprint(serde_json::json!({ "action": "sniff" }));
    for other in [
        serde_json::json!({ "action": "sniff", "sniffer": "tls" }),
        serde_json::json!({ "action": "sniff", "timeout": "50ms" }),
        serde_json::json!({ "action": "sniff", "port": 443 }),
        serde_json::json!({ "action": "sniff", "priority": 0, "network": "udp" }),
    ] {
        assert_ne!(fingerprint(other.clone()), base, "{other}");
    }
}

#[test]
fn process_name_in_a_sniff_rule_needs_process_lookup() {
    let router = sniff_router(serde_json::json!([
        { "action": "sniff", "process_name": "curl" }
    ]));
    assert!(router.uses_process_name());
}

#[test]
fn a_rule_set_of_names_is_a_domain_fact() {
    let router = Router::from_config(
        &serde_json::from_value(serde_json::json!({
            "rule_set": [
                { "tag": "names", "type": "inline",
                  "rules": [{ "domain_suffix": ["a.test"] }, { "domain_keyword": ["ads"] }] },
                { "tag": "more", "type": "inline", "rules": [{ "domain_regex": ["^b\\."] }] },
                { "tag": "mixed", "type": "inline",
                  "rules": [{ "domain_suffix": ["a.test"], "ip_cidr": ["192.0.2.0/24"] }] },
                { "tag": "ports", "type": "inline",
                  "rules": [{ "domain_suffix": ["a.test"], "port": [443] }] },
                { "tag": "inverted", "type": "inline",
                  "rules": [{ "domain_suffix": ["a.test"], "invert": true }] }
            ],
            "rules": [
                { "rule_set": ["names", "more"], "outbound": "names" },
                { "rule_set": ["more", "names"], "port": 80, "outbound": "same" },
                { "rule_set": "mixed", "outbound": "mixed" },
                { "rule_set": "ports", "outbound": "ports" },
                { "rule_set": "inverted", "outbound": "inverted" }
            ],
            "final": "final"
        }))
        .unwrap(),
    )
    .unwrap();
    let ids: Vec<_> = router
        .compiled_routes()
        .iter()
        .map(|route| match &route.conditions[0].predicate {
            CompiledPredicate::RuleSet { domain_id, .. } => *domain_id,
            _ => None,
        })
        .collect();
    assert_eq!(ids[0], Some(0));
    assert_eq!(ids[2..], [None, None, None]);
    assert_eq!(router.domain_predicate_count(), 1);

    let address = ConnectionInfo::default();
    for (domain, hit) in [("x.a.test", true), ("b.test", true), ("c.test", false)] {
        let facts = router.domain_bitmap(domain).unwrap();
        let matched = router.route_full_with_domain_bitmap(&address, Some(&facts));
        assert_eq!(
            matched.is_some_and(|hit| hit.action.outbound == "names"),
            hit,
            "{domain}"
        );
    }
}

#[test]
fn names_in_a_mixed_rule_set_match_from_dns_facts() {
    let router = Router::from_config(
        &serde_json::from_value(serde_json::json!({
            "rule_set": [{ "tag": "mixed", "type": "inline", "rules": [
                { "domain_suffix": ["a.test"] },
                { "ip_cidr": ["192.0.2.0/24"] },
                { "domain_suffix": ["b.test"], "port": [443] },
                { "domain_suffix": ["c.test"], "invert": true, "port": [1] }
            ] }],
            "rules": [
                { "type": "logical", "mode": "and", "outbound": "logical",
                  "rules": [{ "rule_set": "mixed" }, { "port": 80 }] },
                { "rule_set": "mixed", "port": 81, "outbound": "plain" }
            ],
            "final": "final"
        }))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(router.domain_predicate_count(), 1);
    let facts = |domain| router.domain_bitmap(domain).unwrap();
    assert_eq!(facts("x.a.test").bitmap[0], 1);
    assert_eq!(facts("b.test").bitmap[0], 0, "needs the port too");
    assert_eq!(
        facts("other.test").bitmap[0],
        0,
        "inverted rules are no fact"
    );
    for (port, outbound) in [(80, "logical"), (81, "plain")] {
        let flow = ConnectionInfo {
            dst_ip: "198.51.100.1".parse().unwrap(),
            dst_port: port,
            ..Default::default()
        };
        let route = |domain| {
            router
                .route_full_with_domain_bitmap(&flow, Some(&facts(domain)))
                .map(|hit| hit.action.outbound.clone())
        };
        assert_eq!(route("x.a.test").as_deref(), Some(outbound));
    }
}

#[test]
fn rule_sets_take_only_the_domain_predicates_left_over() {
    let sets: Vec<_> = (0..200)
        .map(|n| {
            serde_json::json!({ "tag": format!("s{n}"), "type": "inline",
                "rules": [{ "domain": [format!("s{n}.test")] }] })
        })
        .collect();
    let rules: Vec<_> = (0..200)
        .map(|n| serde_json::json!({ "rule_set": format!("s{n}"), "outbound": format!("s{n}") }))
        .chain((0..100).map(
            |n| serde_json::json!({ "domain": format!("d{n}.test"), "outbound": format!("d{n}") }),
        ))
        .collect();
    let router = Router::from_config(
        &serde_json::from_value(
            serde_json::json!({ "rule_set": sets, "rules": rules, "final": "final" }),
        )
        .unwrap(),
    )
    .expect("rule sets never exhaust the domain predicates");
    assert_eq!(router.domain_predicate_count(), 256);
    for name in ["s0", "s199", "d99"] {
        let conn = ConnectionInfo {
            domain: Some(format!("{name}.test")),
            ..Default::default()
        };
        assert_eq!(router.route(&conn), name);
    }
}

#[test]
fn inline_rule_set_contents_change_the_policy_fingerprint() {
    let fingerprint = |suffix: &str| {
        Router::from_config(
            &serde_json::from_value(serde_json::json!({
                "rule_set": [{ "tag": "s", "type": "inline",
                               "rules": [{ "domain_suffix": [suffix] }] }],
                "rules": [{ "rule_set": "s", "outbound": "a" }]
            }))
            .unwrap(),
        )
        .unwrap()
        .policy_fingerprint()
    };
    assert_eq!(fingerprint("a.test"), fingerprint("a.test"));
    assert_ne!(fingerprint("a.test"), fingerprint("b.test"));
}

#[test]
fn a_userspace_flow_is_sniffed_only_when_a_rule_it_can_match_needs_it() {
    let quic = serde_json::json!({ "protocol": "quic", "outbound": "a" });
    let elsewhere = serde_json::json!({
        "domain_suffix": ["example.com"], "port": [8443], "outbound": "a"
    });
    let not_tls = serde_json::json!({ "protocol": "tls", "invert": true, "outbound": "a" });
    let by_port = serde_json::json!({ "port": [443], "outbound": "a" });
    let name = serde_json::json!({ "domain_suffix": ["example.com"], "outbound": "a" });
    for (rules, protocol, sniffed) in [
        (serde_json::json!([quic]), "udp", true),
        (serde_json::json!([quic]), "tcp", false),
        (serde_json::json!([elsewhere]), "tcp", false),
        (serde_json::json!([not_tls]), "tcp", true),
        (serde_json::json!([by_port, name]), "tcp", false),
        (serde_json::json!([name, by_port]), "tcp", true),
        (serde_json::json!([elsewhere, name]), "tcp", true),
    ] {
        let conn = ConnectionInfo {
            dst_port: 443,
            protocol,
            ..Default::default()
        };
        let plan = sniff_router(rules.clone()).userspace_sniff_plan(&conn);
        assert_eq!(plan.is_some(), sniffed, "{protocol} {rules}");
    }

    // A proxy request is sniffed only by a sniff rule.
    let conn = ConnectionInfo {
        dst_port: 443,
        inbound_type: Some("mixed".into()),
        ..Default::default()
    };
    for (rules, sniffed) in [
        (serde_json::json!([name]), false),
        (serde_json::json!([{ "action": "sniff" }, name]), true),
    ] {
        let plan = sniff_router(rules.clone()).userspace_sniff_plan(&conn);
        assert_eq!(plan.is_some(), sniffed, "{rules}");
    }
}

fn named_flow(domain: &str) -> ConnectionInfo {
    ConnectionInfo {
        domain: Some(domain.into()),
        dst_port: 443,
        ..Default::default()
    }
}

#[test]
fn a_resolve_rule_is_reached_only_by_flows_not_routed_above_it() {
    let router = sniff_router(serde_json::json!([
        { "domain": "early.example", "outbound": "early" },
        { "action": "resolve", "domain_suffix": "example", "server": "dns" },
        { "ip_cidr": ["192.0.2.0/24"], "outbound": "found" },
        { "action": "resolve" }
    ]));
    assert!(!router.has_sniff_rules() && router.has_resolve_rules());
    assert!(
        router
            .next_resolve(&named_flow("early.example"), 0)
            .is_none()
    );

    let mut conn = named_flow("late.example");
    let (index, rule) = router.next_resolve(&conn, 0).unwrap();
    assert_eq!((index, rule.server()), (0, Some("dns")));
    let both = ["198.51.100.1", "192.0.2.1"].map(|ip| ip.parse().unwrap());
    conn.resolved.push(rule.found(both.to_vec()));
    assert_eq!(router.route(&conn), "found");
    assert_eq!(dial_addrs(&conn.resolved), Some(&both[..]));
    // The first answer decides the flow, so the second rule is not reached.
    assert!(router.next_resolve(&conn, 1).is_none());

    let (index, rule) = router.next_resolve(&named_flow("late.test"), 0).unwrap();
    assert_eq!((index, rule.server()), (1, None));
}

#[test]
fn resolved_addresses_reach_rule_sets_and_negated_conditions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lan.json");
    std::fs::write(
        &path,
        r#"{ "version": 3, "rules": [{ "ip_cidr": ["192.0.2.0/24"] }] }"#,
    )
    .unwrap();
    let foreign = dir.path().join("foreign.json");
    std::fs::write(
        &foreign,
        r#"{ "version": 3, "rules": [{ "ip_cidr": ["203.0.113.0/24"], "invert": true }] }"#,
    )
    .unwrap();
    let config: honk_config::routing::RoutingConfig = serde_json::from_value(serde_json::json!({
        "rule_set": [
            { "tag": "lan", "type": "local", "format": "source", "path": path },
            { "tag": "foreign", "type": "local", "format": "source", "path": foreign }
        ],
        "rules": [
            { "action": "resolve", "route_only": true },
            { "rule_set": "lan", "outbound": "set" },
            { "ip_version": 6, "outbound": "v6" },
            { "rule_set": "foreign", "port": 443, "network": "udp", "outbound": "foreign" },
            { "not": { "ip_cidr": ["198.51.100.0/24"] }, "outbound": "elsewhere" }
        ],
        "final": "fallback"
    }))
    .unwrap();
    let router = Router::from_config(&config).unwrap();
    for (addrs, outbound) in [
        (&["203.0.113.1", "192.0.2.1"][..], "set"),
        (&["203.0.113.1"], "elsewhere"),
        (&["2001:db8::1", "203.0.113.1"], "v6"),
        (&["203.0.113.1", "198.51.100.1"], "fallback"),
    ] {
        let mut conn = named_flow("a.example");
        let (_, rule) = router.next_resolve(&conn, 0).unwrap();
        let addrs = addrs.iter().map(|ip| ip.parse().unwrap()).collect();
        conn.resolved.push(rule.found(addrs));
        assert_eq!(router.route(&conn), outbound, "{:?}", conn.resolved);
        // The set's inverted item misses when any address is in its range.
        conn.protocol = "udp";
        assert_ne!(router.route(&conn), "foreign", "{:?}", conn.resolved);
        assert_eq!(dial_addrs(&conn.resolved), None);
    }
}

#[test]
fn resolve_rules_change_the_policy_fingerprint() {
    let fingerprint = |rule: serde_json::Value| {
        sniff_router(serde_json::json!([{ "port": 1, "outbound": "a" }, rule])).policy_fingerprint()
    };
    let base = fingerprint(serde_json::json!({ "action": "resolve" }));
    for other in [
        serde_json::json!({ "action": "sniff" }),
        serde_json::json!({ "action": "resolve", "route_only": true }),
        serde_json::json!({ "action": "resolve", "server": "dns" }),
        serde_json::json!({ "action": "resolve", "port": 443 }),
        serde_json::json!({ "action": "resolve", "priority": 0, "network": "udp" }),
    ] {
        assert_ne!(fingerprint(other.clone()), base, "{other}");
    }
}

#[test]
fn an_unresolved_preferred_by_does_not_compile() {
    let own = serde_json::json!({ "preferred_by": "wg", "port": "22", "outbound": "direct" });
    let nested = serde_json::json!({
        "type": "logical", "mode": "or", "outbound": "direct",
        "rules": [{ "port": "80" }, { "preferred_by": "wg", "port": "22" }]
    });
    for rule in [own, nested] {
        let rule: RoutingRule = serde_json::from_value(rule).unwrap();
        let error = Router::new(&[rule], "direct").unwrap_err();
        assert!(error.to_string().contains("preferred_by"), "{error}");
    }
}
