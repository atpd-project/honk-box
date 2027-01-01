//! Group selection, Score and route health behind the DNS path contract.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use honk_adapter::{
    DnsAttempt, DnsCarrier, DnsExchange, DnsPath, DnsPathEvidence, DnsPathQuery, DnsPaths,
    DnsProgress, DnsSelection,
};
use honk_config::route::{DialKey, ExitCollapse};
use honk_config::types::{DnsProtocol, IpVersion};
use honk_outbound::proxy::{DialFailureScope, PacketRejection, dial_failure_scope};
use honk_transport::error::node_failure;
use parking_lot::Mutex;

use super::{
    GroupManager, OwnedTarget, ScoreAttempt, ScoreBusinessGuard, ScoreContinuation, ScoreOutcome,
    ScoreReporter, ScoreSelectionContext, ScoreTarget, SelectionNetwork, Target,
};
use crate::alive::{ProbeDomain, RouteHealthRevision, RouteHealthStamp};

impl DnsPaths for GroupManager {
    fn has_group(&self, name: &str) -> bool {
        self.get_group_policy(name).is_some()
    }

    fn query(self: Arc<Self>) -> Arc<dyn DnsPathQuery> {
        Arc::new(Query {
            manager: self,
            state: Mutex::default(),
        })
    }
}

struct Query {
    manager: Arc<GroupManager>,
    state: Mutex<QueryState>,
}

#[derive(Default)]
struct QueryState {
    original: Option<ScoreContinuation>,
    reported_failures: Vec<(DialKey, IpVersion)>,
}

impl DnsPathQuery for Query {
    fn select(
        self: Arc<Self>,
        group: &str,
        protocol: DnsProtocol,
        host: &str,
        target: SocketAddr,
    ) -> DnsSelection {
        let context = selection_context(protocol, host, target);
        let original = self.state.lock().original.clone();
        let packet = context.network == SelectionNetwork::Udp;
        let (plan, revision) = if packet {
            self.manager
                .node_packet_dial_plan(group, &context, original.as_ref())
        } else {
            self.manager
                .dial_plan_for_target(group, &context, original.as_ref())
        };
        let health_family = plan.health_family;
        let path = plan.entries.into_iter().next().map(|selected| {
            let mut dialed = self.manager.own_target(Target {
                node: selected.node,
                route: selected.route,
            });
            dialed.collapse = selected.collapse;
            let (member, member_name) = dialed.selected_member();
            let member = (member, member_name.to_owned());
            let health = (!packet && dialed.uses_route_evidence()).then(|| RouteHealth {
                group: group.to_owned(),
                family: health_family,
                revision,
            });
            let evidence = (health.is_some() || selected.feedback.is_some()).then(|| {
                Arc::new(Evidence {
                    query: Arc::clone(&self),
                    target: dialed.clone(),
                    packet,
                    feedback: selected.feedback,
                    health,
                }) as Arc<dyn DnsPathEvidence>
            });
            DnsPath {
                route: dialed.route().copied(),
                collapse: dialed.collapse,
                node: dialed.node,
                member,
                chain: selected.selection_chain,
                health_family,
                evidence,
            }
        });
        DnsSelection {
            observation: plan.observation,
            path,
        }
    }
}

fn selection_context(
    protocol: DnsProtocol,
    host: &str,
    target: SocketAddr,
) -> ScoreSelectionContext {
    // The health gate and the Score bucket follow the carrier the dial
    // exercises: a proxied udp:// upstream is pooled TCP DNS, while DoQ and
    // DoH3 run QUIC over the leaf's packet transport.
    let (network, probe_domain) = match protocol {
        DnsProtocol::Quic | DnsProtocol::H3 => (SelectionNetwork::Udp, ProbeDomain::DataUdp),
        DnsProtocol::Udp
        | DnsProtocol::Tcp
        | DnsProtocol::Tls
        | DnsProtocol::Https
        | DnsProtocol::Tailscale
        | DnsProtocol::Local
        | DnsProtocol::Resolved
        | DnsProtocol::Dhcp
        | DnsProtocol::Mdns
        | DnsProtocol::Group
        | DnsProtocol::Hosts
        | DnsProtocol::Rcode => (SelectionNetwork::Tcp, ProbeDomain::Tcp),
    };
    let family = if target.is_ipv4() {
        IpVersion::V4
    } else {
        IpVersion::V6
    };
    ScoreSelectionContext {
        network,
        probe_domain,
        target_family: Some(family),
        health_family: family,
        target: Some(if host.parse::<IpAddr>().is_ok() {
            ScoreTarget::from(target)
        } else {
            ScoreTarget::domain(host, target.port())
        }),
    }
}

struct RouteHealth {
    group: String,
    family: IpVersion,
    revision: RouteHealthRevision,
}

struct Evidence {
    query: Arc<Query>,
    target: OwnedTarget,
    /// Selected for a node's own packet transport.
    packet: bool,
    feedback: Option<ScoreAttempt>,
    /// Only a stream selection through an exit reports route health.
    health: Option<RouteHealth>,
}

impl DnsPathEvidence for Evidence {
    fn admit(self: Arc<Self>, carrier: DnsCarrier) -> Result<Box<dyn DnsAttempt>, PacketRejection> {
        let feedback = match (&self.feedback, carrier) {
            (Some(feedback), DnsCarrier::TcpFallback) => {
                let mut context = feedback.context().clone();
                context.network = SelectionNetwork::Tcp;
                context.probe_domain = ProbeDomain::Tcp;
                Some(feedback.clone().with_context(context)?)
            }
            (feedback, _) => feedback.clone(),
        };
        let business = feedback.map(|feedback| feedback.begin()).transpose()?;
        if let Some(business) = &business {
            self.query
                .state
                .lock()
                .original
                .get_or_insert_with(|| business.continuation());
        }
        Ok(Box::new(Attempt {
            evidence: self,
            business,
            reporter: None,
            first_stamp: None,
            stamp: None,
        }))
    }
}

