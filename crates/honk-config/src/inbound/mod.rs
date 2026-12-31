//! Server inbound listener configuration (`"inbounds"` section).

mod cli_tun;
mod protocols;
mod proxy;
mod quic;
#[cfg(test)]
mod tests;
mod tls;
mod transparent;

use std::fmt;
use std::net::{IpAddr, SocketAddr};

use ipnet::IpNet;
use serde::{Deserialize, Serialize};

pub use cli_tun::{
    CLI_TUN_DEFAULT_MTU, CLI_TUN_DEFAULT_PREFIX_LEN, CLI_TUN_TAG, CliTunConflict, CliTunOptions,
    effective_tun_excluded_ifaces, synthesize_cli_tun,
};

pub use protocols::{
    AnyTlsInboundConfig, NaiveInboundConfig, ShadowTlsHandshakeConfig, ShadowTlsInboundConfig,
    SnellInboundConfig, TrustTunnelInboundConfig, TsubasaInboundConfig, WildcardSni,
};
pub use proxy::{
    MixedInboundConfig, SsInboundConfig, TrojanInboundConfig, VlessInboundConfig,
    VmessInboundConfig,
};
pub use quic::{
    Hysteria2InboundConfig, Hysteria2MasqueradeConfig, Hysteria2ObfsConfig, TuicInboundConfig,
};
pub use tls::{
    ClientAuthType, InboundEchConfig, InboundRealityConfig, InboundRealityHandshakeConfig,
    InboundTlsConfig,
};
pub use transparent::{
    CloudflaredInboundConfig, CloudflaredToken, DEFAULT_TPROXY_MARK, DirectInboundConfig,
    EbpfInboundConfig, RedirectInboundConfig, TProxyInboundConfig, TunInboundConfig,
    VpnServerBypass, VpnServerBypassConfig, parse_cloudflared_token,
};

use tls::{validate_opt_tls, validate_opt_tls_required};

/// Supported server inbound protocols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InboundType {
    /// Combined SOCKS5 + HTTP proxy listener.
    Mixed,
    /// Dedicated SOCKS4/4a/5 proxy listener.
    Socks,
    /// Dedicated HTTP proxy listener.
    Http,
    /// Shadowsocks AEAD TCP/UDP server.
    SS,
    /// Hysteria2 QUIC/HTTP3 server.
    Hysteria2,
    /// VLESS TCP/UDP (optional TLS / REALITY) server.
    VLess,
    /// VMess AEAD (`alterId=0`) TCP/UDP server.
    Vmess,
    /// Trojan TLS TCP/UDP server.
    Trojan,
    /// AnyTLS v2 multiplexed TLS server.
    AnyTls,
    /// TUIC v5 QUIC TCP/UDP server.
    Tuic,
    /// NaiveProxy HTTP/2 CONNECT + Variant 1 padding server.
    Naive,
    /// TrustTunnel HTTP/2 (+ optional HTTP/3) CONNECT server.
    TrustTunnel,
    /// Tsubasa UDP / FakeTCP server.
    Tsubasa,
    /// Snell v4 / v6 TCP server.
    Snell,
    /// ShadowTLS v3 handshake-relay wrapper server.
    ShadowTls,
    /// Cross-platform L3 TUN device inbound.
    Tun,
    /// Linux iptables/nftables REDIRECT transparent TCP inbound.
    Redirect,
    /// Linux TPROXY transparent TCP/UDP inbound.
    TProxy,
    /// Fixed-port direct TCP/UDP forwarder inbound.
    Direct,
    /// Cloudflare Tunnel (`cloudflared`) ingress inbound.
    Cloudflared,
    /// Linux kernel eBPF transparent proxy gateway inbound.
    Ebpf,
}

