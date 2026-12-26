//! Which outbound the rules name for a flow, before a group picks a member.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use honk_inbound::InboundMeta;
use honk_router::{ResolvedName, Sniffed};

use super::{UserspaceRouter, UserspaceState};
use crate::mode::ModeState;

impl UserspaceRouter {
    /// The name of the outbound the rules pick, and the rule that did.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn route_target(
        &self,
        state: &UserspaceState,
        domain: Option<&str>,
        dst_ip: Option<IpAddr>,
        dst_port: u16,
        src_addr: SocketAddr,
        protocol: &'static str,
        process_name: Option<&str>,
        meta: Option<&InboundMeta>,
        sniff: &Sniffed,
        resolved: &[ResolvedName],
    ) -> (String, String) {
        let mode_snapshot = self.mode.read().clone();
        let mut info = Self::build_conn_info(
            domain,
            dst_ip,
            dst_port,
            src_addr,
            protocol,
            process_name,
            meta,
            mode_snapshot.mode_id,
            sniff,
        );
        info.resolved = resolved.to_vec();
        if !resolved.is_empty() {
            // Rules above the `resolve` rule must not see an address.
            info.dst_ip = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
        }
        let (action, matched) = state.router.route_action(&info);
        let rule_desc = matched
            .as_ref()
            .map(|m| format!("{}:{}", m.rule_type, m.rule_payload))
            .unwrap_or_else(|| "Fallback".to_owned());
        let target = self.override_target(state, &mode_snapshot, action, matched.is_some());
        (target, rule_desc)
    }

    /// The outbound to use for `action` after `--outbound` and the Clash mode had their say.
    pub(super) fn override_target(
        &self,
        state: &UserspaceState,
        mode: &ModeState,
        action: &honk_router::RouteAction,
        matched: bool,
    ) -> String {
        let base_target = match &self.outbound_override {
            Some(over) if !matched => over.as_str(),
            _ => action.outbound.as_str(),
        };
        let global_sel = mode.global_selection();
        let selection_resolvable = !global_sel.is_empty()
            && (global_sel.eq_ignore_ascii_case("direct")
                || global_sel.eq_ignore_ascii_case("block")
                || state.nodes.contains_key(global_sel)
                || self.endpoints.get(global_sel).is_some()
                || state.groups.get_group_policy(global_sel).is_some());
        mode.override_outbound(base_target, action.must, selection_resolvable)
    }
}
