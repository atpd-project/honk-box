//! Shared sing-box transport, TLS/REALITY, multiplex/UoT, packet-network, and QUIC option parsers.

use std::collections::BTreeMap;

use honk_config::node::{
    MultiplexBrutalOptions, MultiplexOptions, MultiplexProtocol, QuicOptions,
    StreamTransportOptions, TlsOptions,
};
use honk_config::options::vocab::{optional_text, packet_network, stream_transport};
use honk_config::types::NodeProtocol;
use serde_json::{Map, Value};

use super::super::{take_nonempty_string, take_optional_string};
use super::{
    active, ech, reject_active_key, reject_active_remainder, reject_unknown_active, take_alias,
    take_bool,
};

pub(super) fn parse_packet_network(
    source: &mut Map<String, Value>,
) -> Result<Option<bool>, &'static str> {
    let network = match source.remove("network") {
        None | Some(Value::Null) => return Ok(None),
        Some(network) => network,
    };
    let Value::String(network) = network else {
        return Err("sing-box packet network must be a string");
    };
    packet_network(&network)
}

pub(super) fn reject_packet_network(source: &mut Map<String, Value>) -> Result<(), &'static str> {
    let Some(network) = source.remove("network") else {
        return Ok(());
    };
    if matches!(&network, Value::String(value) if value.is_empty()) {
        return Ok(());
    }
    Err("sing-box packet network restriction is unsupported for this protocol")
}

pub(super) fn parse_multiplex(
    source: &mut Map<String, Value>,
    allow_all_protocols: bool,
) -> Result<MultiplexOptions, &'static str> {
    let Some(value) = source.remove("multiplex") else {
        return Ok(MultiplexOptions::default());
    };
    if value.is_null() {
        return Ok(MultiplexOptions::default());
    }
    let Value::Object(mut multiplex) = value else {
        return Err("sing-box multiplex settings must be an object");
    };
    if !take_bool(&mut multiplex, "enabled")?.unwrap_or(false) {
        return Ok(MultiplexOptions::default());
    }
    let protocol = match multiplex.remove("protocol") {
        None => MultiplexProtocol::H2Mux,
        Some(Value::String(protocol)) if protocol.is_empty() || protocol == "h2mux" => {
            MultiplexProtocol::H2Mux
        }
        Some(Value::String(protocol))
            if allow_all_protocols && matches!(protocol.as_str(), "smux" | "yamux") =>
        {
            match protocol.as_str() {
                "smux" => MultiplexProtocol::Smux,
                _ => MultiplexProtocol::Yamux,
            }
        }
        Some(Value::String(_)) => return Err("unsupported sing-box multiplex protocol"),
        Some(_) => return Err("sing-box multiplex protocol must be a string"),
    };
    reject_unknown_active(
        &multiplex,
        &[
            "padding",
            "brutal",
            "max_connections",
            "min_streams",
            "max_streams",
        ],
        "unsupported sing-box multiplex setting",
    )?;
    let brutal = match multiplex.remove("brutal") {
        None | Some(Value::Null) | Some(Value::Bool(false)) => MultiplexBrutalOptions::default(),
        Some(Value::Object(mut brutal)) => {
            if !take_bool(&mut brutal, "enabled")?.unwrap_or(false) {
                MultiplexBrutalOptions::default()
            } else {
                let up_mbps = match brutal.remove("up_mbps") {
                    Some(v) => v
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .ok_or("multiplex brutal.up_mbps must be an integer")?,
                    None => 0,
                };
                let down_mbps = match brutal.remove("down_mbps") {
                    Some(v) => v
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .ok_or("multiplex brutal.down_mbps must be an integer")?,
                    None => 0,
                };
                reject_active_remainder(&brutal, "unsupported sing-box multiplex brutal setting")?;
                MultiplexBrutalOptions {
                    enabled: true,
                    up_mbps,
                    down_mbps,
                }
            }
        }
        Some(_) => return Err("sing-box multiplex brutal must be an object"),
    };
    let parse_u16 = |map: &mut Map<String, Value>, key: &str| -> Result<u16, &'static str> {
        match map.remove(key) {
            None | Some(Value::Null) => Ok(0),
            Some(value) => value
                .as_u64()
                .and_then(|v| u16::try_from(v).ok())
                .ok_or("multiplex limit out of range"),
        }
    };
    let mut parsed = MultiplexOptions {
        enabled: true,
        protocol,
        max_connections: parse_u16(&mut multiplex, "max_connections")?,
        min_streams: parse_u16(&mut multiplex, "min_streams")?,
        max_streams: parse_u16(&mut multiplex, "max_streams")?,
        padding: take_bool(&mut multiplex, "padding")?.unwrap_or(false),
        brutal,
    };
    parsed.normalize();
    parsed.validate()?;
    Ok(parsed)
}

