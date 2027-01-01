use serde::{Deserialize, Serialize};

/// The address family of a dial target, and of the health evidence for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IpVersion {
    V4 = 0,
    V6 = 1,
}

impl IpVersion {
    pub const fn count() -> usize {
        2
    }
}

/// Supported proxy node protocols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum NodeProtocol {
    #[default]
    SS,
    Trojan,
    VMess,
    VLess,
    Socks5,
    Hysteria2,
    Tuic,
    AnyTLS,
    Snell,
    Http,
    Naive,
    TrustTunnel,
    ShadowTls,
    WireGuard,
    Masque,
    Tsubasa,
    /// Built-in bypass outbound; reserved, not a configurable protocol.
    Direct,
    /// Built-in reject outbound; reserved, not a configurable protocol.
    Block,
    /// Proxy chain: an ordered list of other nodes dialed hop by hop.
    Chain,
    /// sing-box's packet bridge. Its connections go out directly, by the interface it names.
    Bridge,
    /// Built-in Tailscale tailnet instance; synthesized from `tailscale { ... }`.
    Tailscale,
}

impl NodeProtocol {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeProtocol::SS => "ss",
            NodeProtocol::Trojan => "trojan",
            NodeProtocol::VMess => "vmess",
            NodeProtocol::VLess => "vless",
            NodeProtocol::Socks5 => "socks5",
            NodeProtocol::Hysteria2 => "hysteria2",
            NodeProtocol::Tuic => "tuic",
            NodeProtocol::AnyTLS => "anytls",
            NodeProtocol::Snell => "snell",
            NodeProtocol::Http => "http",
            NodeProtocol::Naive => "naive",
            NodeProtocol::TrustTunnel => "trusttunnel",
            NodeProtocol::ShadowTls => "shadowtls",
            NodeProtocol::WireGuard => "wireguard",
            NodeProtocol::Masque => "masque",
            NodeProtocol::Tsubasa => "tsubasa",
            NodeProtocol::Direct => "direct",
            NodeProtocol::Block => "block",
            NodeProtocol::Chain => "chain",
            NodeProtocol::Bridge => "bridge",
            NodeProtocol::Tailscale => "tailscale",
        }
    }

    /// Whether connections go to their target themselves, with no proxy server between.
    pub fn dials_target(&self) -> bool {
        matches!(self, NodeProtocol::Direct | NodeProtocol::Bridge)
    }
}

impl std::str::FromStr for NodeProtocol {
    type Err = crate::ConfigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ss" | "shadowsocks" => Ok(NodeProtocol::SS),
            "trojan" => Ok(NodeProtocol::Trojan),
            "vmess" => Ok(NodeProtocol::VMess),
            "vless" => Ok(NodeProtocol::VLess),
            "socks5" => Ok(NodeProtocol::Socks5),
            "hysteria2" => Ok(NodeProtocol::Hysteria2),
            "tuic" => Ok(NodeProtocol::Tuic),
            "anytls" => Ok(NodeProtocol::AnyTLS),
            "snell" => Ok(NodeProtocol::Snell),
            "http" | "https" => Ok(NodeProtocol::Http),
            "naive" | "naive+https" => Ok(NodeProtocol::Naive),
            "trusttunnel" | "trust-tunnel" | "tt" => Ok(NodeProtocol::TrustTunnel),
            "shadowtls" | "shadow-tls" => Ok(NodeProtocol::ShadowTls),
            "wireguard" | "wg" => Ok(NodeProtocol::WireGuard),
            "masque" => Ok(NodeProtocol::Masque),
            "tsubasa" => Ok(NodeProtocol::Tsubasa),
            "direct" => Ok(NodeProtocol::Direct),
            "block" => Ok(NodeProtocol::Block),
            "chain" => Ok(NodeProtocol::Chain),
            "bridge" => Ok(NodeProtocol::Bridge),
            "tailscale" => Ok(NodeProtocol::Tailscale),
            _ => Err(crate::ConfigError::UnknownProtocol(s.to_string())),
        }
    }
}

/// Dial mode for outbound connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DialMode {
    /// IP mode: resolve domain to IP locally, then dial proxy by IP.
    /// Sniffing is disabled in this mode.
    Ip,
    /// Domain mode: verify a sniffed name against the destination, then
    /// re-run routing when verification succeeds; otherwise keep IP routing.
    Domain,
    /// Domain+: use a sniffed domain for dialing but never re-run routing.
    /// Useful when DNS does not go through dae.
    #[serde(rename = "domain+")]
    DomainPlus,
    /// Domain++: use a sniffed domain and always re-run routing.
    #[serde(rename = "domain++")]
    DomainPlusPlus,
}

