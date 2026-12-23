#![recursion_limit = "256"]

//! Clash/Zashboard-compatible HTTP/WebSocket control-plane API layered above `honk-core`.

#[cfg(unix)]
pub mod gateway;
pub mod userspace;

pub use userspace::UserspaceClashApiComponent;

use honk_config::group::GroupPolicy;
use honk_config::types::NodeProtocol;

/// Map a node protocol to a Clash-compatible type name.
pub(crate) fn clash_protocol_type(protocol: NodeProtocol) -> &'static str {
    match protocol {
        NodeProtocol::SS => "Shadowsocks",
        NodeProtocol::Trojan => "Trojan",
        NodeProtocol::VMess => "Vmess",
        NodeProtocol::VLess => "Vless",
        NodeProtocol::Socks5 => "Socks5",
        NodeProtocol::Hysteria2 => "Hysteria2",
        NodeProtocol::Tuic => "Tuic",
        NodeProtocol::AnyTLS => "AnyTLS",
        NodeProtocol::Snell => "Snell",
        NodeProtocol::Http => "Http",
        NodeProtocol::Naive => "Naive",
        NodeProtocol::TrustTunnel => "TrustTunnel",
        NodeProtocol::ShadowTls => "ShadowTLS",
        NodeProtocol::WireGuard => "WireGuard",
        NodeProtocol::Masque => "MASQUE",
        NodeProtocol::Direct => "Direct",
        NodeProtocol::Block => "Reject",
        NodeProtocol::Chain => "Chain",
        NodeProtocol::Tailscale => "Tailscale",
    }
}

/// Map a GroupPolicy to a Clash-compatible type name.
pub(crate) fn clash_group_type(policy: GroupPolicy) -> &'static str {
    match policy {
        GroupPolicy::Selector => "selector",
        GroupPolicy::URLTest => "url_test",
        GroupPolicy::LoadBalance => "load_balance",
        GroupPolicy::Fallback => "fallback",
        GroupPolicy::Score => "url_test",
    }
}

/// Split a tracked `"ip:port"` endpoint string into `(ip, port)`.
pub(crate) fn connection_addr_parts(raw: &str) -> (String, String) {
    if let Ok(addr) = raw.parse::<std::net::SocketAddr>() {
        return (addr.ip().to_string(), addr.port().to_string());
    }
    if let Ok(ip) = raw.parse::<std::net::IpAddr>() {
        return (ip.to_string(), String::new());
    }
    (String::new(), String::new())
}
