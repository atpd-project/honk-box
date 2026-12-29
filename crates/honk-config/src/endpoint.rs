//! Bidirectional L3 Endpoint configuration (`"endpoints"` section).

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::{Deserialize, Serialize};

use crate::node::{decode_wireguard_key, parse_wireguard_local_ip};

/// Supported bidirectional L3 endpoint types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EndpointType {
    /// WireGuard multi-peer bidirectional L3 endpoint (`gotatun` + `ShardedNetstack`).
    WireGuard,
    /// RFC 9484 MASQUE (`CONNECT-IP`) HTTP/3 server endpoint.
    Masque,
    /// Tailscale / Headscale mesh endpoint (`honk-tailscale`).
    Tailscale,
}

impl EndpointType {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "wireguard" | "wg" => Some(Self::WireGuard),
            "masque" | "masque-server" | "connect-ip" => Some(Self::Masque),
            "tailscale" | "ts" => Some(Self::Tailscale),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::WireGuard => "wireguard",
            Self::Masque => "masque",
            Self::Tailscale => "tailscale",
        }
    }
}

/// Static peer entry for a `wireguard` endpoint (`peer: <pub_b64>[@<endpoint>][/<allowed_ips>]`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndpointPeer {
    pub public_key: String,
    #[serde(default, alias = "pre_shared_key")]
    pub preshared_key: Option<String>,
    #[serde(default)]
    pub endpoint: Option<String>,
    /// sing-box peer spelling: `address` + `port` (synthesized into `endpoint` when `endpoint` is omitted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// sing-box peer spelling: `address` + `port`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default)]
    pub allowed_ips: Vec<String>,
    #[serde(default, alias = "persistent_keepalive_interval")]
    pub persistent_keepalive: Option<u16>,
}

impl EndpointPeer {
    /// Return the effective `host:port` endpoint string, combining sing-box
    /// `address` + `port` when `endpoint` is omitted.
    pub fn effective_endpoint(&self) -> Option<String> {
        if let Some(ep) = self
            .endpoint
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(ep.to_owned());
        }
        let addr = self
            .address
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        let port = self.port?;
        if addr.contains(':') && !addr.starts_with('[') {
            Some(format!("[{addr}]:{port}"))
        } else {
            Some(format!("{addr}:{port}"))
        }
    }
}

impl fmt::Debug for EndpointPeer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EndpointPeer")
            .field("public_key", &self.public_key)
            .field(
                "preshared_key",
                &self.preshared_key.as_ref().map(|_| "<redacted>"),
            )
            .field("endpoint", &self.endpoint)
            .field("address", &self.address)
            .field("port", &self.port)
            .field("allowed_ips", &self.allowed_ips)
            .field("persistent_keepalive", &self.persistent_keepalive)
            .finish()
    }
}

/// TLS certificate configuration for a MASQUE endpoint.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EndpointTlsConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub certificate_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
}

/// Native WireGuard endpoint configuration.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireGuardEndpointConfig {
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen_port: Option<u16>,
    #[serde(
        default,
        alias = "local_address",
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_address_list"
    )]
    pub address: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub peers: Vec<EndpointPeer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub advertise_routes: Vec<String>,
}

impl fmt::Debug for WireGuardEndpointConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WireGuardEndpointConfig")
            .field("tag", &self.tag)
            .field("listen", &self.listen)
            .field("listen_port", &self.listen_port)
            .field("address", &self.address)
            .field(
                "private_key",
                &self.private_key.as_ref().map(|_| "<redacted>"),
            )
            .field("peers", &self.peers)
            .field("mtu", &self.mtu)
            .field("advertise_routes", &self.advertise_routes)
            .finish()
    }
}

impl WireGuardEndpointConfig {
    pub fn listen_addr(&self) -> Result<SocketAddr, String> {
        if self
            .listen
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_none()
            && self.listen_port.is_none()
        {
            // Client-only WireGuard endpoint: bind an ephemeral UDP port (sing-box parity).
            return Ok(SocketAddr::from(([0, 0, 0, 0], 0)));
        }
        resolve_listen_addr(&self.tag, self.listen.as_deref(), self.listen_port)
    }