impl InboundType {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mixed" => Some(Self::Mixed),
            "socks" | "socks5" => Some(Self::Socks),
            "http" => Some(Self::Http),
            "ss" | "shadowsocks" => Some(Self::SS),
            "hysteria2" | "hy2" => Some(Self::Hysteria2),
            "vless" => Some(Self::VLess),
            "vmess" => Some(Self::Vmess),
            "trojan" => Some(Self::Trojan),
            "anytls" => Some(Self::AnyTls),
            "tuic" => Some(Self::Tuic),
            "naive" => Some(Self::Naive),
            "trusttunnel" | "trust-tunnel" | "tt" => Some(Self::TrustTunnel),
            "tsubasa" => Some(Self::Tsubasa),
            "snell" => Some(Self::Snell),
            "shadowtls" | "shadow-tls" => Some(Self::ShadowTls),
            "tun" => Some(Self::Tun),
            "redirect" => Some(Self::Redirect),
            "tproxy" => Some(Self::TProxy),
            "direct" => Some(Self::Direct),
            "cloudflared" => Some(Self::Cloudflared),
            "ebpf" => Some(Self::Ebpf),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mixed => "mixed",
            Self::Socks => "socks",
            Self::Http => "http",
            Self::SS => "ss",
            Self::Hysteria2 => "hysteria2",
            Self::VLess => "vless",
            Self::Vmess => "vmess",
            Self::Trojan => "trojan",
            Self::AnyTls => "anytls",
            Self::Tuic => "tuic",
            Self::Naive => "naive",
            Self::TrustTunnel => "trusttunnel",
            Self::Tsubasa => "tsubasa",
            Self::Snell => "snell",
            Self::ShadowTls => "shadowtls",
            Self::Tun => "tun",
            Self::Redirect => "redirect",
            Self::TProxy => "tproxy",
            Self::Direct => "direct",
            Self::Cloudflared => "cloudflared",
            Self::Ebpf => "ebpf",
        }
    }
}

/// A named user credential entry for multi-user inbounds (modeled after sing-box `users`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InboundUser {
    #[serde(alias = "username")]
    pub name: String,
    #[serde(alias = "password", alias = "uuid")]
    pub credential: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
}

impl fmt::Debug for InboundUser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InboundUser")
            .field("name", &self.name)
            .field("credential", &"<redacted>")
            .field("flow", &self.flow)
            .finish()
    }
}

/// A TUIC v5 user entry carrying both UUID and password (matches sing-box `tuic` `users`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TuicUser {
    #[serde(default)]
    pub name: String,
    pub uuid: String,
    #[serde(default)]
    pub password: String,
}

impl fmt::Debug for TuicUser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TuicUser")
            .field("name", &self.name)
            .field("uuid", &"<redacted>")
            .field("password", &"<redacted>")
            .finish()
    }
}

/// Inbound stream multiplex settings (matches sing-box `InboundMultiplexOptions`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InboundMultiplexConfig {
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub padding: bool,
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_true(v: &bool) -> bool {
    *v
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn default_udp() -> bool {
    true
}

fn default_ebpf_tag() -> String {
    "ebpf-in".to_owned()
}

pub(crate) fn deser_listable_strings<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<String>, D::Error> {
    let val = Option::<serde_json::Value>::deserialize(d)?;
    match val {
        None | Some(serde_json::Value::Null) => Ok(Vec::new()),
        Some(serde_json::Value::String(s)) => Ok(vec![s]),
        Some(serde_json::Value::Array(items)) => items
            .into_iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| serde::de::Error::custom("string list items must be strings"))
            })
            .collect(),
        _ => Err(serde::de::Error::custom("expected string or array")),
    }
}

/// Addresses and networks of the proxies that may send a PROXY protocol header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedProxies(Vec<IpNet>);

