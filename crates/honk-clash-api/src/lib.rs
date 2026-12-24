#![recursion_limit = "256"]

//! Clash/Zashboard-compatible HTTP/WebSocket control-plane API layered above `honk-core`.

#[cfg(unix)]
pub mod gateway;
pub mod userspace;

pub use userspace::UserspaceClashApiComponent;

use honk_config::group::GroupPolicy;
use honk_config::types::NodeProtocol;

/// Whether a request to a listener without a secret comes from this machine.
/// Such a listener is loopback-only, but a web page the user opens can still
/// send requests to it, directly or through a name rebound to 127.0.0.1.
pub(crate) fn from_local_page(headers: &http::HeaderMap) -> bool {
    [http::header::HOST, http::header::ORIGIN]
        .into_iter()
        .filter_map(|name| headers.get(name))
        .all(|value| {
            let Some(host) = value
                .to_str()
                .ok()
                .and_then(|value| value.parse::<http::Uri>().ok())
                .and_then(|uri| uri.host().map(str::to_owned))
            else {
                return false;
            };
            host.eq_ignore_ascii_case("localhost")
                || host
                    .trim_matches(['[', ']'])
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        })
}

pub(crate) const FOREIGN_PAGE: &str = "the Clash API without a secret answers only this machine; set experimental.clash_api.secret to use it from another site";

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

#[cfg(test)]
mod tests {
    #[test]
    fn a_listener_without_a_secret_refuses_other_sites() {
        let allowed = |host: &str, origin: Option<&str>| {
            let mut headers = http::HeaderMap::new();
            headers.insert(http::header::HOST, host.parse().unwrap());
            if let Some(origin) = origin {
                headers.insert(http::header::ORIGIN, origin.parse().unwrap());
            }
            super::from_local_page(&headers)
        };
        assert!(super::from_local_page(&http::HeaderMap::new()));
        assert!(allowed("127.0.0.1:9090", None));
        assert!(allowed("[::1]:9090", Some("http://localhost:3000")));
        assert!(!allowed("127.0.0.1:9090", Some("https://site.example")));
        assert!(!allowed("127.0.0.1:9090", Some("null")));
        assert!(!allowed("site.example:9090", None));
    }
}
