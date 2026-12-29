//! RFC 9484 `CONNECT-IP` server state machine aligned with `sing-box` `masque-server`.
//!
//! Owns tunnel IP pool allocation/release, fail-closed HTTP Basic authentication,
//! `advertise_routes` filtering, and RFC 9484 `ADDRESS_ASSIGN` / `ROUTE_ADVERTISEMENT`
//! capsule helpers. Transport listeners (H3/H2) drive this state machine without
//! duplicating policy or address-pool logic.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose};
use honk_config::endpoint::MasqueEndpointConfig;
use parking_lot::Mutex;

use crate::wire::{
    AddressRange, AssignedAddress, encode_address_assign, encode_route_advertisement,
    inspect_ip_packet, routes_contain,
};

/// Parsed IPv4 or IPv6 CIDR prefix using only stdlib integer math.
/// Preserves the originally written `host` address (matching `sing-box`
/// host/prefix semantics for `address` and `users.address`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpPrefix {
    V4 {
        host: u32,
        network: u32,
        prefix_len: u8,
    },
    V6 {
        host: u128,
        network: u128,
        prefix_len: u8,
    },
}

impl IpPrefix {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let (addr_s, len_s) = raw
            .trim()
            .split_once('/')
            .ok_or_else(|| format!("invalid CIDR prefix '{raw}'"))?;
        let ip: IpAddr = addr_s
            .parse()
            .map_err(|_| format!("invalid IP in prefix '{raw}'"))?;
        let prefix_len: u8 = len_s
            .parse()
            .map_err(|_| format!("invalid prefix length in '{raw}'"))?;
        match ip {
            IpAddr::V4(v4) if prefix_len <= 32 => {
                let host = u32::from(v4);
                let mask = if prefix_len == 0 {
                    0
                } else {
                    !0u32 << (32 - prefix_len)
                };
                Ok(Self::V4 {
                    host,
                    network: host & mask,
                    prefix_len,
                })
            }
            IpAddr::V6(v6) if prefix_len <= 128 => {
                let host = u128::from(v6);
                let mask = if prefix_len == 0 {
                    0
                } else {
                    !0u128 << (128 - prefix_len)
                };
                Ok(Self::V6 {
                    host,
                    network: host & mask,
                    prefix_len,
                })
            }
            _ => Err(format!("prefix length out of range in '{raw}'")),
        }
    }

    pub fn addr(&self) -> IpAddr {
        match *self {
            Self::V4 { host, .. } => IpAddr::V4(Ipv4Addr::from(host)),
            Self::V6 { host, .. } => IpAddr::V6(Ipv6Addr::from(host)),
        }
    }

    pub fn prefix_len(&self) -> u8 {
        match *self {
            Self::V4 { prefix_len, .. } | Self::V6 { prefix_len, .. } => prefix_len,
        }
    }

    fn to_range(self) -> AddressRange {
        match self {
            Self::V4 {
                network,
                prefix_len,
                ..
            } => {
                let host_bits = 32 - prefix_len;
                let end = if host_bits == 32 {
                    u32::MAX
                } else {
                    network | ((1u32 << host_bits) - 1)
                };
                AddressRange {
                    start: IpAddr::V4(Ipv4Addr::from(network)),
                    end: IpAddr::V4(Ipv4Addr::from(end)),
                    ip_protocol: 0,
                }
            }
            Self::V6 {
                network,
                prefix_len,
                ..
            } => {
                let host_bits = 128 - prefix_len;
                let end = if host_bits == 128 {
                    u128::MAX
                } else {
                    network | ((1u128 << host_bits) - 1)
                };
                AddressRange {
                    start: IpAddr::V6(Ipv6Addr::from(network)),
                    end: IpAddr::V6(Ipv6Addr::from(end)),
                    ip_protocol: 0,
                }
            }
        }
    }

    fn server_host_ip(&self) -> IpAddr {
        match *self {
            Self::V4 {
                host,
                network,
                prefix_len,
            } => {
                let ip = if host != network || prefix_len > 30 {
                    host
                } else {
                    network + 1
                };
                IpAddr::V4(Ipv4Addr::from(ip))
            }
            Self::V6 {
                host,
                network,
                prefix_len,
            } => {
                let ip = if host != network || prefix_len > 126 {
                    host
                } else {
                    network + 1
                };
                IpAddr::V6(Ipv6Addr::from(ip))
            }
        }
    }

    fn host_count(&self) -> u128 {
        match *self {
            Self::V4 { prefix_len, .. } => {
                let host_bits = 32 - prefix_len;
                if host_bits <= 1 {
                    0
                } else {
                    (1u128 << host_bits).saturating_sub(2)
                }
            }
            Self::V6 { prefix_len, .. } => {
                let host_bits = 128 - prefix_len;
                if host_bits <= 1 {
                    0
                } else if host_bits >= 127 {
                    u128::MAX
                } else {
                    (1u128 << host_bits).saturating_sub(2)
                }
            }
        }
    }

    fn host_at(&self, offset: u128) -> Option<IpAddr> {
        match *self {
            Self::V4 {
                network,
                prefix_len,
                ..
            } => {
                let host_bits = 32 - prefix_len;
                if host_bits <= 1 {
                    return None;
                }
                let max = (1u128 << host_bits) - 2;
                if offset >= max {
                    return None;
                }
                // `in_use` reserves the server's chosen host IP; iterate all usable hosts.
                let host = network.checked_add(u32::try_from(offset + 1).ok()?)?;
                Some(IpAddr::V4(Ipv4Addr::from(host)))
            }
            Self::V6 {
                network,
                prefix_len,
                ..
            } => {
                let host_bits = 128 - prefix_len;
                if host_bits <= 1 {
                    return None;
                }
                let max = if host_bits >= 127 {
                    u128::MAX
                } else {
                    (1u128 << host_bits) - 2
                };
                if offset >= max {
                    return None;
                }
                let host = network.checked_add(offset.checked_add(1)?)?;
                Some(IpAddr::V6(Ipv6Addr::from(host)))
            }
        }
    }
}

