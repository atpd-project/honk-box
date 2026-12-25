#![recursion_limit = "256"]

//! Clash/Zashboard-compatible HTTP/WebSocket control-plane API layered above `honk-core`.

#[cfg(unix)]
pub mod gateway;
pub mod userspace;

pub use userspace::UserspaceClashApiComponent;

use axum::http::{HeaderMap, HeaderValue, Method, header};
use honk_config::group::GroupPolicy;
use honk_config::types::NodeProtocol;
use tower_http::cors::{AllowOrigin, CorsLayer};

/// Which web pages may use the API, from `access_control_*`.
#[derive(Clone, Default)]
pub struct AccessControl {
    origins: Vec<String>,
    private_network: bool,
}

impl AccessControl {
    pub fn new(config: &honk_config::experimental::ClashApiConfig) -> Self {
        Self {
            origins: config
                .access_control_allow_origin
                .iter()
                .map(|origin| origin.trim().to_ascii_lowercase())
                .collect(),
            private_network: config.access_control_allow_private_network,
        }
    }

    fn allows(&self, origin: &str) -> bool {
        let origin = origin.to_ascii_lowercase();
        self.origins.is_empty()
            || self
                .origins
                .iter()
                .any(|allowed| match allowed.split_once('*') {
                    Some((start, end)) => {
                        origin.len() >= start.len() + end.len()
                            && origin.starts_with(start)
                            && origin.ends_with(end)
                    }
                    None => *allowed == origin,
                })
    }

    /// Without a secret, local pages may use the API whatever the list says.
    pub(crate) fn cors(&self, has_secret: bool) -> CorsLayer {
        let access = self.clone();
        CorsLayer::new()
            .allow_origin(if self.allows("*") {
                AllowOrigin::any()
            } else {
                AllowOrigin::predicate(move |origin, _| {
                    origin.to_str().is_ok_and(|origin| access.allows(origin))
                        || !has_secret && is_local(origin)
                })
            })
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
            .allow_private_network(self.private_network)
    }

    /// Why a request must be refused before its credential is looked at.
    ///
    /// A listener without a secret is loopback-only, but a web page the user
    /// opens can still send requests to it, directly or through a name rebound
    /// to 127.0.0.1. So the host must be local, and the page local or listed by
    /// its full origin. Browsers do not apply CORS to WebSocket upgrades, so
    /// those are checked here with a secret too.
    pub(crate) fn refusal(&self, headers: &HeaderMap, has_secret: bool) -> Option<&'static str> {
        let host = headers.get(header::HOST);
        let origin = headers.get(header::ORIGIN);
        if !has_secret {
            let listed = |origin: &HeaderValue| {
                origin.to_str().is_ok_and(|origin| {
                    self.origins.iter().any(|allowed| {
                        !allowed.contains('*') && allowed.eq_ignore_ascii_case(origin)
                    })
                })
            };
            let admitted =
                host.is_none_or(is_local) && origin.is_none_or(|o| is_local(o) || listed(o));
            return (!admitted).then_some(FOREIGN_PAGE);
        }
        let upgrade = headers
            .get(header::UPGRADE)
            .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket"));
        let origin = origin.filter(|_| upgrade)?;
        let admitted = origin.to_str().is_ok_and(|origin| {
            let same_host = origin.split_once("://").is_some_and(|(_, page)| {
                host.is_some_and(|host| host.as_bytes().eq_ignore_ascii_case(page.as_bytes()))
            });
            same_host || self.allows(origin)
        });
        (!admitted).then_some(
            "experimental.clash_api.access_control_allow_origin does not list this page's origin",
        )
    }
}

fn is_local(value: &HeaderValue) -> bool {
    let Some(host) = value
        .to_str()
        .ok()
        .and_then(|value| value.parse::<axum::http::Uri>().ok())
        .and_then(|uri| uri.host().map(str::to_owned))
    else {
        return false;
    };
    host.eq_ignore_ascii_case("localhost")
        || host
            .trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

const FOREIGN_PAGE: &str = "the Clash API without a secret answers only this machine; to use it from another site, set experimental.clash_api.secret or list the site in access_control_allow_origin";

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
    use super::*;

    fn access(origins: &[&str]) -> AccessControl {
        AccessControl::new(&honk_config::experimental::ClashApiConfig {
            access_control_allow_origin: origins.iter().map(|&o| o.to_owned()).collect(),
            ..Default::default()
        })
    }

    fn headers(host: &str, origin: Option<&str>, upgrade: bool) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, host.parse().unwrap());
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, origin.parse().unwrap());
        }
        if upgrade {
            headers.insert(header::UPGRADE, "WebSocket".parse().unwrap());
        }
        headers
    }

    #[test]
    fn a_listener_without_a_secret_refuses_other_sites() {
        let admitted = |origins: &[&str], host: &str, origin: Option<&str>| {
            access(origins)
                .refusal(&headers(host, origin, false), false)
                .is_none()
        };
        let local = "127.0.0.1:9090";
        let site = Some("https://site.example");
        assert!(access(&[]).refusal(&HeaderMap::new(), false).is_none());
        assert!(admitted(&[], local, None));
        assert!(admitted(&[], "[::1]:9090", Some("http://localhost:3000")));
        assert!(!admitted(&[], local, site));
        assert!(!admitted(&[], local, Some("null")));
        assert!(!admitted(&[], "site.example:9090", None));

        assert!(admitted(&["https://Site.example"], local, site));
        assert!(!admitted(&["https://site.example"], "site.example", site));
        assert!(!admitted(&["https://other.example"], local, site));
        for pattern in ["*", "https://*", "https://*.example"] {
            assert!(!admitted(&[pattern], local, site), "{pattern}");
        }
        assert!(!admitted(&["https://*.a"], local, Some("https://*.a")));
    }

    #[test]
    fn a_secret_leaves_only_websocket_origins_to_check() {
        let admitted = |origins: &[&str], origin: Option<&str>, upgrade: bool| {
            access(origins)
                .refusal(&headers("router.lan:9090", origin, upgrade), true)
                .is_none()
        };
        let listed = ["https://*.panel.example"];
        let site = Some("https://site.example");
        assert!(admitted(&[], site, true));
        assert!(admitted(&listed, None, true));
        assert!(admitted(&listed, Some("https://a.panel.example"), true));
        assert!(admitted(&listed, Some("http://router.lan:9090"), true));
        assert!(admitted(&listed, site, false));
        assert!(!admitted(&listed, site, true));
        assert!(!admitted(&listed, Some("https://panel.example"), true));
    }
}
