//! Batch 3 alignment golden tests (#61 endpoint parity: WireGuard / Tailscale / MASQUE).

use honk_config::Config;
use honk_config::endpoint::{EndpointConfig, EndpointType};

const WG_PRIV: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
const WG_PUB: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";
const WG_PSK: &str = "AwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwM=";

#[test]
fn wireguard_accepts_sing_box_client_only_and_peer_spellings() {
    let json = format!(
        r#"{{
            "endpoints": [{{
                "tag": "wg-client",
                "type": "wireguard",
                "address": ["10.66.0.2/32", "fd00:66::2/128"],
                "private_key": "{WG_PRIV}",
                "peers": [{{
                    "public_key": "{WG_PUB}",
                    "pre_shared_key": "{WG_PSK}",
                    "address": "wg.example.com",
                    "port": 51820,
                    "allowed_ips": ["0.0.0.0/0", "::/0"],
                    "persistent_keepalive_interval": 25
                }}]
            }}]
        }}"#
    );
    let cfg = Config::from_json_str(&json).expect("parse sing-box WireGuard client-only config");
    assert_eq!(cfg.endpoints.len(), 1);
    cfg.endpoints[0]
        .validate()
        .expect("client-only WireGuard with domain peer and sing-box aliases must validate");
    let EndpointConfig::WireGuard(wg) = &cfg.endpoints[0] else {
        panic!("expected WireGuard endpoint");
    };
    assert_eq!(wg.listen_addr().unwrap().port(), 0);
    assert_eq!(
        wg.peers[0].effective_endpoint().as_deref(),
        Some("wg.example.com:51820")
    );
    assert_eq!(wg.peers[0].preshared_key.as_deref(), Some(WG_PSK));
    assert_eq!(wg.peers[0].persistent_keepalive, Some(25));
}

#[test]
fn wireguard_rejects_invalid_allowed_ips_and_malformed_peer_endpoint() {
    let bad_cidr = format!(
        r#"{{
            "endpoints": [{{
                "tag": "wg-bad-cidr",
                "type": "wireguard",
                "address": ["10.66.0.2/32"],
                "private_key": "{WG_PRIV}",
                "peers": [{{
                    "public_key": "{WG_PUB}",
                    "allowed_ips": ["not-a-cidr"]
                }}]
            }}]
        }}"#
    );
    let cfg = Config::from_json_str(&bad_cidr).expect("deserialize");
    let err = cfg.endpoints[0]
        .validate()
        .expect_err("invalid allowed_ips must fail");
    assert!(err.contains("allowed_ips"), "{err}");

    let bad_ep = format!(
        r#"{{
            "endpoints": [{{
                "tag": "wg-bad-ep",
                "type": "wireguard",
                "address": ["10.66.0.2/32"],
                "private_key": "{WG_PRIV}",
                "peers": [{{
                    "public_key": "{WG_PUB}",
                    "endpoint": "no-port-here"
                }}]
            }}]
        }}"#
    );
    let cfg = Config::from_json_str(&bad_ep).expect("deserialize");
    let err = cfg.endpoints[0]
        .validate()
        .expect_err("malformed peer endpoint must fail");
    assert!(err.contains("endpoint"), "{err}");
}

#[test]
fn wireguard_unsupported_sing_box_fields_emit_actionable_errors() {
    for field in [
        r#""system": true"#,
        r#""name": "wg0""#,
        r#""tcp_congestion_control": "bbr""#,
        r#""udp_timeout": "5m""#,
        r#""workers": 4"#,
        r#""on_demand": true"#,
    ] {
        let json = format!(
            r#"{{"endpoints":[{{"tag":"wg","type":"wireguard","address":["10.0.0.2/32"],"private_key":"{WG_PRIV}",{field},"peers":[{{"public_key":"{WG_PUB}"}}]}}]}}"#
        );
        let err = Config::from_json_str(&json)
            .expect_err(&format!("expected actionable error for {field}"));
        let msg = err.to_string();
        assert!(msg.contains("endpoints[1]."), "{msg}");
        assert!(
            msg.contains("unsupported sing-box WireGuard option"),
            "{msg}"
        );
    }

    let reserved = format!(
        r#"{{"endpoints":[{{"tag":"wg","type":"wireguard","address":["10.0.0.2/32"],"private_key":"{WG_PRIV}","peers":[{{"public_key":"{WG_PUB}","reserved":[1,2,3]}}]}}]}}"#
    );
    let err = Config::from_json_str(&reserved).expect_err("reserved must fail with hint");
    assert!(err.to_string().contains("reserved"), "{err}");
}

