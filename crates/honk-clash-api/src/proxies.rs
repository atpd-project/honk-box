//! Proxy and rule provider documents.

use honk_config::Config;
use honk_group::alive::AliveDialerSet;
use honk_group::group::GroupManager;
use honk_outbound::runtime::OutboundRuntimeRegistry;
use honk_sing_api::proxies::build_node_proxy_info;

/// Each group is exposed as a proxy provider holding its members — the
/// minimal provider document dashboards (zashboard/Metacubexd) render. Nested
/// sub-groups appear under their own tag (their representative leaf
/// supplies the delay history), matching the `all` member list.
pub(crate) fn proxy_providers(
    config: &Config,
    gm: &GroupManager,
    alive_set: &AliveDialerSet,
    registry: &OutboundRuntimeRegistry,
) -> serde_json::Value {
    let mut providers = serde_json::Map::new();

    let nodes = config.nodes_vec();
    for group in config.groups() {
        let members = gm.delay_test_members(&group.name);
        // Skip empty groups (e.g. subscription-less groups at startup).
        if members.is_empty() {
            continue;
        }
        let proxies: Vec<serde_json::Value> = members
            .iter()
            .map(|(tag, leaf)| {
                let mut info = build_node_proxy_info(leaf, &nodes, alive_set, registry);
                info["name"] = serde_json::Value::String(tag.clone());
                info
            })
            .collect();
        providers.insert(
            group.name.clone(),
            serde_json::json!({
                "name": group.name,
                "type": "Proxy",
                "vehicleType": "Compatible",
                "updatedAt": null,
                "proxies": proxies,
            }),
        );
    }

    serde_json::json!({"providers": providers})
}

pub(crate) fn build_rule_provider_info(
    rs: &honk_config::routing::RuleSetConfig,
) -> serde_json::Value {
    let vehicle = if rs.kind.eq_ignore_ascii_case("remote") {
        "HTTP"
    } else if rs.kind.eq_ignore_ascii_case("local") {
        "File"
    } else {
        "Inline"
    };
    let updated_at = jiff::Timestamp::now().to_string();
    serde_json::json!({
        "name": rs.tag,
        "type": "Rule",
        "vehicleType": vehicle,
        "behavior": "classical",
        "format": rs.format,
        "ruleCount": rs.rules.len(),
        "updatedAt": updated_at,
    })
}

pub(crate) fn rule_providers(config: &Config) -> serde_json::Value {
    let providers: serde_json::Map<_, _> = config
        .routing
        .rule_set
        .iter()
        .map(|rs| (rs.tag.clone(), build_rule_provider_info(rs)))
        .collect();
    serde_json::json!({"providers": providers})
}