impl Evidence {
    fn outcome(&self, result: DnsExchange<'_>) -> ScoreOutcome {
        match result {
            DnsExchange::Answered => ScoreOutcome::Success,
            DnsExchange::Invalid if self.attributes_path() => ScoreOutcome::RouteFailure,
            DnsExchange::Invalid => ScoreOutcome::Other,
            DnsExchange::Failed(error) => self.score_failure(error),
        }
    }

    /// No packet chain was dialed yet, so unlike [`Self::score_failure`] this
    /// does not debit one.
    fn setup_outcome(&self, error: &anyhow::Error) -> ScoreOutcome {
        let outcome = ScoreOutcome::from_error(error);
        if self.target.uses_route_evidence() {
            self.target.score_failure(outcome, error.as_ref())
        } else {
            outcome
        }
    }

    fn score_failure(&self, error: &anyhow::Error) -> ScoreOutcome {
        let outcome = ScoreOutcome::from_error(error);
        // A configured chain is the selected leaf. The hop locator still needs
        // to identify a hop within the bound path before Score can debit it.
        if self.packet
            && let Some(hops) = self.target.node.resolved_chain_hops()
            && !matches!(
                outcome,
                ScoreOutcome::Cancelled | ScoreOutcome::Shutdown | ScoreOutcome::Rejected
            )
            && match dial_failure_scope(error.as_ref()) {
                DialFailureScope::Hop(index) => index >= hops.len(),
                DialFailureScope::Prefix(index) => index == 0 || index >= hops.len(),
                DialFailureScope::Unattributed => true,
                DialFailureScope::LocalRejection | DialFailureScope::Target => false,
            }
        {
            return ScoreOutcome::RouteFailure;
        }
        if self.attributes_path() {
            self.target.score_failure(outcome, error.as_ref())
        } else {
            outcome
        }
    }

    fn attributes_path(&self) -> bool {
        self.target.uses_route_evidence()
            || self.packet && self.target.node.resolved_chain_hops().is_some()
    }

    fn has_failure_cause(&self, error: &anyhow::Error) -> bool {
        match dial_failure_scope(error.as_ref()) {
            DialFailureScope::Hop(_) | DialFailureScope::Prefix(_) => true,
            DialFailureScope::Unattributed if self.target.collapse != ExitCollapse::None => {
                node_failure(error)
            }
            _ => false,
        }
    }
}

struct Attempt {
    evidence: Arc<Evidence>,
    business: Option<ScoreBusinessGuard>,
    reporter: Option<Arc<ScoreReporter>>,
    first_stamp: Option<RouteHealthStamp>,
    /// The latest exchange's stamp.
    stamp: Option<RouteHealthStamp>,
}

impl DnsAttempt for Attempt {
    fn begin(&mut self) -> Option<Arc<dyn DnsProgress>> {
        self.stamp = self
            .evidence
            .health
            .as_ref()
            .map(|health| health.revision.admit());
        self.first_stamp = self.first_stamp.or(self.stamp);
        if let Some(business) = self.business.take() {
            self.reporter = Some(Arc::new(business.start()));
        }
        self.reporter.clone().map(|reporter| reporter as _)
    }

    fn setup_failed(self: Box<Self>, error: &anyhow::Error) {
        if let Some(business) = self.business {
            business.finish(self.evidence.setup_outcome(error));
        }
    }

    fn settle(self: Box<Self>, result: DnsExchange<'_>, first_error: Option<&anyhow::Error>) {
        let evidence = &self.evidence;
        if let Some(reporter) = &self.reporter {
            reporter.finish(evidence.outcome(result));
        }
        let (Some(health), Some(stamp)) = (&evidence.health, self.stamp) else {
            return;
        };
        let manager = &evidence.query.manager;
        let failed = match result {
            DnsExchange::Answered => {
                manager.report_route_response(
                    &health.group,
                    evidence.target.key(),
                    health.family,
                    stamp,
                    None,
                );
                return;
            }
            // Our own refusal says nothing about the path, and must not fall
            // back to blaming what the first exchange met.
            DnsExchange::Failed(error)
                if dial_failure_scope(error.as_ref()) == DialFailureScope::LocalRejection =>
            {
                None
            }
            DnsExchange::Failed(error) if evidence.has_failure_cause(error) => Some((error, stamp)),
            _ => first_error
                .filter(|error| evidence.has_failure_cause(error))
                .zip(self.first_stamp),
        };
        let key = (evidence.target.key(), health.family);
        if let Some((error, stamp)) = failed
            && !evidence.query.state.lock().reported_failures.contains(&key)
            && manager.report_route_failure(
                &health.group,
                &evidence.target,
                health.family,
                stamp,
                error.as_ref(),
            )
        {
            evidence.query.state.lock().reported_failures.push(key);
        }
    }
}

impl DnsProgress for ScoreReporter {
    fn setup_succeeded(&self) {
        ScoreReporter::setup_succeeded(self);
    }

    fn first_response(&self) {
        ScoreReporter::first_response(self);
    }

    fn tx(&self, bytes: u64) {
        ScoreReporter::tx(self, bytes);
    }

    fn rx(&self, bytes: u64) {
        ScoreReporter::rx(self, bytes);
    }
}

#[cfg(test)]
mod tests;