impl std::str::FromStr for DialMode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ip" => Ok(Self::Ip),
            "domain" => Ok(Self::Domain),
            "domain+" => Ok(Self::DomainPlus),
            "domain++" => Ok(Self::DomainPlusPlus),
            _ => Err(()),
        }
    }
}

/// Subscription type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionType {
    /// Simple subscription (e.g., base64 encoded node list)
    #[default]
    Simple,
    /// Clash-compatible subscription
    Clash,
    /// SIP008 subscription
    Sip008,
    /// Custom parser
    Custom,
}

/// DNS upstream protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DnsProtocol {
    /// Plain UDP DNS
    #[default]
    Udp,
    /// DNS over TCP
    Tcp,
    /// DNS over TLS (DoT, RFC 7858)
    Tls,
    /// DNS over HTTPS / HTTP/2 (DoH, RFC 8484)
    Https,
    /// DNS over HTTP/3 (DoH3)
    H3,
    /// DNS over QUIC (DoQ, RFC 9250)
    Quic,
    /// Tailscale MagicDNS (`tailscale://<instance>`)
    Tailscale,
    /// OS system resolver (`local`)
    Local,
    /// Linux `systemd-resolved` stub resolver (`resolved`)
    Resolved,
    /// System/interface DHCP-discovered DNS (`dhcp`)
    Dhcp,
    /// RFC 6762 Multicast DNS (`mdns`)
    Mdns,
    /// Multi-upstream DNS strategy group (`group`: fallback/parallel/round_robin)
    Group,
    /// Static hosts table (`hosts`); the address is the server as JSON
    Hosts,
    /// Fixed response code (`rcode`); the address is the code's name
    Rcode,
}

/// Serde `default = "..."` helper for boolean fields that default to true.
pub fn default_true() -> bool {
    true
}

/// Parse a Go/sing-box compound duration string (e.g. `1d`, `1m30s`, `1.5s`,
/// `500ms`, `100us`, `500ns`) into total nanoseconds (as `f64`).
fn parse_compound_duration_ns(s: &str) -> Option<f64> {
    let mut rest = s.trim();
    if rest.is_empty() || rest.starts_with('-') || rest.starts_with('+') {
        return None;
    }
    let mut total_ns = 0.0_f64;
    let mut any = false;
    while !rest.is_empty() {
        let num_end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        if num_end == 0 {
            return None;
        }
        let num_str = &rest[..num_end];
        if num_str == "." {
            return None;
        }
        let val = num_str.parse::<f64>().ok()?;
        if !val.is_finite() || val < 0.0 {
            return None;
        }
        rest = &rest[num_end..];
        let unit_end = rest
            .find(|c: char| c.is_ascii_digit() || c == '.')
            .unwrap_or(rest.len());
        if unit_end == 0 {
            return None;
        }
        let unit = &rest[..unit_end];
        let factor = match unit {
            "ns" => 1.0,
            "us" | "µs" | "μs" => 1e3,
            "ms" => 1e6,
            "s" => 1e9,
            "m" => 60.0 * 1e9,
            "h" => 3600.0 * 1e9,
            "d" => 86_400.0 * 1e9,
            _ => return None,
        };
        total_ns += val * factor;
        if !total_ns.is_finite() {
            return None;
        }
        rest = &rest[unit_end..];
        any = true;
    }
    any.then_some(total_ns)
}

/// Parse a duration string like `30s`, `1m30s`, `1.5s`, `500ms`, `100us`, `2h`,
/// or `1d` into seconds.
pub fn parse_duration_secs(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Ok(bare) = s.parse::<u64>() {
        return Some(bare);
    }
    if let Some(v) = s.strip_suffix("ms") {
        if let Ok(value) = v.parse::<f64>() {
            if !value.is_finite() || value < 0.0 {
                return None;
            }
            return checked_duration_float((value / 1000.0).ceil());
        }
    } else if let Some(v) = s.strip_suffix('s')
        && let Ok(n) = v.parse::<u64>()
    {
        return Some(n);
    } else if let Some(v) = s.strip_suffix('m')
        && let Ok(n) = v.parse::<u64>()
    {
        return n.checked_mul(60);
    } else if let Some(v) = s.strip_suffix('h')
        && let Ok(n) = v.parse::<u64>()
    {
        return n.checked_mul(3600);
    } else if let Some(v) = s.strip_suffix('d')
        && let Ok(n) = v.parse::<u64>()
    {
        return n.checked_mul(86_400);
    }
    let ns = parse_compound_duration_ns(s)?;
    checked_duration_float((ns / 1e9).ceil())
}

