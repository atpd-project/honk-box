#[derive(Debug, PartialEq, Eq)]
pub enum ClashRuleDisplay {
    Simple {
        rule_type: &'static str,
        payload: String,
    },
    Match,
}

impl ClashRuleDisplay {
    pub fn rule_type(&self) -> &'static str {
        match self {
            Self::Simple { rule_type, .. } => rule_type,
            Self::Match => "match",
        }
    }

    pub fn payload(&self) -> &str {
        match self {
            Self::Simple { payload, .. } => payload,
            Self::Match => "",
        }
    }
}

pub(super) fn clash_api_rule_type(kind: &'static str) -> &'static str {
    match kind {
        "suffix" => "domain-suffix",
        "keyword" => "domain-keyword",
        "regex" => "domain-regex",
        "dip" => "ip-cidr",
        "src_ip" => "src-ip-cidr",
        "dport" => "dst-port",
        "sport" => "src-port",
        "process" => "process-name",
        "smac" => "src-mac",
        "ip_version" => "ip-version",
        "clash_mode" => "clash-mode",
        "inbound_type" => "inbound-type",
        "auth_user" => "auth-user",
        "user_id" => "user-id",
        "android_user" => "android-user",
        "package_name" => "package-name",
        "process_path" => "process-path",
        "process_path_regex" => "process-path-regex",
        "package_name_regex" => "package-name-regex",
        "interface_name" => "interface-name",
        "rule_set" => "rule-set",
        "wifi_ssid" => "wifi-ssid",
        "default_interface_address" => "default-interface-address",
        other => other,
    }
}