    pub fn effective_mtu(&self) -> u16 {
        self.mtu.unwrap_or(1280)
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_common_endpoint(&self.tag, self.mtu, &self.address)?;
        self.listen_addr()?;
        let priv_key = self
            .private_key
            .as_deref()
            .ok_or_else(|| format!("endpoint '{}': wireguard requires private_key", self.tag))?;
        if decode_wireguard_key(priv_key).is_none() {
            return Err(format!(
                "endpoint '{}': invalid wireguard private_key (expected 32-byte base64)",
                self.tag
            ));
        }
        if self.peers.is_empty() {
            return Err(format!(
                "endpoint '{}': wireguard requires at least one peer",
                self.tag
            ));
        }
        for (idx, peer) in self.peers.iter().enumerate() {
            if decode_wireguard_key(&peer.public_key).is_none() {
                return Err(format!(
                    "endpoint '{}': peers[{idx}] invalid peer public_key (expected 32-byte base64)",
                    self.tag
                ));
            }
            if let Some(psk) = peer.preshared_key.as_deref()
                && decode_wireguard_key(psk).is_none()
            {
                return Err(format!(
                    "endpoint '{}': peers[{idx}] invalid peer preshared_key",
                    self.tag
                ));
            }
            if peer.address.is_some() != peer.port.is_some() && peer.endpoint.is_none() {
                return Err(format!(
                    "endpoint '{}': peers[{idx}] must set both 'address' and 'port' (or 'endpoint')",
                    self.tag
                ));
            }
            if let Some(ep) = peer.effective_endpoint() {
                validate_peer_endpoint(&self.tag, idx, &ep)?;
            }
            for raw in &peer.allowed_ips {
                if raw.parse::<ipnet::IpNet>().is_err() {
                    return Err(format!(
                        "endpoint '{}': peers[{idx}] invalid allowed_ips CIDR '{raw}' (expected IPv4/IPv6 prefix like 0.0.0.0/0)",
                        self.tag
                    ));
                }
            }
        }
        Ok(())
    }
}

fn validate_peer_endpoint(tag: &str, idx: usize, raw: &str) -> Result<(), String> {
    if raw.parse::<SocketAddr>().is_ok() {
        return Ok(());
    }
    let Some((host, port_str)) = raw.rsplit_once(':') else {
        return Err(format!(
            "endpoint '{tag}': peers[{idx}] invalid peer endpoint '{raw}' (expected host:port or IP:port)"
        ));
    };
    let host = host.trim();
    let port: u16 = port_str.parse().map_err(|_| {
        format!("endpoint '{tag}': peers[{idx}] invalid peer endpoint port in '{raw}'")
    })?;
    if host.is_empty() || host.chars().any(char::is_whitespace) || port == 0 {
        return Err(format!(
            "endpoint '{tag}': peers[{idx}] invalid peer endpoint '{raw}' (expected host:port with port 1..=65535)"
        ));
    }
    Ok(())
}

/// Authenticated client entry for a `masque` server endpoint (`sing-box` `masque-server` parity).
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasqueUserConfig {
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_address_list"
    )]
    pub address: Vec<String>,
    /// Opt-in CIDRs this client is authorized to advertise via ROUTE_ADVERTISEMENT.
    /// Empty by default (reject all client-advertised routes, matching sing-box).
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_address_list"
    )]
    pub allowed_routes: Vec<String>,
}

impl fmt::Debug for MasqueUserConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MasqueUserConfig")
            .field("username", &self.username)
            .field("password", &"<redacted>")
            .field("address", &self.address)
            .field("allowed_routes", &self.allowed_routes)
            .finish()
    }
}

fn default_true() -> bool {
    true
}

/// Native MASQUE (`CONNECT-IP`) HTTP/3 server endpoint configuration.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasqueEndpointConfig {
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen_port: Option<u16>,
    #[serde(
        default,
        alias = "local_address",
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deser_address_list"
    )]
    pub address: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub advertise_routes: Vec<String>,
    #[serde(default = "default_true")]
    pub allow_peer_forward: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<EndpointTlsConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<MasqueUserConfig>,
}

impl Default for MasqueEndpointConfig {
    fn default() -> Self {
        Self {
            tag: String::new(),
            listen: None,
            listen_port: None,
            address: Vec::new(),
            mtu: None,
            advertise_routes: Vec::new(),
            allow_peer_forward: true,
            tls: None,
            path: None,
            username: None,
            password: None,
            users: Vec::new(),
        }
    }
}

