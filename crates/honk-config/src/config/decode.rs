use super::*;

struct DecodeLocation {
    line: Option<usize>,
    byte_column: Option<usize>,
    reason: Option<&'static str>,
}

pub(super) fn parse_json_str_direct(
    content: &str,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: SourceRef,
) -> Result<Config, DetailedConfigError> {
    let diagnostic_start = diagnostics.len();
    let mut track = Track::new();
    let seed = RawConfigSeed {
        diagnostics,
        source: source.clone(),
    };
    let cleaned = crate::jsonc::strip_jsonc(content);
    let mut decoder = serde_json::Deserializer::from_str(&cleaned);
    let result = seed
        .deserialize(PathDeserializer::new(&mut decoder, &mut track))
        .and_then(|config| decoder.end().map(|_| config))
        .map_err(|error| DecodeLocation {
            line: (error.line() != 0).then_some(error.line()),
            byte_column: (error.column() != 0).then_some(error.column()),
            reason: Some(safe_json_reason(&error)),
        });
    let config = match result {
        Ok(config) => config,
        Err(location) => {
            if let Some(index) = diagnostics[diagnostic_start..]
                .iter()
                .position(|diagnostic| {
                    diagnostic.terminal && diagnostic.severity == crate::diagnostic::Severity::Error
                })
            {
                let mut diagnostic = diagnostics.remove(diagnostic_start + index);
                diagnostic.line = location.line;
                diagnostic.byte_column = location.byte_column;
                return Err(DetailedConfigError {
                    category: ErrorCategory::Validation,
                    diagnostic: Box::new(diagnostic),
                });
            }
            return Err(structured_decode_error(source, track.path(), location));
        }
    };
    Ok(config)
}

pub(crate) fn parse_json_str_detailed(
    content: &str,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: SourceRef,
) -> Result<Config, DetailedConfigError> {
    parse_json_str_direct(content, diagnostics, source)
}

pub(crate) fn parse_json_value_detailed(
    value: serde_json::Value,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: SourceRef,
) -> Result<Config, DetailedConfigError> {
    let diagnostic_start = diagnostics.len();
    let mut track = Track::new();
    let seed = RawConfigSeed {
        diagnostics,
        source: source.clone(),
    };
    let mut config = seed
        .deserialize(PathDeserializer::new(&value, &mut track))
        .map_err(|error| {
            if let Some(index) = diagnostics[diagnostic_start..]
                .iter()
                .position(|diagnostic| {
                    diagnostic.terminal && diagnostic.severity == crate::diagnostic::Severity::Error
                })
            {
                return DetailedConfigError {
                    category: ErrorCategory::Validation,
                    diagnostic: Box::new(diagnostics.remove(diagnostic_start + index)),
                };
            }
            let location = DecodeLocation {
                line: None,
                byte_column: None,
                reason: Some(safe_json_reason(&error)),
            };
            structured_decode_error(source.clone(), track.path(), location)
        })?;
    config.derive_physical_node_ids(&source)?;
    config.resolve_programmatic_groups();
    Ok(config)
}

pub(crate) fn safe_json_reason_pub(error: &serde_json::Error) -> &'static str {
    safe_json_reason(error)
}

pub(super) fn safe_json_reason(error: &serde_json::Error) -> &'static str {
    // Decoder prose is transient. Only these schema-defined reasons may escape.
    let text = error.to_string();
    let reason = text
        .rsplit_once(" at line ")
        .map_or(text.as_str(), |(reason, _)| reason);
    if reason == crate::routing::UNKNOWN_ROUTE_RULE_KEY {
        crate::routing::UNKNOWN_ROUTE_RULE_KEY
    } else if let Some(known) = crate::dns::DNS_RULE_REASONS
        .iter()
        .find(|known| **known == reason)
    {
        known
    } else if let Some(reason) = crate::routing::action_rule_reason(reason)
        .or_else(|| crate::routing::rule_set_reason(reason))
        .or_else(|| crate::subscription::http_client_reason(reason))
    {
        reason
    } else if reason == "expected value" {
        "expected a JSON value"
    } else if reason == "expected ident" {
        "invalid JSON literal"
    } else if reason.starts_with("unknown field `") && reason.ends_with("expected `enabled`") {
        "unknown field; expected enabled"
    } else if reason.starts_with("invalid type:") {
        if reason.ends_with("expected struct Group") {
            "expected a group object"
        } else if reason.ends_with("expected a sequence") {
            "expected a sequence"
        } else {
            "incorrect value type for configuration field"
        }
    } else {
        match error.classify() {
            serde_json::error::Category::Io => "configuration IO failed",
            serde_json::error::Category::Syntax => "invalid JSON syntax",
            serde_json::error::Category::Eof => "incomplete JSON input",
            serde_json::error::Category::Data => "invalid configuration fields",
        }
    }
}

fn structured_decode_error(
    source: SourceRef,
    path: serde_path_to_error::Path,
    location: DecodeLocation,
) -> DetailedConfigError {
    let (setting, entry_index) = setting_from_decode_path(&path);
    let mut error = DetailedConfigError::new(
        ErrorCategory::Parse,
        "invalid-structured-config",
        source,
        setting,
        location.reason.unwrap_or("invalid configuration fields"),
    );
    error.diagnostic.entry_index = entry_index;
    error.diagnostic.line = location.line;
    error.diagnostic.byte_column = location.byte_column;
    error
}

