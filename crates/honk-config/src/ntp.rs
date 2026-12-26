//! The `ntp` section: a time server whose time honk uses instead of the system's.

use serde::{Deserialize, Serialize};

use crate::routing::DomainResolverConfig;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NtpConfig {
    pub enabled: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub server: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_port: Option<u16>,
    /// Seconds between two questions.
    #[serde(
        deserialize_with = "crate::node::deserialize_opt_duration",
        skip_serializing_if = "Option::is_none"
    )]
    pub interval: Option<u64>,
    pub write_to_system: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub detour: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_resolver: Option<DomainResolverConfig>,
}

impl NtpConfig {
    /// The time server; without one it is sing-box's default.
    pub fn target(&self) -> (&str, u16) {
        let server = match self.server.trim() {
            "" => "time.apple.com",
            server => server,
        };
        (
            server,
            self.server_port.filter(|port| *port != 0).unwrap_or(123),
        )
    }

    pub fn interval_secs(&self) -> u64 {
        self.interval.filter(|secs| *secs > 0).unwrap_or(30 * 60)
    }

    pub fn detour(&self) -> &str {
        match self.detour.trim() {
            "" => crate::Config::BUILTIN_DIRECT_NODE,
            detour => detour,
        }
    }
}