impl fmt::Debug for MasqueEndpointConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MasqueEndpointConfig")
            .field("tag", &self.tag)
            .field("listen", &self.listen)
            .field("listen_port", &self.listen_port)
            .field("address", &self.address)
            .field("mtu", &self.mtu)
            .field("advertise_routes", &self.advertise_routes)
            .field("allow_peer_forward", &self.allow_peer_forward)
            .field("tls", &self.tls)
            .field("path", &self.path)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("users", &self.users)
            .finish()
    }
}

impl MasqueEndpointConfig {
    pub fn listen_addr(&self) -> Result<SocketAddr, String> {
        resolve_listen_addr(&self.tag, self.listen.as_deref(), self.listen_port)
    }

    pub fn effective_mtu(&self) -> u16 {
        self.mtu.unwrap_or(1280)
    }

    pub fn tls_cert(&self) -> Option<&str> {
        self.tls
            .as_ref()
            .and_then(|tls| tls.certificate_path.as_deref())
    }

    pub fn tls_key(&self) -> Option<&str> {
        self.tls.as_ref().and_then(|tls| tls.key_path.as_deref())
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_common_endpoint(&self.tag, self.mtu, &self.address)?;
        self.listen_addr()?;
        if self.tls_cert().is_none() || self.tls_key().is_none() {
            return Err(format!(
                "endpoint '{}': masque server requires tls.certificate_path and tls.key_path",
                self.tag
            ));
        }
        let mut pool_v4 = None;
        let mut pool_v6 = None;
        let mut server_nets: Vec<ipnet::IpNet> = Vec::with_capacity(self.address.len());
        for raw in &self.address {
            let net = raw.parse::<ipnet::IpNet>().map_err(|_| {
                format!(
                    "endpoint '{}': invalid masque address prefix '{raw}'",
                    self.tag
                )
            })?;
            match net {
                ipnet::IpNet::V4(v4) if v4.prefix_len() == 0 || v4.prefix_len() >= 31 => {
                    return Err(format!(
                        "endpoint '{}': masque IPv4 pool prefix '{raw}' must be between /1 and /30",
                        self.tag
                    ));
                }
                ipnet::IpNet::V6(v6) if v6.prefix_len() == 0 || v6.prefix_len() >= 127 => {
                    return Err(format!(
                        "endpoint '{}': masque IPv6 pool prefix '{raw}' must be between /1 and /126",
                        self.tag
                    ));
                }
                ipnet::IpNet::V4(_) if pool_v4.replace(net).is_some() => {
                    return Err(format!(
                        "endpoint '{}': masque server allows at most one IPv4 address prefix",
                        self.tag
                    ));
                }
                ipnet::IpNet::V6(_) if pool_v6.replace(net).is_some() => {
                    return Err(format!(
                        "endpoint '{}': masque server allows at most one IPv6 address prefix",
                        self.tag
                    ));
                }
                _ => {}
            }
            server_nets.push(net);
        }
        let mut parsed_advertise_routes = Vec::with_capacity(self.advertise_routes.len());
        for route in &self.advertise_routes {
            let net = route.parse::<ipnet::IpNet>().map_err(|_| {
                format!(
                    "endpoint '{}': invalid advertise_routes prefix '{route}'",
                    self.tag
                )
            })?;
            parsed_advertise_routes.push(net);
        }
        let advertises_default_route = self.advertise_routes.is_empty()
            || advertise_routes_cover_full_space(&parsed_advertise_routes);
        let has_top_level_auth = self.username.is_some() || self.password.is_some();
        if has_top_level_auth {
            let u = self.username.as_deref().unwrap_or("");
            let p = self.password.as_deref().unwrap_or("");
            if u.trim().is_empty() {
                return Err(format!(
                    "endpoint '{}': masque username must not be empty",
                    self.tag
                ));
            }
            if u.contains(':') {
                return Err(format!(
                    "endpoint '{}': masque username '{}' must not contain ':'",
                    self.tag, u
                ));
            }
            if p.is_empty() {
                return Err(format!(
                    "endpoint '{}': masque password must not be empty",
                    self.tag
                ));
            }
        }
        let has_auth = !self.users.is_empty() || has_top_level_auth;
        if !has_auth && advertises_default_route {
            return Err(format!(
                "endpoint '{}': anonymous masque server cannot advertise default/full routes (0.0.0.0/0 or ::/0); configure users/credentials or restrict advertise_routes to specific prefixes",
                self.tag
            ));
        }
        let mut seen_users = std::collections::HashSet::with_capacity(self.users.len());
        let mut pinned_nets: Vec<(&str, ipnet::IpNet)> = Vec::new();
        let mut authorized_routes: Vec<(&str, ipnet::IpNet)> = Vec::new();
        for user in &self.users {
            if user.username.trim().is_empty() {
                return Err(format!(
                    "endpoint '{}': masque user username must not be empty",
                    self.tag
                ));
            }
            if user.username.contains(':') {
                return Err(format!(
                    "endpoint '{}': masque user '{}' must not contain ':'",
                    self.tag, user.username
                ));
            }
            if user.password.is_empty() {
                return Err(format!(
                    "endpoint '{}': masque user '{}' password must not be empty",
                    self.tag, user.username
                ));
            }
            if !seen_users.insert(user.username.as_str()) {
                return Err(format!(
                    "endpoint '{}': duplicate masque user '{}'",
                    self.tag, user.username
                ));
            }
            for raw in &user.address {
                let net = raw.parse::<ipnet::IpNet>().map_err(|_| {
                    format!(
                        "endpoint '{}': masque user '{}' has invalid address '{raw}'",
                        self.tag, user.username
                    )
                })?;
                let Some(pool) = server_nets.iter().copied().find(|pool| {
                    matches!(
                        (pool, &net),
                        (ipnet::IpNet::V4(p), ipnet::IpNet::V4(n))
                            if p.contains(&n.addr()) && n.prefix_len() >= p.prefix_len()
                    ) || matches!(
                        (pool, &net),
                        (ipnet::IpNet::V6(p), ipnet::IpNet::V6(n))
                            if p.contains(&n.addr()) && n.prefix_len() >= p.prefix_len()
                    )
                }) else {
                    return Err(format!(
                        "endpoint '{}': masque user '{}' address '{raw}' is outside server address pool",
                        self.tag, user.username
                    ));
                };
                let claimed = if net.prefix_len() == pool.prefix_len() {
                    match net.addr() {
                        IpAddr::V4(ip) => {
                            ipnet::IpNet::V4(ipnet::Ipv4Net::new(ip, 32).expect("valid /32"))
                        }
                        IpAddr::V6(ip) => {
                            ipnet::IpNet::V6(ipnet::Ipv6Net::new(ip, 128).expect("valid /128"))
                        }
                    }
                } else {
                    net.trunc()
                };
                let srv_ip = server_pool_host_ip(pool);
                if claimed.contains(&srv_ip) {
                    return Err(format!(
                        "endpoint '{}': masque user '{}' address '{raw}' conflicts with server IP {srv_ip}",
                        self.tag, user.username
                    ));
                }
                let (pool_net, pool_bcast) = match pool {
                    ipnet::IpNet::V4(p) => (IpAddr::V4(p.network()), IpAddr::V4(p.broadcast())),
                    ipnet::IpNet::V6(p) => (IpAddr::V6(p.network()), IpAddr::V6(p.broadcast())),
                };
                if claimed.contains(&pool_net) || claimed.contains(&pool_bcast) {
                    return Err(format!(
                        "endpoint '{}': masque user '{}' address '{raw}' conflicts with pool network or broadcast address",
                        self.tag, user.username
                    ));
                }
                for &(other_user, other_claimed) in &pinned_nets {
                    if ipnets_overlap(claimed, other_claimed) {
                        return Err(format!(
                            "endpoint '{}': masque user '{}' address '{raw}' overlaps with user '{}' address '{other_claimed}'",
                            self.tag, user.username, other_user
                        ));
                    }
                }
                pinned_nets.push((user.username.as_str(), claimed));
            }
            for raw in &user.allowed_routes {
                let net = raw.parse::<ipnet::IpNet>().map_err(|_| {
                    format!(
                        "endpoint '{}': masque user '{}' has invalid allowed_routes prefix '{raw}'",
                        self.tag, user.username
                    )
                })?;
                for (other_user, other_net) in &authorized_routes {
                    if *other_user != user.username.as_str() && ipnets_overlap(net, *other_net) {
                        return Err(format!(
                            "endpoint '{}': masque user '{}' allowed_routes '{raw}' overlaps with user '{}' route '{}'",
                            self.tag, user.username, other_user, other_net
                        ));
                    }
                }
                authorized_routes.push((user.username.as_str(), net));
            }
        }
        Ok(())
    }
}