/// Authentication failure class mapped to HTTP status codes by transport listeners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasqueAuthError {
    MissingHeader,
    InvalidCredentials,
}

#[derive(Debug)]
struct PoolUser {
    password: String,
    pinned: Vec<(IpAddr, u8)>,
}

#[derive(Debug, Default)]
struct PoolState {
    in_use: HashSet<IpAddr>,
    cursor_v4: u128,
    cursor_v6: u128,
}

/// Shared state machine for one `masque-server` endpoint.
#[derive(Debug)]
pub struct MasqueServerPool {
    pool_v4: Option<IpPrefix>,
    pool_v6: Option<IpPrefix>,
    server_ips: Vec<IpAddr>,
    users: HashMap<String, PoolUser>,
    advertised_routes: Vec<AddressRange>,
    state: Arc<Mutex<PoolState>>,
}

/// Active address lease returned to a connected client session.
/// Dropping the lease automatically releases leased IPs back to the pool.
#[derive(Debug)]
pub struct AddressLease {
    addresses: Vec<(IpAddr, u8)>,
    state: Arc<Mutex<PoolState>>,
}

impl AddressLease {
    pub fn addresses(&self) -> &[(IpAddr, u8)] {
        &self.addresses
    }

    pub fn address_assign_capsule(&self) -> Vec<u8> {
        let items: Vec<AssignedAddress> = self
            .addresses
            .iter()
            .enumerate()
            .map(|(idx, &(ip, prefix_len))| AssignedAddress {
                request_id: idx as u64,
                ip,
                prefix_len,
            })
            .collect();
        encode_address_assign(&items)
    }
}

impl Drop for AddressLease {
    fn drop(&mut self) {
        let mut state = self.state.lock();
        for &(ip, _) in &self.addresses {
            state.in_use.remove(&ip);
        }
    }
}