pub(super) fn parse_uot(
    source: &mut Map<String, Value>,
    protocol: NodeProtocol,
) -> Result<bool, &'static str> {
    let Some(value) = source.remove("udp_over_tcp") else {
        return Ok(false);
    };
    match value {
        Value::Bool(false) | Value::Null => Ok(false),
        Value::Bool(true) => Ok(true),
        Value::Object(mut options) => {
            if !take_bool(&mut options, "enabled")?.unwrap_or(false) {
                return Ok(false);
            }
            if let Some(version) = options.remove("version")
                && version.as_u64() != Some(2)
            {
                return Err("only sing-box UoT version 2 is supported");
            }
            if options
                .values()
                .any(|value| protocol == NodeProtocol::VMess || active(value))
            {
                return Err("unsupported sing-box UoT setting");
            }
            Ok(true)
        }
        _ => Err("sing-box UoT settings must be boolean or an object"),
    }
}

pub(super) fn parse_transport(
    source: &mut Map<String, Value>,
    protocol: NodeProtocol,
    out: &mut StreamTransportOptions,
) -> Result<(), &'static str> {
    let Some(value) = source.remove("transport") else {
        return Ok(());
    };
    if value.is_null() {
        return Ok(());
    }
    let Value::Object(mut transport) = value else {
        return Err("sing-box transport settings must be an object");
    };
    let kind = match transport.remove("type") {
        Some(Value::String(kind)) => kind,
        Some(_) => return Err("sing-box transport type must be a string"),
        None if transport.values().all(|value| !active(value)) => return Ok(()),
        None => return Err("sing-box transport type is missing"),
    };
    let normalized = stream_transport(&kind)?;
    if kind.is_empty() {
        return if transport.values().any(active) {
            Err("sing-box raw TCP transport has unsupported settings")
        } else {
            Ok(())
        };
    }
    if normalized == "xhttp" && protocol == NodeProtocol::SS {
        return Err("Shadowsocks does not support XHTTP transport");
    }
    match normalized {
        "tcp" => {
            reject_active_remainder(
                &transport,
                "sing-box raw TCP transport has unsupported settings",
            )?;
            out.transport = kind;
            Ok(())
        }
        "ws" => parse_ws_transport(transport, out),
        "httpupgrade" => parse_httpupgrade_transport(transport, out),
        "grpc" => parse_grpc_transport(transport, out),
        "http" => Err("sing-box HTTP transport is not supported in subscription import"),
        _ => Err("unsupported sing-box stream transport"),
    }
}

fn parse_ws_transport(
    mut transport: Map<String, Value>,
    out: &mut StreamTransportOptions,
) -> Result<(), &'static str> {
    out.transport = "ws".into();
    out.ws_path = take_nonempty_string(&mut transport, "path")?;
    let (host, headers) = parse_ws_headers(transport.remove("headers"), None, "WebSocket")?;
    out.ws_host = host;
    out.ws_headers = headers;
    if let Some(max_early_data) = transport.remove("max_early_data")
        && !max_early_data.is_null()
    {
        let Some(value) = max_early_data.as_u64().and_then(|n| u32::try_from(n).ok()) else {
            return Err("sing-box WebSocket max_early_data must be an unsigned 32-bit integer");
        };
        out.ws_max_early_data = value;
    }
    out.ws_early_data_header = take_nonempty_string(&mut transport, "early_data_header_name")?;
    reject_active_remainder(&transport, "unsupported sing-box WebSocket settings")?;
    Ok(())
}