fn advertise_routes_cover_full_space(routes: &[ipnet::IpNet]) -> bool {
    let mut v4 = Vec::new();
    let mut v6 = Vec::new();
    for net in routes {
        match net {
            ipnet::IpNet::V4(n) => v4.push((u32::from(n.network()), u32::from(n.broadcast()))),
            ipnet::IpNet::V6(n) => v6.push((u128::from(n.network()), u128::from(n.broadcast()))),
        }
    }
    covers_full_space_u32(v4) || covers_full_space_u128(v6)
}

fn covers_full_space_u32(mut ranges: Vec<(u32, u32)>) -> bool {
    if ranges.is_empty() {
        return false;
    }
    ranges.sort_unstable_by_key(|&(start, _)| start);
    if ranges[0].0 != 0 {
        return false;
    }
    let mut covered_end = ranges[0].1;
    for (start, end) in ranges.into_iter().skip(1) {
        if covered_end == u32::MAX {
            return true;
        }
        if start > covered_end + 1 {
            return false;
        }
        if end > covered_end {
            covered_end = end;
        }
    }
    covered_end == u32::MAX
}

fn covers_full_space_u128(mut ranges: Vec<(u128, u128)>) -> bool {
    if ranges.is_empty() {
        return false;
    }
    ranges.sort_unstable_by_key(|&(start, _)| start);
    if ranges[0].0 != 0 {
        return false;
    }
    let mut covered_end = ranges[0].1;
    for (start, end) in ranges.into_iter().skip(1) {
        if covered_end == u128::MAX {
            return true;
        }
        if start > covered_end + 1 {
            return false;
        }
        if end > covered_end {
            covered_end = end;
        }
    }
    covered_end == u128::MAX
}

