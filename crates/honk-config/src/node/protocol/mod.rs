mod configs;
mod shadowsocks;
mod stream;
mod tls;

pub use self::configs::*;
pub use self::shadowsocks::*;
pub use self::stream::*;
pub use self::tls::*;

use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;

use super::validation::ValidationFailure;
use super::{VlessConfig, identity_field};
use crate::diagnostic::{SettingPath, SourceRef};
use crate::error::DetailedConfigError;
use crate::routing::DomainResolverConfig;
use crate::types::NodeProtocol;

/// Unified dialer options modeled after sing-box `DialerOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DialerOptions {
    pub detour: Option<String>,
    pub bind_interface: Option<String>,
    pub inet4_bind_address: Option<Ipv4Addr>,
    pub inet6_bind_address: Option<Ipv6Addr>,
    pub routing_mark: Option<u32>,
    pub connect_timeout: Option<String>,
    pub tcp_fast_open: bool,
    pub tcp_multi_path: bool,
    pub udp_fragment: Option<bool>,
    /// Tag, path or name of the network namespace its sockets belong to (Linux).
    pub netns: Option<String>,
    /// Per-outbound DNS resolver (`sing-box` `DialerOptions.domain_resolver`).
    pub domain_resolver: Option<DomainResolverConfig>,
    pub reuse_addr: bool,
    pub disable_tcp_keep_alive: bool,
    pub tcp_keep_alive: Option<String>,
    pub tcp_keep_alive_interval: Option<String>,
    pub network_strategy: Option<String>,
    pub network_type: Vec<String>,
    pub fallback_network_type: Vec<String>,
    pub fallback_delay: Option<String>,
    /// Upstream detour chain IDs resolved during snapshot assembly (entry first).
    pub resolved_detour: Option<Arc<[uuid::Uuid]>>,
}

impl DialerOptions {
    pub fn is_empty(&self) -> bool {
        self.uses_plain_socket()
            && self.connect_timeout.is_none()
            && self.udp_fragment.is_none()
            && self.domain_resolver.is_none()
            && !self.reuse_addr
            && !self.disable_tcp_keep_alive
            && self.tcp_keep_alive.is_none()
            && self.tcp_keep_alive_interval.is_none()
            && self.network_strategy.is_none()
            && self.network_type.is_empty()
            && self.fallback_network_type.is_empty()
            && self.fallback_delay.is_none()
    }

    pub fn uses_plain_socket(&self) -> bool {
        self.detour.is_none()
            && self.bind_interface.is_none()
            && self.inet4_bind_address.is_none()
            && self.inet6_bind_address.is_none()
            && self.routing_mark.is_none()
            && !self.tcp_fast_open
            && !self.tcp_multi_path
            && self.netns.is_none()
    }

    /// The configured `domain_resolver`; its explicit sing-box defaults set none.
    pub fn domain_resolver(&self) -> Option<&DomainResolverConfig> {
        self.domain_resolver
            .as_ref()
            .filter(|resolver| !resolver.is_unset())
    }

    pub fn connect_timeout_ms(&self) -> Option<u64> {
        self.connect_timeout
            .as_deref()
            .and_then(crate::types::parse_duration_ms)
    }

