use serde::{Deserialize, Serialize};

use crate::dns::DnsStrategy;

/// `sing-box` `route.default_domain_resolver` value (either a DNS server tag
/// string or an options object).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DomainResolverConfig {
    Server(String),
    Options(DomainResolverOptions),
}

impl DomainResolverConfig {
    pub fn server(&self) -> &str {
        match self {
            Self::Server(tag) => tag.as_str(),
            Self::Options(opts) => opts.server.as_str(),
        }
    }

    pub fn strategy(&self) -> Option<DnsStrategy> {
        self.strategy_name().and_then(parse_strategy)
    }

    fn strategy_name(&self) -> Option<&str> {
        let Self::Options(options) = self else {
            return None;
        };
        let name = options.strategy.as_deref()?.trim();
        (!name.is_empty()).then_some(name)
    }

    /// Whether a node's `domain_resolver` holds only sing-box defaults.
    pub(crate) fn is_unset(&self) -> bool {
        self.server().trim().is_empty()
            && match self {
                Self::Server(_) => true,
                Self::Options(options) => {
                    self.strategy_name().is_none()
                        && !options.disable_cache
                        && options.rewrite_ttl.is_none()
                        && !options.has_client_subnet()
                }
            }
    }

    /// Why a node cannot use these options.
    pub(crate) fn node_rejection(&self) -> Option<&'static str> {
        if self.is_unset() {
            return None;
        }
        if self.server().trim().is_empty() {
            return Some("domain_resolver.server must be the tag of a dns server");
        }
        if self
            .strategy_name()
            .is_some_and(|name| parse_strategy(name).is_none())
        {
            return Some("domain_resolver.strategy is not a dns strategy");
        }
        match self {
            Self::Options(options)
                if options.rewrite_ttl.is_some() || options.has_client_subnet() =>
            {
                Some(
                    "domain_resolver.rewrite_ttl and client_subnet are not implemented for outbounds; remove them",
                )
            }
            _ => None,
        }
    }
}

fn parse_strategy(name: &str) -> Option<DnsStrategy> {
    serde_json::from_value(name.into()).ok()
}

/// Structured form of `sing-box` `route.default_domain_resolver`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DomainResolverOptions {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
    #[serde(default, skip_serializing_if = "crate::routing::is_false")]
    pub disable_cache: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewrite_ttl: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_subnet: Option<String>,
}

impl DomainResolverOptions {
    fn has_client_subnet(&self) -> bool {
        self.client_subnet
            .as_deref()
            .is_some_and(|subnet| !subnet.trim().is_empty())
    }
}
