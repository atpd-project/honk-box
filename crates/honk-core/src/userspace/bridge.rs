//! Which flows of a TUN leave through a `bridge` outbound as the packets they came in.

use std::net::SocketAddr;

use honk_group::alive::{IpVersion, ProbeDomain};
use honk_inbound::{BridgeGrant, InboundMeta, TargetAddr};
use honk_router::Sniffed;

use super::{RouteDecision, UserspaceRouter};
use crate::bridged::{sniff_first, via};
use crate::connection_tracker::FlowPath;
use crate::flow_sniff::or_dns_name;

impl UserspaceRouter {
    pub(super) async fn grant_bridge(
        &self,
        meta: &InboundMeta,
        network: &'static str,
        dst: SocketAddr,
        first: &[u8],
    ) -> Option<BridgeGrant> {
        let reloads = self.tracker.reloads();
        let (process, sniffed) = if network == "icmp" {
            (None, Sniffed::default())
        } else {
            let process = self.process_name(meta.src_addr, network == "udp");
            let process = process.await.ok()?;
            let plan = self.sniff_plan(meta, dst, network, process.as_deref());
            let sniffed = sniff_first(&self.sniffer, plan, meta, network, dst, first).await?;
            (process, sniffed)
        };
        let sniffed = or_dns_name(sniffed, &self.dns_names, &TargetAddr::Ip(dst));

        let state = self.state();
        let (name, rule) = self.route_target(
            &state,
            None,
            Some(dst.ip()),
            dst.port(),
            meta.src_addr,
            network,
            process.as_deref(),
            Some(meta),
            &sniffed,
            &[],
        );
        if !state.bridges.may_take(&name) {
            return None;
        }
        let probe = if network == "udp" {
            ProbeDomain::DataUdp
        } else {
            ProbeDomain::Tcp
        };
        let family = if dst.is_ipv6() {
            IpVersion::V6
        } else {
            IpVersion::V4
        };
        let to = (Some(dst.ip()), dst.port());
        let (decision, groups) = self.resolve_outbound_name(&state, &name, to, probe, family);
        let RouteDecision::Node(target) = decision else {
            return None;
        };
        let via = via(&target)?;
        let path = FlowPath {
            dial: Some(target.key()),
            reloads,
        };
        Some(self.tracker.track_bridged(
            network,
            meta.src_addr,
            dst.to_string(),
            target.node.name.clone(),
            rule,
            process,
            groups,
            path,
            via,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_config::Config;
    use honk_inbound::{BridgeVia, InboundRouter};
    use std::sync::atomic::Ordering;

    fn router(route: serde_json::Value) -> UserspaceRouter {
        let config = serde_json::json!({
            "outbounds": [
                { "type": "bridge", "tag": "lan", "interface": "eth7", "bridge_name": "br7",
                  "iproute2_table_index": 77, "iproute2_rule_index": 7 },
                { "type": "bridge", "tag": "fixed", "inet4_bind_address": "192.0.2.9" },
                { "type": "socks", "tag": "proxy", "server": "127.0.0.1", "server_port": 9 },
                { "type": "selector", "tag": "pick", "outbounds": ["lan", "proxy"] },
                { "type": "selector", "tag": "outer", "outbounds": ["pick"] },
                { "type": "selector", "tag": "other", "outbounds": ["proxy", "lan"] },
                { "type": "loadbalance", "tag": "turns", "outbounds": ["lan"] },
            ],
            "route": route
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        UserspaceRouter::from_config(&config, None, None).unwrap()
    }

    fn meta() -> InboundMeta {
        InboundMeta {
            inbound_name: "tun".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: "10.0.0.2:5000".parse().unwrap(),
        }
    }

    async fn grant(router: &UserspaceRouter, network: &'static str) -> Option<BridgeGrant> {
        let dst = "192.0.2.1:443".parse().unwrap();
        router.bridge_flow(&meta(), network, dst, b"x").await
    }

    #[tokio::test]
    async fn only_flows_for_a_bridge_outbound_are_granted() {
        let lan = BridgeVia {
            interface: Some("eth7".into()),
            name: Some("br7".into()),
            table: Some(77),
            rule_priority: Some(7),
        };
        for (outbound, granted) in [
            ("lan", true),
            ("pick", true),
            ("outer", true),
            ("other", false),
            ("turns", false),
            ("fixed", false),
            ("proxy", false),
            ("direct", false),
            ("block", false),
        ] {
            let router = router(serde_json::json!({ "final": outbound }));
            assert!(router.bridges().is_some());
            for network in ["tcp", "udp", "icmp"] {
                let grant = grant(&router, network).await;
                assert_eq!(grant.is_some(), granted, "{outbound} {network}");
                if let Some(grant) = grant {
                    assert_eq!(grant.via, lan);
                }
            }
        }
        let config = Config::from_json_str(r#"{"outbounds":[{"type":"direct"}]}"#).unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        assert!(router.bridges().is_none());
    }

    #[tokio::test]
    async fn a_connection_whose_name_decides_is_not_granted() {
        let route = serde_json::json!({
            "rules": [{ "domain_suffix": "example.com", "outbound": "proxy" }],
            "final": "lan"
        });
        let sniffing = router(serde_json::json!({
            "rules": [{ "action": "sniff" }, route["rules"][0].clone()],
            "final": "lan"
        }));
        assert!(grant(&sniffing, "tcp").await.is_none());
        assert!(grant(&sniffing, "udp").await.is_some());
        assert!(grant(&sniffing, "icmp").await.is_some());
        assert!(grant(&router(route), "tcp").await.is_none());
        let by_port = serde_json::json!({
            "rules": [{ "port": 80, "outbound": "proxy" }],
            "final": "lan"
        });
        assert!(grant(&router(by_port), "tcp").await.is_some());
    }

    #[tokio::test]
    async fn a_granted_flow_is_listed_until_it_ends() {
        let router = router(serde_json::json!({ "final": "pick" }));
        router.connection_tracker().enable();
        let grant = grant(&router, "udp").await.unwrap();
        grant.upload.fetch_add(3, Ordering::Relaxed);
        let listed = router.connection_tracker().snapshot();
        assert_eq!(listed.len(), 1);
        assert_eq!((listed[0].proxy.as_str(), listed[0].upload), ("lan", 3));
        assert!(grant.close.check().is_ok());
        let id = listed[0].id.clone();
        let closing = router.connection_tracker().close_id(&id);
        let ending = async {
            grant.close.closed().await;
            drop(grant.guard);
        };
        tokio::join!(closing, ending);
        assert!(router.connection_tracker().snapshot().is_empty());
    }

    #[tokio::test]
    async fn a_tun_does_not_reach_the_host_through_a_bridge() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let config = Config::from_json_str(r#"{"outbounds":[{"type":"bridge","tag":"lan"}]}"#);
        let router = UserspaceRouter::from_config(&config.unwrap(), None, None).unwrap();
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        let refused = |error: std::io::Error| error.kind() == std::io::ErrorKind::ConnectionRefused;
        assert!(router.open_tcp(&meta(), &target).await.is_err_and(refused));
        assert!(router.open_udp(&meta(), &target).await.is_err_and(refused));
        let mixed = InboundMeta {
            inbound_type: "mixed",
            ..meta()
        };
        assert!(router.open_tcp(&mixed, &target).await.is_ok());
    }
}
