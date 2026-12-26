//! What the rules are matched against.

use std::borrow::Cow;
use std::net::IpAddr;

use super::ResolvedName;
use super::resolve::seen_from;

#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub domain: Option<String>,
    pub dst_ip: IpAddr,
    pub dst_port: u16,
    pub src_ip: IpAddr,
    pub src_port: u16,
    pub protocol: &'static str,
    pub sniffed_protocol: Option<&'static str>,
    /// The sniffed facts (domain, protocol, ECH, client) came from a `sniff`
    /// rule: rules above it are evaluated without them.
    pub sniffed_by_rule: bool,
    /// The name DNS answered `dst_ip` for. It is what rules above the `sniff` rule see.
    pub dns_name: Option<String>,
    pub process_name: Option<String>,
    pub mac: Option<String>,
    pub dscp: Option<u8>,
    /// Active Clash mode id, read once per flow from `ModeState`.
    pub clash_mode: u8,
    pub inbound: Option<String>,
    pub inbound_type: Option<String>,
    pub auth_user: Option<String>,
    pub user_id: Option<u32>,
    pub android_user: Option<u32>,
    pub package_name: Option<String>,
    pub process_path: Option<String>,
    pub domain_is_ech: bool,
    pub interface_name: Option<String>,
    pub user: Option<String>,
    pub client: Option<String>,
    /// What the `resolve` rules on the way found, in order.
    pub resolved: Vec<ResolvedName>,
}

impl Default for ConnectionInfo {
    fn default() -> Self {
        Self {
            domain: None,
            dst_ip: IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED),
            dst_port: 0,
            src_ip: IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED),
            src_port: 0,
            protocol: "tcp",
            sniffed_protocol: None,
            sniffed_by_rule: false,
            dns_name: None,
            process_name: None,
            mac: None,
            dscp: None,
            clash_mode: 0,
            inbound: None,
            inbound_type: None,
            auth_user: None,
            user_id: None,
            android_user: None,
            package_name: None,
            process_path: None,
            domain_is_ech: false,
            interface_name: None,
            user: None,
            client: None,
            resolved: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct PredicateInput<'a> {
    pub domain: Option<&'a str>,
    pub dst_ip: Option<IpAddr>,
    pub dst_port: Option<u16>,
    pub src_ip: Option<IpAddr>,
    pub src_port: Option<u16>,
    pub protocol: &'a str,
    pub sniffed_protocol: Option<&'a str>,
    pub process_name: Option<&'a str>,
    pub mac: Option<&'a str>,
    pub dscp: Option<u8>,
    pub clash_mode: Option<u8>,
    pub inbound: Option<&'a str>,
    pub inbound_type: Option<&'a str>,
    pub auth_user: Option<&'a str>,
    pub user_id: Option<u32>,
    pub android_user: Option<u32>,
    pub package_name: Option<&'a str>,
    pub process_path: Option<&'a str>,
    pub domain_is_ech: Option<bool>,
    pub interface_name: Option<&'a str>,
    pub user: Option<&'a str>,
    pub client: Option<&'a str>,
    /// Addresses of `domain`; when known, they stand in for `dst_ip`.
    pub resolved: &'a [IpAddr],
}

/// What every rule is matched against, built once per pass over the rules.
pub(super) struct Facts<'a> {
    input: PredicateInput<'a>,
    found: &'a [ResolvedName],
}

impl<'a> Facts<'a> {
    pub(super) fn new(conn: &'a ConnectionInfo) -> Self {
        Self {
            input: PredicateInput {
                domain: conn.domain.as_deref(),
                dst_ip: Some(conn.dst_ip),
                dst_port: Some(conn.dst_port),
                src_ip: Some(conn.src_ip),
                src_port: Some(conn.src_port),
                protocol: conn.protocol,
                sniffed_protocol: conn.sniffed_protocol,
                process_name: conn.process_name.as_deref(),
                mac: conn.mac.as_deref(),
                dscp: conn.dscp,
                clash_mode: Some(conn.clash_mode),
                inbound: conn.inbound.as_deref(),
                inbound_type: conn.inbound_type.as_deref(),
                auth_user: conn.auth_user.as_deref(),
                user_id: conn.user_id,
                android_user: conn.android_user,
                package_name: conn.package_name.as_deref(),
                process_path: conn.process_path.as_deref(),
                domain_is_ech: Some(conn.domain_is_ech),
                interface_name: conn.interface_name.as_deref(),
                user: conn.user.as_deref(),
                client: conn.client.as_deref(),
                resolved: &[],
            },
            found: &conn.resolved,
        }
    }

    pub(super) fn protocol(&self) -> &str {
        self.input.protocol
    }

    /// The input as the rule at `position` sees it.
    pub(super) fn at(&self, position: usize) -> Cow<'_, PredicateInput<'a>> {
        if self.found.is_empty() {
            return Cow::Borrowed(&self.input);
        }
        Cow::Owned(PredicateInput {
            resolved: seen_from(self.found, position),
            ..self.input
        })
    }
}
