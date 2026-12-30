use std::collections::BTreeMap;
use std::net::SocketAddr;

use serde::{Deserialize, Serialize};

use super::is_false;
use super::routing::StringOrVec;
use super::upstream::{DnsUpstream, DohMethod};
use crate::routing::DomainResolverConfig;
use crate::types::DnsProtocol;

/// TLS settings for a DNS server (`dns.servers[].tls`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DnsServerTlsConfig {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub insecure: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alpn: Vec<String>,
}

macro_rules! define_dns_server {
    (
        $(#[$struct_meta:meta])*
        pub struct $name:ident {
            $(
                $(#[$field_meta:meta])*
                pub $field:ident : $ty:ty
            ),* $(,)?
        }
    ) => {
        $(#[$struct_meta])*
        #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            #[serde(default, skip_serializing_if = "String::is_empty")]
            pub tag: String,
            $(
                $(#[$field_meta])*
                pub $field: $ty,
            )*
        }
    };
}

define_dns_server! {
    /// Plain UDP or TCP DNS server (`"type": "udp"` or `"tcp"`).
    pub struct PlainDnsServer {
        pub server: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub server_port: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domain_resolver: Option<DomainResolverConfig>,
        #[serde(skip)]
        pub tls_server_name: Option<String>,
        #[serde(default, skip_serializing)]
        pub method: DohMethod,
        #[serde(
            default,
            deserialize_with = "deserialize_dns_server_headers",
            skip_serializing
        )]
        pub headers: BTreeMap<String, String>,
    }
}

define_dns_server! {
    /// TLS or QUIC DNS server (`"type": "tls"` or `"quic"`).
    pub struct TlsDnsServer {
        pub server: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub server_port: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domain_resolver: Option<DomainResolverConfig>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tls: Option<DnsServerTlsConfig>,
        #[serde(default, skip_serializing)]
        pub method: DohMethod,
        #[serde(
            default,
            deserialize_with = "deserialize_dns_server_headers",
            skip_serializing
        )]
        pub headers: BTreeMap<String, String>,
    }
}

define_dns_server! {
    /// DoH or DoH3 DNS server (`"type": "https"` or `"h3"`).
    pub struct DohDnsServer {
        pub server: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub server_port: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domain_resolver: Option<DomainResolverConfig>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tls: Option<DnsServerTlsConfig>,
        #[serde(default, skip_serializing_if = "DohMethod::is_post")]
        pub method: DohMethod,
        #[serde(
            default,
            deserialize_with = "deserialize_dns_server_headers",
            skip_serializing_if = "BTreeMap::is_empty"
        )]
        pub headers: BTreeMap<String, String>,
    }
}

define_dns_server! {
    /// Tailscale MagicDNS server (`"type": "tailscale"`). The loader reads
    /// sing-box's `endpoint` as `server`.
    pub struct TailscaleDnsServer {
        pub server: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
    }
}

define_dns_server! {
    /// System local DNS resolver (`"type": "local"`).
    pub struct LocalDnsServer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub prefer_go: Option<bool>,
    }
}

define_dns_server! {
    /// systemd-resolved DNS server (`"type": "resolved"`).
    pub struct ResolvedDnsServer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub service: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
    }
}

define_dns_server! {
    /// DHCP-discovered DNS server (`"type": "dhcp"`).
    pub struct DhcpDnsServer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub interface: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
    }
}

define_dns_server! {
    /// Multicast DNS server (`"type": "mdns"`).
    pub struct MdnsDnsServer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detour: Option<String>,
    }
}

define_dns_server! {
    /// Composite DNS server group (`"type": "group"`).
    pub struct GroupDnsServer {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub servers: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub strategy: Option<String>,
    }
}

define_dns_server! {
    /// Synthetic RCODE DNS server (`"type": "rcode"`).
    pub struct RcodeDnsServer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
    }
}

/// Predefined entry value for a `hosts` DNS server (single IP, IP list, or domain name).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HostsDnsPredefinedValue {
    Address(std::net::IpAddr),
    Domain(String),
    Addresses(Vec<std::net::IpAddr>),
}