    /// Sing-box dial fields honk only parses: a non-default value must fail
    /// closed instead of silently doing nothing. Explicit sing-box defaults
    /// (`tcp_keep_alive: "5m"`, `tcp_keep_alive_interval: "75s"`,
    /// `network_strategy: "default"`, `fallback_delay: "300ms"`, empty or
    /// `false` elsewhere) stay accepted so copied sing-box configs load.
    fn unsupported_parse_only_field(&self) -> Option<(&'static str, &'static str)> {
        let duration_is_default = |raw: &Option<String>, default_secs: u64| {
            raw.as_deref().is_none_or(|v| {
                v.trim().is_empty() || crate::types::parse_duration_secs(v) == Some(default_secs)
            })
        };
        let list_is_default = |values: &[String]| values.iter().all(|v| v.trim().is_empty());
        if self.reuse_addr {
            Some((
                "reuse_addr",
                "reuse_addr is not implemented for outbounds; remove it or set it to false",
            ))
        } else if self.disable_tcp_keep_alive {
            Some((
                "disable_tcp_keep_alive",
                "disable_tcp_keep_alive is not implemented; remove it or set it to false",
            ))
        } else if !duration_is_default(&self.tcp_keep_alive, 300) {
            Some((
                "tcp_keep_alive",
                "tcp_keep_alive is not implemented; remove it or use the default \"5m\"",
            ))
        } else if !duration_is_default(&self.tcp_keep_alive_interval, 75) {
            Some((
                "tcp_keep_alive_interval",
                "tcp_keep_alive_interval is not implemented; remove it or use the default \"75s\"",
            ))
        } else if self
            .network_strategy
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty() && !v.trim().eq_ignore_ascii_case("default"))
        {
            Some((
                "network_strategy",
                "network_strategy is not implemented; remove it or use the default \"default\"",
            ))
        } else if !list_is_default(&self.network_type) {
            Some((
                "network_type",
                "network_type is not implemented; remove it or leave it empty",
            ))
        } else if !list_is_default(&self.fallback_network_type) {
            Some((
                "fallback_network_type",
                "fallback_network_type is not implemented; remove it or leave it empty",
            ))
        } else if self.fallback_delay.as_deref().is_some_and(|v| {
            !v.trim().is_empty() && crate::types::parse_duration_ms(v) != Some(300)
        }) {
            Some((
                "fallback_delay",
                "fallback_delay is not implemented; remove it or use the default \"300ms\"",
            ))
        } else {
            None
        }
    }

    pub(crate) fn validate_detailed_at(
        &self,
        source: &SourceRef,
        setting: SettingPath,
    ) -> Result<(), DetailedConfigError> {
        self.validate()
            .map_err(|failure| failure.into_detailed(source.clone(), setting))
    }

    pub(super) fn validate(&self) -> Result<(), ValidationFailure> {
        if let Some((field, message)) = self.unsupported_parse_only_field() {
            return Err(ValidationFailure::new(Some(field), message));
        }
        if let Some(message) = self
            .domain_resolver
            .as_ref()
            .and_then(DomainResolverConfig::node_rejection)
        {
            return Err(ValidationFailure::new(Some("domain_resolver"), message));
        }
        if let Some(detour) = &self.detour
            && detour.trim().is_empty()
        {
            return Err(ValidationFailure::new(
                Some("detour"),
                "detour outbound tag must not be empty",
            ));
        }
        if let Some(iface) = &self.bind_interface {
            // Windows names have spaces and any script, up to 256 characters.
            let valid = !iface.trim().is_empty()
                && iface.chars().count() <= 256
                && !iface.chars().any(char::is_control);
            if !valid {
                return Err(ValidationFailure::new(
                    Some("bind_interface"),
                    "bind_interface must be an interface name of 1 to 256 characters",
                ));
            }
        }
        if let Some(raw) = &self.connect_timeout {
            let ms = crate::types::parse_duration_ms(raw).filter(|&v| v > 0);
            if ms.is_none() {
                return Err(ValidationFailure::new(
                    Some("connect_timeout"),
                    "connect_timeout must be a positive duration",
                ));
            }
        }
        Ok(())
    }
}

/// How Linux and rooted Android set up the packet bridge of a `bridge` outbound. Zero numbers in
/// the configuration mean unset, as in sing-box.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BridgeConfig {
    /// The name of the bridge's own TUN.
    pub bridge_name: Option<String>,
    pub iproute2_table_index: Option<u32>,
    pub iproute2_rule_index: Option<u32>,
}

