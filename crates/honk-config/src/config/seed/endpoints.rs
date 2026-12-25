use crate::diagnostic::{DetailedDiagnostic, SettingPath, SourceRef};

pub(super) fn parse_endpoints_with_diagnostics(
    raw_endpoints: Vec<serde_json::Value>,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) -> Result<Vec<crate::endpoint::EndpointConfig>, (usize, &'static str, &'static str)> {
    let mut out = Vec::with_capacity(raw_endpoints.len());
    for (idx, mut item) in raw_endpoints.into_iter().enumerate() {
        let Some(obj) = item.as_object_mut() else {
            return Err((idx, "", "endpoint entry must be a JSON object"));
        };
        let ep_type = obj
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        match ep_type.as_str() {
            "masque-client" => {
                return Err((
                    idx,
                    "type",
                    "MASQUE client is configured under 'outbounds' with '\"type\": \"masque\"', not under 'endpoints'",
                ));
            }
            "ikev2-client" | "ikev2-server" | "sstp-client" | "sstp-server" | "openconnect"
            | "openvpn-client" | "openvpn-server" => {
                return Err((
                    idx,
                    "type",
                    "endpoint type is not supported by honk (supported endpoint types: wireguard, masque, tailscale)",
                ));
            }
            "wireguard" | "wg" => {
                const UNSUPPORTED_WG: &[(&str, &str)] = &[
                    (
                        "system",
                        "unsupported sing-box WireGuard option 'system'; honk runs userspace gotatun WireGuard — remove 'system'",
                    ),
                    (
                        "name",
                        "unsupported sing-box WireGuard option 'name'; honk does not create a named host WG interface — remove 'name'",
                    ),
                    (
                        "tcp_congestion_control",
                        "unsupported sing-box WireGuard option 'tcp_congestion_control'; remove 'tcp_congestion_control'",
                    ),
                    (
                        "udp_timeout",
                        "unsupported sing-box WireGuard option 'udp_timeout'; remove 'udp_timeout'",
                    ),
                    (
                        "udp_mapping",
                        "unsupported sing-box WireGuard option 'udp_mapping'; remove 'udp_mapping'",
                    ),
                    (
                        "udp_filtering",
                        "unsupported sing-box WireGuard option 'udp_filtering'; remove 'udp_filtering'",
                    ),
                    (
                        "udp_nat_max",
                        "unsupported sing-box WireGuard option 'udp_nat_max'; remove 'udp_nat_max'",
                    ),
                    (
                        "workers",
                        "unsupported sing-box WireGuard option 'workers'; worker count is managed automatically — remove 'workers'",
                    ),
                    (
                        "on_demand",
                        "unsupported sing-box WireGuard option 'on_demand'; on-demand dialing is not supported — remove 'on_demand'",
                    ),
                ];
                for &(field, msg) in UNSUPPORTED_WG {
                    if obj.contains_key(field) {
                        return Err((idx, field, msg));
                    }
                }
                if let Some(peers) = obj.get("peers").and_then(serde_json::Value::as_array) {
                    for peer in peers {
                        if peer.get("reserved").is_some() {
                            return Err((
                                idx,
                                "peers",
                                "WireGuard peer 'reserved' bytes are not supported on endpoints yet; remove 'reserved' or use a wireguard/masque outbound",
                            ));
                        }
                    }
                }
            }
            "tailscale" | "ts" => {
                if let Some(ssh_val) = obj.remove("ssh_server") {
                    match ssh_val {
                        serde_json::Value::Bool(enabled) => {
                            obj.insert("ssh".to_owned(), serde_json::Value::Bool(enabled));
                        }
                        serde_json::Value::Object(ref map) => {
                            const SSH_FLAGS: &[(&str, &str)] = &[
                                (
                                    "disable_pty",
                                    "Tailscale ssh_server.disable_pty=true is not implemented yet; set 'ssh': false to fail closed or remove 'disable_pty'",
                                ),
                                (
                                    "disable_sftp",
                                    "Tailscale ssh_server.disable_sftp=true is not implemented yet; set 'ssh': false to fail closed or remove 'disable_sftp'",
                                ),
                                (
                                    "disable_forwarding",
                                    "Tailscale ssh_server.disable_forwarding=true is not implemented yet; set 'ssh': false to fail closed or remove 'disable_forwarding'",
                                ),
                            ];
                            for &(flag, msg) in SSH_FLAGS {
                                if map.get(flag).and_then(serde_json::Value::as_bool) == Some(true)
                                {
                                    return Err((idx, "ssh_server", msg));
                                }
                            }
                            let enabled = map
                                .get("enabled")
                                .and_then(serde_json::Value::as_bool)
                                .unwrap_or(false);
                            obj.insert("ssh".to_owned(), serde_json::Value::Bool(enabled));
                        }
                        _ => {
                            return Err((
                                idx,
                                "ssh_server",
                                "Tailscale 'ssh_server' must be a boolean or object {enabled}",
                            ));
                        }
                    }
                }
                if obj.remove("state_directory").is_some() {
                    diagnostics.push(DetailedDiagnostic::warning(
                        "ignored-endpoint-field",
                        source.clone(),
                        SettingPath::new("endpoints")
                            .index(idx + 1)
                            .field("state_directory"),
                        crate::diagnostic::SafeValue::Redacted,
                        "Tailscale 'state_directory' has no effect: honk-box keeps Tailscale state in <data_dir>/state/honk.db; this key is ignored",
                    ));
                }
                const UNSUPPORTED_TS: &[(&str, &str)] = &[
                    (
                        "exit_node_allow_lan_access",
                        "unsupported sing-box Tailscale option 'exit_node_allow_lan_access'; LAN bypass with exit_node is controlled by routing rules — remove 'exit_node_allow_lan_access'",
                    ),
                    (
                        "listen_port",
                        "unsupported sing-box Tailscale option 'listen_port'; Tailscale UDP bind port is chosen automatically — remove 'listen_port'",
                    ),
                    (
                        "relay_server_static_endpoints",
                        "unsupported sing-box Tailscale option 'relay_server_static_endpoints'; only 'relay_server_port' is supported — remove 'relay_server_static_endpoints'",
                    ),
                    (
                        "system_interface_mtu",
                        "unsupported sing-box Tailscale option 'system_interface_mtu'; MTU is managed by honk-tailscale — remove 'system_interface_mtu'",
                    ),
                    (
                        "udp_timeout",
                        "unsupported sing-box Tailscale option 'udp_timeout'; UDP timeout is managed by honk-tailscale — remove 'udp_timeout'",
                    ),
                    (
                        "tcp_congestion_control",
                        "unsupported sing-box Tailscale option 'tcp_congestion_control'; remove 'tcp_congestion_control'",
                    ),
                    (
                        "on_demand",
                        "unsupported sing-box Tailscale option 'on_demand'; on-demand mode is not supported — remove 'on_demand'",
                    ),
                ];
                for &(field, msg) in UNSUPPORTED_TS {
                    if obj.contains_key(field) {
                        return Err((idx, field, msg));
                    }
                }
            }
            "masque" | "masque-server" => {
                const UNSUPPORTED_MQ: &[(&str, &str)] = &[
                    (
                        "version",
                        "unsupported sing-box MASQUE server option 'version'; honk MASQUE server uses RFC 9484 HTTP/3 — remove 'version'",
                    ),
                    (
                        "h3_congestion_control",
                        "unsupported sing-box MASQUE server option 'h3_congestion_control'; remove 'h3_congestion_control'",
                    ),
                    (
                        "tcp_congestion_control",
                        "unsupported sing-box MASQUE server option 'tcp_congestion_control'; remove 'tcp_congestion_control'",
                    ),
                    (
                        "system",
                        "unsupported sing-box MASQUE server option 'system'; honk runs userspace MASQUE server — remove 'system'",
                    ),
                    (
                        "name",
                        "unsupported sing-box MASQUE server option 'name'; remove 'name'",
                    ),
                    (
                        "udp_mapping",
                        "unsupported sing-box MASQUE server option 'udp_mapping'; remove 'udp_mapping'",
                    ),
                    (
                        "udp_filtering",
                        "unsupported sing-box MASQUE server option 'udp_filtering'; remove 'udp_filtering'",
                    ),
                    (
                        "udp_nat_max",
                        "unsupported sing-box MASQUE server option 'udp_nat_max'; remove 'udp_nat_max'",
                    ),
                ];
                for &(field, msg) in UNSUPPORTED_MQ {
                    if obj.contains_key(field) {
                        return Err((idx, field, msg));
                    }
                }
            }
            _ => {}
        }
        let parsed: crate::endpoint::EndpointConfig = serde_json::from_value(item)
            .map_err(|_| (idx, "", "invalid endpoint configuration fields"))?;
        out.push(parsed);
    }
    Ok(out)
}