fn deserialize_hosts_path<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(Option::<StringOrVec>::deserialize(d)?
        .map(StringOrVec::into_vec)
        .unwrap_or_default())
}

define_dns_server! {
    /// Static hosts DNS server (`"type": "hosts"`).
    pub struct HostsDnsServer {
        #[serde(
            default,
            deserialize_with = "deserialize_hosts_path",
            skip_serializing_if = "Vec::is_empty"
        )]
        pub path: Vec<String>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        pub predefined: BTreeMap<String, HostsDnsPredefinedValue>,
    }
}

impl HostsDnsServer {
    /// The files to read. As in sing-box, no `path` means the system hosts
    /// file, which may be absent.
    pub fn source_paths(&self) -> Vec<String> {
        if !self.path.is_empty() {
            return self.path.clone();
        }
        let system = system_hosts_path();
        if std::path::Path::new(&system).is_file() {
            vec![system]
        } else {
            Vec::new()
        }
    }
}

fn system_hosts_path() -> String {
    #[cfg(windows)]
    if let Ok(root) = std::env::var("SystemRoot") {
        return format!(r"{root}\System32\drivers\etc\hosts");
    }
    super::SYSTEM_HOSTS_PATH.to_owned()
}

/// Typed `sing-box` 1.12+ DNS server entry (`dns.servers[]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum DnsServer {
    Udp(PlainDnsServer),
    Tcp(PlainDnsServer),
    Tls(TlsDnsServer),
    Https(DohDnsServer),
    H3(DohDnsServer),
    Quic(TlsDnsServer),
    Tailscale(TailscaleDnsServer),
    Local(LocalDnsServer),
    Resolved(ResolvedDnsServer),
    Dhcp(DhcpDnsServer),
    Mdns(MdnsDnsServer),
    Group(GroupDnsServer),
    Rcode(RcodeDnsServer),
    Hosts(HostsDnsServer),
}

fn deserialize_dns_server_headers<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<String, String>, D::Error> {
    let raw = Option::<BTreeMap<String, serde_json::Value>>::deserialize(d)?.unwrap_or_default();
    let mut headers = BTreeMap::new();
    for (k, v) in raw {
        let s = match v {
            serde_json::Value::String(s) => s,
            serde_json::Value::Array(arr) if arr.len() == 1 => arr[0]
                .as_str()
                .ok_or_else(|| serde::de::Error::custom("header array value must be string"))?
                .to_owned(),
            _ => {
                return Err(serde::de::Error::custom(
                    "DNS header value must be a string",
                ));
            }
        };
        headers.insert(k, s);
    }
    crate::node::headers::normalize(&mut headers).map_err(serde::de::Error::custom)?;
    Ok(headers)
}