fn server_pool_host_ip(net: ipnet::IpNet) -> IpAddr {
    match net {
        ipnet::IpNet::V4(v4) => {
            if v4.addr() != v4.network() {
                IpAddr::V4(v4.addr())
            } else {
                IpAddr::V4(Ipv4Addr::from(u32::from(v4.network()) + 1))
            }
        }
        ipnet::IpNet::V6(v6) => {
            if v6.addr() != v6.network() {
                IpAddr::V6(v6.addr())
            } else {
                IpAddr::V6(Ipv6Addr::from(u128::from(v6.network()) + 1))
            }
        }
    }
}

fn ipnets_overlap(a: ipnet::IpNet, b: ipnet::IpNet) -> bool {
    match (a, b) {
        (ipnet::IpNet::V4(a), ipnet::IpNet::V4(b)) => {
            a.contains(&b.network()) || b.contains(&a.network())
        }
        (ipnet::IpNet::V6(a), ipnet::IpNet::V6(b)) => {
            a.contains(&b.network()) || b.contains(&a.network())
        }
        _ => false,
    }
}

/// Configuration for one bidirectional L3 endpoint in `"endpoints"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EndpointConfig {
    #[serde(rename = "wireguard", alias = "wg")]
    WireGuard(WireGuardEndpointConfig),
    #[serde(rename = "masque", alias = "masque-server")]
    Masque(MasqueEndpointConfig),
    #[serde(rename = "tailscale")]
    Tailscale(Box<crate::tailscale::TailscaleConfig>),
}

impl EndpointConfig {
    pub fn from_tailscale(ts: crate::tailscale::TailscaleConfig) -> Self {
        Self::Tailscale(Box::new(ts))
    }

    pub fn tag(&self) -> &str {
        match self {
            Self::WireGuard(wg) => &wg.tag,
            Self::Masque(mq) => &mq.tag,
            Self::Tailscale(ts) => &ts.name,
        }
    }

    pub fn kind(&self) -> EndpointType {
        match self {
            Self::WireGuard(_) => EndpointType::WireGuard,
            Self::Masque(_) => EndpointType::Masque,
            Self::Tailscale(_) => EndpointType::Tailscale,
        }
    }

    pub fn listen_addr(&self) -> Result<SocketAddr, String> {
        match self {
            Self::WireGuard(wg) => wg.listen_addr(),
            Self::Masque(mq) => mq.listen_addr(),
            Self::Tailscale(ts) => Err(format!(
                "tailscale endpoint '{}' does not configure a listen address",
                ts.name
            )),
        }
    }