impl TrustedProxies {
    pub fn parse(items: &[String]) -> Result<Self, String> {
        items
            .iter()
            .map(|item| {
                let item = item.trim();
                item.parse::<IpNet>()
                    .or_else(|_| item.parse::<IpAddr>().map(|ip| ip.to_canonical().into()))
                    .ok()
                    // `contains` compares IPv4 peers as IPv4, so such a network never matches.
                    .filter(|net: &IpNet| net.addr() == net.addr().to_canonical())
                    .ok_or_else(|| {
                        format!("invalid address or network '{item}' in proxy_protocol_trusted")
                    })
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        // A dual-stack listener reports IPv4 peers as `::ffff:a.b.c.d`.
        let ip = ip.to_canonical();
        self.0.iter().any(|net| net.contains(&ip))
    }
}

/// Configuration for one server inbound listener in `"inbounds"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InboundConfig {
    #[serde(rename = "mixed")]
    Mixed(Box<MixedInboundConfig>),
    #[serde(rename = "socks", alias = "socks5")]
    Socks(Box<MixedInboundConfig>),
    #[serde(rename = "http")]
    Http(Box<MixedInboundConfig>),
    #[serde(rename = "ss", alias = "shadowsocks")]
    Ss(Box<SsInboundConfig>),
    #[serde(rename = "hysteria2", alias = "hy2")]
    Hysteria2(Box<Hysteria2InboundConfig>),
    #[serde(rename = "vless")]
    Vless(Box<VlessInboundConfig>),
    #[serde(rename = "vmess")]
    Vmess(Box<VmessInboundConfig>),
    #[serde(rename = "trojan")]
    Trojan(Box<TrojanInboundConfig>),
    #[serde(rename = "anytls")]
    AnyTls(Box<AnyTlsInboundConfig>),
    #[serde(rename = "tuic")]
    Tuic(Box<TuicInboundConfig>),
    #[serde(rename = "naive")]
    Naive(Box<NaiveInboundConfig>),
    #[serde(rename = "trusttunnel", alias = "trust-tunnel", alias = "tt")]
    TrustTunnel(Box<TrustTunnelInboundConfig>),
    #[serde(rename = "tsubasa")]
    Tsubasa(Box<TsubasaInboundConfig>),
    #[serde(rename = "snell")]
    Snell(Box<SnellInboundConfig>),
    #[serde(rename = "shadowtls", alias = "shadow-tls")]
    ShadowTls(Box<ShadowTlsInboundConfig>),
    #[serde(rename = "tun")]
    Tun(Box<TunInboundConfig>),
    #[serde(rename = "redirect")]
    Redirect(RedirectInboundConfig),
    #[serde(rename = "tproxy")]
    TProxy(TProxyInboundConfig),
    #[serde(rename = "direct")]
    Direct(DirectInboundConfig),
    #[serde(rename = "cloudflared")]
    Cloudflared(CloudflaredInboundConfig),
    #[serde(rename = "ebpf")]
    Ebpf(Box<EbpfInboundConfig>),
}

impl InboundConfig {
    /// Construct a native `ebpf` inbound carrying [`EbpfInboundConfig`].
    pub fn from_ebpf(tag: String, mut ebpf: EbpfInboundConfig) -> Self {
        ebpf.tag = if tag.trim().is_empty() {
            "ebpf-in".to_owned()
        } else {
            tag
        };
        Self::Ebpf(Box::new(ebpf))
    }

    pub fn tag(&self) -> &str {
        match self {
            Self::Mixed(c) | Self::Socks(c) | Self::Http(c) => &c.tag,
            Self::Ss(c) => &c.tag,
            Self::Hysteria2(c) => &c.tag,
            Self::Vless(c) => &c.tag,
            Self::Vmess(c) => &c.tag,
            Self::Trojan(c) => &c.tag,
            Self::AnyTls(c) => &c.tag,
            Self::Tuic(c) => &c.tag,
            Self::Naive(c) => &c.tag,
            Self::TrustTunnel(c) => &c.tag,
            Self::Tsubasa(c) => &c.tag,
            Self::Snell(c) => &c.tag,
            Self::ShadowTls(c) => &c.tag,
            Self::Tun(c) => &c.tag,
            Self::Redirect(c) => &c.tag,
            Self::TProxy(c) => &c.tag,
            Self::Direct(c) => &c.tag,
            Self::Cloudflared(c) => &c.tag,
            Self::Ebpf(c) => c.effective_tag(),
        }
    }

