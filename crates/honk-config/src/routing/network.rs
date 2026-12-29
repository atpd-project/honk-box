//! Conditions on the network the host is in, and the private address ranges.

use serde::{Deserialize, Serialize};

use super::deser_string_or_list;

/// `wifi_ssid` and `default_interface_address`: every flow gets the same answer.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkCondition {
    /// Names of the connected Wi-Fi network, any of which matches.
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    pub wifi_ssid: Vec<String>,
    /// Prefixes, each of which must overlap an address of the default interface.
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_string_or_list"
    )]
    pub default_interface_address: Vec<String>,
}

impl NetworkCondition {
    pub(super) fn is_empty(&self) -> bool {
        self.wifi_ssid.is_empty() && self.default_interface_address.is_empty()
    }
}

const PRIVATE_IP_CIDRS: &[&str] = &[
    "10.0.0.0/8",
    "100.64.0.0/10",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "::1/128",
    "fc00::/7",
    "fe80::/10",
];

pub(super) fn add_private_ranges(cidrs: &mut Vec<String>) {
    for cidr in PRIVATE_IP_CIDRS {
        if !cidrs.iter().any(|listed| listed == cidr) {
            cidrs.push((*cidr).to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::routing::{RoutingRule, unknown_rule_keys};

    #[test]
    fn network_conditions_keep_their_sing_box_names() {
        let raw = serde_json::json!({
            "wifi_ssid": "Home",
            "not": { "default_interface_address": ["10.0.0.0/8", "fd00::/8"] },
            "outbound": "proxy"
        });
        assert!(unknown_rule_keys(&raw).is_empty());
        let rule: RoutingRule = serde_json::from_value(raw).unwrap();
        assert_eq!(rule.condition.network_state.wifi_ssid, ["Home"]);
        assert_eq!(
            rule.condition.not.network_state.default_interface_address,
            ["10.0.0.0/8", "fd00::/8"]
        );
        let written = serde_json::to_value(&rule).unwrap();
        assert_eq!(written["wifi_ssid"], serde_json::json!(["Home"]));
        assert_eq!(
            serde_json::from_value::<RoutingRule>(written).unwrap(),
            rule
        );
        let unknown = serde_json::json!({ "wifi_ssid": "Home", "wifi_bssid": "x" });
        assert_eq!(unknown_rule_keys(&unknown), ["wifi_bssid"]);
    }
}
