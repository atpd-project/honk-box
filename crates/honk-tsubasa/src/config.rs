//! Runtime configuration types and cloud-metadata SSRF guard (`v314.03`).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use honk_proto_tsubasa::crypto::MAX_PATHS;
use honk_proto_tsubasa::obfs::ObfsPrefix;

/// Default MTU used when calculating payload budgets.
pub const DEFAULT_MTU: u16 = 1440;
/// Default per-stream flow-control window (8 MiB).
pub const DEFAULT_STREAM_WINDOW: u64 = 8 * 1024 * 1024;
/// Default connection-wide flow-control window (32 MiB).
pub const DEFAULT_CONN_WINDOW: u64 = 32 * 1024 * 1024;
/// Default client keepalive interval.
pub const DEFAULT_KEEPALIVE: Duration = Duration::from_secs(15);
/// Default client handshake timeout.
pub const DEFAULT_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// Default client idle session timeout.
pub const DEFAULT_CLIENT_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// Default server idle session timeout.
pub const DEFAULT_SERVER_IDLE_TIMEOUT: Duration = Duration::from_secs(120);
/// Default maximum concurrent server sessions.
pub const DEFAULT_MAX_SESSIONS: usize = 4096;
/// Default maximum concurrent pending server handshakes.
pub const DEFAULT_MAX_PENDING_HANDSHAKES: usize = 1024;

/// Outer packet obfuscation mode (§7 / §7.1).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ObfsMode {
    /// No outer obfuscation.
    #[default]
    None,
    /// §7 AES-256-CTR with 5 random prefix bytes (long) / unprefixed header mask (short).
    Random,
    /// §7 AES-256-CTR with 5-byte TLS 1.2 application-data prefix (`0x17 0x03 0x03 | len`).
    Tls,
}

impl ObfsMode {
    /// Convert to [`ObfsPrefix`] when obfuscation is enabled.
    #[inline]
    pub const fn prefix(self) -> Option<ObfsPrefix> {
        match self {
            Self::None => None,
            Self::Random => Some(ObfsPrefix::Random),
            Self::Tls => Some(ObfsPrefix::Tls),
        }
    }

    /// True if TLS application-data record prefix should be emitted.
    #[inline]
    pub const fn tls_prefix(self) -> bool {
        matches!(self, Self::Tls)
    }

    /// True if any obfuscation is enabled.
    #[inline]
    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// Runtime configuration for [`crate::TsubasaClient`].
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub server_addr: SocketAddr,
    pub password: String,
    /// Ignored under a look.
    pub obfs: ObfsMode,
    /// Name of the site to which the session looks like a browser's HTTP/3 connection (§8).
    /// Such a session has one path only, and is always post-quantum.
    pub look_site: Option<String>,
    pub fec: bool,
    pub mtu: u16,
    pub keepalive: Duration,
    pub handshake_timeout: Duration,
    pub idle_timeout: Duration,
    pub stream_window: u64,
    pub conn_window: u64,
    /// Enable two-step ML-KEM-768 post-quantum key upgrade (§6). Defaults to `true`.
    pub pq: bool,
    /// Number of concurrent multipath UDP legs (`1..=MAX_PATHS`). Defaults to `1`.
    pub paths: u8,
    /// Additional server UDP ports on `server_addr.ip()`. Defaults to empty.
    pub server_ports: Vec<u16>,
    /// Additional server UDP endpoints (`ip:port`). Defaults to empty.
    pub also: Vec<SocketAddr>,
}

impl ClientConfig {
    /// Create a [`ClientConfig`] with production-sensible defaults.
    pub fn new(server_addr: SocketAddr, password: impl Into<String>) -> Self {
        Self {
            server_addr,
            password: password.into(),
            obfs: ObfsMode::None,
            look_site: None,
            fec: true,
            mtu: DEFAULT_MTU,
            keepalive: DEFAULT_KEEPALIVE,
            handshake_timeout: DEFAULT_HANDSHAKE_TIMEOUT,
            idle_timeout: DEFAULT_CLIENT_IDLE_TIMEOUT,
            stream_window: DEFAULT_STREAM_WINDOW,
            conn_window: DEFAULT_CONN_WINDOW,
            pq: true,
            paths: 1,
            server_ports: Vec::new(),
            also: Vec::new(),
        }
    }

    /// Configured multipath leg count clamped to `1..=MAX_PATHS`.
    #[inline]
    pub fn effective_paths(&self) -> u8 {
        self.paths.clamp(1, MAX_PATHS as u8)
    }
}

