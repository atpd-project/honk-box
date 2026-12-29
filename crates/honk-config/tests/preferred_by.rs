use honk_config::Config;
use honk_config::routing::{LogicalMode, RoutingCondition};

const KEY: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

fn load(tailscale: &str, rule: serde_json::Value) -> Result<RoutingCondition, String> {
    let mut rule = rule;
    rule["outbound"] = "direct".into();
    let peer = |ips: &[&str]| {
        serde_json::json!({
            "public_key": KEY, "address": "192.0.2.1", "port": 51820, "allowed_ips": ips
        })
    };
    let mut ts = serde_json::json!({ "type": "tailscale", "tag": "ts" });
    if !tailscale.is_empty() {
        ts[tailscale] = true.into();
    }
    let config = serde_json::json!({
        "endpoints": [
            {
                "type": "wireguard", "tag": "wg", "address": ["10.9.0.2/32"], "private_key": KEY,
                "peers": [peer(&["10.9.0.0/24"]), peer(&["fd09::/64"])]
            },
            ts
        ],
        "route": { "rules": [rule], "final": "direct" }
    });
    let config = Config::from_json_str(&config.to_string()).map_err(|e| e.to_string())?;
    config.validate().map_err(|e| e.to_string())?;
    Ok(config.routing.rules[0].condition.clone())
}

#[test]
fn preferred_by_becomes_the_addresses_of_the_endpoints() {
    let condition = load(
        "",
        serde_json::json!({ "preferred_by": "wg", "port": "22" }),
    )
    .unwrap();
    assert_eq!(condition.ip, ["10.9.0.0/24", "fd09::/64"]);
    assert_eq!(condition.port, ["22"]);
    assert!(condition.preferred_by.is_empty());

    let condition = load(
        "",
        serde_json::json!({ "preferred_by": ["ts", "wg"], "invert": true }),
    )
    .unwrap();
    assert_eq!(
        condition.ip,
        [
            "100.64.0.0/10",
            "fd7a:115c:a1e0::/48",
            "10.9.0.0/24",
            "fd09::/64"
        ]
    );
    assert!(condition.invert);
}

#[test]
fn preferred_by_narrows_the_addresses_a_rule_lists() {
    let condition = load(
        "",
        serde_json::json!({ "preferred_by": "wg", "ip_cidr": "10.9.0.7/32", "invert": true }),
    )
    .unwrap();
    assert_eq!(condition.logical_mode, Some(LogicalMode::And));
    assert!(condition.invert && condition.ip.is_empty());
    let lists: Vec<_> = condition
        .logical_rules
        .iter()
        .map(|child| (child.ip.clone(), child.invert))
        .collect();
    assert_eq!(
        lists,
        [
            (vec!["10.9.0.7/32".to_owned()], false),
            (
                vec!["10.9.0.0/24".to_owned(), "fd09::/64".to_owned()],
                false
            )
        ]
    );
}

#[test]
fn preferred_by_is_refused_where_the_addresses_are_unknown() {
    let logical = serde_json::json!({
        "type": "logical", "mode": "or", "rules": [{ "preferred_by": "wg" }, { "preferred_by": "ts" }]
    });
    assert!(load("", logical.clone()).is_ok());
    for (tailscale, rule) in [
        ("accept_routes", serde_json::json!({ "preferred_by": "ts" })),
        ("accept_routes", logical),
        ("", serde_json::json!({ "preferred_by": ["wg", "other"] })),
        ("", serde_json::json!({ "preferred_by": "direct" })),
    ] {
        let error = load(tailscale, rule.clone()).expect_err(&rule.to_string());
        assert!(error.contains("preferred_by"), "{error}");
    }
    let negated = serde_json::json!({ "port": "22", "not": { "preferred_by": "wg" } });
    assert!(load("", negated).is_err());
}