fn parse_httpupgrade_transport(
    mut transport: Map<String, Value>,
    out: &mut StreamTransportOptions,
) -> Result<(), &'static str> {
    out.transport = "httpupgrade".into();
    out.ws_path = take_nonempty_string(&mut transport, "path")?;
    let host = take_optional_string(&mut transport, "host")?;
    let (ws_host, headers) =
        parse_ws_headers(transport.remove("headers"), host.as_deref(), "HTTPUpgrade")?;
    out.ws_host = ws_host;
    out.ws_headers = headers;
    reject_active_remainder(&transport, "unsupported sing-box HTTPUpgrade settings")?;
    Ok(())
}

fn parse_ws_headers(
    headers: Option<Value>,
    host: Option<&str>,
    label: &str,
) -> Result<(Option<String>, BTreeMap<String, String>), &'static str> {
    let mut ws_host = host
        .map(str::trim)
        .filter(|h| !h.is_empty())
        .map(str::to_owned);
    let mut normalized = BTreeMap::new();
    let Some(headers) = headers.filter(|v| !v.is_null()) else {
        return Ok((ws_host, normalized));
    };
    let Value::Object(headers) = headers else {
        return Err(if label == "HTTPUpgrade" {
            "sing-box HTTPUpgrade headers must be an object"
        } else {
            "sing-box WebSocket headers must be an object"
        });
    };
    for (key, value) in headers {
        if key.eq_ignore_ascii_case("host") {
            let Some(host_val) = value.as_str() else {
                return Err("sing-box WebSocket Host header must be a string");
            };
            if ws_host.replace(host_val.to_owned()).is_some() {
                return Err("duplicate sing-box WebSocket Host headers");
            }
        } else if !value.is_null() {
            let Some(val) = value.as_str() else {
                return Err("sing-box WebSocket header values must be strings");
            };
            normalized.insert(key, val.to_owned());
        }
    }
    Ok((ws_host, normalized))
}

fn parse_grpc_transport(
    mut transport: Map<String, Value>,
    out: &mut StreamTransportOptions,
) -> Result<(), &'static str> {
    out.transport = "grpc".into();
    out.grpc_service =
        Some(take_optional_string(&mut transport, "service_name")?.unwrap_or_default());
    reject_active_remainder(&transport, "unsupported sing-box gRPC settings")?;
    Ok(())
}