impl BridgeConfig {
    pub(in crate::node) fn check(&self) -> Result<(), ValidationFailure> {
        let is_name = |name: &str| {
            name.len() <= 15
                && !matches!(name, "." | "..")
                && name
                    .bytes()
                    .all(|b| b.is_ascii_graphic() && !matches!(b, b'/' | b':' | b'%'))
        };
        if self
            .bridge_name
            .as_deref()
            .is_some_and(|name| !is_name(name))
        {
            return Err(ValidationFailure::new(
                Some("bridge_name"),
                "bridge_name must be an interface name of at most 15 characters",
            ));
        }
        // `default`, `main` and `local` belong to the system.
        if matches!(self.iproute2_table_index, Some(253..=255)) {
            return Err(ValidationFailure::new(
                Some("iproute2_table_index"),
                "iproute2_table_index must not be a table of the system (253 to 255)",
            ));
        }
        // The rules of the bridge must come before those for `main`.
        if self.iproute2_rule_index.is_some_and(|index| index >= 32766) {
            return Err(ValidationFailure::new(
                Some("iproute2_rule_index"),
                "iproute2_rule_index must be below 32766",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutboundConfig {
    Shadowsocks(ShadowsocksConfig),
    Trojan(TrojanConfig),
    Vmess(VmessConfig),
    Vless(VlessConfig),
    Socks5(Socks5Config),
    Hysteria2(Hysteria2Config),
    Tuic(TuicConfig),
    AnyTls(AnyTlsConfig),
    Snell(SnellConfig),
    Http(HttpConfig),
    Naive(NaiveConfig),
    TrustTunnel(TrustTunnelConfig),
    ShadowTls(ShadowTlsConfig),
    WireGuard(WireGuardConfig),
    Masque(MasqueConfig),
    Tsubasa(TsubasaConfig),
    Direct,
    Block,
    Chain(ChainConfig),
    /// Its `interface` is the node's [`DialerOptions::bind_interface`](super::DialerOptions).
    Bridge(BridgeConfig),
    Tailscale,
}

impl Default for OutboundConfig {
    fn default() -> Self {
        Self::Shadowsocks(ShadowsocksConfig::default())
    }
}

impl OutboundConfig {
    pub fn from_protocol(protocol: NodeProtocol) -> Self {
        match protocol {
            NodeProtocol::SS => Self::Shadowsocks(ShadowsocksConfig::default()),
            NodeProtocol::Trojan => Self::Trojan(TrojanConfig::default()),
            NodeProtocol::VMess => Self::Vmess(VmessConfig::default()),
            NodeProtocol::VLess => Self::Vless(VlessConfig::default()),
            NodeProtocol::Socks5 => Self::Socks5(Socks5Config::default()),
            NodeProtocol::Hysteria2 => Self::Hysteria2(Hysteria2Config::default()),
            NodeProtocol::Tuic => Self::Tuic(TuicConfig::default()),
            NodeProtocol::AnyTLS => Self::AnyTls(AnyTlsConfig::default()),
            NodeProtocol::Snell => Self::Snell(SnellConfig::default()),
            NodeProtocol::Http => Self::Http(HttpConfig::default()),
            NodeProtocol::Naive => Self::Naive(NaiveConfig::default()),
            NodeProtocol::TrustTunnel => Self::TrustTunnel(TrustTunnelConfig::default()),
            NodeProtocol::ShadowTls => Self::ShadowTls(ShadowTlsConfig::default()),
            NodeProtocol::WireGuard => Self::WireGuard(WireGuardConfig::default()),
            NodeProtocol::Masque => Self::Masque(MasqueConfig::default()),
            NodeProtocol::Tsubasa => Self::Tsubasa(TsubasaConfig::default()),
            NodeProtocol::Direct => Self::Direct,
            NodeProtocol::Block => Self::Block,
            NodeProtocol::Chain => Self::Chain(ChainConfig::new(Vec::new())),
            NodeProtocol::Bridge => Self::Bridge(BridgeConfig::default()),
            NodeProtocol::Tailscale => Self::Tailscale,
        }
    }

    pub fn protocol(&self) -> NodeProtocol {
        match self {
            Self::Shadowsocks(_) => NodeProtocol::SS,
            Self::Trojan(_) => NodeProtocol::Trojan,
            Self::Vmess(_) => NodeProtocol::VMess,
            Self::Vless(_) => NodeProtocol::VLess,
            Self::Socks5(_) => NodeProtocol::Socks5,
            Self::Hysteria2(_) => NodeProtocol::Hysteria2,
            Self::Tuic(_) => NodeProtocol::Tuic,
            Self::AnyTls(_) => NodeProtocol::AnyTLS,
            Self::Snell(_) => NodeProtocol::Snell,
            Self::Http(_) => NodeProtocol::Http,
            Self::Naive(_) => NodeProtocol::Naive,
            Self::TrustTunnel(_) => NodeProtocol::TrustTunnel,
            Self::ShadowTls(_) => NodeProtocol::ShadowTls,
            Self::WireGuard(_) => NodeProtocol::WireGuard,
            Self::Masque(_) => NodeProtocol::Masque,
            Self::Tsubasa(_) => NodeProtocol::Tsubasa,
            Self::Direct => NodeProtocol::Direct,
            Self::Block => NodeProtocol::Block,
            Self::Chain(_) => NodeProtocol::Chain,
            Self::Bridge(_) => NodeProtocol::Bridge,
            Self::Tailscale => NodeProtocol::Tailscale,
        }
    }

    pub fn tls(&self) -> Option<&TlsOptions> {
        match self {
            Self::Shadowsocks(config) => Some(&config.tls),
            Self::Trojan(config) => Some(&config.tls),
            Self::Vmess(config) => Some(&config.tls),
            Self::Vless(config) => Some(&config.tls),
            Self::Hysteria2(config) => Some(&config.quic.tls),
            Self::Tuic(config) => Some(&config.quic.tls),
            Self::AnyTls(config) => Some(&config.tls),
            Self::Http(config) => Some(&config.tls),
            Self::Naive(config) => Some(&config.tls),
            Self::TrustTunnel(config) => Some(&config.tls),
            Self::ShadowTls(config) => Some(&config.tls),
            Self::Masque(config) => Some(&config.tls),
            Self::Socks5(_)
            | Self::Snell(_)
            | Self::WireGuard(_)
            | Self::Tsubasa(_)
            | Self::Direct
            | Self::Block
            | Self::Chain(_)
            | Self::Bridge(_)
            | Self::Tailscale => None,
        }
    }

    pub fn tls_mut(&mut self) -> Option<&mut TlsOptions> {
        match self {
            Self::Shadowsocks(config) => Some(&mut config.tls),
            Self::Trojan(config) => Some(&mut config.tls),
            Self::Vmess(config) => Some(&mut config.tls),
            Self::Vless(config) => Some(&mut config.tls),
            Self::Hysteria2(config) => Some(&mut config.quic.tls),
            Self::Tuic(config) => Some(&mut config.quic.tls),
            Self::AnyTls(config) => Some(&mut config.tls),
            Self::Http(config) => Some(&mut config.tls),
            Self::Naive(config) => Some(&mut config.tls),
            Self::TrustTunnel(config) => Some(&mut config.tls),
            Self::ShadowTls(config) => Some(&mut config.tls),
            Self::Masque(config) => Some(&mut config.tls),
            Self::Socks5(_)
            | Self::Snell(_)
            | Self::WireGuard(_)
            | Self::Tsubasa(_)
            | Self::Direct
            | Self::Block
            | Self::Chain(_)
            | Self::Bridge(_)
            | Self::Tailscale => None,
        }
    }

    pub fn quic(&self) -> Option<&QuicOptions> {
        match self {
            Self::Hysteria2(config) => Some(&config.quic),
            Self::Tuic(config) => Some(&config.quic),
            _ => None,
        }
    }

    pub fn quic_mut(&mut self) -> Option<&mut QuicOptions> {
        match self {
            Self::Hysteria2(config) => Some(&mut config.quic),
            Self::Tuic(config) => Some(&mut config.quic),
            _ => None,
        }
    }

    pub fn transport(&self) -> Option<&StreamTransportOptions> {
        match self {
            Self::Shadowsocks(config) => Some(&config.transport),
            Self::Trojan(config) => Some(&config.transport),
            Self::Vmess(config) => Some(&config.transport),
            Self::Vless(config) => Some(&config.transport),
            _ => None,
        }
    }

    pub fn transport_mut(&mut self) -> Option<&mut StreamTransportOptions> {
        match self {
            Self::Shadowsocks(config) => Some(&mut config.transport),
            Self::Trojan(config) => Some(&mut config.transport),
            Self::Vmess(config) => Some(&mut config.transport),
            Self::Vless(config) => Some(&mut config.transport),
            _ => None,
        }
    }

    pub fn multiplex(&self) -> Option<&MultiplexOptions> {
        match self {
            Self::Shadowsocks(config) => Some(&config.multiplex),
            Self::Trojan(config) => Some(&config.multiplex),
            Self::Vmess(config) => Some(&config.multiplex),
            _ => None,
        }
    }

    pub fn multiplex_mut(&mut self) -> Option<&mut MultiplexOptions> {
        match self {
            Self::Shadowsocks(config) => Some(&mut config.multiplex),
            Self::Trojan(config) => Some(&mut config.multiplex),
            Self::Vmess(config) => Some(&mut config.multiplex),
            _ => None,
        }
    }

    pub fn network(&self) -> Option<&str> {
        match self {
            Self::Shadowsocks(config) => config.network.as_deref(),
            Self::Trojan(config) => config.network.as_deref(),
            Self::Vmess(config) => config.network.as_deref(),
            Self::Vless(config) => config.network.as_deref(),
            Self::AnyTls(config) => config.network.as_deref(),
            Self::Snell(config) => config.network.as_deref(),
            Self::WireGuard(config) => config.network.as_deref(),
            Self::Masque(config) => config.network.as_deref(),
            Self::TrustTunnel(config) => config.network.as_deref(),
            _ => None,
        }
    }

    /// Hop names of a proxy chain, entry first.
    pub fn chain_hops(&self) -> Option<&[String]> {
        match self {
            Self::Chain(config) => Some(&config.hops),
            _ => None,
        }
    }

    pub fn vless(&self) -> Option<&VlessConfig> {
        match self {
            Self::Vless(config) => Some(config),
            _ => None,
        }
    }

    pub fn vless_mut(&mut self) -> Option<&mut VlessConfig> {
        match self {
            Self::Vless(config) => Some(config),
            _ => None,
        }
    }

    pub fn snell(&self) -> Option<&SnellConfig> {
        match self {
            Self::Snell(config) => Some(config),
            _ => None,
        }
    }

    pub fn snell_mut(&mut self) -> Option<&mut SnellConfig> {
        match self {
            Self::Snell(config) => Some(config),
            _ => None,
        }
    }

    pub(crate) fn credential_fingerprint(&self) -> String {
        match self {
            Self::Shadowsocks(config) => identity_join(&[
                config.encryption.as_deref().unwrap_or(""),
                config.password.as_deref().unwrap_or(""),
            ]),
            Self::Trojan(config) => identity_join(&[config.password.as_deref().unwrap_or("")]),
            Self::Vmess(config) => identity_join(&[config.uuid.as_deref().unwrap_or("")]),
            Self::Vless(config) if config.is_encrypted() => identity_join(&[
                config.encryption.as_deref().unwrap_or_default(),
                config.uuid.as_deref().unwrap_or(""),
            ]),
            Self::Vless(config) => identity_join(&[config.uuid.as_deref().unwrap_or("")]),
            Self::Socks5(config) => {
                let mut fp = identity_join(&[
                    config.username.as_deref().unwrap_or(""),
                    config.password.as_deref().unwrap_or(""),
                ]);
                if !config.version.is_v5() {
                    fp.push_str("|socks:");
                    fp.push_str(config.version.as_str());
                }
                fp
            }
            Self::Http(config) => identity_join(&[
                config.username.as_deref().unwrap_or(""),
                config.password.as_deref().unwrap_or(""),
            ]),
            Self::Naive(config) => identity_join(&[
                config.username.as_deref().unwrap_or(""),
                config.password.as_deref().unwrap_or(""),
            ]),
            Self::TrustTunnel(config) => identity_join(&[
                config.username.as_deref().unwrap_or(""),
                config.password.as_deref().unwrap_or(""),
            ]),
            Self::Hysteria2(config) => identity_join(&[config.auth.as_deref().unwrap_or("")]),
            Self::Tuic(config) => identity_join(&[
                config.uuid.as_deref().unwrap_or(""),
                config.password.as_deref().unwrap_or(""),
            ]),
            Self::AnyTls(config) => identity_join(&[config.password.as_deref().unwrap_or("")]),
            Self::ShadowTls(config) => identity_join(&[config.password.as_deref().unwrap_or("")]),
            Self::WireGuard(config) => identity_join(&[
                config.private_key.as_deref().unwrap_or(""),
                config.public_key.as_deref().unwrap_or(""),
                config.preshared_key.as_deref().unwrap_or(""),
            ]),
            Self::Masque(config) => identity_join(&[
                config.username.as_deref().unwrap_or(""),
                config.password.as_deref().unwrap_or(""),
            ]),
            Self::Tsubasa(config) => {
                identity_join(&[&config.password, config.via.as_deref().unwrap_or("")])
            }
            Self::Snell(config) => {
                let version_str = config.version.map_or(String::new(), |v| v.to_string());
                let mut fp = identity_join(&[
                    config.psk.as_deref().unwrap_or(""),
                    &version_str,
                    config.mode.as_deref().unwrap_or(""),
                ]);
                if let Some(userkey) = config.userkey.as_deref().filter(|k| !k.is_empty()) {
                    fp.push_str("|userkey:");
                    fp.push_str(&identity_field(userkey));
                }
                fp
            }
            Self::Direct | Self::Block | Self::Chain(_) | Self::Bridge(_) | Self::Tailscale => {
                String::new()
            }
        }
    }

    pub(crate) fn dial_shape_fingerprint(&self) -> String {
        let tls = self.tls();
        let transport = self.transport();
        let mut fingerprint = [
            tls.and_then(|tls| tls.sni.as_deref()).unwrap_or(""),
            transport
                .map(|transport| transport.transport.as_str())
                .filter(|transport| !transport.is_empty())
                .unwrap_or("tcp"),
            transport
                .and_then(|transport| transport.ws_path.as_deref())
                .unwrap_or(""),
            transport
                .and_then(|transport| transport.ws_host.as_deref())
                .unwrap_or(""),
            transport
                .and_then(|transport| transport.grpc_service.as_deref())
                .unwrap_or(""),
            match self {
                Self::Hysteria2(config) => config.obfs.as_deref().unwrap_or(""),
                Self::Snell(config) => config.obfs.as_deref().unwrap_or(""),
                Self::Shadowsocks(config) => config
                    .simple_obfs()
                    .ok()
                    .flatten()
                    .map_or("", |obfs| obfs.mode.as_str()),
                _ => "",
            },
            tls.and_then(|tls| tls.reality_public_key.as_deref())
                .unwrap_or(""),
            tls.and_then(|tls| tls.reality_short_id.as_deref())
                .unwrap_or(""),
            tls.and_then(|tls| tls.reality_spider_x.as_deref())
                .unwrap_or(""),
            match self {
                Self::Vless(config) => config.wire_flow().unwrap_or(""),
                _ => "",
            },
        ]
        .map(identity_field)
        .join("|");
        if let Some(tls) = tls {
            if let Some(verify) = tls.reality_mldsa65_verify.as_deref() {
                fingerprint.push_str("|reality-mldsa65:");
                fingerprint.push_str(&identity_field(verify));
            }
            if !tls.reality_cipher_suites.is_empty() {
                fingerprint.push_str("|reality-ciphers:");
                fingerprint.push_str(&tls.reality_cipher_suites.join(","));
            }
        }
        if let Some(transport) = transport {
            if !transport.ws_headers.is_empty() {
                fingerprint.push_str("|ws-headers:");
                fingerprint.push_str(
                    &serde_json::to_string(&transport.ws_headers)
                        .expect("WebSocket headers serialize"),
                );
            }
            if transport.ws_max_early_data > 0 {
                fingerprint.push_str("|ws-ed:");
                fingerprint.push_str(&transport.ws_max_early_data.to_string());
                if let Some(header) = &transport.ws_early_data_header {
                    fingerprint.push_str("|ws-edh:");
                    fingerprint.push_str(&identity_field(header));
                }
            }
            if let Some(method) = &transport.http_method {
                fingerprint.push_str("|http-method:");
                fingerprint.push_str(&identity_field(method));
            }
        }
        if let Self::Snell(config) = self {
            if let Some(cipher) = config.cipher.as_deref().filter(|c| *c != "aes-128-gcm") {
                fingerprint.push_str("|snell-cipher:");
                fingerprint.push_str(&identity_field(cipher));
            }
            if config.obfs.is_some()
                && let Some(host) = &config.obfs_host
            {
                fingerprint.push_str("|snell-obfs-host:");
                fingerprint.push_str(&identity_field(host));
            }
            if config.obfs.as_deref() == Some("http")
                && let Some(uri) = &config.obfs_uri
            {
                fingerprint.push_str("|snell-obfs-uri:");
                fingerprint.push_str(&identity_field(uri));
            }
        }
        if let Self::Shadowsocks(config) = self {
            if let Ok(Some(obfs)) = config.simple_obfs()
                && let Some(host) = &obfs.host
            {
                fingerprint.push_str("|ss-obfs-host:");
                fingerprint.push_str(&identity_field(host));
            }
            if let Ok(Some(st)) = config.shadow_tls() {
                fingerprint.push_str("|ss-shadowtls:");
                fingerprint.push_str(&st.version.to_string());
                fingerprint.push('|');
                fingerprint.push_str(&identity_field(&st.password));
                if let Some(host) = &st.host {
                    fingerprint.push('|');
                    fingerprint.push_str(&identity_field(host));
                }
            }
            if config.tls.enabled {
                fingerprint.push_str("|ss-tls:1");
            }
            if config.udp_over_tcp {
                fingerprint.push_str("|uot:1");
            }
        }
        if let Self::Socks5(config) = self
            && config.udp_over_tcp
        {
            fingerprint.push_str("|uot:1");
        }
        if let Self::Naive(config) = self
            && config.udp_over_tcp
        {
            fingerprint.push_str("|uot:1");
        }
        if let Self::Trojan(config) = self
            && let Some(ss) = &config.shadowsocks
        {
            fingerprint.push_str("|trojan-ss:");
            fingerprint.push_str(&identity_join(&[&ss.method, &ss.password]));
        }
        if let Some(mux) = self.multiplex() {
            mux.fingerprint_into(&mut fingerprint);
        }
        if let Self::Vless(config) = self {
            fingerprint.push('|');
            fingerprint.push_str(&config.identity_fingerprint());
            // Keep TLS-on IDs stable while separating the plaintext dial path.
            if !config.tls.enabled && config.tls.reality_public_key.is_none() {
                fingerprint.push_str("|tls:0");
            }
        }
        if let Some(options) = transport
            .filter(|transport| transport.is_xhttp())
            .and_then(|transport| transport.xhttp.as_ref())
        {
            fingerprint.push_str("|xhttp:");
            fingerprint.push_str(&serde_json::to_string(options).expect("XHTTP options serialize"));
            fingerprint.push_str(if tls.is_some_and(TlsOptions::is_secure) {
                "|xhttp-tls:1"
            } else {
                "|xhttp-tls:0"
            });
        }
        if let Self::Vmess(config) = self {
            if let Some(cipher) = config
                .encryption
                .as_deref()
                .filter(|c| matches!(*c, "chacha20-poly1305" | "none" | "zero"))
            {
                fingerprint.push_str("|vmess-cipher:");
                fingerprint.push_str(cipher);
            }
            if config.global_padding {
                fingerprint.push_str("|vmess-gpad:1");
            }
            if config.authenticated_length {
                fingerprint.push_str("|vmess-authlen:1");
            }
            if config.udp_over_tcp {
                fingerprint.push_str("|uot:v2");
                if !config.udp_enabled() {
                    fingerprint.push_str("|net:tcp");
                }
            } else if let Some(encoding) = config.packet_encoding.as_deref() {
                fingerprint.push_str("|vmess-udp:");
                fingerprint.push_str(encoding);
                if !config.udp_enabled() {
                    fingerprint.push_str("|net:tcp");
                }
            }
        }
        if let Self::Hysteria2(config) = self {
            if config
                .obfs_kind()
                .is_some_and(|k| k.eq_ignore_ascii_case("gecko"))
            {
                fingerprint.push_str(&format!(
                    "|hy2-obfs:gecko:{}:{}",
                    config.obfs_gecko_min_packet_size.unwrap_or(512),
                    config.obfs_gecko_max_packet_size.unwrap_or(1200)
                ));
            }
            if let Some(profile) = config.bbr_profile.as_deref() {
                fingerprint.push_str("|hy2-bbr:");
                fingerprint.push_str(profile);
            }
        }
        if let Self::Tuic(config) = self {
            if config.udp_over_stream {
                fingerprint.push_str("|tuic-uos:1");
            }
            if config.udp_relay_mode.as_deref() == Some("quic") {
                fingerprint.push_str("|tuic-udp:quic");
            }
            if config.zero_rtt {
                fingerprint.push_str("|tuic-0rtt:1");
            }
        }
        if let Self::AnyTls(config) = self
            && config.disable_reuse
        {
            fingerprint.push_str("|anytls-reuse:0");
        }
        if let Self::Http(config) = self {
            if config.tls.enabled {
                fingerprint.push_str("|http-tls:1");
            }
            if !config.headers.is_empty() {
                fingerprint.push_str("|http-headers:");
                fingerprint.push_str(
                    &serde_json::to_string(&config.headers).expect("HTTP headers serialize"),
                );
            }
            if let Some(version) = &config.http_version {
                fingerprint.push_str("|http-ver:");
                fingerprint.push_str(&identity_field(version));
            }
            if config.resolve_hostname {
                fingerprint.push_str("|http-resolve:1");
            }
            if config.disable_version_fallback {
                fingerprint.push_str("|http-nofb:1");
            }
            if let Some(cc) = config.h3_congestion_control.as_deref() {
                fingerprint.push_str("|http-h3cc:");
                fingerprint.push_str(cc);
            }
        }
        if let Self::Naive(config) = self {
            if !config.headers.is_empty() {
                fingerprint.push_str("|naive-headers:");
                fingerprint.push_str(
                    &serde_json::to_string(&config.headers).expect("Naive headers serialize"),
                );
            }
            if let Some(concurrency) = config.insecure_concurrency {
                fingerprint.push_str("|naive-conc:");
                fingerprint.push_str(&concurrency.to_string());
            }
            if !config.padding_enabled() {
                fingerprint.push_str("|naive-pad:0");
            }
            if config.quic {
                fingerprint.push_str("|naive-quic:1");
            }
            if let Some(cc) = config.quic_congestion_control.as_deref() {
                fingerprint.push_str("|naive-qcc:");
                fingerprint.push_str(cc);
            }
        }
        if let Self::TrustTunnel(config) = self {
            if !config.headers.is_empty() {
                fingerprint.push_str("|tt-headers:");
                fingerprint.push_str(
                    &serde_json::to_string(&config.headers).expect("TrustTunnel headers serialize"),
                );
            }
            if config.quic {
                fingerprint.push_str("|tt-quic:1");
            }
            if let Some(cc) = config.congestion_controller.as_deref() {
                fingerprint.push_str("|tt-cc:");
                fingerprint.push_str(cc);
            }
            if !config.health_check_enabled() {
                fingerprint.push_str("|tt-hc:0");
            }
            if let Some(n) = config.max_connections {
                fingerprint.push_str("|tt-mconn:");
                fingerprint.push_str(&n.to_string());
            }
            if let Some(n) = config.max_streams {
                fingerprint.push_str("|tt-mstr:");
                fingerprint.push_str(&n.to_string());
            }
            if let Some(key) = config.client_random_auth_key.as_deref() {
                fingerprint.push_str("|tt-crak:");
                fingerprint.push_str(&identity_field(key));
            }
        }
        if let Self::ShadowTls(config) = self {
            if config.effective_version() != 3 {
                fingerprint.push_str("|shadowtls-v:");
                fingerprint.push_str(&config.effective_version().to_string());
            }
            if config.strict_mode {
                fingerprint.push_str("|shadowtls-strict:1");
            }
        }
        if let Self::Snell(config) = self
            && config.quic_proxy
        {
            fingerprint.push_str("|snell-qp:1");
        }
        if let Self::WireGuard(config) = self {
            fingerprint.push_str("|wg-addr:");
            fingerprint.push_str(&config.local_address.join(","));
            if let Some(mtu) = config.mtu {
                fingerprint.push_str("|wg-mtu:");
                fingerprint.push_str(&mtu.to_string());
            }
            if let Some(reserved) = config.reserved {
                fingerprint.push_str(&format!(
                    "|wg-res:{},{},{}",
                    reserved[0], reserved[1], reserved[2]
                ));
            }
            if let Some(ka) = config.persistent_keepalive {
                fingerprint.push_str("|wg-ka:");
                fingerprint.push_str(&ka.to_string());
            }
            if let Some(network) = config.network.as_deref() {
                fingerprint.push_str("|wg-net:");
                fingerprint.push_str(network);
            }
        }
        if let Self::Masque(config) = self {
            fingerprint.push_str("|masque-v:");
            fingerprint.push_str(&config.effective_version().to_string());
            if config.disable_version_fallback {
                fingerprint.push_str("|masque-nofb:1");
            }
            fingerprint.push_str("|masque-path:");
            fingerprint.push_str(&identity_field(&config.effective_path()));
            if config.tls.enabled {
                fingerprint.push_str("|masque-tls:1");
            }
            if !config.local_address.is_empty() {
                fingerprint.push_str("|masque-addr:");
                fingerprint.push_str(&config.local_address.join(","));
            }
            if let Some(mtu) = config.mtu {
                fingerprint.push_str("|masque-mtu:");
                fingerprint.push_str(&mtu.to_string());
            }
            if let Some(cc) = config.congestion.as_deref() {
                fingerprint.push_str("|masque-cc:");
                fingerprint.push_str(cc);
            }
            if let Some(network) = config.network.as_deref() {
                fingerprint.push_str("|masque-net:");
                fingerprint.push_str(network);
            }
            if let Some(mode) = config.http2_connect_mode.as_deref() {
                fingerprint.push_str("|masque-h2mode:");
                fingerprint.push_str(mode);
            }
            if !config.includes_capsule_context_id() {
                fingerprint.push_str("|masque-ctxid:0");
            }
            if let Some(mode) = config.address_mode.as_deref() {
                fingerprint.push_str("|masque-addrmode:");
                fingerprint.push_str(mode);
            }
            if !config.advertise_routes.is_empty() {
                fingerprint.push_str("|masque-advroutes:");
                fingerprint.push_str(&config.advertise_routes.join(","));
            }
            if !config.headers.is_empty() {
                fingerprint.push_str("|masque-headers:");
                fingerprint.push_str(
                    &serde_json::to_string(&config.headers).expect("MASQUE headers serialize"),
                );
            }
        }
        if let Self::Tsubasa(config) = self {
            fingerprint.push_str("|tsubasa-tr:");
            fingerprint.push_str(config.effective_transport());
            if let Some(obfs) = config.obfs {
                fingerprint.push_str("|tsubasa-obfs:");
                fingerprint.push_str(if obfs { "1" } else { "0" });
            }
            if let Some(prefix) = config.obfs_prefix.as_deref() {
                fingerprint.push_str("|tsubasa-obfs-prefix:");
                fingerprint.push_str(prefix);
            }
            if let Some(look) = config.look.as_deref() {
                fingerprint.push_str("|tsubasa-look:");
                fingerprint.push_str(look);
            }
            if let Some(sni) = config.sni.as_deref() {
                fingerprint.push_str("|tsubasa-sni:");
                fingerprint.push_str(&identity_field(sni));
            }
            if let Some(hello) = config.hello.as_deref() {
                fingerprint.push_str("|tsubasa-hello:");
                fingerprint.push_str(hello);
            }
            if let Some(paths) = config.paths {
                fingerprint.push_str("|tsubasa-paths:");
                fingerprint.push_str(&paths.to_string());
            }
            if !config.server_ports.is_empty() {
                fingerprint.push_str("|tsubasa-ports:");
                for (i, port) in config.server_ports.iter().enumerate() {
                    if i != 0 {
                        fingerprint.push(',');
                    }
                    fingerprint.push_str(&port.to_string());
                }
            }
            if !config.also.is_empty() {
                fingerprint.push_str("|tsubasa-also:");
                fingerprint.push_str(&identity_field(&config.also.join(",")));
            }
            if let Some(fec) = config.fec {
                fingerprint.push_str("|tsubasa-fec:");
                fingerprint.push_str(if fec { "1" } else { "0" });
            }
            if !config.effective_streams() {
                fingerprint.push_str("|tsubasa-streams:0");
            }
            if let Some(mtu) = config.mtu {
                fingerprint.push_str("|tsubasa-mtu:");
                fingerprint.push_str(&mtu.to_string());
            }
            if let Some(rate) = config.max_rate.as_deref() {
                fingerprint.push_str("|tsubasa-rate:");
                fingerprint.push_str(&identity_field(rate));
            }
            if let Some(ip) = config.ip.as_deref() {
                fingerprint.push_str("|tsubasa-ip:");
                fingerprint.push_str(&identity_field(ip));
            }
        }
        fingerprint
    }
}

fn identity_join(fields: &[&str]) -> String {
    let capacity =
        fields.iter().map(|field| field.len()).sum::<usize>() + fields.len().saturating_sub(1);
    let mut identity = String::with_capacity(capacity);
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            identity.push('|');
        }
        identity.push_str(&identity_field(field));
    }
    identity
}