#[test]
fn tailscale_accepts_aliases_and_emits_actionable_errors_for_unsupported_fields() {
    let ok_json = r#"{
        "endpoints": [{
            "tag": "ts-home",
            "type": "tailscale",
            "taildrop_directory": "/tmp/taildrop",
            "ssh_server": { "enabled": true }
        }]
    }"#;
    let cfg = Config::from_json_str(ok_json).expect("tailscale aliases must parse");
    let ts = cfg.tailscales().next().expect("tailscale");
    assert!(ts.ssh);
    assert_eq!(ts.taildrop_dir.as_deref(), Some("/tmp/taildrop"));

    for flag in ["disable_pty", "disable_sftp", "disable_forwarding"] {
        let bad_ssh = format!(
            r#"{{"endpoints":[{{"tag":"ts","type":"tailscale","ssh_server":{{"enabled":true,"{flag}":true}}}}]}}"#
        );
        let err = Config::from_json_str(&bad_ssh).expect_err("ssh disable_* must fail closed");
        assert!(err.to_string().contains(flag), "{err}");
    }

    for (field, expected_hint) in [
        (r#""state_directory": "/var/lib/ts""#, "<data_dir>/state/"),
        (r#""exit_node_allow_lan_access": true"#, "routing rules"),
        (r#""listen_port": 41641"#, "automatically"),
        (
            r#""relay_server_static_endpoints": ["1.2.3.4:40000"]"#,
            "relay_server_port",
        ),
        (r#""system_interface_mtu": 1280"#, "honk-tailscale"),
        (r#""udp_timeout": "5m""#, "honk-tailscale"),
        (r#""tcp_congestion_control": "bbr""#, "remove"),
        (r#""on_demand": true"#, "remove"),
    ] {
        let json = format!(r#"{{"endpoints":[{{"tag":"ts","type":"tailscale",{field}}}]}}"#);
        let err = Config::from_json_str(&json)
            .expect_err(&format!("expected actionable error for {field}"));
        let msg = err.to_string();
        assert!(msg.contains(expected_hint), "{msg}");
    }
}

#[test]
fn masque_allowed_routes_validates_non_overlapping_and_rejects_unsupported_fields() {
    let ok = r#"{
        "endpoints": [{
            "tag": "mq",
            "type": "masque-server",
            "listen": "0.0.0.0:443",
            "address": ["172.16.0.1/24"],
            "tls": {"certificate_path": "/tmp/c.pem", "key_path": "/tmp/k.pem"},
            "users": [
                {"username": "u1", "password": "p1", "address": ["172.16.0.2/32"], "allowed_routes": ["10.1.0.0/16"]},
                {"username": "u2", "password": "p2", "address": ["172.16.0.3/32"], "allowed_routes": ["10.2.0.0/16"]}
            ]
        }]
    }"#;
    let cfg = Config::from_json_str(ok).expect("parse masque with allowed_routes");
    assert_eq!(cfg.endpoints[0].kind(), EndpointType::Masque);
    cfg.endpoints[0]
        .validate()
        .expect("disjoint allowed_routes must validate");

    let overlap = r#"{
        "endpoints": [{
            "tag": "mq",
            "type": "masque-server",
            "listen": "0.0.0.0:443",
            "address": ["172.16.0.1/24"],
            "tls": {"certificate_path": "/tmp/c.pem", "key_path": "/tmp/k.pem"},
            "users": [
                {"username": "u1", "password": "p1", "allowed_routes": ["10.1.0.0/16"]},
                {"username": "u2", "password": "p2", "allowed_routes": ["10.1.2.0/24"]}
            ]
        }]
    }"#;
    let cfg = Config::from_json_str(overlap).expect("deserialize");
    let err = cfg.endpoints[0]
        .validate()
        .expect_err("overlapping allowed_routes across users must fail closed");
    assert!(err.contains("overlaps"), "{err}");

    let unsupported = r#"{
        "endpoints": [{
            "tag": "mq",
            "type": "masque-server",
            "listen": "0.0.0.0:443",
            "address": ["172.16.0.1/24"],
            "version": 1,
            "tls": {"certificate_path": "/tmp/c.pem", "key_path": "/tmp/k.pem"}
        }]
    }"#;
    let err = Config::from_json_str(unsupported).expect_err("version must fail with hint");
    assert!(err.to_string().contains("RFC 9484"), "{err}");
}

#[test]
fn unsupported_sing_box_endpoint_types_emit_actionable_diagnostics() {
    let mc = r#"{"endpoints":[{"tag":"mc","type":"masque-client"}]}"#;
    let err = Config::from_json_str(mc).expect_err("masque-client in endpoints must fail");
    assert!(err.to_string().contains("outbounds"), "{err}");

    let ovpn = r#"{"endpoints":[{"tag":"ovpn","type":"openvpn-client"}]}"#;
    let err = Config::from_json_str(ovpn).expect_err("openvpn-client must fail");
    assert!(
        err.to_string().contains("supported endpoint types"),
        "{err}"
    );
}

#[test]
fn group_include_exclude_aliases_and_interval_warning() {
    use honk_config::{config::ConfigSeed, diagnostic::DiagnosticSources};
    use serde::de::DeserializeSeed;

    let json = r#"{
        "outbounds": [
            {
                "tag": "auto",
                "type": "urltest",
                "include": "HK|SG",
                "exclude": "expire",
                "interval": "3m"
            }
        ]
    }"#;
    let mut diagnostics = Vec::new();
    let config = ConfigSeed {
        diagnostics: &mut diagnostics,
        source: DiagnosticSources::new(None).root(),
    }
    .deserialize(&mut serde_json::Deserializer::from_str(json))
    .expect("group aliases and interval must parse");
    let group = config.groups().next().expect("urltest group");
    assert_eq!(group.filter.as_deref(), Some("HK|SG"));
    assert_eq!(group.exclude_filter.as_deref(), Some("expire"));
    assert_eq!(group.check_interval, Some(180));
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == "ignored-group-field" && d.setting.to_string().contains("interval")),
        "expected ignored-group-field warning for group interval, got: {diagnostics:?}"
    );
}

#[test]
fn unused_experimental_runtime_fields_emit_structured_warnings() {
    use honk_config::{config::ConfigSeed, diagnostic::DiagnosticSources};
    use serde::de::DeserializeSeed;

    let json = r#"{
        "experimental": {
            "runtime": {
                "fallback_resolver": "1.1.1.1:53",
                "relay_idle_timeout_secs": 120
            }
        }
    }"#;
    let mut diagnostics = Vec::new();
    ConfigSeed {
        diagnostics: &mut diagnostics,
        source: DiagnosticSources::new(None).root(),
    }
    .deserialize(&mut serde_json::Deserializer::from_str(json))
    .expect("unused runtime fields must still parse");
    for field in ["fallback_resolver", "relay_idle_timeout_secs"] {
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == "ignored-experimental-field"
                    && d.setting.to_string().contains(field)),
            "expected ignored-experimental-field warning for {field}, got: {diagnostics:?}"
        );
    }
}