    /// This inbound's TLS options, when the protocol supports TLS.
    pub fn tls(&self) -> Option<&InboundTlsConfig> {
        match self {
            Self::Hysteria2(c) => c.tls.as_ref(),
            Self::Vless(c) => c.tls.as_ref(),
            Self::Vmess(c) => c.tls.as_ref(),
            Self::Trojan(c) => c.tls.as_ref(),
            Self::AnyTls(c) => c.tls.as_ref(),
            Self::Tuic(c) => c.tls.as_ref(),
            Self::Naive(c) => c.tls.as_ref(),
            Self::TrustTunnel(c) => c.tls.as_ref(),
            _ => None,
        }
    }

    /// Mutable access to this inbound's TLS options, when the protocol supports TLS.
    pub fn tls_mut(&mut self) -> Option<&mut InboundTlsConfig> {
        match self {
            Self::Hysteria2(c) => c.tls.as_mut(),
            Self::Vless(c) => c.tls.as_mut(),
            Self::Vmess(c) => c.tls.as_mut(),
            Self::Trojan(c) => c.tls.as_mut(),
            Self::AnyTls(c) => c.tls.as_mut(),
            Self::Tuic(c) => c.tls.as_mut(),
            Self::Naive(c) => c.tls.as_mut(),
            Self::TrustTunnel(c) => c.tls.as_mut(),
            _ => None,
        }
    }

    pub fn kind(&self) -> InboundType {
        match self {
            Self::Mixed(_) => InboundType::Mixed,
            Self::Socks(_) => InboundType::Socks,
            Self::Http(_) => InboundType::Http,
            Self::Ss(_) => InboundType::SS,
            Self::Hysteria2(_) => InboundType::Hysteria2,
            Self::Vless(_) => InboundType::VLess,
            Self::Vmess(_) => InboundType::Vmess,
            Self::Trojan(_) => InboundType::Trojan,
            Self::AnyTls(_) => InboundType::AnyTls,
            Self::Tuic(_) => InboundType::Tuic,
            Self::Naive(_) => InboundType::Naive,
            Self::TrustTunnel(_) => InboundType::TrustTunnel,
            Self::Tsubasa(_) => InboundType::Tsubasa,
            Self::Snell(_) => InboundType::Snell,
            Self::ShadowTls(_) => InboundType::ShadowTls,
            Self::Tun(_) => InboundType::Tun,
            Self::Redirect(_) => InboundType::Redirect,
            Self::TProxy(_) => InboundType::TProxy,
            Self::Direct(_) => InboundType::Direct,
            Self::Cloudflared(_) => InboundType::Cloudflared,
            Self::Ebpf(_) => InboundType::Ebpf,
        }
    }

    pub fn listen_addr(&self) -> Result<SocketAddr, String> {
        match self {
            Self::Mixed(c) | Self::Socks(c) | Self::Http(c) => c.listen_addr(),
            Self::Ss(c) => c.listen_addr(),
            Self::Hysteria2(c) => c.listen_addr(),
            Self::Vless(c) => c.listen_addr(),
            Self::Vmess(c) => c.listen_addr(),
            Self::Trojan(c) => c.listen_addr(),
            Self::AnyTls(c) => c.listen_addr(),
            Self::Tuic(c) => c.listen_addr(),
            Self::Naive(c) => c.listen_addr(),
            Self::TrustTunnel(c) => c.listen_addr(),
            Self::Tsubasa(c) => c.listen_addr(),
            Self::Snell(c) => c.listen_addr(),
            Self::ShadowTls(c) => c.listen_addr(),
            Self::Redirect(c) => c.listen_addr(),
            Self::TProxy(c) => c.listen_addr(),
            Self::Direct(c) => c.listen_addr(),
            Self::Cloudflared(c) => c.listen_addr(),
            Self::Tun(c) => Err(format!(
                "tun inbound '{}' does not configure a listen address",
                c.tag
            )),
            Self::Ebpf(c) => Err(format!(
                "ebpf inbound '{}' does not configure a listen address",
                c.effective_tag()
            )),
        }
    }

