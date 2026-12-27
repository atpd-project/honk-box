//! `resolve` rule tests for [`super::UserspaceRouter`].

#[cfg(test)]
mod tests {
    use super::super::UserspaceRouter;
    use honk_config::Config;
    use honk_group::alive::{IpVersion, ProbeDomain};
    use honk_inbound::{InboundMeta, InboundRouter, TargetAddr};
    use std::io;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// `site.example` is 127.0.0.1 by the DNS rules and 192.0.2.7 at the server `other`.
    fn router(rules: serde_json::Value, last: &str, proxy_port: u16) -> UserspaceRouter {
        let config = serde_json::json!({
            "dns": {
                "servers": [
                    { "tag": "main", "type": "hosts",
                      "predefined": { "site.example": "127.0.0.1" } },
                    { "tag": "other", "type": "hosts",
                      "predefined": { "site.example": "192.0.2.7" } }
                ],
                "rules": [{ "domain": ["site.example"], "action": "route", "server": "main" }],
                "final": "main"
            },
            "outbounds": [{
                "tag": "proxy", "type": "socks",
                "server": "127.0.0.1", "server_port": proxy_port
            }],
            "route": { "rules": rules, "final": last }
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        UserspaceRouter::from_config(&config, None, None).unwrap()
    }

    fn meta() -> InboundMeta {
        InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "socks",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        }
    }

    fn site(port: u16) -> TargetAddr {
        TargetAddr::Domain("site.example".into(), port)
    }

    #[tokio::test]
    async fn ip_rules_below_a_resolve_rule_match_what_it_found() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let local = serde_json::json!({ "ip_cidr": "127.0.0.0/8", "outbound": "block" });
        let other = serde_json::json!({ "ip_cidr": "192.0.2.0/24", "outbound": "block" });
        let resolve = |options: serde_json::Value| {
            let mut rule = options;
            rule["action"] = "resolve".into();
            rule
        };
        let plain = resolve(serde_json::json!({}));
        let route_only = resolve(serde_json::json!({ "route_only": true }));
        let match_only = resolve(serde_json::json!({ "match_only": true }));
        let through = resolve(serde_json::json!({ "server": "other", "route_only": true }));
        let elsewhere = resolve(serde_json::json!({ "domain": "else.example" }));
        for (rules, blocked) in [
            (serde_json::json!([plain, local]), true),
            (serde_json::json!([route_only, local]), true),
            (serde_json::json!([match_only, local]), true),
            (serde_json::json!([local, plain]), false),
            (serde_json::json!([plain, other]), false),
            (serde_json::json!([through, other]), true),
            (serde_json::json!([through, local]), false),
            // The later answer replaces the earlier one for the rules below it.
            (serde_json::json!([plain, through, local]), false),
            (serde_json::json!([through, plain, local]), true),
            (serde_json::json!([plain, local, through]), true),
            (serde_json::json!([elsewhere, plain, local]), true),
        ] {
            let router = router(rules.clone(), "direct", 9);
            let results = [
                router.open_tcp(&meta(), &site(port)).await.err(),
                router.open_udp(&meta(), &site(port)).await.err(),
            ];
            for error in results {
                let kind = error.map(|error| error.kind());
                let expected = blocked.then_some(io::ErrorKind::PermissionDenied);
                assert_eq!(kind, expected, "{rules}");
            }
        }
        // A rule whose conditions do not match looks nothing up.
        let router = router(serde_json::json!([elsewhere, local]), "direct", 9);
        router.open_tcp(&meta(), &site(port)).await.unwrap();
    }

    #[tokio::test]
    async fn a_failed_lookup_fails_the_flow() {
        for rule in [
            serde_json::json!({ "action": "resolve" }),
            serde_json::json!({ "action": "resolve", "server": "other", "route_only": true }),
        ] {
            let router = router(serde_json::json!([rule]), "block", 9);
            let target = TargetAddr::Domain("unknown.example".into(), 443);
            let error = router.open_tcp(&meta(), &target).await.err().unwrap();
            assert_ne!(
                error.kind(),
                io::ErrorKind::PermissionDenied,
                "the flow went on to the next rule after {rule}"
            );
        }
    }

    #[tokio::test]
    async fn a_proxy_gets_the_name_only_with_route_only() {
        for (rules, asked) in [
            (serde_json::json!([]), "site.example"),
            (
                serde_json::json!([{ "action": "resolve", "route_only": true }]),
                "site.example",
            ),
            (serde_json::json!([{ "action": "resolve" }]), "127.0.0.1"),
            (
                serde_json::json!([{ "action": "resolve", "server": "other" }]),
                "192.0.2.7",
            ),
            (
                serde_json::json!([
                    { "action": "resolve", "server": "other" },
                    { "action": "resolve", "route_only": true }
                ]),
                "192.0.2.7",
            ),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let proxy = tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut greeting = [0; 2];
                stream.read_exact(&mut greeting).await.unwrap();
                let mut methods = vec![0; usize::from(greeting[1])];
                stream.read_exact(&mut methods).await.unwrap();
                stream.write_all(&[5, 0]).await.unwrap();
                let mut request = [0; 4];
                stream.read_exact(&mut request).await.unwrap();
                let host = if request[3] == 3 {
                    let mut name = vec![0; usize::from(stream.read_u8().await.unwrap())];
                    stream.read_exact(&mut name).await.unwrap();
                    String::from_utf8(name).unwrap()
                } else {
                    let mut ip = [0; 4];
                    stream.read_exact(&mut ip).await.unwrap();
                    std::net::Ipv4Addr::from(ip).to_string()
                };
                stream.read_u16().await.unwrap();
                stream
                    .write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0])
                    .await
                    .unwrap();
                host
            });
            let router = router(rules.clone(), "proxy", port);
            let _stream = router.open_tcp(&meta(), &site(443)).await.unwrap();
            assert_eq!(proxy.await.unwrap(), asked, "{rules}");
        }
    }

    #[tokio::test]
    async fn a_bridge_dials_the_target_and_is_not_blamed_for_it() {
        let config = Config::from_json_str(
            r#"{
                "dns": { "servers": [{ "type": "hosts", "tag": "h", "predefined": {
                    "a.example": ["127.0.0.2", "127.0.0.1"],
                    "b.example": ["127.0.0.1", "127.0.0.2"] } }], "final": "h" },
                "outbounds": [{ "type": "bridge", "tag": "lan" }],
                "route": { "final": "lan" }
            }"#,
        )
        .unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (meta, target) = (meta(), TargetAddr::Ip(address));
        let (dialed, accepted) = tokio::join!(router.open_tcp(&meta, &target), listener.accept());
        dialed.unwrap();
        accepted.unwrap();
        for host in ["a.example", "b.example"] {
            let named = TargetAddr::Domain(host.into(), address.port());
            router.open_tcp(&meta, &named).await.unwrap();
        }

        drop(listener);
        let id = router.nodes()["lan"].id;
        for _ in 0..12 {
            let refused = router.open_tcp(&meta, &target).await;
            assert!(refused.is_err());
        }
        assert!(
            router
                .alive_set()
                .is_alive_for(id, ProbeDomain::Tcp, IpVersion::V4)
        );
    }
}
