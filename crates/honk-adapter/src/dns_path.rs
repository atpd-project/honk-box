//! How DNS asks for an outbound path and reports what its exchanges found.

use std::net::SocketAddr;
use std::sync::Arc;

use honk_config::node::Node;
use honk_config::route::{DialKey, ExitCollapse, Route};
use honk_config::types::{DnsProtocol, IpVersion};

use crate::selection::SelectionObservation;
use crate::transport::PacketRejection;

/// The outbound groups of one configuration.
pub trait DnsPaths: Send + Sync {
    fn has_group(&self, name: &str) -> bool;
    fn query(self: Arc<Self>) -> Arc<dyn DnsPathQuery>;
}

/// The selections of one DNS query. Its retries continue the first admitted
/// attempt, and it reports a failed path once however often it redials it.
pub trait DnsPathQuery: Send + Sync {
    /// `host` is the upstream's configured host, `target` the address to dial.
    fn select(
        self: Arc<Self>,
        group: &str,
        protocol: DnsProtocol,
        host: &str,
        target: SocketAddr,
    ) -> DnsSelection;
}

pub struct DnsSelection {
    pub observation: Option<Arc<SelectionObservation>>,
    /// `None` when no member can carry the query.
    pub path: Option<DnsPath>,
}

/// A selected node, or the leaf of a route through group exits.
#[derive(Clone)]
pub struct DnsPath {
    pub node: Node,
    pub route: Option<Route>,
    pub collapse: ExitCollapse,
    /// The leaf the group selected, before exits replaced it.
    pub member: (uuid::Uuid, String),
    /// Selected groups from outermost to innermost, then the member.
    pub chain: Vec<String>,
    pub health_family: IpVersion,
    /// Set when something learns from this path's exchanges.
    pub evidence: Option<Arc<dyn DnsPathEvidence>>,
}

impl DnsPath {
    /// A node the configuration names itself, which no group learns from.
    pub fn node(node: Node) -> Self {
        Self {
            member: (node.id, node.name.clone()),
            node,
            route: None,
            collapse: ExitCollapse::None,
            chain: Vec::new(),
            health_family: IpVersion::V4,
            evidence: None,
        }
    }

    pub fn key(&self) -> DialKey {
        DialKey::of(&self.node, self.route.as_ref())
    }

    pub fn uses_route_evidence(&self) -> bool {
        self.route.is_some() || self.collapse != ExitCollapse::None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DnsCarrier {
    /// The carrier the path was selected for.
    Selected,
    /// TCP after a truncated answer on the selected carrier.
    TcpFallback,
}

pub trait DnsPathEvidence: Send + Sync {
    /// Admit an exchange before it waits for a connection.
    fn admit(self: Arc<Self>, carrier: DnsCarrier) -> Result<Box<dyn DnsAttempt>, PacketRejection>;
}

/// One admitted exchange with its one retry. Dropping it unsettled, together
/// with its progress handles, counts as cancelled.
pub trait DnsAttempt: Send {
    /// Call before the first exchange and again before the retry. Both share
    /// one progress record.
    fn begin(&mut self) -> Option<Arc<dyn DnsProgress>>;
    /// There was no transport to exchange over, so [`Self::begin`] never ran.
    fn setup_failed(self: Box<Self>, error: &anyhow::Error);
    /// `first_error` is what made the exchange retry.
    fn settle(self: Box<Self>, result: DnsExchange<'_>, first_error: Option<&anyhow::Error>);
}

#[derive(Clone, Copy, Debug)]
pub enum DnsExchange<'a> {
    Answered,
    /// A response that does not answer the query.
    Invalid,
    Failed(&'a anyhow::Error),
}

pub trait DnsProgress: Send + Sync {
    fn setup_succeeded(&self);
    fn first_response(&self);
    fn tx(&self, bytes: u64);
    fn rx(&self, bytes: u64);
}