    /// Tag, path or name of the network namespace it listens in (Linux).
    pub fn netns(&self) -> Option<&str> {
        match self {
            Self::Mixed(c) | Self::Socks(c) | Self::Http(c) => &c.netns,
            Self::Ss(c) => &c.netns,
            Self::Hysteria2(c) => &c.netns,
            Self::Vless(c) => &c.netns,
            Self::Vmess(c) => &c.netns,
            Self::Trojan(c) => &c.netns,
            Self::AnyTls(c) => &c.netns,
            Self::Tuic(c) => &c.netns,
            Self::Naive(c) => &c.netns,
            Self::TrustTunnel(c) => &c.netns,
            Self::Tsubasa(c) => &c.netns,
            Self::Snell(c) => &c.netns,
            Self::ShadowTls(c) => &c.netns,
            Self::Redirect(c) => &c.netns,
            Self::TProxy(c) => &c.netns,
            Self::Direct(c) => &c.netns,
            Self::Cloudflared(c) => &c.netns,
            Self::Tun(_) | Self::Ebpf(_) => return None,
        }
        .as_deref()
        .filter(|netns| !netns.trim().is_empty())
    }

    pub fn allows_tcp(&self) -> bool {
        match self {
            Self::Ss(c) => c.allows_tcp(),
            Self::TProxy(c) => c.allows_tcp(),
            Self::Direct(c) => c.allows_tcp(),
            _ => true,
        }
    }

    pub fn allows_udp(&self) -> bool {
        match self {
            Self::Mixed(c) | Self::Socks(c) => c.udp,
            Self::Http(_) => false,
            Self::Ss(c) => c.udp_enabled(),
            Self::Vless(c) => c.udp,
            Self::Vmess(c) => c.udp,
            Self::Trojan(c) => c.udp,
            Self::Snell(c) => c.udp,
            Self::TProxy(c) => c.allows_udp(),
            Self::Direct(c) => c.allows_udp(),
            _ => true,
        }
    }