pub(super) fn parse_tls(
    source: &mut Map<String, Value>,
    out: &mut TlsOptions,
    protocol: NodeProtocol,
    is_quic: bool,
) -> Result<Option<String>, &'static str> {
    let Some(value) = source.remove("tls") else {
        out.enabled = false;
        return Ok(None);
    };
    let Value::Object(mut tls) = value else {
        return Err("sing-box TLS settings must be an object");
    };
    let enabled = take_bool(&mut tls, "enabled")?.unwrap_or(false);
    let mut server_name = take_optional_string(&mut tls, "server_name")?;
    if optional_text([server_name.as_deref()])?.is_none() {
        server_name = None;
    }
    let disable_sni = take_bool(&mut tls, "disable_sni")?.unwrap_or(false);
    let insecure = take_bool(&mut tls, "insecure")?.unwrap_or(false);
    let min_version = take_optional_string(&mut tls, "min_version")?
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let max_version = take_optional_string(&mut tls, "max_version")?
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let cipher_suites = match tls.remove("cipher_suites") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => parse_string_or_list(
            &value,
            "sing-box TLS cipher_suites must be a string or string array",
        )?,
    };
    let certificate = match tls.remove("certificate") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => parse_pem_string_or_list(
            &value,
            "sing-box TLS certificate must be a string or string array",
        )?,
    };
    let certificate_path = take_optional_string(&mut tls, "certificate_path")?
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let client_certificate = match tls.remove("client_certificate") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => parse_pem_string_or_list(
            &value,
            "sing-box TLS client_certificate must be a string or string array",
        )?,
    };
    let client_certificate_path = take_optional_string(&mut tls, "client_certificate_path")?
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let client_key = match tls.remove("client_key") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => parse_pem_string_or_list(
            &value,
            "sing-box TLS client_key must be a string or string array",
        )?,
    };
    let client_key_path = take_optional_string(&mut tls, "client_key_path")?
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let reality = tls.remove("reality");
    let alpn = tls.remove("alpn");
    let ech = tls.remove("ech");
    if let Some(engine) = take_optional_string(&mut tls, "engine")?
        && !matches!(engine.as_str(), "" | "go")
    {
        return Err("unsupported sing-box TLS engine");
    }
    let utls_fingerprint = match tls.remove("utls") {
        None | Some(Value::Null) => None,
        Some(Value::Object(mut utls)) => {
            let utls_enabled = take_bool(&mut utls, "enabled")?.unwrap_or(false);
            let fp = take_optional_string(&mut utls, "fingerprint")?
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            reject_active_remainder(&utls, "unsupported sing-box uTLS settings")?;
            if utls_enabled {
                Some(fp.unwrap_or_else(|| "chrome".to_owned()))
            } else {
                None
            }
        }
        Some(_) => return Err("sing-box uTLS settings must be an object"),
    };
    if !enabled
        && (server_name.is_some()
            || disable_sni
            || insecure
            || min_version.is_some()
            || max_version.is_some()
            || !cipher_suites.is_empty()
            || !certificate.is_empty()
            || certificate_path.is_some()
            || !client_certificate.is_empty()
            || client_certificate_path.is_some()
            || !client_key.is_empty()
            || client_key_path.is_some()
            || reality.as_ref().is_some_and(active)
            || alpn.as_ref().is_some_and(active)
            || ech.as_ref().is_some_and(ech::active_ech))
    {
        return Err("disabled sing-box TLS has active TLS-only settings");
    }
    reject_active_remainder(&tls, "unsupported sing-box TLS settings")?;

    out.enabled = enabled;
    out.sni = server_name;
    out.disable_sni = disable_sni;
    out.skip_cert_verify = insecure;
    out.min_version = min_version;
    out.max_version = max_version;
    out.cipher_suites = cipher_suites;
    out.certificate = certificate;
    out.certificate_path = certificate_path;
    out.client_certificate = client_certificate;
    out.client_certificate_path = client_certificate_path;
    out.client_key = client_key;
    out.client_key_path = client_key_path;
    out.utls_fingerprint = utls_fingerprint;
    if let Some(reality) = reality {
        parse_reality(reality, protocol, enabled, out)?;
    }
    let mut tuic_alpn = None;
    if let Some(alpn) = alpn.filter(|value| !value.is_null()) {
        if protocol == NodeProtocol::Tuic {
            tuic_alpn = Some(match &alpn {
                Value::String(s) => s.clone(),
                Value::Array(items) => {
                    let parts = items
                        .iter()
                        .map(|item| {
                            item.as_str()
                                .map(str::trim)
                                .ok_or("sing-box TLS ALPN must be a string or string array")
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    parts.join(",")
                }
                _ => return Err("sing-box TLS ALPN must be a string or string array"),
            });
        } else {
            let items =
                parse_string_or_list(&alpn, "sing-box TLS ALPN must be a string or string array")?;
            if protocol == NodeProtocol::Hysteria2 {
                if !items.is_empty() && !items.iter().all(|v| v == "h3") {
                    return Err("unsupported fixed QUIC ALPN");
                }
            } else if !is_quic {
                out.alpn = items;
            }
        }
    }
    if enabled && let Some(ech) = ech {
        ech::apply(ech, out)?;
    }
    Ok(tuic_alpn)
}

fn parse_reality(
    value: Value,
    protocol: NodeProtocol,
    tls_enabled: bool,
    out: &mut TlsOptions,
) -> Result<(), &'static str> {
    if value.is_null() {
        return Ok(());
    }
    let Value::Object(mut reality) = value else {
        return Err("sing-box REALITY settings must be an object");
    };
    if !take_bool(&mut reality, "enabled")?.unwrap_or(false) {
        return Ok(());
    }
    if !matches!(
        protocol,
        NodeProtocol::VMess | NodeProtocol::VLess | NodeProtocol::Trojan
    ) {
        return Err("REALITY is unsupported for this protocol");
    }
    if !tls_enabled {
        return Err("REALITY conflicts with tls=false");
    }
    let Some(public_key) =
        take_optional_string(&mut reality, "public_key")?.filter(|value| !value.trim().is_empty())
    else {
        return Err("sing-box REALITY public key is missing");
    };
    let short_id = take_optional_string(&mut reality, "short_id")?;
    let mldsa65_verify = take_optional_string(&mut reality, "mldsa65_verify")?;
    let cipher_suites = match reality.remove("cipher_suites") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => {
            parse_string_or_list(&value, "sing-box TLS ALPN must be a string or string array")?
        }
    };
    reject_active_remainder(&reality, "unsupported sing-box REALITY settings")?;
    out.reality_public_key = Some(public_key);
    out.reality_short_id = short_id;
    out.reality_mldsa65_verify = mldsa65_verify;
    out.reality_cipher_suites = cipher_suites;
    Ok(())
}

