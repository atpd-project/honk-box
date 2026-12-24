use honk_config::routing::SNIFFED_PROTOCOLS;

use super::{CompiledCondition, CompiledRoute, ConnectionInfo, DomainRouting, Router};

/// What a gateway flow has to be sniffed for before it can be routed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SniffPlan {
    protocols: u16,
    /// `None` leaves the wait to the sniffer's default.
    pub timeout: Option<std::time::Duration>,
    /// A `sniff` rule asked for it, so rules above that rule must not see the result.
    pub by_rule: bool,
    /// A domain condition sits above the sniff rule, so the sniffed name must
    /// not become a fact the kernel applies to every rule.
    pub after_domain_rules: bool,
}

impl SniffPlan {
    /// Every protocol, not tied to a rule: what `dial_mode` alone asks for.
    pub const ALL: Self = Self {
        protocols: u16::MAX,
        timeout: None,
        by_rule: false,
        after_domain_rules: false,
    };

    pub fn wants(&self, protocol: &str) -> bool {
        sniffed_protocol_bit(protocol).is_some_and(|bit| bit & self.protocols != 0)
    }

    pub fn wants_all(&self) -> bool {
        self.protocols == u16::MAX
    }
}

#[derive(Debug, Clone)]
pub(super) struct CompiledSniff {
    /// Index of the first compiled route evaluated after it.
    pub(super) position: usize,
    pub(super) conditions: Vec<CompiledCondition>,
    pub(super) invert: bool,
    pub(super) protocols: u16,
    pub(super) timeout: Option<std::time::Duration>,
}

impl Router {
    /// What to sniff `conn` for, given that nothing is sniffed yet. `None` when
    /// the policy has `sniff` rules and `conn` is routed before reaching one.
    /// `domain_facts` is what the kernel knows of the destination from DNS.
    pub fn sniff_plan(
        &self,
        conn: &ConnectionInfo,
        domain_facts: Option<&DomainRouting>,
    ) -> Option<SniffPlan> {
        if self.sniffs.is_empty() {
            return Some(SniffPlan::ALL);
        }
        let routed_at = self
            .routes
            .iter()
            .position(|route| self.matches_route(route, conn, domain_facts, |_, _| {}))
            .unwrap_or(usize::MAX);
        let mut plan: Option<SniffPlan> = None;
        for sniff in self
            .sniffs
            .iter()
            .take_while(|sniff| sniff.position <= routed_at)
            .filter(|sniff| self.reaches_sniff(sniff, conn, domain_facts))
        {
            let plan = plan.get_or_insert(SniffPlan {
                protocols: 0,
                timeout: sniff.timeout,
                by_rule: true,
                after_domain_rules: false,
            });
            // One read serves every sniff rule on the way, so it waits for the longest.
            plan.protocols |= sniff.protocols;
            plan.timeout = match (plan.timeout, sniff.timeout) {
                (Some(a), Some(b)) => Some(a.max(b)),
                _ => None,
            };
            plan.after_domain_rules = self.routes[..sniff.position]
                .iter()
                .any(CompiledRoute::has_domain_conditions);
        }
        plan
    }

    pub(super) fn reaches_sniff(
        &self,
        sniff: &CompiledSniff,
        conn: &ConnectionInfo,
        domain_facts: Option<&DomainRouting>,
    ) -> bool {
        sniff.conditions.is_empty()
            || self.matches_conditions(
                &sniff.conditions,
                sniff.invert,
                conn,
                domain_facts,
                |_, _| {},
            )
    }
}

/// L4 protocols (TCP=1, UDP=2) that can carry one of the sniffed protocols in `mask`.
pub fn sniffed_protocol_l4(mask: u16) -> u8 {
    SNIFFED_PROTOCOLS
        .iter()
        .enumerate()
        .filter(|(index, _)| mask & (1 << index) != 0)
        .fold(0, |l4, (_, name)| {
            l4 | match *name {
                "tls" | "http" | "ssh" | "rdp" => 1,
                "bittorrent" => 3,
                _ => 2,
            }
        })
}

pub(super) fn sniffed_protocol_bit(protocol: &str) -> Option<u16> {
    SNIFFED_PROTOCOLS
        .iter()
        .position(|known| protocol.eq_ignore_ascii_case(known))
        .map(|index| 1 << index)
}

pub(super) fn protocol_masks(protocols: &[String]) -> anyhow::Result<(u8, u16)> {
    protocols
        .iter()
        .try_fold((0u8, 0u16), |(l4_mask, l7_mask), protocol| {
            if protocol.eq_ignore_ascii_case("tcp") {
                Ok((l4_mask | 1, l7_mask))
            } else if protocol.eq_ignore_ascii_case("udp") {
                Ok((l4_mask | 2, l7_mask))
            } else if let Some(bit) = sniffed_protocol_bit(protocol) {
                Ok((l4_mask, l7_mask | bit))
            } else {
                anyhow::bail!(
                    "unsupported routing protocol/network matcher {protocol:?}: supported values are L4 \"tcp\"/\"udp\" and sniffed L7 \"quic\"/\"dns\"/\"stun\"/\"dtls\"/\"ntp\"/\"bittorrent\"/\"tls\"/\"http\"/\"ssh\"/\"rdp\""
                )
            }
        })
}
