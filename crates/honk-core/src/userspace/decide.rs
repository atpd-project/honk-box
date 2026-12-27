//! Outbound decision adapter reusing [`crate::flow_router::source::FlowSnapshot`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use honk_router::ConnectionInfo;

use super::{RouteDecision, UserspaceRouter};
use crate::flow_router::source::{OverrideSelection, ResolvedOutbound};

impl UserspaceRouter {
    pub fn decide(
        &self,
        domain: Option<&str>,
        dst_ip: Option<IpAddr>,
        dst_port: u16,
        src_addr: SocketAddr,
        protocol: &'static str,
        process_name: Option<&str>,
    ) -> RouteDecision {
        let snap = self.core.flow_snapshot_sync(&self.view());
        let info = ConnectionInfo {
            domain: domain.map(str::to_owned),
            dst_ip: dst_ip.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
            dst_port,
            src_ip: src_addr.ip(),
            src_port: src_addr.port(),
            protocol,
            process_name: process_name.map(|name| name.trim().to_owned()),
            clash_mode: snap.mode.mode_id,
            ..Default::default()
        };
        let (action, matched) = snap.router.route_action(&info);
        let sel = snap.mode_override(action, matched.is_some());
        let host = domain
            .map(str::to_owned)
            .or_else(|| dst_ip.map(|ip| ip.to_string()))
            .unwrap_or_default();
        match snap
            .resolve_outbound(sel, domain, &host, dst_ip, dst_port, protocol)
            .0
        {
            ResolvedOutbound::Direct => RouteDecision::Direct,
            ResolvedOutbound::Block => RouteDecision::Block,
            ResolvedOutbound::Node(n) => RouteDecision::Node(n),
            ResolvedOutbound::Endpoint(ep) => RouteDecision::Endpoint(ep),
        }
    }

    pub fn effective_outbound(&self, action: &honk_router::RouteAction, matched: bool) -> String {
        let snap = self.core.flow_snapshot_sync(&self.view());
        match snap.mode_override(action, matched) {
            OverrideSelection::Name(name) => name,
            #[cfg(feature = "native_api")]
            OverrideSelection::Node(id) => snap
                .config
                .nodes()
                .find(|n| n.id == id)
                .map_or_else(|| "block".to_owned(), |n| n.name.clone()),
        }
    }
}