fn format_dns_host_port(host: &str, port: u16) -> String {
    let host = host.trim();
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

impl From<&DnsUpstream> for DnsServer {
    fn from(u: &DnsUpstream) -> Self {
        Self::from_upstream(u)
    }
}

impl From<DnsUpstream> for DnsServer {
    fn from(u: DnsUpstream) -> Self {
        Self::from_upstream(&u)
    }
}

impl DnsServer {
    pub fn tag(&self) -> &str {
        match self {
            Self::Udp(s) | Self::Tcp(s) => &s.tag,
            Self::Tls(s) | Self::Quic(s) => &s.tag,
            Self::Https(s) | Self::H3(s) => &s.tag,
            Self::Tailscale(s) => &s.tag,
            Self::Local(s) => &s.tag,
            Self::Resolved(s) => &s.tag,
            Self::Dhcp(s) => &s.tag,
            Self::Mdns(s) => &s.tag,
            Self::Group(s) => &s.tag,
            Self::Rcode(s) => &s.tag,
            Self::Hosts(s) => &s.tag,
        }
    }

    pub fn from_upstream(u: &DnsUpstream) -> Self {
        let tls =
            (u.tls_server_name.is_some() || u.tls_insecure || !u.tls_alpn.is_empty()).then(|| {
                DnsServerTlsConfig {
                    enabled: false,
                    server_name: u.tls_server_name.clone(),
                    insecure: u.tls_insecure,
                    alpn: u.tls_alpn.clone(),
                }
            });
        let (server, server_port, path) = if u.protocol == DnsProtocol::Tailscale {
            (
                u.address
                    .strip_prefix("tailscale://")
                    .unwrap_or(&u.address)
                    .to_owned(),
                None,
                None,
            )
        } else if matches!(u.protocol, DnsProtocol::Https | DnsProtocol::H3)
            && let Ok(parsed) = url::Url::parse(&u.address)
        {
            let host = parsed.host_str().unwrap_or_default().to_owned();
            let port = parsed.port();
            let p = match parsed.query() {
                Some(q) => format!("{}?{q}", parsed.path()),
                None => parsed.path().to_owned(),
            };
            (
                host,
                port,
                (!p.is_empty() && p != "/dns-query").then_some(p),
            )
        } else if let Ok(sa) = u.address.parse::<SocketAddr>() {
            (sa.ip().to_string(), Some(sa.port()), None)
        } else if let Some((h, p)) = u.address.rsplit_once(':')
            && let Ok(port) = p.parse::<u16>()
        {
            (
                h.trim_matches(|c| c == '[' || c == ']').to_owned(),
                Some(port),
                None,
            )
        } else {
            (u.address.clone(), None, None)
        };
        match u.protocol {
            DnsProtocol::Udp => DnsServer::Udp(PlainDnsServer {
                tag: u.name.clone(),
                server,
                server_port,
                detour: u.outbound.clone(),
                domain_resolver: u.domain_resolver.clone(),
                tls_server_name: u.tls_server_name.clone(),
                method: u.method,
                headers: u.headers.clone(),
            }),
            DnsProtocol::Tcp => DnsServer::Tcp(PlainDnsServer {
                tag: u.name.clone(),
                server,
                server_port,
                detour: u.outbound.clone(),
                domain_resolver: u.domain_resolver.clone(),
                tls_server_name: u.tls_server_name.clone(),
                method: u.method,
                headers: u.headers.clone(),
            }),
            DnsProtocol::Tls => DnsServer::Tls(TlsDnsServer {
                tag: u.name.clone(),
                server,
                server_port,
                detour: u.outbound.clone(),
                domain_resolver: u.domain_resolver.clone(),
                tls,
                method: u.method,
                headers: u.headers.clone(),
            }),
            DnsProtocol::Quic => DnsServer::Quic(TlsDnsServer {
                tag: u.name.clone(),
                server,
                server_port,
                detour: u.outbound.clone(),
                domain_resolver: u.domain_resolver.clone(),
                tls,
                method: u.method,
                headers: u.headers.clone(),
            }),
            DnsProtocol::Https => DnsServer::Https(DohDnsServer {
                tag: u.name.clone(),
                server,
                server_port,
                path,
                detour: u.outbound.clone(),
                domain_resolver: u.domain_resolver.clone(),
                tls,
                method: u.method,
                headers: u.headers.clone(),
            }),
            DnsProtocol::H3 => DnsServer::H3(DohDnsServer {
                tag: u.name.clone(),
                server,
                server_port,
                path,
                detour: u.outbound.clone(),
                domain_resolver: u.domain_resolver.clone(),
                tls,
                method: u.method,
                headers: u.headers.clone(),
            }),
            DnsProtocol::Tailscale => DnsServer::Tailscale(TailscaleDnsServer {
                tag: u.name.clone(),
                server,
                detour: u.outbound.clone(),
            }),
            DnsProtocol::Local => DnsServer::Local(LocalDnsServer {
                tag: u.name.clone(),
                detour: u.outbound.clone(),
                prefer_go: None,
            }),
            DnsProtocol::Resolved => DnsServer::Resolved(ResolvedDnsServer {
                tag: u.name.clone(),
                service: (!u.address.trim().is_empty() && u.address != "systemd-resolved")
                    .then(|| u.address.clone()),
                detour: u.outbound.clone(),
            }),
            DnsProtocol::Dhcp => DnsServer::Dhcp(DhcpDnsServer {
                tag: u.name.clone(),
                interface: (!u.address.trim().is_empty() && u.address != "auto")
                    .then(|| u.address.clone()),
                detour: u.outbound.clone(),
            }),
            DnsProtocol::Mdns => DnsServer::Mdns(MdnsDnsServer {
                tag: u.name.clone(),
                detour: u.outbound.clone(),
            }),
            DnsProtocol::Group => {
                let (strategy, members) = u.group_spec();
                DnsServer::Group(GroupDnsServer {
                    tag: u.name.clone(),
                    servers: members.into_iter().map(str::to_owned).collect(),
                    strategy: (strategy != "parallel").then(|| strategy.to_owned()),
                })
            }
            DnsProtocol::Hosts => DnsServer::Hosts(HostsDnsServer {
                tag: u.name.clone(),
                ..serde_json::from_str(&u.address).unwrap_or_default()
            }),
            DnsProtocol::Rcode => DnsServer::Rcode(RcodeDnsServer {
                tag: u.name.clone(),
                code: Some(u.address.clone()),
            }),
        }
    }

    pub(crate) fn detour_mut(&mut self) -> Option<&mut String> {
        match self {
            DnsServer::Udp(w) | DnsServer::Tcp(w) => w.detour.as_mut(),
            DnsServer::Tls(w) | DnsServer::Quic(w) => w.detour.as_mut(),
            DnsServer::Https(w) | DnsServer::H3(w) => w.detour.as_mut(),
            DnsServer::Tailscale(w) => w.detour.as_mut(),
            DnsServer::Local(w) => w.detour.as_mut(),
            DnsServer::Resolved(w) => w.detour.as_mut(),
            DnsServer::Dhcp(w) => w.detour.as_mut(),
            DnsServer::Mdns(w) => w.detour.as_mut(),
            DnsServer::Group(_) | DnsServer::Rcode(_) | DnsServer::Hosts(_) => None,
        }
    }

    pub fn to_upstream(&self) -> Option<DnsUpstream> {
        match self {
            DnsServer::Hosts(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: serde_json::to_string(w).ok()?,
                protocol: DnsProtocol::Hosts,
                ..Default::default()
            }),
            DnsServer::Rcode(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: w.code.clone().unwrap_or_else(|| "NOERROR".to_owned()),
                protocol: DnsProtocol::Rcode,
                ..Default::default()
            }),
            DnsServer::Local(w) => Some(DnsUpstream {
                name: if w.tag.trim().is_empty() {
                    "local".to_owned()
                } else {
                    w.tag.clone()
                },
                address: "local".to_owned(),
                protocol: DnsProtocol::Local,
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                ..Default::default()
            }),
            DnsServer::Resolved(w) => Some(DnsUpstream {
                name: if w.tag.trim().is_empty() {
                    "resolved".to_owned()
                } else {
                    w.tag.clone()
                },
                address: w
                    .service
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "systemd-resolved".to_owned()),
                protocol: DnsProtocol::Resolved,
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                ..Default::default()
            }),
            DnsServer::Dhcp(w) => Some(DnsUpstream {
                name: if w.tag.trim().is_empty() {
                    "dhcp".to_owned()
                } else {
                    w.tag.clone()
                },
                address: w
                    .interface
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "auto".to_owned()),
                protocol: DnsProtocol::Dhcp,
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                ..Default::default()
            }),
            DnsServer::Mdns(w) => Some(DnsUpstream {
                name: if w.tag.trim().is_empty() {
                    "mdns".to_owned()
                } else {
                    w.tag.clone()
                },
                address: "224.0.0.251:5353".to_owned(),
                protocol: DnsProtocol::Mdns,
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                ..Default::default()
            }),
            DnsServer::Group(w) => {
                let strategy = w
                    .strategy
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("parallel");
                let members = w
                    .servers
                    .iter()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(",");
                Some(DnsUpstream {
                    name: w.tag.clone(),
                    address: format!("{strategy}:{members}"),
                    protocol: DnsProtocol::Group,
                    ..Default::default()
                })
            }
            DnsServer::Udp(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: format_dns_host_port(&w.server, w.server_port.unwrap_or(53)),
                protocol: DnsProtocol::Udp,
                tls_server_name: w.tls_server_name.clone(),
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                domain_resolver: w.domain_resolver.clone().filter(|r| !r.is_unset()),
                method: w.method,
                headers: w.headers.clone(),
                ..Default::default()
            }),
            DnsServer::Tcp(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: format_dns_host_port(&w.server, w.server_port.unwrap_or(53)),
                protocol: DnsProtocol::Tcp,
                tls_server_name: w.tls_server_name.clone(),
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                domain_resolver: w.domain_resolver.clone().filter(|r| !r.is_unset()),
                method: w.method,
                headers: w.headers.clone(),
                ..Default::default()
            }),
            DnsServer::Tls(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: format_dns_host_port(&w.server, w.server_port.unwrap_or(853)),
                protocol: DnsProtocol::Tls,
                tls_server_name: w.tls.as_ref().and_then(|t| t.server_name.clone()),
                tls_insecure: w.tls.as_ref().is_some_and(|t| t.insecure),
                tls_alpn: w.tls.as_ref().map(|t| t.alpn.clone()).unwrap_or_default(),
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                domain_resolver: w.domain_resolver.clone().filter(|r| !r.is_unset()),
                method: w.method,
                headers: w.headers.clone(),
            }),
            DnsServer::Quic(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: format_dns_host_port(&w.server, w.server_port.unwrap_or(853)),
                protocol: DnsProtocol::Quic,
                tls_server_name: w.tls.as_ref().and_then(|t| t.server_name.clone()),
                tls_insecure: w.tls.as_ref().is_some_and(|t| t.insecure),
                tls_alpn: w.tls.as_ref().map(|t| t.alpn.clone()).unwrap_or_default(),
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                domain_resolver: w.domain_resolver.clone().filter(|r| !r.is_unset()),
                method: w.method,
                headers: w.headers.clone(),
            }),
            DnsServer::Https(w) => {
                let path = w.path.as_deref().unwrap_or("/dns-query");
                Some(DnsUpstream {
                    name: w.tag.clone(),
                    address: format!(
                        "https://{}{path}",
                        format_dns_host_port(&w.server, w.server_port.unwrap_or(443))
                    ),
                    protocol: DnsProtocol::Https,
                    tls_server_name: w.tls.as_ref().and_then(|t| t.server_name.clone()),
                    tls_insecure: w.tls.as_ref().is_some_and(|t| t.insecure),
                    tls_alpn: w.tls.as_ref().map(|t| t.alpn.clone()).unwrap_or_default(),
                    outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                    domain_resolver: w.domain_resolver.clone().filter(|r| !r.is_unset()),
                    method: w.method,
                    headers: w.headers.clone(),
                })
            }
            DnsServer::H3(w) => {
                let path = w.path.as_deref().unwrap_or("/dns-query");
                Some(DnsUpstream {
                    name: w.tag.clone(),
                    address: format!(
                        "https://{}{path}",
                        format_dns_host_port(&w.server, w.server_port.unwrap_or(443))
                    ),
                    protocol: DnsProtocol::H3,
                    tls_server_name: w.tls.as_ref().and_then(|t| t.server_name.clone()),
                    tls_insecure: w.tls.as_ref().is_some_and(|t| t.insecure),
                    tls_alpn: w.tls.as_ref().map(|t| t.alpn.clone()).unwrap_or_default(),
                    outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                    domain_resolver: w.domain_resolver.clone().filter(|r| !r.is_unset()),
                    method: w.method,
                    headers: w.headers.clone(),
                })
            }
            DnsServer::Tailscale(w) => Some(DnsUpstream {
                name: w.tag.clone(),
                address: w
                    .server
                    .strip_prefix("tailscale://")
                    .unwrap_or(&w.server)
                    .to_owned(),
                protocol: DnsProtocol::Tailscale,
                outbound: w.detour.clone().filter(|d| !d.trim().is_empty()),
                ..Default::default()
            }),
        }
    }
}
