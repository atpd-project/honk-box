//! What the rules are matched against.

use std::net::IpAddr;

use super::ResolvedName;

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
