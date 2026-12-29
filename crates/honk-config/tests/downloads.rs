//! sing-box spellings of rule-set and provider downloads.

use honk_config::Config;

fn parse(value: serde_json::Value) -> Config {
    Config::from_json_str(&value.to_string()).unwrap()
}

fn check_error(value: serde_json::Value) -> String {
    Config::check_sing_box_strict(&value.to_string())
        .unwrap_err()
        .to_string()
}

#[test]
fn a_rule_set_with_several_tags_becomes_one_rule_set_per_tag() {
    let config = parse(serde_json::json!({"route": {"rule_set": [
        {"tag": ["geosite/cn", "geoip/cn"], "type": "remote", "url": "https://192.0.2.1/{tag}.json?raw=1",
         "path": "cache/{tag}.json", "http_client": {"detour": "direct"}},
        {"tag": ["one"], "rules": [{"domain": ["a.example"]}]}
    ]}}));
    let sets = &config.routing.rule_set;
    let tags: Vec<_> = sets.iter().map(|set| set.tag.as_str()).collect();
    assert_eq!(tags, ["geosite/cn", "geoip/cn", "one"]);
    assert_eq!(sets[0].url, sets[1].url);
    assert_eq!(sets[1].format, "source");
    assert_eq!(sets[1].download_detour, "direct");
    assert_eq!(sets[2].kind, "inline");
    let again = Config::from_json_str(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(again.routing.rule_set, config.routing.rule_set);

    for broken in [
        serde_json::json!({"type": "remote", "url": "https://192.0.2.1/a.srs"}),
        serde_json::json!({"type": "remote", "url": "https://192.0.2.1/{tag}.srs", "path": "one.srs"}),
        serde_json::json!({"type": "local", "path": "a.srs"}),
        serde_json::json!({"rules": []}),
    ] {
        let mut rule_set = broken;
        rule_set["tag"] = serde_json::json!(["a", "b"]);
        let error = check_error(serde_json::json!({"route": {"rule_set": [rule_set]}}));
        assert!(error.contains("{tag} placeholder"), "{error}");
    }
    assert!(
        check_error(serde_json::json!({"route": {"rule_set": [{"tag": [], "rules": []}]}}))
            .contains("tag must not be empty")
    );
}

#[test]
fn an_http_client_supplies_the_detour_of_a_provider() {
    let config = |provider: serde_json::Value| {
        let mut entry =
            serde_json::json!({"type": "remote", "tag": "p", "url": "https://192.0.2.1/sub"});
        entry
            .as_object_mut()
            .unwrap()
            .extend(provider.as_object().unwrap().clone());
        serde_json::json!({
            "outbounds": [{"type": "direct", "tag": "out"}],
            "http_clients": [{"tag": "hc", "detour": "out"}],
            "providers": [entry]
        })
    };
    for (provider, detour) in [
        (serde_json::json!({"http_client": "hc"}), "direct"),
        (
            serde_json::json!({"http_client": {"detour": "out"}}),
            "direct",
        ),
        (serde_json::json!({"http_client": {}}), ""),
        (
            serde_json::json!({"http_client": "hc", "download_detour": "routing"}),
            "routing",
        ),
    ] {
        let raw = config(provider);
        Config::check_sing_box_strict(&raw.to_string()).unwrap();
        assert_eq!(parse(raw).subscriptions[0].download_detour, detour);
    }
    let undeclared = check_error(config(serde_json::json!({"http_client": "nope"})));
    assert!(
        undeclared.contains("undeclared http_clients tag"),
        "{undeclared}"
    );
    let headers = check_error(config(serde_json::json!({"http_client": {"headers": {}}})));
    assert!(headers.contains("only 'detour'"), "{headers}");
}

#[test]
fn override_dialer_is_validated() {
    let config = |dialer: serde_json::Value| {
        serde_json::json!({
            "outbounds": [{"type": "socks", "tag": "front", "server": "192.0.2.2", "server_port": 1080}],
            "providers": [{"type": "remote", "tag": "p", "url": "https://192.0.2.1/sub", "override_dialer": dialer}]
        })
    };
    Config::check_sing_box_strict(
        &config(serde_json::json!({"detour": "front", "connect_timeout": "3s"})).to_string(),
    )
    .unwrap();
    for (dialer, reason) in [
        (
            serde_json::json!({"detour": "missing"}),
            "must name a proxy outbound",
        ),
        (
            serde_json::json!({"connect_timeout": "soon"}),
            "positive duration",
        ),
        (
            serde_json::json!({"network_strategy": "fallback"}),
            "unknown configuration field",
        ),
    ] {
        let error = check_error(config(dialer));
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn a_domain_resolver_names_a_dns_server_that_can_be_asked() {
    let config = |resolver: &serde_json::Value| {
        serde_json::json!({
            "dns": {"servers": [
                {"type": "udp", "tag": "plain", "server": "192.0.2.53"},
                {"type": "https", "tag": "pinned", "server": "192.0.2.54", "detour": "direct"},
                {"type": "udp", "tag": "proxied", "server": "192.0.2.55", "detour": "front"},
                {"type": "hosts", "tag": "table", "predefined": {"a.example": "192.0.2.1"}}
            ]},
            "outbounds": [{"type": "socks", "tag": "front", "server": "front.example", "server_port": 1080}],
            "providers": [{"type": "remote", "tag": "p", "url": "https://192.0.2.1/sub",
                "override_dialer": {"domain_resolver": resolver}}]
        })
    };
    let on_outbound = |resolver: &serde_json::Value| {
        let mut config = config(resolver);
        config["outbounds"][0]["domain_resolver"] = resolver.clone();
        config["providers"] = serde_json::json!([]);
        config
    };
    for resolver in [
        serde_json::json!("plain"),
        serde_json::json!("pinned"),
        serde_json::json!({"server": "plain", "strategy": "ipv4_only", "disable_cache": true, "client_subnet": ""}),
        serde_json::json!(""),
    ] {
        for config in [config(&resolver), on_outbound(&resolver)] {
            Config::check_sing_box_strict(&config.to_string())
                .unwrap_or_else(|error| panic!("{resolver}: {error}"));
        }
    }
    for (resolver, reason) in [
        (serde_json::json!("missing"), "must name a dns server"),
        (serde_json::json!("table"), "must name a dns server"),
        (
            serde_json::json!({"strategy": "ipv4_only"}),
            "domain_resolver.server",
        ),
        (
            serde_json::json!({"server": "plain", "strategy": "ipv5"}),
            "not a dns strategy",
        ),
        (
            serde_json::json!({"server": "plain", "rewrite_ttl": 60}),
            "not implemented",
        ),
    ] {
        for config in [config(&resolver), on_outbound(&resolver)] {
            let error = check_error(config);
            assert!(error.contains(reason), "{resolver}: {error}");
        }
    }

    // Only the outbound that the server itself is reached through cannot use it.
    let proxied = serde_json::json!("proxied");
    Config::check_sing_box_strict(&config(&proxied).to_string()).unwrap();
    let error = check_error(on_outbound(&proxied));
    assert!(error.contains("need its answer first"), "{error}");
    let through = |members: serde_json::Value| {
        let mut config = config(&proxied);
        config["dns"]["servers"][2]["detour"] = "group".into();
        config["outbounds"] = serde_json::json!([
            {"type": "socks", "tag": "front", "server": "front.example", "server_port": 1080, "domain_resolver": "proxied"},
            {"type": "socks", "tag": "back", "server": "192.0.2.3", "server_port": 1080},
            {"type": "selector", "tag": "inner", "outbounds": ["front"]},
            {"type": "selector", "tag": "group", "outbounds": members}
        ]);
        config
    };
    Config::check_sing_box_strict(&through(serde_json::json!(["inner", "back"])).to_string())
        .unwrap();
    let error = check_error(through(serde_json::json!(["inner"])));
    assert!(error.contains("need its answer first"), "{error}");
    let with_back = |key: &str, value: serde_json::Value| {
        let mut config = through(serde_json::json!(["back"]));
        config["outbounds"][1][key] = value;
        config
    };
    // Its front needs the answer, or its name is looked up by the same server.
    for config in [
        with_back("detour", "front".into()),
        with_back("server", "Front.example.".into()),
    ] {
        let error = check_error(config);
        assert!(error.contains("need its answer first"), "{error}");
    }
    // Behind a detour the name is not looked up here.
    let mut unused = through(serde_json::json!(["front"]));
    unused["outbounds"][0]["detour"] = "back".into();
    Config::check_sing_box_strict(&unused.to_string()).unwrap();

    let typo = config(&serde_json::json!({"server": "plain", "stratgy": "ipv4_only"}));
    assert_eq!(
        honk_config::config::unknown_sing_box_keys(&typo),
        ["providers[1].override_dialer.domain_resolver.stratgy"]
    );
    assert!(Config::from_json_str(&typo.to_string()).is_err());
}

#[test]
fn a_provider_path_is_a_local_source_or_the_first_nodes_of_a_remote_one() {
    let config = parse(serde_json::json!({"providers": [
        {"type": "local", "tag": "a", "path": "nodes.json"},
        {"type": "remote", "tag": "b", "url": "https://192.0.2.1/sub", "path": "cache.json"}
    ]}));
    config.validate().unwrap();
    assert_eq!(config.subscriptions[0].url, "nodes.json");
    assert!(!config.subscriptions[0].cache);
    assert_eq!(config.subscriptions[1].initial_path, "cache.json");
    let again = Config::from_json_str(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(again.subscriptions, config.subscriptions);

    for broken in [
        serde_json::json!({"type": "local", "tag": "a"}),
        serde_json::json!({"type": "local", "tag": "a", "url": "https://192.0.2.1/"}),
        serde_json::json!({"type": "local", "tag": "a", "path": "a.json", "url": "https://192.0.2.1/"}),
        serde_json::json!({"type": "inline", "tag": "a", "url": "https://192.0.2.1/"}),
        serde_json::json!({"type": "remote", "tag": "a", "path": "a.json"}),
    ] {
        let config = parse(serde_json::json!({"providers": [broken.clone()]}));
        assert!(config.validate().is_err(), "{broken}");
    }
}