    pub fn as_ebpf(&self) -> Option<&EbpfInboundConfig> {
        match self {
            Self::Ebpf(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_ebpf_mut(&mut self) -> Option<&mut EbpfInboundConfig> {
        match self {
            Self::Ebpf(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_tun(&self) -> Option<&TunInboundConfig> {
        match self {
            Self::Tun(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_tun_mut(&mut self) -> Option<&mut TunInboundConfig> {
        match self {
            Self::Tun(c) => Some(c),
            _ => None,
        }
    }

    /// Normalize legacy compatibility fields (e.g. `tun` `inet4_*`/`inet6_*`).
    pub fn normalize(&mut self) {
        if let Self::Tun(tun) = self {
            tun.normalize_legacy_fields();
        }
    }

    /// Sing-box listen/TUN fields honk only parses: the first non-default
    /// one as `(field, message)`, so config admission can name the field in
    /// its diagnostic instead of a generic invalid-inbound error. Explicit
    /// sing-box defaults (`udp_timeout: "5m"`, `routing_mark: 0`,
    /// `udp_mapping`/`udp_filtering: "endpoint_independent"`,
    /// `udp_nat_max: 0`, empty or `false` elsewhere) stay accepted.
    pub(crate) fn unsupported_parse_only_field(&self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Mixed(c) | Self::Socks(c) | Self::Http(c) => listen_parse_only_field(
                c.bind_interface.as_deref(),
                c.routing_mark,
                c.reuse_addr,
                c.udp_timeout.as_deref(),
                c.detour.as_deref(),
                c.proxy_protocol,
                c.proxy_protocol_accept_no_header,
            ),
            Self::Redirect(c) => listen_parse_only_field(
                c.bind_interface.as_deref(),
                c.routing_mark,
                c.reuse_addr,
                c.udp_timeout.as_deref(),
                c.detour.as_deref(),
                c.proxy_protocol,
                c.proxy_protocol_accept_no_header,
            ),
            Self::TProxy(c) => listen_parse_only_field(
                c.bind_interface.as_deref(),
                c.routing_mark,
                c.reuse_addr,
                c.udp_timeout.as_deref(),
                c.detour.as_deref(),
                c.proxy_protocol,
                c.proxy_protocol_accept_no_header,
            ),
            Self::Direct(c) => listen_parse_only_field(
                c.bind_interface.as_deref(),
                c.routing_mark,
                c.reuse_addr,
                c.udp_timeout.as_deref(),
                c.detour.as_deref(),
                c.proxy_protocol,
                c.proxy_protocol_accept_no_header,
            ),
            Self::Tun(c) => tun_parse_only_field(c),
            _ => None,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Some((_, message)) = self.unsupported_parse_only_field() {
            return Err(format!("inbound '{}': {message}", self.tag()));
        }
        match self {
            Self::Mixed(c) | Self::Socks(c) | Self::Http(c) => c.validate(),
            Self::Ss(c) => c.validate(),
            Self::Hysteria2(c) => c.validate(),
            Self::Vless(c) => c.validate(),
            Self::Vmess(c) => c.validate(),
            Self::Trojan(c) => c.validate(),
            Self::AnyTls(c) => c.validate(),
            Self::Tuic(c) => c.validate(),
            Self::Naive(c) => c.validate(),
            Self::TrustTunnel(c) => c.validate(),
            Self::Tsubasa(c) => c.validate(),
            Self::Snell(c) => c.validate(),
            Self::ShadowTls(c) => c.validate(),
            Self::Tun(c) => c.validate(),
            Self::Redirect(c) => c.validate(),
            Self::TProxy(c) => c.validate(),
            Self::Direct(c) => c.validate(),
            Self::Cloudflared(c) => c.validate(),
            Self::Ebpf(c) => validate_tag(c.effective_tag()),
        }
    }
}

fn listen_parse_only_field(
    bind_interface: Option<&str>,
    routing_mark: Option<u32>,
    reuse_addr: bool,
    udp_timeout: Option<&str>,
    detour: Option<&str>,
    proxy_protocol: bool,
    proxy_protocol_accept_no_header: bool,
) -> Option<(&'static str, &'static str)> {
    let set = |value: Option<&str>| value.is_some_and(|v| !v.trim().is_empty());
    if set(bind_interface) {
        Some((
            "bind_interface",
            "bind_interface is not implemented for inbounds; remove it or leave it unset",
        ))
    } else if routing_mark.is_some_and(|mark| mark != 0) {
        Some((
            "routing_mark",
            "routing_mark is not implemented for inbounds; remove it or set it to 0",
        ))
    } else if reuse_addr {
        Some((
            "reuse_addr",
            "reuse_addr is not implemented for inbounds; remove it or set it to false",
        ))
    } else if udp_timeout
        .is_some_and(|v| !v.trim().is_empty() && crate::types::parse_duration_secs(v) != Some(300))
    {
        Some((
            "udp_timeout",
            "udp_timeout is not implemented for this inbound; remove it or use the default \"5m\"",
        ))
    } else if set(detour) {
        Some((
            "detour",
            "detour is not implemented for inbounds; remove it or leave it unset",
        ))
    } else if proxy_protocol {
        Some((
            "proxy_protocol",
            "proxy_protocol is not implemented; remove it or set it to false",
        ))
    } else if proxy_protocol_accept_no_header {
        Some((
            "proxy_protocol_accept_no_header",
            "proxy_protocol_accept_no_header is not implemented; remove it or set it to false",
        ))
    } else {
        None
    }
}

fn tun_parse_only_field(c: &TunInboundConfig) -> Option<(&'static str, &'static str)> {
    let nat_mode_is_default = |value: &Option<String>| {
        value.as_deref().is_none_or(|v| {
            v.trim().is_empty() || v.trim().eq_ignore_ascii_case("endpoint_independent")
        })
    };
    if c.netns.as_deref().is_some_and(|v| !v.trim().is_empty()) {
        Some((
            "netns",
            "netns is not implemented for tun inbounds; remove it or leave it unset",
        ))
    } else if c.exclude_mptcp {
        Some((
            "exclude_mptcp",
            "exclude_mptcp is not implemented; remove it or set it to false",
        ))
    } else if c.loopback_address.iter().any(|v| !v.trim().is_empty()) {
        Some((
            "loopback_address",
            "loopback_address is not implemented; remove it or leave it empty",
        ))
    } else if !nat_mode_is_default(&c.udp_mapping) {
        Some((
            "udp_mapping",
            "udp_mapping is not implemented; remove it or use the default \"endpoint_independent\"",
        ))
    } else if !nat_mode_is_default(&c.udp_filtering) {
        Some((
            "udp_filtering",
            "udp_filtering is not implemented; remove it or use the default \"endpoint_independent\"",
        ))
    } else if c.udp_nat_max.is_some_and(|max| max != 0) {
        Some((
            "udp_nat_max",
            "udp_nat_max is not implemented; remove it or set it to 0",
        ))
    } else {
        None
    }
}

fn validate_tag(tag: &str) -> Result<(), String> {
    if tag.trim().is_empty() {
        return Err("inbound name must not be empty".to_owned());
    }
    Ok(())
}

fn validate_opt_transport(
    transport: Option<&crate::node::StreamTransportOptions>,
    inbound_name: &str,
) -> Result<(), String> {
    if let Some(transport) = transport {
        transport
            .validate()
            .map_err(|(_, msg)| format!("inbound '{inbound_name}': {msg}"))?;
    }
    Ok(())
}

fn effective_users_from(
    users: &[InboundUser],
    single_cred: Option<&str>,
    username: Option<&str>,
    flow: Option<&str>,
) -> Vec<InboundUser> {
    if !users.is_empty() {
        return users.to_vec();
    }
    if let Some(c) = single_cred.map(str::trim).filter(|s| !s.is_empty()) {
        vec![InboundUser {
            name: username.unwrap_or("default").to_owned(),
            credential: c.to_owned(),
            flow: flow.map(str::to_owned),
        }]
    } else {
        Vec::new()
    }
}

fn validate_users(
    inbound_name: &str,
    protocol: &str,
    users: &[InboundUser],
    require_name: bool,
) -> Result<(), String> {
    let mut seen = std::collections::HashSet::with_capacity(users.len());
    for (idx, u) in users.iter().enumerate() {
        if require_name && u.name.trim().is_empty() {
            return Err(format!(
                "inbound '{inbound_name}': {protocol} users[{idx}] username must not be empty"
            ));
        }
        if u.credential.trim().is_empty() {
            return Err(format!(
                "inbound '{inbound_name}': {protocol} users[{idx}] credential must not be empty"
            ));
        }
        let key = if require_name {
            (Some(u.name.as_str()), u.credential.as_str())
        } else {
            (None, u.credential.as_str())
        };
        if !seen.insert(key) {
            return Err(format!(
                "inbound '{inbound_name}': {protocol} users[{idx}] has duplicate credential"
            ));
        }
    }
    Ok(())
}

fn resolve_listen_addr(
    tag: &str,
    listen: Option<&str>,
    listen_port: Option<u16>,
) -> Result<SocketAddr, String> {
    match (listen.map(str::trim).filter(|s| !s.is_empty()), listen_port) {
        (Some(addr), Some(port)) => {
            if let Ok(sa) = addr.parse::<SocketAddr>() {
                return Ok(sa);
            }
            let combined = if addr.contains(':') && !addr.starts_with('[') {
                format!("[{addr}]:{port}")
            } else {
                format!("{addr}:{port}")
            };
            combined
                .parse::<SocketAddr>()
                .map_err(|_| format!("inbound '{tag}': invalid listen address '{combined}'"))
        }
        (Some(addr), None) => addr
            .parse::<SocketAddr>()
            .map_err(|_| format!("inbound '{tag}': invalid listen address '{addr}'")),
        (None, Some(port)) => Ok(SocketAddr::from(([0, 0, 0, 0], port))),
        (None, None) => Err(format!("inbound '{tag}': missing listen address")),
    }
}

fn validate_inbound_network(inbound_name: &str, network: &[String]) -> Result<(), String> {
    for item in network {
        if !matches!(item.trim().to_ascii_lowercase().as_str(), "tcp" | "udp") {
            return Err(format!(
                "inbound '{inbound_name}': invalid network '{item}'"
            ));
        }
    }
    Ok(())
}

fn is_valid_uuid_str(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (idx, &b) in bytes.iter().enumerate() {
        if matches!(idx, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}
