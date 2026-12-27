//! Which outbounds pass on the packets of a TUN flow, for either router.

use std::collections::HashSet;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use honk_config::node::{Group, GroupPolicy, Node, OutboundConfig};
use honk_config::types::NodeProtocol;
use honk_group::group::OwnedTarget;
use honk_inbound::{BridgeVia, InboundMeta, TargetAddr};
use honk_router::{SniffPlan, Sniffed};

use crate::flow_sniff::FlowSniffer;
use crate::sniffing::is_server_first_port;

#[derive(Default)]
pub(crate) struct Bridges {
    names: HashSet<String>,
    pub(crate) vias: Option<Arc<[BridgeVia]>>,
}

impl Bridges {
    pub(crate) fn of<'a>(
        nodes: impl Iterator<Item = &'a Node>,
        groups: impl Iterator<Item = &'a Group>,
    ) -> Self {
        let bridges: Vec<&Node> = nodes
            .filter(|node| node.protocol() == NodeProtocol::Bridge)
            .collect();
        let vias: Arc<[BridgeVia]> = bridges.iter().filter_map(|node| node_via(node)).collect();
        Bridges {
            names: names(&bridges, &groups.collect::<Vec<_>>()),
            vias: (!vias.is_empty()).then_some(vias),
        }
    }

    /// Whether the outbound `name` may lead to a bridge.
    pub(crate) fn may_take(&self, name: &str) -> bool {
        self.vias.is_some() && self.names.contains(name.trim())
    }
}

/// The `bridge` outbounds and the groups that may pick one. A flow that ends up elsewhere is
/// decided again when it is opened, which a group that rotates or keeps score would count twice.
fn names(bridges: &[&Node], groups: &[&Group]) -> HashSet<String> {
    let ids: HashSet<_> = bridges.iter().map(|node| node.id).collect();
    let mut names: HashSet<String> = bridges.iter().map(|node| node.name.clone()).collect();
    if names.is_empty() {
        return names;
    }
    loop {
        let known = names.len();
        for group in groups {
            let steady = matches!(
                group.policy,
                GroupPolicy::Selector | GroupPolicy::URLTest | GroupPolicy::Fallback
            );
            if steady
                && (group.nodes.iter().any(|id| ids.contains(id))
                    || group.groups.iter().any(|name| names.contains(name))
                    || group
                        .final_outbound
                        .as_ref()
                        .is_some_and(|name| names.contains(name)))
            {
                names.insert(group.name.clone());
            }
        }
        if names.len() == known {
            return names;
        }
    }
}

/// `None` with socket options that packets cannot follow.
fn node_via(node: &Node) -> Option<BridgeVia> {
    let OutboundConfig::Bridge(bridge) = &node.outbound else {
        return None;
    };
    let dialer = &node.dialer;
    if dialer.inet4_bind_address.is_some()
        || dialer.inet6_bind_address.is_some()
        || dialer.netns.is_some()
    {
        return None;
    }
    Some(BridgeVia {
        interface: dialer.bind_interface.clone(),
        name: bridge.bridge_name.clone(),
        table: bridge.iproute2_table_index,
        rule_priority: bridge.iproute2_rule_index,
    })
}

pub(crate) fn via(target: &OwnedTarget) -> Option<BridgeVia> {
    node_via(&target.node).filter(|_| target.route.is_none())
}

/// A TUN's flows for a bridge do not reach the host itself, as they would not in sing-box.
pub(crate) fn refuse_host(meta: &InboundMeta, node: &Node, target: &TargetAddr) -> io::Result<()> {
    match target {
        TargetAddr::Ip(dst)
            if meta.inbound_type == "tun"
                && node.protocol() == NodeProtocol::Bridge
                && honk_transport::util::is_host_address(dst.ip()) =>
        {
            Err(io::Error::new(
                io::ErrorKind::ConnectionRefused,
                format!("bridge outbound '{}' does not lead to this host", node.name),
            ))
        }
        _ => Ok(()),
    }
}

/// `None` when the rules need more of the flow than its first packet shows: a TCP client
/// sends nothing before something has accepted its connection.
pub(crate) async fn sniff_first(
    sniffer: &FlowSniffer,
    plan: Option<SniffPlan>,
    meta: &InboundMeta,
    network: &'static str,
    dst: SocketAddr,
    first: &[u8],
) -> Option<Sniffed> {
    if network == "tcp" {
        let unneeded = plan.is_none() || is_server_first_port(dst.port());
        return unneeded.then(Sniffed::default);
    }
    let mut held = vec![first.to_vec()];
    let sniffed = sniffer.udp(plan, meta.src_addr, dst, &mut held, None).await;
    let incomplete =
        sniffed.protocol == Some("quic") && sniffed.domain.is_none() && !sniffed.is_ech;
    (!incomplete).then_some(sniffed)
}