pub(super) fn setting_from_decode_path(
    path: &serde_path_to_error::Path,
) -> (SettingPath, Option<usize>) {
    let mut segments = path.iter();
    let root = match segments.next() {
        Some(Segment::Map { key }) => seed::CONFIG_FIELDS
            .iter()
            .copied()
            .find(|&field| field == key),
        Some(Segment::Seq { index }) => seed::CONFIG_FIELDS.get(*index).copied(),
        _ => None,
    };
    let Some(root) = root else {
        return (SettingPath::new("config"), None);
    };
    let mut setting = SettingPath::new(root);
    let mut entry_index = None;
    let mut field_seen = false;
    for segment in segments {
        match segment {
            Segment::Seq { index }
                if matches!(root, "outbounds" | "inbounds" | "endpoints" | "providers") =>
            {
                let index = index + 1;
                setting = setting.index(index);
                entry_index.get_or_insert(index);
            }
            Segment::Map { key } if !field_seen => {
                let field = match root {
                    "outbounds" if entry_index.is_some() => outbound_schema_field(key),
                    "providers" if entry_index.is_some() => [
                        "id",
                        "tag",
                        "type",
                        "name",
                        "url",
                        "sub_type",
                        "update_interval",
                        "user_agent",
                        "headers",
                        "enabled",
                        "cache",
                        "download_detour",
                        "http_client",
                        "path",
                        "initial_path",
                        "override_dialer",
                        "last_updated",
                        "node_count",
                        "created_at",
                    ]
                    .into_iter()
                    .find(|field| field == key),
                    "log" => [
                        "level",
                        "output",
                        "disabled",
                        "timestamp",
                        "syslog_addr",
                        "syslog_dns_enabled",
                        "syslog_cee_enabled",
                        "syslog_hostname",
                        "syslog_app_name",
                    ]
                    .into_iter()
                    .find(|field| field == key),
                    _ => None,
                };
                let Some(field) = field else {
                    break;
                };
                setting = setting.field(field);
                field_seen = true;
            }
            _ => break,
        }
    }
    (setting, entry_index)
}

pub(super) fn outbound_schema_field(field: &str) -> Option<&'static str> {
    Some(match field {
        "id" => "id",
        "type" => "type",
        "tag" => "tag",
        "server" => "server",
        "server_port" => "server_port",
        "method" => "method",
        "password" => "password",
        "username" => "username",
        "version" => "version",
        "plugin" => "plugin",
        "plugin_opts" => "plugin_opts",
        "uuid" => "uuid",
        "security" => "security",
        "encryption" => "encryption",
        "flow" => "flow",
        "packet_encoding" => "packet_encoding",
        "udp_over_tcp" => "udp_over_tcp",
        "multiplex" => "multiplex",
        "network" => "network",
        "ss_opts" => "ss_opts",
        "transport" => "transport",
        "tls" => "tls",
        "obfs" => "obfs",
        "up_mbps" => "up_mbps",
        "down_mbps" => "down_mbps",
        "server_ports" => "server_ports",
        "hop_interval" => "hop_interval",
        "hop_interval_max" => "hop_interval_max",
        "congestion_control" => "congestion_control",
        "udp_relay_mode" => "udp_relay_mode",
        "udp_over_stream" => "udp_over_stream",
        "zero_rtt_handshake" => "zero_rtt_handshake",
        "heartbeat" => "heartbeat",
        "initial_stream_receive_window" => "initial_stream_receive_window",
        "initial_connection_receive_window" => "initial_connection_receive_window",
        "initial_packet_size" => "initial_packet_size",
        "disable_mtu_discovery" => "disable_mtu_discovery",
        "min_idle_session" => "min_idle_session",
        "idle_session_check_interval" => "idle_session_check_interval",
        "idle_session_timeout" => "idle_session_timeout",
        "padding_scheme" => "padding_scheme",
        "disable_reuse" => "disable_reuse",
        "psk" => "psk",
        "cipher" => "cipher",
        "userkey" => "userkey",
        "mode" => "mode",
        "reuse" => "reuse",
        "obfs_opts" => "obfs_opts",
        "quic_proxy" => "quic_proxy",
        "headers" => "headers",
        "extra_headers" => "extra_headers",
        "http_version" => "http_version",
        "resolve_hostname" => "resolve_hostname",
        "insecure_concurrency" => "insecure_concurrency",
        "padding" => "padding",
        "strict_mode" => "strict_mode",
        "private_key" => "private_key",
        "public_key" => "public_key",
        "peer_public_key" => "peer_public_key",
        "pre_shared_key" => "pre_shared_key",
        "local_address" => "local_address",
        "address" => "address",
        "reserved" => "reserved",
        "persistent_keepalive_interval" => "persistent_keepalive_interval",
        "peers" => "peers",
        "uri" => "uri",
        "path" => "path",
        "disable_version_fallback" => "disable_version_fallback",
        "warp" => "warp",
        "hops" => "hops",
        "mark" => "mark",
        "tags" => "tags",
        "subscription_id" => "subscription_id",
        "group_id" => "group_id",
        "created_at" => "created_at",
        "updated_at" => "updated_at",
        "outbounds" => "outbounds",
        "strategy" => "strategy",
        "filter" => "filter",
        "exclude_filter" => "exclude_filter",
        "providers" => "providers",
        "groups" => "groups",
        "default" => "default",
        "final" => "final",
        "exit" => "exit",
        "url" => "url",
        "interval" => "interval",
        "tolerance" => "tolerance",
        "idle_timeout" => "idle_timeout",
        "interrupt_exist_connections" => "interrupt_exist_connections",
        "icon" => "icon",
        _ => return None,
    })
}