#[test]
fn route_default_domain_match_strategy_emits_structured_warning() {
    use honk_config::{config::ConfigSeed, diagnostic::DiagnosticSources};
    use serde::de::DeserializeSeed;

    let json = r#"{
        "route": {
            "default_domain_match_strategy": "prefer_fqdn"
        }
    }"#;
    let mut diagnostics = Vec::new();
    ConfigSeed {
        diagnostics: &mut diagnostics,
        source: DiagnosticSources::new(None).root(),
    }
    .deserialize(&mut serde_json::Deserializer::from_str(json))
    .expect("default_domain_match_strategy must still parse");
    assert!(
        diagnostics.iter().any(|d| d.code == "ignored-route-field"
            && d.setting
                .to_string()
                .contains("default_domain_match_strategy")),
        "expected ignored-route-field warning, got: {diagnostics:?}"
    );
}

#[test]
fn provider_update_interval_parses_zero_as_manual_and_rejects_invalid_strings() {
    let manual = r#"{
        "providers": [{
            "tag": "sub-manual",
            "url": "https://example.com/sub.txt",
            "update_interval": "0s"
        }]
    }"#;
    let cfg = Config::from_json_str(manual).expect("0s update_interval must parse as manual (0)");
    assert_eq!(cfg.subscriptions[0].update_interval, 0);

    let invalid = r#"{
        "providers": [{
            "tag": "sub-bad",
            "url": "https://example.com/sub.txt",
            "update_interval": "not-a-duration"
        }]
    }"#;
    assert!(
        Config::from_json_str(invalid).is_err(),
        "invalid update_interval string must fail instead of silently defaulting to 24h"
    );
}

#[test]
fn duplicate_group_member_emits_warning_and_deduplicates() {
    use honk_config::{config::ConfigSeed, diagnostic::DiagnosticSources};
    use serde::de::DeserializeSeed;

    let json = r#"{
        "outbounds": [
            { "type": "direct", "tag": "direct" },
            {
                "tag": "auto",
                "type": "selector",
                "outbounds": ["direct", "direct"]
            }
        ]
    }"#;
    let mut diagnostics = Vec::new();
    let config = ConfigSeed {
        diagnostics: &mut diagnostics,
        source: DiagnosticSources::new(None).root(),
    }
    .deserialize(&mut serde_json::Deserializer::from_str(json))
    .expect("duplicate member warns rather than hard-failing");
    let group = config.groups().find(|g| g.name == "auto").unwrap();
    assert_eq!(group.outbounds, vec!["direct"]);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == "duplicate-group-member"),
        "expected duplicate-group-member warning, got: {diagnostics:?}"
    );
}