impl MasqueServerPool {
    /// Build a validated server pool from `MasqueEndpointConfig`.
    pub fn from_config(cfg: &MasqueEndpointConfig) -> Result<Self, String> {
        cfg.validate()?;
        let mut pool_v4 = None;
        let mut pool_v6 = None;
        let mut server_ips = Vec::new();
        let mut in_use = HashSet::new();
        for raw in &cfg.address {
            let prefix = IpPrefix::parse(raw)?;
            let srv_ip = prefix.server_host_ip();
            server_ips.push(srv_ip);
            in_use.insert(srv_ip);
            match prefix {
                IpPrefix::V4 { .. } => pool_v4 = Some(prefix),
                IpPrefix::V6 { .. } => pool_v6 = Some(prefix),
            }
        }
        let mut users = HashMap::new();
        for user in &cfg.users {
            let mut pinned = Vec::with_capacity(user.address.len());
            for raw in &user.address {
                let prefix = IpPrefix::parse(raw)?;
                pinned.push((prefix.addr(), prefix.prefix_len()));
            }
            users.insert(
                user.username.clone(),
                PoolUser {
                    password: user.password.clone(),
                    pinned,
                },
            );
        }
        // Keep single top-level username/password compatibility when `users` is empty.
        if users.is_empty()
            && (cfg.username.as_deref().is_some_and(|u| !u.is_empty())
                || cfg.password.as_deref().is_some_and(|p| !p.is_empty()))
        {
            let username = cfg.username.clone().unwrap_or_default();
            let password = cfg.password.clone().unwrap_or_default();
            users.insert(
                username,
                PoolUser {
                    password,
                    pinned: Vec::new(),
                },
            );
        }
        let advertised_routes = if cfg.advertise_routes.is_empty() {
            vec![
                AddressRange {
                    start: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                    end: IpAddr::V4(Ipv4Addr::BROADCAST),
                    ip_protocol: 0,
                },
                AddressRange {
                    start: IpAddr::V6(Ipv6Addr::UNSPECIFIED),
                    end: IpAddr::V6(Ipv6Addr::from(u128::MAX)),
                    ip_protocol: 0,
                },
            ]
        } else {
            let mut out = Vec::with_capacity(cfg.advertise_routes.len());
            for raw in &cfg.advertise_routes {
                out.push(IpPrefix::parse(raw)?.to_range());
            }
            out
        };
        Ok(Self {
            pool_v4,
            pool_v6,
            server_ips,
            users,
            advertised_routes,
            state: Arc::new(Mutex::new(PoolState {
                in_use,
                cursor_v4: 0,
                cursor_v6: 0,
            })),
        })
    }

    pub fn server_ips(&self) -> &[IpAddr] {
        &self.server_ips
    }

    pub fn requires_auth(&self) -> bool {
        !self.users.is_empty()
    }

    /// Authenticate an HTTP `Authorization` header (constant-time Basic auth).
    /// Returns `Ok(None)` for anonymous mode when no users are configured.
    pub fn authenticate(
        &self,
        auth_header: Option<&str>,
    ) -> Result<Option<String>, MasqueAuthError> {
        if self.users.is_empty() {
            return Ok(None);
        }
        let header = auth_header.ok_or(MasqueAuthError::MissingHeader)?;
        let encoded = header
            .strip_prefix("Basic ")
            .or_else(|| header.strip_prefix("basic "))
            .ok_or(MasqueAuthError::InvalidCredentials)?;
        let decoded = general_purpose::STANDARD
            .decode(encoded.trim())
            .map_err(|_| MasqueAuthError::InvalidCredentials)?;
        let creds =
            std::str::from_utf8(&decoded).map_err(|_| MasqueAuthError::InvalidCredentials)?;
        let (username, password) = creds
            .split_once(':')
            .ok_or(MasqueAuthError::InvalidCredentials)?;
        let user = self
            .users
            .get(username)
            .ok_or(MasqueAuthError::InvalidCredentials)?;
        if !constant_time_eq(password.as_bytes(), user.password.as_bytes()) {
            return Err(MasqueAuthError::InvalidCredentials);
        }
        Ok(Some(username.to_owned()))
    }

    /// Allocate pinned addresses for `username`, or lease free addresses from the pool.
    pub fn allocate(&self, username: Option<&str>) -> Result<AddressLease, String> {
        let mut guard = self.state.lock();
        let state = &mut *guard;
        if let Some(name) = username
            && let Some(user) = self.users.get(name)
            && !user.pinned.is_empty()
        {
            for &(ip, _) in &user.pinned {
                if state.in_use.contains(&ip) {
                    return Err(format!(
                        "pinned address {ip} already in use for user '{name}'"
                    ));
                }
            }
            for &(ip, _) in &user.pinned {
                state.in_use.insert(ip);
            }
            return Ok(AddressLease {
                addresses: user.pinned.clone(),
                state: Arc::clone(&self.state),
            });
        }
        let mut leased = Vec::new();
        if let Some(pool) = self.pool_v4 {
            let ip = alloc_from_prefix(pool, &mut state.cursor_v4, &mut state.in_use)
                .ok_or_else(|| "IPv4 tunnel address pool exhausted".to_owned())?;
            leased.push((ip, 32));
        }
        if let Some(pool) = self.pool_v6 {
            let Some(ip) = alloc_from_prefix(pool, &mut state.cursor_v6, &mut state.in_use) else {
                // Roll back any IPv4 leased above so pool failures never leak addresses.
                for &(prev_ip, _) in &leased {
                    state.in_use.remove(&prev_ip);
                }
                return Err("IPv6 tunnel address pool exhausted".to_owned());
            };
            leased.push((ip, 128));
        }
        if leased.is_empty() {
            return Err("no tunnel address pool configured".to_owned());
        }
        Ok(AddressLease {
            addresses: leased,
            state: Arc::clone(&self.state),
        })
    }