/// Parse a millisecond duration like `500ms`, `0.5s`, `100us`, or a bare `500`.
/// The minute and hour suffixes `parse_duration_secs` accepts are deliberately
/// not part of this grammar. `as u64` saturates, so a non-finite or negative
/// value is refused rather than becoming `u64::MAX` or zero.
pub fn parse_duration_ms(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Some(v) = s.strip_suffix("ms") {
        return v.parse().ok();
    }
    if let Some(v) = s
        .strip_suffix("us")
        .or_else(|| s.strip_suffix("µs"))
        .or_else(|| s.strip_suffix("μs"))
    {
        let value = v.parse::<f64>().ok()?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        return checked_duration_float((value / 1000.0).ceil());
    }
    if let Some(v) = s.strip_suffix('s') {
        return v
            .parse::<f64>()
            .ok()
            .and_then(|v| checked_duration_float(v * 1000.0));
    }
    s.parse::<f64>().ok().and_then(checked_duration_float)
}

fn checked_duration_float(value: f64) -> Option<u64> {
    // u64::MAX rounds to 2^64 as f64; equality is already out of range.
    (value.is_finite() && value >= 0.0 && value < u64::MAX as f64).then_some(value as u64)
}

#[cfg(test)]
mod tests {
    use super::parse_duration_secs;

    #[test]
    fn second_durations_reject_overflow_at_the_unit_boundary() {
        for (suffix, multiplier) in [('m', 60), ('h', 3600)] {
            let maximum = u64::MAX / multiplier;
            assert_eq!(
                parse_duration_secs(&format!("{maximum}{suffix}")),
                Some(maximum * multiplier)
            );
            assert_eq!(
                parse_duration_secs(&format!("{}{suffix}", maximum + 1)),
                None
            );
        }
    }

    #[test]
    fn c14_float_durations_reject_nonfinite_negative_and_out_of_range() {
        for text in ["NaNms", "infms", "-1ms", "18446744073709551616000ms"] {
            assert_eq!(parse_duration_secs(text), None, "{text}");
        }
        for text in ["NaN", "-1", "18446744073709551616", "18446744073709552s"] {
            assert_eq!(super::parse_duration_ms(text), None, "{text}");
        }
        assert_eq!(parse_duration_secs("0.5ms"), Some(1));
        assert_eq!(super::parse_duration_ms("0.0005s"), Some(0));
        assert_eq!(super::parse_duration_ms("1m"), None);
    }

    #[test]
    fn test_node_protocol_parsing() {
        use super::NodeProtocol;
        use std::str::FromStr;
        assert_eq!(NodeProtocol::from_str("ss").unwrap(), NodeProtocol::SS);
        assert_eq!(NodeProtocol::from_str("SS").unwrap(), NodeProtocol::SS);
        assert_eq!(
            NodeProtocol::from_str("shadowsocks").unwrap(),
            NodeProtocol::SS
        );
        assert_eq!(
            NodeProtocol::from_str("trojan").unwrap(),
            NodeProtocol::Trojan
        );
        assert_eq!(
            NodeProtocol::from_str("vmess").unwrap(),
            NodeProtocol::VMess
        );
        assert_eq!(
            NodeProtocol::from_str("hysteria2").unwrap(),
            NodeProtocol::Hysteria2
        );
        assert_eq!(NodeProtocol::from_str("tuic").unwrap(), NodeProtocol::Tuic);
        assert_eq!(
            NodeProtocol::from_str("anytls").unwrap(),
            NodeProtocol::AnyTLS
        );
        assert_eq!(
            NodeProtocol::from_str("snell").unwrap(),
            NodeProtocol::Snell
        );
        assert_eq!(NodeProtocol::from_str("http").unwrap(), NodeProtocol::Http);
        assert_eq!(NodeProtocol::from_str("https").unwrap(), NodeProtocol::Http);
        assert_eq!(
            NodeProtocol::from_str("naive").unwrap(),
            NodeProtocol::Naive
        );
        assert_eq!(
            NodeProtocol::from_str("naive+https").unwrap(),
            NodeProtocol::Naive
        );
        assert_eq!(
            NodeProtocol::from_str("shadowtls").unwrap(),
            NodeProtocol::ShadowTls
        );
        assert_eq!(
            NodeProtocol::from_str("shadow-tls").unwrap(),
            NodeProtocol::ShadowTls
        );
        assert!(NodeProtocol::from_str("unknown").is_err());
    }
}