fn parse_string_or_list(value: &Value, err: &'static str) -> Result<Vec<String>, &'static str> {
    match value {
        Value::String(s) => Ok(s.split(',').map(|item| item.trim().to_owned()).collect()),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(|s| s.trim().to_owned()).ok_or(err))
            .collect(),
        _ => Err(err),
    }
}

fn parse_pem_string_or_list(value: &Value, err: &'static str) -> Result<Vec<String>, &'static str> {
    match value {
        Value::String(s) => {
            if s.trim().is_empty() {
                Ok(Vec::new())
            } else {
                Ok(vec![s.clone()])
            }
        }
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned).ok_or(err))
            .collect(),
        _ => Err(err),
    }
}

pub(super) fn parse_quic_fields(
    source: &mut Map<String, Value>,
    quic: &mut QuicOptions,
) -> Result<(Option<u64>, Option<u64>), &'static str> {
    let stream_window = take_alias(
        source,
        &[
            "initial_stream_receive_window",
            "init_stream_receive_window",
        ],
        "conflicting sing-box QUIC stream window fields",
    )?
    .filter(active)
    .map(|v| {
        v.as_u64()
            .filter(|&w| w > 0)
            .ok_or("QUIC stream window is invalid")
    })
    .transpose()?;
    let conn_window = take_alias(
        source,
        &[
            "initial_connection_receive_window",
            "initial_conn_receive_window",
        ],
        "conflicting sing-box QUIC connection window fields",
    )?
    .filter(active)
    .map(|v| {
        v.as_u64()
            .filter(|&w| w > 0)
            .ok_or("QUIC connection window is invalid")
    })
    .transpose()?;
    if let Some(mtu) = source.remove("initial_packet_size").filter(active) {
        let mtu = mtu
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .filter(|&m| (1200..=65527).contains(&m))
            .ok_or("QUIC MTU is invalid")?;
        quic.mtu = Some(mtu);
    }
    if let Some(disable_mtu) = take_alias(
        source,
        &["disable_path_mtu_discovery", "disable_mtu_discovery"],
        "conflicting sing-box QUIC MTU discovery fields",
    )? {
        let Value::Bool(disabled) = disable_mtu else {
            return Err("sing-box QUIC MTU discovery setting must be boolean");
        };
        quic.disable_mtu_discovery = disabled;
    }
    for key in [
        "stream_receive_window",
        "connection_receive_window",
        "max_concurrent_streams",
    ] {
        reject_active_key(
            source,
            key,
            "unsupported sing-box QUIC flow-control setting",
        )?;
    }
    Ok((stream_window, conn_window))
}
