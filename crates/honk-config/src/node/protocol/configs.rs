use std::collections::BTreeMap;
use std::fmt;
use std::net::IpAddr;

use base64::Engine as _;
use base64::engine::general_purpose;
use serde::{Deserialize, Serialize};

use super::{
    MultiplexOptions, QuicOptions, StreamTransportOptions, TlsOptions, TrojanShadowsocksConfig,
};
use crate::node::headers;

/// SOCKS wire protocol version for `socks5` nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SocksVersion {
    #[default]
    #[serde(rename = "5", alias = "v5", alias = "socks5")]
    V5,
    #[serde(rename = "4", alias = "v4", alias = "socks4")]
    V4,
    #[serde(rename = "4a", alias = "v4a", alias = "socks4a")]
    V4a,
}

impl SocksVersion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V5 => "5",
            Self::V4 => "4",
            Self::V4a => "4a",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "5" | "v5" | "socks5" => Some(Self::V5),
            "4" | "v4" | "socks4" => Some(Self::V4),
            "4a" | "v4a" | "socks4a" => Some(Self::V4a),
            _ => None,
        }
    }

    pub fn is_v5(self) -> bool {
        self == Self::V5
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Socks5Config {
    pub version: SocksVersion,
    pub username: Option<String>,
    pub password: Option<String>,
    pub udp_over_tcp: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrojanConfig {
    pub password: Option<String>,
    pub network: Option<String>,
    pub shadowsocks: Option<TrojanShadowsocksConfig>,
    pub multiplex: MultiplexOptions,
    pub transport: StreamTransportOptions,
    pub tls: TlsOptions,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct VmessConfig {
    pub uuid: Option<String>,
    pub encryption: Option<String>,
    pub global_padding: bool,
    pub authenticated_length: bool,
    pub network: Option<String>,
    pub udp_over_tcp: bool,
    pub packet_encoding: Option<String>,
    pub multiplex: MultiplexOptions,
    pub transport: StreamTransportOptions,
    pub tls: TlsOptions,
}

impl VmessConfig {
    pub fn udp_enabled(&self) -> bool {
        (self.udp_over_tcp || self.packet_encoding.is_some() || self.multiplex.enabled)
            && self.network.as_deref().is_none_or(|network| {
                matches!(
                    crate::options::vocab::packet_network(network),
                    Ok(Some(true))
                )
            })
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hysteria2Config {
    pub auth: Option<String>,
    pub obfs: Option<String>,
    pub obfs_type: Option<String>,
    pub obfs_gecko_min_packet_size: Option<u16>,
    pub obfs_gecko_max_packet_size: Option<u16>,
    pub up_mbps: Option<u32>,
    pub down_mbps: Option<u32>,
    pub bbr_profile: Option<String>,
    pub port_hopping: Option<String>,
    pub hop_interval: Option<u64>,
    pub hop_interval_max: Option<u64>,
    pub init_stream_recv_window: Option<u64>,
    pub init_conn_recv_window: Option<u64>,
    pub quic: QuicOptions,
}

impl Hysteria2Config {
    pub fn obfs_kind(&self) -> Option<&str> {
        match self.obfs_type.as_deref().map(str::trim) {
            Some(kind) if !kind.is_empty() => Some(kind),
            _ if self.obfs.as_deref().is_some_and(|p| !p.is_empty()) => Some("salamander"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TuicConfig {
    pub uuid: Option<String>,
    pub password: Option<String>,
    pub congestion: Option<String>,
    pub alpn: Option<String>,
    pub udp_relay_mode: Option<String>,
    pub udp_over_stream: bool,
    pub zero_rtt: bool,
    pub heartbeat_interval: Option<u64>,
    pub init_stream_recv_window: Option<u64>,
    pub init_conn_recv_window: Option<u64>,
    pub quic: QuicOptions,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnyTlsConfig {
    pub password: Option<String>,
    pub network: Option<String>,
    pub min_idle_session: Option<usize>,
    pub idle_session_check_interval: Option<u64>,
    pub idle_session_timeout: Option<u64>,
    pub padding_scheme: Option<String>,
    pub disable_reuse: bool,
    pub tls: TlsOptions,
}

fn normalize_quic_congestion(
    raw: Option<String>,
    field: &'static str,
    allow_bbr2: bool,
) -> Result<Option<String>, (&'static str, &'static str)> {
    let Some(val) = raw
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| !c.is_empty())
    else {
        return Ok(None);
    };
    match val.as_str() {
        "cubic" => Ok(Some("cubic".to_owned())),
        "bbr" => Ok(Some("bbr".to_owned())),
        "bbr2" if allow_bbr2 => Ok(Some("bbr".to_owned())),
        "new_reno" | "newreno" | "new-reno" | "reno" => Ok(Some("new_reno".to_owned())),
        _ => Err((field, "congestion control must be cubic, bbr, or new_reno")),
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HttpConfig {
    pub username: Option<String>,
    pub password: Option<String>,
    pub tls: TlsOptions,
    pub headers: BTreeMap<String, String>,
    pub http_version: Option<String>,
    pub disable_version_fallback: bool,
    pub h3_congestion_control: Option<String>,
    pub resolve_hostname: bool,
}

impl HttpConfig {
    pub fn normalize(&mut self) -> Result<(), (&'static str, &'static str)> {
        headers::normalize(&mut self.headers).map_err(|msg| ("http_headers", msg))?;
        self.http_version = match self.http_version.take() {
            Some(version) => crate::options::vocab::http_version(&version)
                .map_err(|msg| ("http_version", msg))?
                .map(str::to_owned),
            None => None,
        };
        self.h3_congestion_control = normalize_quic_congestion(
            self.h3_congestion_control.take(),
            "h3_congestion_control",
            false,
        )?;
        Ok(())
    }

    pub(in crate::node) fn check(&self) -> Result<(), (&'static str, &'static str)> {
        headers::validate(
            &self.headers,
            &[
                "proxy-authorization",
                "connection",
                "proxy-connection",
                "content-length",
                "transfer-encoding",
                "upgrade",
            ],
        )
        .map_err(|msg| ("http_headers", msg))?;
        if let Some(version) = self.http_version.as_deref()
            && !matches!(version, "http/1.1" | "h2" | "h3")
        {
            return Err((
                "http_version",
                "HTTP proxy version must be normalized before validation",
            ));
        }
        if self.http_version.as_deref() == Some("h3") && !self.tls.enabled {
            return Err(("tls", "HTTP/3 proxy requires enabled TLS"));
        }
        if let Some(cc) = self.h3_congestion_control.as_deref()
            && !matches!(cc, "cubic" | "bbr" | "new_reno")
        {
            return Err((
                "h3_congestion_control",
                "HTTP/3 congestion control must be cubic, bbr, or new_reno",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct NaiveConfig {
    pub username: Option<String>,
    pub password: Option<String>,
    pub tls: TlsOptions,
    pub headers: BTreeMap<String, String>,
    pub insecure_concurrency: Option<u8>,
    pub padding: Option<bool>,
    pub udp_over_tcp: bool,
    pub quic: bool,
    pub quic_congestion_control: Option<String>,
}

impl NaiveConfig {
    pub fn normalize(&mut self) -> Result<(), (&'static str, &'static str)> {
        headers::normalize(&mut self.headers).map_err(|msg| ("naive_headers", msg))?;
        self.quic_congestion_control = normalize_quic_congestion(
            self.quic_congestion_control.take(),
            "quic_congestion_control",
            true,
        )?;
        Ok(())
    }

    pub fn padding_enabled(&self) -> bool {
        self.padding.unwrap_or(true)
    }

    pub(in crate::node) fn check(&self) -> Result<(), (&'static str, &'static str)> {
        headers::validate(
            &self.headers,
            &[
                "proxy-authorization",
                "padding",
                "padding-type-request",
                "padding-type-reply",
                "connection",
                "proxy-connection",
                "content-length",
                "transfer-encoding",
                "upgrade",
            ],
        )
        .map_err(|msg| ("naive_headers", msg))?;
        if self.insecure_concurrency == Some(0) {
            return Err((
                "naive_insecure_concurrency",
                "NaiveProxy insecure_concurrency must be at least 1",
            ));
        }
        if let Some(cc) = self.quic_congestion_control.as_deref()
            && !matches!(cc, "cubic" | "bbr" | "new_reno")
        {
            return Err((
                "quic_congestion_control",
                "NaiveProxy QUIC congestion control must be bbr, cubic, or new_reno",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrustTunnelConfig {
    pub username: Option<String>,
    pub password: Option<String>,
    pub network: Option<String>,
    pub tls: TlsOptions,
    pub headers: BTreeMap<String, String>,
    pub quic: bool,
    pub congestion_controller: Option<String>,
    pub health_check: Option<bool>,
    pub max_connections: Option<u32>,
    pub max_streams: Option<u32>,
    pub client_random_auth_key: Option<String>,
}

impl TrustTunnelConfig {
    pub fn normalize(&mut self) -> Result<(), (&'static str, &'static str)> {
        headers::normalize(&mut self.headers).map_err(|msg| ("headers", msg))?;
        self.congestion_controller = normalize_quic_congestion(
            self.congestion_controller.take(),
            "congestion_controller",
            true,
        )?;
        if let Some(key) = &mut self.client_random_auth_key {
            let trimmed = key.trim().to_ascii_lowercase();
            if trimmed.is_empty() {
                self.client_random_auth_key = None;
            } else {
                *key = trimmed;
            }
        }
        Ok(())
    }

    pub fn health_check_enabled(&self) -> bool {
        self.health_check.unwrap_or(true)
    }

    pub fn effective_max_connections(&self) -> u32 {
        self.max_connections.unwrap_or(4).max(1)
    }

    pub(in crate::node) fn check(&self) -> Result<(), (&'static str, &'static str)> {
        headers::validate(
            &self.headers,
            &[
                "proxy-authorization",
                "connection",
                "proxy-connection",
                "content-length",
                "transfer-encoding",
                "upgrade",
            ],
        )
        .map_err(|msg| ("headers", msg))?;
        if self.username.as_deref().is_none_or(|s| s.trim().is_empty()) {
            return Err(("username", "TrustTunnel requires non-empty username"));
        }
        if self.password.as_deref().is_none_or(|s| s.is_empty()) {
            return Err(("password", "TrustTunnel requires non-empty password"));
        }
        if self.max_connections.unwrap_or(0) > 0 && self.max_streams.unwrap_or(0) > 0 {
            return Err((
                "max_streams",
                "TrustTunnel max_connections and max_streams are mutually exclusive",
            ));
        }
        if let Some(cc) = self.congestion_controller.as_deref()
            && !matches!(cc, "cubic" | "bbr" | "new_reno")
        {
            return Err((
                "congestion_controller",
                "TrustTunnel congestion_controller must be bbr, cubic, or new_reno",
            ));
        }
        if let Some(key) = self.client_random_auth_key.as_deref() {
            validate_client_random_auth_key_hex(key)
                .map_err(|msg| ("client_random_auth_key", msg))?;
        }
        Ok(())
    }
}

pub(crate) fn validate_client_random_auth_key_hex(raw: &str) -> Result<(), &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("client_random_auth_key must not be empty");
    }
    if !trimmed.len().is_multiple_of(2) {
        return Err("client_random_auth_key must have an even number of hex characters");
    }
    if !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("client_random_auth_key must contain only hex characters");
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShadowTlsConfig {
    pub version: Option<u8>,
    pub password: Option<String>,
    pub tls: TlsOptions,
    pub strict_mode: bool,
}

impl ShadowTlsConfig {
    pub fn effective_version(&self) -> u8 {
        self.version.unwrap_or(3)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WireGuardConfig {
    pub private_key: Option<String>,
    pub public_key: Option<String>,
    pub preshared_key: Option<String>,
    pub local_address: Vec<String>,
    pub mtu: Option<u16>,
    pub reserved: Option<[u8; 3]>,
    pub persistent_keepalive: Option<u16>,
    pub network: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MasqueConfig {
    pub username: Option<String>,
    pub password: Option<String>,
    pub local_address: Vec<String>,
    pub path: Option<String>,
    pub headers: BTreeMap<String, String>,
    pub version: Option<u8>,
    pub disable_version_fallback: bool,
    pub http2_connect_mode: Option<String>,
    pub capsule_include_context_id: Option<bool>,
    pub address_mode: Option<String>,
    pub advertise_routes: Vec<String>,
    pub mtu: Option<u16>,
    pub congestion: Option<String>,
    pub warp: bool,
    pub private_key: Option<String>,
    pub peer_public_key: Option<String>,
    pub network: Option<String>,
    pub tls: TlsOptions,
}

impl MasqueConfig {
    pub fn effective_version(&self) -> u8 {
        self.version.unwrap_or(3)
    }

    pub fn effective_mtu(&self) -> u16 {
        self.mtu.unwrap_or(1280)
    }

    pub fn is_plain_h2_connect(&self) -> bool {
        self.http2_connect_mode.as_deref() == Some("plain")
    }

    pub fn includes_capsule_context_id(&self) -> bool {
        self.capsule_include_context_id.unwrap_or(true)
    }

    pub fn requests_static_addresses(&self) -> bool {
        match self.address_mode.as_deref() {
            Some("request") => true,
            Some("static") => false,
            _ => !self.warp && !self.local_address.is_empty(),
        }
    }

    pub fn effective_path(&self) -> String {
        match self
            .path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
        {
            Some(path) => {
                let with_slash = if path.starts_with('/') {
                    path.to_owned()
                } else {
                    format!("/{path}")
                };
                with_slash
                    .replace("{target}", "*")
                    .replace("{ipproto}", "*")
            }
            None if self.warp => "/".to_owned(),
            None => "/.well-known/masque/ip/*/*/".to_owned(),
        }
    }

    pub fn normalize(&mut self) -> Result<(), (&'static str, &'static str)> {
        headers::normalize(&mut self.headers).map_err(|msg| ("masque_headers", msg))?;
        self.path = self
            .path
            .take()
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty());
        self.congestion =
            normalize_quic_congestion(self.congestion.take(), "masque_congestion", false)?;
        self.http2_connect_mode = match self
            .http2_connect_mode
            .take()
            .map(|m| m.trim().to_ascii_lowercase())
            .filter(|m| !m.is_empty())
            .as_deref()
        {
            Some("extended") => Some("extended".to_owned()),
            Some("plain") => Some("plain".to_owned()),
            Some(other) => {
                self.http2_connect_mode = Some(other.to_owned());
                return Err((
                    "http2_connect_mode",
                    "MASQUE http2_connect_mode must be extended or plain",
                ));
            }
            None => None,
        };
        self.address_mode = match self
            .address_mode
            .take()
            .map(|m| m.trim().to_ascii_lowercase())
            .filter(|m| !m.is_empty())
            .as_deref()
        {
            Some("static") => Some("static".to_owned()),
            Some("request") => Some("request".to_owned()),
            Some(other) => {
                self.address_mode = Some(other.to_owned());
                return Err((
                    "address_mode",
                    "MASQUE address_mode must be static or request",
                ));
            }
            None => None,
        };
        self.private_key = self
            .private_key
            .take()
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty());
        self.peer_public_key = self
            .peer_public_key
            .take()
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty());
        Ok(())
    }

    pub(in crate::node) fn check(&self) -> Result<(), (&'static str, &'static str)> {
        headers::validate(
            &self.headers,
            &[
                "connection",
                "upgrade",
                "proxy-connection",
                "content-length",
                "transfer-encoding",
                "proxy-authorization",
                "authorization",
                "capsule-protocol",
                "host",
            ],
        )
        .map_err(|msg| ("masque_headers", msg))?;
        if let Some(version) = self.version
            && !matches!(version, 1..=3)
        {
            return Err(("masque_version", "MASQUE version must be 1, 2, or 3"));
        }
        if self.effective_version() == 3 && !self.tls.enabled {
            return Err(("tls", "MASQUE HTTP/3 requires enabled TLS"));
        }
        if let Some(mtu) = self.mtu
            && !(1280..=9000).contains(&mtu)
        {
            return Err(("masque_mtu", "MASQUE mtu must be between 1280 and 9000"));
        }
        if self
            .local_address
            .iter()
            .any(|addr| parse_wireguard_local_ip(addr).is_none())
        {
            return Err((
                "masque_local_address",
                "MASQUE local_address entries must be valid IP or CIDR addresses",
            ));
        }
        if let Some(cc) = self.congestion.as_deref()
            && !matches!(cc, "cubic" | "bbr" | "new_reno")
        {
            return Err((
                "masque_congestion",
                "MASQUE congestion control must be cubic, bbr, or new_reno",
            ));
        }
        if let Some(path) = self.path.as_deref()
            && path.bytes().any(|b| b <= b' ' || b == 0x7f)
        {
            return Err((
                "masque_path",
                "MASQUE path must not contain whitespace or control characters",
            ));
        }
        if self.warp && self.private_key.is_none() {
            return Err((
                "masque_private_key",
                "WARP MASQUE requires masque_private_key (ECDSA P-256 PKCS#8 base64 or PEM)",
            ));
        }
        if let Some(mode) = self.http2_connect_mode.as_deref()
            && !matches!(mode, "extended" | "plain")
        {
            return Err((
                "http2_connect_mode",
                "MASQUE http2_connect_mode must be extended or plain",
            ));
        }
        if let Some(mode) = self.address_mode.as_deref() {
            if !matches!(mode, "static" | "request") {
                return Err((
                    "address_mode",
                    "MASQUE address_mode must be static or request",
                ));
            }
            if self.local_address.is_empty() {
                return Err(("address_mode", "MASQUE address_mode requires local_address"));
            }
        }
        if self
            .advertise_routes
            .iter()
            .any(|cidr| cidr.trim().parse::<ipnet::IpNet>().is_err())
        {
            return Err((
                "advertise_routes",
                "MASQUE advertise_routes entries must be valid CIDR prefixes",
            ));
        }
        Ok(())
    }
}

/// Decode a base64-encoded 32-byte WireGuard key (standard or URL-safe, with or without padding).
pub fn decode_wireguard_key(encoded: &str) -> Option<[u8; 32]> {
    let encoded = encoded.trim();
    for engine in [
        &general_purpose::STANDARD,
        &general_purpose::STANDARD_NO_PAD,
        &general_purpose::URL_SAFE,
        &general_purpose::URL_SAFE_NO_PAD,
    ] {
        if let Ok(bytes) = engine.decode(encoded)
            && let Ok(key) = <[u8; 32]>::try_from(bytes.as_slice())
        {
            return Some(key);
        }
    }
    None
}

/// Parse a WireGuard interface local IP or CIDR (`10.0.0.2/32`, `fd00::2/128`, `10.0.0.2`).
pub fn parse_wireguard_local_ip(raw: &str) -> Option<std::net::IpAddr> {
    let trimmed = raw.trim();
    match trimmed.split_once('/') {
        Some((ip_str, prefix_str)) => {
            let ip: std::net::IpAddr = ip_str.trim().parse().ok()?;
            let prefix: u8 = prefix_str.trim().parse().ok()?;
            let max = if ip.is_ipv4() { 32 } else { 128 };
            (prefix <= max).then_some(ip)
        }
        None => trimmed.parse().ok(),
    }
}

/// A chain declaration and its snapshot-local binding, both entry first.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainConfig {
    pub(in crate::node) hops: Vec<String>,
    pub(in crate::node) resolved: Option<std::sync::Arc<[uuid::Uuid]>>,
}

impl ChainConfig {
    pub(in crate::node) fn new(hops: Vec<String>) -> Self {
        Self {
            hops,
            resolved: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SnellConfig {
    pub psk: Option<String>,
    pub version: Option<u8>,
    pub cipher: Option<String>,
    pub userkey: Option<String>,
    pub mode: Option<String>,
    pub network: Option<String>,
    pub reuse: Option<bool>,
    pub obfs: Option<String>,
    pub obfs_host: Option<String>,
    pub obfs_uri: Option<String>,
    pub quic_proxy: bool,
}

/// Rejects empty hostnames, values exceeding the RFC 1034 253-byte FQDN ceiling,
/// or any control/whitespace byte that could split headers or smuggle request data.
pub fn is_valid_obfs_host(host: &str) -> bool {
    !host.is_empty() && host.len() <= 253 && !host.bytes().any(|b| b <= b' ' || b == 0x7f)
}

/// Validates an HTTP simple-obfs request target path.
pub fn is_valid_obfs_uri(uri: &str) -> bool {
    uri.starts_with('/') && uri.len() <= 2048 && !uri.bytes().any(|b| b <= b' ' || b == 0x7f)
}

/// Tsubasa outbound configuration (aligned to v314.03 & MetaCubeX/mihomo Alpha).
#[derive(Clone, PartialEq, Default)]
pub struct TsubasaConfig {
    pub password: String,
    pub transport: Option<String>,
    pub obfs: Option<bool>,
    pub obfs_prefix: Option<String>,
    pub look: Option<String>,
    pub sni: Option<String>,
    pub hello: Option<String>,
    pub paths: Option<u8>,
    pub server_ports: Vec<u16>,
    pub also: Vec<String>,
    pub via: Option<String>,
    pub fec: Option<bool>,
    pub streams: Option<bool>,
    pub mtu: Option<u16>,
    pub max_rate: Option<String>,
    pub ip: Option<String>,
}

impl fmt::Debug for TsubasaConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TsubasaConfig")
            .field(
                "password",
                if self.password.is_empty() {
                    &""
                } else {
                    &"<redacted>"
                },
            )
            .field("transport", &self.transport)
            .field("obfs", &self.obfs)
            .field("obfs_prefix", &self.obfs_prefix)
            .field("look", &self.look)
            .field("sni", &self.sni)
            .field("hello", &self.hello)
            .field("paths", &self.paths)
            .field("server_ports", &self.server_ports)
            .field("also", &self.also)
            .field("via", &self.via.as_ref().map(|_| "<redacted>"))
            .field("fec", &self.fec)
            .field("streams", &self.streams)
            .field("mtu", &self.mtu)
            .field("max_rate", &self.max_rate)
            .field("ip", &self.ip)
            .finish()
    }
}

impl TsubasaConfig {
    pub fn effective_transport(&self) -> &str {
        self.transport.as_deref().unwrap_or("udp")
    }

    pub fn effective_streams(&self) -> bool {
        self.streams.unwrap_or(true)
    }

    pub fn normalize(&mut self) {
        if let Some(transport) = &mut self.transport {
            let normalized = transport.trim().to_ascii_lowercase();
            if normalized.is_empty() {
                self.transport = None;
            } else {
                *transport = normalized;
            }
        }
        if let Some(prefix) = &mut self.obfs_prefix {
            let normalized = prefix.trim().to_ascii_lowercase();
            if normalized.is_empty() {
                self.obfs_prefix = None;
            } else {
                *prefix = normalized;
            }
        }
        if let Some(look) = &mut self.look {
            let normalized = look.trim().to_ascii_lowercase();
            if normalized.is_empty() || normalized == "none" {
                self.look = None;
            } else {
                *look = normalized;
            }
        }
        if let Some(sni) = &mut self.sni {
            let trimmed = sni.trim();
            if trimmed.is_empty() {
                self.sni = None;
            } else {
                *sni = trimmed.to_owned();
            }
        }
        if let Some(hello) = &mut self.hello {
            let normalized = hello.trim().to_ascii_lowercase();
            if normalized.is_empty() {
                self.hello = None;
            } else {
                *hello = normalized;
            }
        }
        self.also = self
            .also
            .iter()
            .map(|entry| entry.trim())
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect();
        if let Some(via) = &mut self.via {
            let trimmed = via.trim();
            if trimmed.is_empty() {
                self.via = None;
            } else {
                *via = trimmed.to_owned();
            }
        }
        if let Some(rate) = &mut self.max_rate {
            let trimmed = rate.trim();
            if trimmed.is_empty() {
                self.max_rate = None;
            } else {
                *rate = trimmed.to_owned();
            }
        }
        if let Some(ip) = &mut self.ip {
            let trimmed = ip.trim();
            if trimmed.is_empty() {
                self.ip = None;
            } else {
                *ip = trimmed.to_owned();
            }
        }
    }

    pub(in crate::node) fn check(&self) -> Result<(), (&'static str, &'static str)> {
        if self.password.is_empty() {
            return Err(("password", "tsubasa requires non-empty password"));
        }
        if let Some(transport) = self.transport.as_deref()
            && !matches!(transport, "udp" | "faketcp" | "faketcp-auto")
        {
            return Err((
                "transport",
                "tsubasa transport must be udp, faketcp, or faketcp-auto",
            ));
        }
        if let Some(prefix) = self.obfs_prefix.as_deref()
            && !matches!(prefix, "none" | "tls")
        {
            return Err(("obfs_prefix", "tsubasa obfs_prefix must be none or tls"));
        }
        if let Some(look) = self.look.as_deref()
            && !matches!(look, "" | "none" | "quic" | "tls")
        {
            return Err(("look", "tsubasa look must be none, quic, or tls"));
        }
        if let Some(hello) = self.hello.as_deref()
            && hello != "browser"
        {
            return Err(("hello", "tsubasa hello must be browser"));
        }
        if let Some(paths) = self.paths
            && !(1..=16).contains(&paths)
        {
            return Err(("paths", "tsubasa paths must be between 1 and 16"));
        }
        if self.server_ports.contains(&0) {
            return Err(("server_ports", "tsubasa server_ports must not contain 0"));
        }
        if let Some(mtu) = self.mtu
            && !(576..=9000).contains(&mtu)
        {
            return Err(("mtu", "tsubasa mtu must be between 576 and 9000"));
        }
        if let Some(ip) = self.ip.as_deref()
            && ip.parse::<IpAddr>().is_err()
            && ip.parse::<ipnet::IpNet>().is_err()
        {
            return Err(("ip", "tsubasa ip must be a valid IP address or CIDR"));
        }
        Ok(())
    }
}