    pub fn route_advertisement_capsule(&self) -> Vec<u8> {
        encode_route_advertisement(&self.advertised_routes)
    }

    /// Verify a client IP packet is well-formed, originates from `allowed_srcs`
    /// (anti-spoofing), and targets an advertised route. Returns the destination IP
    /// on success in a single parse pass.
    pub fn validate_packet_for_lease(
        &self,
        packet: &[u8],
        allowed_srcs: &[(IpAddr, u8)],
    ) -> Option<IpAddr> {
        let info = inspect_ip_packet(packet)?;
        if !allowed_srcs.is_empty() && !allowed_srcs.iter().any(|&(ip, _)| ip == info.src) {
            return None;
        }
        routes_contain(&self.advertised_routes, info.dst, info.l4_proto).then_some(info.dst)
    }

    /// Verify a client IP packet is well-formed and targets an advertised route.
    pub fn allows_packet(&self, packet: &[u8]) -> bool {
        let Some(info) = inspect_ip_packet(packet) else {
            return false;
        };
        routes_contain(&self.advertised_routes, info.dst, info.l4_proto)
    }
}

fn alloc_from_prefix(
    prefix: IpPrefix,
    cursor: &mut u128,
    in_use: &mut HashSet<IpAddr>,
) -> Option<IpAddr> {
    let count = prefix.host_count();
    if count == 0 {
        return None;
    }
    let start = *cursor % count;
    // Bound probe attempts for huge IPv6 prefixes.
    let max_probes = count.min(4096);
    for step in 0..max_probes {
        let offset = (start + step) % count;
        let ip = prefix.host_at(offset)?;
        if in_use.insert(ip) {
            *cursor = (offset + 1) % count;
            return Some(ip);
        }
    }
    None
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= usize::from(x ^ y);
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Capsule, CapsuleDecoder, basic_auth_header};
    use honk_config::endpoint::{EndpointTlsConfig, MasqueUserConfig};

    fn base_cfg() -> MasqueEndpointConfig {
        MasqueEndpointConfig {
            tag: "mq_test".to_owned(),
            listen: Some("127.0.0.1".to_owned()),
            listen_port: Some(8443),
            address: vec!["172.16.0.1/30".to_owned()],
            advertise_routes: vec!["10.0.0.0/8".to_owned()],
            tls: Some(EndpointTlsConfig {
                certificate_path: Some("/tmp/c.pem".to_owned()),
                key_path: Some("/tmp/k.pem".to_owned()),
            }),
            ..Default::default()
        }
    }

    #[test]
    fn anonymous_mode_and_dynamic_pool_release() {
        let pool = MasqueServerPool::from_config(&base_cfg()).unwrap();
        assert!(!pool.requires_auth());
        assert_eq!(pool.authenticate(None), Ok(None));
        assert_eq!(
            pool.server_ips(),
            &[IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1))]
        );

        // /30 has 2 usable host slots: .1 (server) and .2 (client).
        let lease1 = pool.allocate(None).expect("first lease");
        assert_eq!(
            lease1.addresses(),
            &[(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)), 32)]
        );
        assert!(pool.allocate(None).is_err(), "pool should be exhausted");

        // Capsule round-trip.
        let encoded = lease1.address_assign_capsule();
        let mut dec = CapsuleDecoder::new();
        dec.feed(&encoded).unwrap();
        assert_eq!(
            dec.next_capsule().unwrap(),
            Some(Capsule::AddressAssign(vec![AssignedAddress {
                request_id: 0,
                ip: IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)),
                prefix_len: 32,
            }]))
        );

        drop(lease1);
        let lease2 = pool.allocate(None).expect("reused after drop");
        assert_eq!(
            lease2.addresses(),
            &[(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)), 32)]
        );
    }

    #[test]
    fn auth_fail_closed_and_pinned_user_addresses() {
        let mut cfg = base_cfg();
        cfg.address = vec!["172.16.0.1/24".to_owned()];
        cfg.users = vec![MasqueUserConfig {
            username: "alice".to_owned(),
            password: "pw".to_owned(),
            address: vec!["172.16.0.42/32".to_owned()],
            allowed_routes: Vec::new(),
        }];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        assert!(pool.requires_auth());
        assert_eq!(pool.authenticate(None), Err(MasqueAuthError::MissingHeader));
        let bad = basic_auth_header(Some("alice"), Some("wrong"));
        assert_eq!(
            pool.authenticate(bad.as_deref()),
            Err(MasqueAuthError::InvalidCredentials)
        );
        let ok = basic_auth_header(Some("alice"), Some("pw"));
        assert_eq!(
            pool.authenticate(ok.as_deref()),
            Ok(Some("alice".to_owned()))
        );
        let lease = pool.allocate(Some("alice")).unwrap();
        assert_eq!(
            lease.addresses(),
            &[(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 42)), 32)]
        );
        assert!(pool.allocate(Some("alice")).is_err());
    }

    #[test]
    fn advertise_routes_filters_client_packets() {
        let mut cfg = base_cfg();
        cfg.advertise_routes = vec!["10.0.0.0/8".to_owned()];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();

        let make_ipv4 = |dst: [u8; 4]| {
            let mut pkt = vec![0u8; 20];
            pkt[0] = 0x45;
            pkt[2..4].copy_from_slice(&20u16.to_be_bytes());
            pkt[9] = 17; // UDP
            pkt[12..16].copy_from_slice(&[172, 16, 0, 2]);
            pkt[16..20].copy_from_slice(&dst);
            pkt
        };
        assert!(pool.allows_packet(&make_ipv4([10, 1, 2, 3])));
        assert!(!pool.allows_packet(&make_ipv4([8, 8, 8, 8])));
        assert!(!pool.allows_packet(&[0x45, 0x00]));

        let allowed = [(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)), 32)];
        assert_eq!(
            pool.validate_packet_for_lease(&make_ipv4([10, 1, 2, 3]), &allowed),
            Some(IpAddr::V4(Ipv4Addr::new(10, 1, 2, 3)))
        );
        // Spoofed source IP must be rejected even when destination is allowed.
        let mut spoofed = make_ipv4([10, 1, 2, 3]);
        spoofed[12..16].copy_from_slice(&[172, 16, 0, 99]);
        assert_eq!(pool.validate_packet_for_lease(&spoofed, &allowed), None);
    }

    #[test]
    fn dual_stack_alloc_rolls_back_v4_when_v6_exhausted() {
        let mut cfg = base_cfg();
        cfg.address = vec!["172.16.0.1/24".to_owned(), "fd00::1/126".to_owned()];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        // /126 leaves 1 client host (::2); second alloc fails on v6 and must free v4.
        let lease1 = pool.allocate(None).expect("first dual-stack lease");
        assert!(pool.allocate(None).is_err(), "v6 pool exhausted");
        // Only server (.1, ::1) and lease1 (.2, ::2) may stay in_use; failed v4 must be rolled back.
        assert_eq!(pool.state.lock().in_use.len(), 4);
        drop(lease1);
        assert_eq!(pool.state.lock().in_use.len(), 2);
        let lease2 = pool.allocate(None).expect("v4 and v6 both reusable");
        assert_eq!(lease2.addresses().len(), 2);
    }

    #[test]
    fn preserves_host_bits_for_server_and_pinned_user_addresses() {
        let mut cfg = base_cfg();
        cfg.address = vec!["172.16.0.5/24".to_owned()];
        cfg.users = vec![MasqueUserConfig {
            username: "bob".to_owned(),
            password: "pw".to_owned(),
            address: vec!["172.16.0.2/24".to_owned()],
            allowed_routes: Vec::new(),
        }];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        assert_eq!(
            pool.server_ips(),
            &[IpAddr::V4(Ipv4Addr::new(172, 16, 0, 5))]
        );
        let pinned = pool.allocate(Some("bob")).unwrap();
        assert_eq!(
            pinned.addresses(),
            &[(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)), 24)]
        );
        // Dynamic allocation must never hand out server's .5 or bob's .2.
        for _ in 0..8 {
            let dyn_lease = pool.allocate(None).unwrap();
            let ip = dyn_lease.addresses()[0].0;
            assert_ne!(ip, IpAddr::V4(Ipv4Addr::new(172, 16, 0, 5)));
            assert_ne!(ip, IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)));
        }
    }

    #[test]
    fn anonymous_default_full_route_rejected_by_pool() {
        for routes in [
            vec![],
            vec!["0.0.0.0/0".to_owned()],
            vec!["::/0".to_owned()],
        ] {
            let mut cfg = base_cfg();
            cfg.advertise_routes = routes;
            let err = MasqueServerPool::from_config(&cfg)
                .expect_err("anonymous default/full route must fail closed");
            assert!(
                err.contains("mq_test") && err.contains("anonymous"),
                "{err}"
            );
        }
    }

    #[test]
    fn pool_boundary_matrix() {
        // IPv4 /30 given as network address: server takes .1, single client takes .2.
        let mut cfg = base_cfg();
        cfg.address = vec!["172.16.0.0/30".to_owned()];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        assert_eq!(
            pool.server_ips(),
            &[IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1))]
        );
        let l1 = pool.allocate(None).expect("client .2");
        assert_eq!(
            l1.addresses(),
            &[(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2)), 32)]
        );
        assert!(pool.allocate(None).is_err());
        drop(l1);

        // IPv4 /29 with custom server host .6: 5 usable client slots (.1..=.5), never .0/.6/.7.
        cfg.address = vec!["172.16.0.6/29".to_owned()];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        assert_eq!(
            pool.server_ips(),
            &[IpAddr::V4(Ipv4Addr::new(172, 16, 0, 6))]
        );
        let mut leases = Vec::new();
        let mut seen = HashSet::new();
        for _ in 0..5 {
            let lease = pool.allocate(None).expect("usable /29 client");
            let ip = lease.addresses()[0].0;
            assert_ne!(ip, IpAddr::V4(Ipv4Addr::new(172, 16, 0, 0)));
            assert_ne!(ip, IpAddr::V4(Ipv4Addr::new(172, 16, 0, 6)));
            assert_ne!(ip, IpAddr::V4(Ipv4Addr::new(172, 16, 0, 7)));
            assert!(seen.insert(ip));
            leases.push(lease);
        }
        assert!(pool.allocate(None).is_err());
        drop(leases);

        // IPv6 /126: 1 client slot (::2), reusable after drop.
        cfg.address = vec!["fd00::1/126".to_owned()];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        let v6_lease = pool.allocate(None).expect("v6 /126 client");
        assert_eq!(
            v6_lease.addresses(),
            &[(IpAddr::V6("fd00::2".parse().unwrap()), 128)]
        );
        assert!(pool.allocate(None).is_err());
        drop(v6_lease);
        assert!(pool.allocate(None).is_ok());

        // IPv6 /125 given as network address: server takes ::1, 5 clients take ::2..=::6.
        cfg.address = vec!["fd00::/125".to_owned()];
        let pool = MasqueServerPool::from_config(&cfg).unwrap();
        assert_eq!(pool.server_ips(), &[IpAddr::V6("fd00::1".parse().unwrap())]);
        let mut v6_leases = Vec::new();
        let mut v6_seen = HashSet::new();
        for _ in 0..5 {
            let lease = pool.allocate(None).expect("usable /125 client");
            let ip = lease.addresses()[0].0;
            assert_ne!(ip, IpAddr::V6("fd00::".parse().unwrap()));
            assert_ne!(ip, IpAddr::V6("fd00::1".parse().unwrap()));
            assert_ne!(ip, IpAddr::V6("fd00::7".parse().unwrap()));
            assert!(v6_seen.insert(ip));
            v6_leases.push(lease);
        }
        assert!(pool.allocate(None).is_err());
        drop(v6_leases);

        // Unusable pool prefixes rejected.
        for bad in [
            "0.0.0.0/0",
            "172.16.0.1/31",
            "172.16.0.1/32",
            "::/0",
            "fd00::1/127",
            "fd00::1/128",
        ] {
            let mut bad_cfg = base_cfg();
            bad_cfg.address = vec![bad.to_owned()];
            assert!(
                MasqueServerPool::from_config(&bad_cfg).is_err(),
                "expected pool prefix {bad} to be rejected"
            );
        }
    }
}