    pub fn effective_mtu(&self) -> u16 {
        match self {
            Self::WireGuard(wg) => wg.effective_mtu(),
            Self::Masque(mq) => mq.effective_mtu(),
            Self::Tailscale(_) => 1280,
        }
    }

    pub fn as_tailscale(&self) -> Option<&crate::tailscale::TailscaleConfig> {
        match self {
            Self::Tailscale(ts) => Some(ts),
            _ => None,
        }
    }

    pub fn as_tailscale_mut(&mut self) -> Option<&mut crate::tailscale::TailscaleConfig> {
        match self {
            Self::Tailscale(ts) => Some(ts),
            _ => None,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::WireGuard(wg) => wg.validate(),
            Self::Masque(mq) => mq.validate(),
            Self::Tailscale(ts) => {
                if ts.name.trim().is_empty() {
                    return Err("endpoint name must not be empty".to_owned());
                }
                Ok(())
            }
        }
    }
}

fn validate_common_endpoint(tag: &str, mtu: Option<u16>, address: &[String]) -> Result<(), String> {
    if tag.trim().is_empty() {
        return Err("endpoint name must not be empty".to_owned());
    }
    if let Some(mtu) = mtu
        && !(1280..=9000).contains(&mtu)
    {
        return Err(format!(
            "endpoint '{tag}': mtu must be between 1280 and 9000"
        ));
    }
    for addr in address {
        if parse_wireguard_local_ip(addr).is_none() {
            return Err(format!("endpoint '{tag}': invalid local_address '{addr}'"));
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
                .map_err(|_| format!("endpoint '{tag}': invalid listen address '{combined}'"))
        }
        (Some(addr), None) => addr
            .parse::<SocketAddr>()
            .map_err(|_| format!("endpoint '{tag}': invalid listen address '{addr}'")),
        (None, Some(port)) => Ok(SocketAddr::from(([0, 0, 0, 0], port))),
        (None, None) => Err(format!("endpoint '{tag}': missing listen address")),
    }
}