/// Runtime configuration for [`crate::TsubasaServer`].
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// `(username, password)` pairs authorized to connect.
    pub users: Vec<(String, String)>,
    /// Preferred obfuscation prefix (`None` or `Some(ObfsPrefix::Tls)` / `Random`).
    /// The server automatically detects plain vs obfuscated/TLS handshakes per §7.
    pub obfs_prefix: Option<ObfsPrefix>,
    pub fec: bool,
    pub mtu: u16,
    pub idle_timeout: Duration,
    pub max_sessions: usize,
    pub max_pending_handshakes: usize,
    /// `v314.03` SSRF guard blocking `169.254.169.254` & cloud metadata IPs. Defaults to `true`.
    pub block_cloud_metadata: bool,
    pub stream_window: u64,
    pub conn_window: u64,
    /// Enable two-step ML-KEM-768 post-quantum key upgrade (§6). Defaults to `true`.
    pub pq: bool,
    /// Server UDP ports advertised to clients via `OuterField::Ports` when more than one.
    pub advertised_ports: Vec<u16>,
}

impl ServerConfig {
    /// Create a [`ServerConfig`] with production-sensible defaults.
    pub fn new(users: Vec<(String, String)>) -> Self {
        Self {
            users,
            obfs_prefix: None,
            fec: true,
            mtu: DEFAULT_MTU,
            idle_timeout: DEFAULT_SERVER_IDLE_TIMEOUT,
            max_sessions: DEFAULT_MAX_SESSIONS,
            max_pending_handshakes: DEFAULT_MAX_PENDING_HANDSHAKES,
            block_cloud_metadata: true,
            stream_window: DEFAULT_STREAM_WINDOW,
            conn_window: DEFAULT_CONN_WINDOW,
            pq: true,
            advertised_ports: Vec::new(),
        }
    }
}

/// Returns `true` if `ip` is a cloud instance metadata address blocked by the
/// Tsubasa `v314.03` SSRF guard.
///
/// Covers:
/// - `169.254.169.254` (AWS / GCP / Azure / OpenStack / DigitalOcean IMDS)
/// - `169.254.170.2` (AWS ECS task metadata)
/// - `169.254.0.0/16` (IPv4 link-local metadata range)
/// - `100.100.100.200` (Alibaba Cloud metadata)
/// - `192.0.0.192` (Oracle Cloud metadata)
/// - `fd00:ec2::254` (AWS IMDSv2 IPv6)
/// - IPv4-mapped IPv6 equivalents (`::ffff:169.254.169.254`, etc.)
pub fn is_blocked_metadata_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_metadata_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_blocked_metadata_v4(mapped);
            }
            // AWS IMDSv2 IPv6 endpoint: fd00:ec2::254
            const AWS_IMDS_V6: Ipv6Addr = Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254);
            v6 == AWS_IMDS_V6
        }
    }
}

#[inline]
fn is_blocked_metadata_v4(v4: Ipv4Addr) -> bool {
    let octets = v4.octets();
    // 169.254.0.0/16 (includes 169.254.169.254 and 169.254.170.2)
    if octets[0] == 169 && octets[1] == 254 {
        return true;
    }
    // Alibaba Cloud metadata: 100.100.100.200
    if octets == [100, 100, 100, 200] {
        return true;
    }
    // Oracle Cloud metadata: 192.0.0.192
    if octets == [192, 0, 0, 192] {
        return true;
    }
    false
}

/// Returns `true` if a Tsubasa `OPEN` target string (`"host:port"` or
/// `"udp:host:port"`) points at a blocked cloud metadata IP or hostname.
pub fn is_blocked_metadata_target(target: &str) -> bool {
    let addr = target.strip_prefix("udp:").unwrap_or(target);
    let host = if let Some(rest) = addr.strip_prefix('[') {
        match rest.split_once(']') {
            Some((h, _)) => h,
            None => return false,
        }
    } else {
        match addr.rsplit_once(':') {
            Some((h, _)) => h,
            None => addr,
        }
    };

    if let Ok(ip) = host.parse::<IpAddr>() {
        return is_blocked_metadata_ip(ip);
    }

    let lower = host.trim_end_matches('.').to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "metadata.google.internal" | "metadata.goog" | "instance-data"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_ip_blocking() {
        assert!(is_blocked_metadata_ip("169.254.169.254".parse().unwrap()));
        assert!(is_blocked_metadata_ip("169.254.170.2".parse().unwrap()));
        assert!(is_blocked_metadata_ip("100.100.100.200".parse().unwrap()));
        assert!(is_blocked_metadata_ip("192.0.0.192".parse().unwrap()));
        assert!(is_blocked_metadata_ip("fd00:ec2::254".parse().unwrap()));
        assert!(is_blocked_metadata_ip(
            "::ffff:169.254.169.254".parse().unwrap()
        ));

        assert!(!is_blocked_metadata_ip("1.1.1.1".parse().unwrap()));
        assert!(!is_blocked_metadata_ip("127.0.0.1".parse().unwrap()));
        assert!(!is_blocked_metadata_ip("::1".parse().unwrap()));

        assert!(is_blocked_metadata_target("169.254.169.254:80"));
        assert!(is_blocked_metadata_target("udp:169.254.169.254:53"));
        assert!(is_blocked_metadata_target("[fd00:ec2::254]:80"));
        assert!(is_blocked_metadata_target("metadata.google.internal:80"));
        assert!(!is_blocked_metadata_target("example.com:443"));
    }
}