fn deser_address_list<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    struct AddressListVisitor;

    impl<'de> serde::de::Visitor<'de> for AddressListVisitor {
        type Value = Vec<String>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a string, string array, or null")
        }

        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(Vec::new())
        }

        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(Vec::new())
        }

        fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Self::Value, E> {
            Ok(s.split(',')
                .map(|item| item.trim().to_owned())
                .filter(|item| !item.is_empty())
                .collect())
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some(item) = seq.next_element::<String>()? {
                out.push(item.trim().to_owned());
            }
            Ok(out)
        }
    }

    d.deserialize_any(AddressListVisitor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_endpoint_section_wireguard_and_masque() {
        let json = r#"{
            "endpoints": [
                {
                    "tag": "wg_hub",
                    "type": "wireguard",
                    "listen": "0.0.0.0:51820",
                    "address": ["10.66.0.1/24", "fd00:66::1/64"],
                    "private_key": "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=",
                    "peers": [
                        {
                            "public_key": "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI="
                        }
                    ],
                    "mtu": 1420
                },
                {
                    "tag": "masque_srv",
                    "type": "masque",
                    "listen": "0.0.0.0",
                    "listen_port": 8443,
                    "address": ["10.77.0.1/24"],
                    "tls": {
                        "certificate_path": "/tmp/cert.pem",
                        "key_path": "/tmp/key.pem"
                    },
                    "username": "alice",
                    "password": "secret"
                }
            ]
        }"#;
        let cfg = crate::Config::from_json_str(json).expect("parse endpoint section");
        assert_eq!(cfg.endpoints.len(), 2);
        assert_eq!(cfg.endpoints[0].kind(), EndpointType::WireGuard);
        match &cfg.endpoints[0] {
            EndpointConfig::WireGuard(wg) => assert_eq!(wg.peers.len(), 1),
            other => panic!("expected WireGuard, got {other:?}"),
        }
        assert_eq!(cfg.endpoints[1].kind(), EndpointType::Masque);
        assert_eq!(
            cfg.endpoints[1].listen_addr().unwrap(),
            "0.0.0.0:8443".parse::<SocketAddr>().unwrap()
        );
        for ep in &cfg.endpoints {
            ep.validate().expect("valid endpoint");
        }
        let dbg = format!("{:?}", cfg.endpoints[1]);
        assert!(!dbg.contains("secret"));
    }

    #[test]
    fn endpoint_rejects_cross_type_and_unknown_fields() {
        let bad_cases = [
            r#"{"tag":"wg","type":"wireguard","listen":"0.0.0.0:51820","tls":{"certificate_path":"/tmp/c.pem"}}"#,
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:8443","private_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE="}"#,
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:8443","tls":{"unknown":true}}"#,
        ];
        for raw in bad_cases {
            assert!(
                serde_json::from_str::<EndpointConfig>(raw).is_err(),
                "expected rejection for {raw}"
            );
        }
    }

    #[test]
    fn masque_server_users_and_validation() {
        let valid = r#"{
            "tag": "mq_hub",
            "type": "masque-server",
            "listen": "::",
            "listen_port": 443,
            "address": ["172.16.0.1/24", "fd00::1/64"],
            "advertise_routes": ["0.0.0.0/0", "::/0"],
            "tls": {"certificate_path": "/tmp/cert.pem", "key_path": "/tmp/key.pem"},
            "users": [
                {"username": "u1", "password": "pw1", "address": ["172.16.0.2/32", "fd00::2/128"]},
                {"username": "u2", "password": "pw2", "address": ["172.16.0.3/32"]}
            ]
        }"#;
        let ep: EndpointConfig = serde_json::from_str(valid).expect("parse masque-server");
        assert_eq!(ep.kind(), EndpointType::Masque);
        ep.validate().expect("valid masque-server config");
        let dbg = format!("{ep:?}");
        assert!(!dbg.contains("pw1"));
        assert!(!dbg.contains("pw2"));

        let bad_cases = [
            // Duplicate IPv4 pool prefix.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24","10.0.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Invalid advertise_routes prefix.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["not-a-cidr"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // User address outside server pool.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","address":["10.0.0.2/32"]}]}"#,
            // Duplicate user address.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","address":["172.16.0.2/32"]},{"username":"u2","address":["172.16.0.2/32"]}]}"#,
            // Duplicate username.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1"},{"username":"u1"}]}"#,
            // Username containing ':' breaks HTTP Basic auth framing.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u:1"}]}"#,
            // Unusable IPv4 pool prefix (/32, /31, /0).
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/32"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/31"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
        ];
        for raw in bad_cases {
            let ep: EndpointConfig = serde_json::from_str(raw).expect("deserialize");
            assert!(
                ep.validate().is_err(),
                "expected validation error for {raw}"
            );
        }
    }

    #[test]
    fn masque_anonymous_fail_closed_matrix() {
        let rejected = [
            // Default advertise_routes (empty -> 0.0.0.0/0, ::/0) with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Explicit IPv4 full route with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["0.0.0.0/0"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Explicit IPv6 full route with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["::/0"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Mixed specific + default route with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["10.0.0.0/8","0.0.0.0/0"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Split-default IPv4 /1 union covering full space with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["0.0.0.0/1","128.0.0.0/1"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Split-default IPv6 /1 union covering full space with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["::/1","8000::/1"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Unsorted multi-prefix IPv4 union covering full space with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["192.0.0.0/2","0.0.0.0/1","128.0.0.0/2"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Unsorted multi-prefix IPv6 union covering full space with no auth.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["c000::/2","::/1","8000::/2"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Split-default IPv4 /1s with non-zero host bits.
            r#"{"tag":"mq_anon","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["1.2.3.4/1","200.0.0.1/1"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
        ];
        for raw in rejected {
            let ep: EndpointConfig = serde_json::from_str(raw).expect("deserialize");
            let err = ep
                .validate()
                .expect_err(&format!("expected anonymous fail-closed error for {raw}"));
            assert!(
                err.contains("mq_anon") && err.contains("anonymous"),
                "error should name endpoint and reason: {err}"
            );
        }

        let accepted = [
            // Anonymous with restricted advertise_routes.
            r#"{"tag":"mq_lan","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["10.0.0.0/8","fd00::/8"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Anonymous with partial /1 + /2 coverage (still excludes 192.0.0.0/2).
            r#"{"tag":"mq_partial","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["0.0.0.0/1","128.0.0.0/2"],"tls":{"certificate_path":"c","key_path":"k"}}"#,
            // Authenticated with split-default /1 routes.
            r#"{"tag":"mq_split_auth","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["0.0.0.0/1","128.0.0.0/1"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u1","password":"p1"}"#,
            // Authenticated via users with default advertise_routes.
            r#"{"tag":"mq_users","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1"}]}"#,
            // Authenticated via top-level username/password with explicit full routes.
            r#"{"tag":"mq_top","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"advertise_routes":["0.0.0.0/0","::/0"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u1","password":"p1"}"#,
        ];
        for raw in accepted {
            let ep: EndpointConfig = serde_json::from_str(raw).expect("deserialize");
            ep.validate()
                .unwrap_or_else(|e| panic!("expected valid config for {raw}, got: {e}"));
        }
    }

    #[test]
    fn masque_config_validation_matrix() {
        let rejected: &[(&str, &str)] = &[
            // Pool prefix boundaries: IPv4 /0, /31, /32; IPv6 /0, /127, /128.
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["0.0.0.0/0"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
                "must be between /1 and /30",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/31"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
                "must be between /1 and /30",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/32"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
                "must be between /1 and /30",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["::/0"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
                "must be between /1 and /126",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["fd00::1/127"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
                "must be between /1 and /126",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["fd00::1/128"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
                "must be between /1 and /126",
            ),
            // Pinned == server IP (explicit host, implicit first host, IPv6).
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.1/32"]}]}"#,
                "conflicts with server IP",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.0/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.1/32"]}]}"#,
                "conflicts with server IP",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["fd00::1/64"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["fd00::1/128"]}]}"#,
                "conflicts with server IP",
            ),
            // Pinned == pool network or broadcast (and subnet covering broadcast).
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.0/32"]}]}"#,
                "network or broadcast",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.255/32"]}]}"#,
                "network or broadcast",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.252/30"]}]}"#,
                "network or broadcast",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["fd00::1/64"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["fd00::/128"]}]}"#,
                "network or broadcast",
            ),
            // Overlapping pinned addresses (not just exact duplicates).
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.4/30"]},{"username":"u2","password":"p2","address":["172.16.0.5/32"]}]}"#,
                "overlaps",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.4/30"]},{"username":"u2","password":"p2","address":["172.16.0.6/31"]}]}"#,
                "overlaps",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.2/24"]},{"username":"u2","password":"p2","address":["172.16.0.2/32"]}]}"#,
                "overlaps",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["fd00::1/64"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["fd00::10/124"]},{"username":"u2","password":"p2","address":["fd00::15/128"]}]}"#,
                "overlaps",
            ),
            // Empty username/password and ':' in username (both users[] and top-level).
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"   ","password":"p1"}]}"#,
                "username must not be empty",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":""}]}"#,
                "password must not be empty",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u:1","password":"p1"}]}"#,
                "must not contain ':'",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u:1","password":"p1"}"#,
                "must not contain ':'",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u1"}"#,
                "password must not be empty",
            ),
            (
                r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"password":"p1"}"#,
                "username must not be empty",
            ),
        ];
        for &(raw, expected) in rejected {
            let ep: EndpointConfig = serde_json::from_str(raw).expect("deserialize");
            let err = ep
                .validate()
                .expect_err(&format!("expected error '{expected}' for {raw}"));
            assert!(
                err.contains(expected),
                "for {raw}: expected '{expected}' in '{err}'"
            );
        }

        let accepted = [
            // Valid boundary pools: IPv4 /30, /1; IPv6 /126, /1.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/30","fd00::1/126"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["10.0.0.1/1","2000::1/1"],"tls":{"certificate_path":"c","key_path":"k"},"username":"u","password":"p"}"#,
            // Non-overlapping pinned subnets and host-with-pool-mask entries.
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.1/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.4/30"]},{"username":"u2","password":"p2","address":["172.16.0.8/30"]}]}"#,
            r#"{"tag":"m","type":"masque","listen":"0.0.0.0:443","address":["172.16.0.5/24"],"tls":{"certificate_path":"c","key_path":"k"},"users":[{"username":"u1","password":"p1","address":["172.16.0.2/24"]},{"username":"u2","password":"p2","address":["172.16.0.3/24"]}]}"#,
        ];
        for raw in accepted {
            let ep: EndpointConfig = serde_json::from_str(raw).expect("deserialize");
            ep.validate()
                .unwrap_or_else(|e| panic!("expected valid config for {raw}, got: {e}"));
        }
    }
}
