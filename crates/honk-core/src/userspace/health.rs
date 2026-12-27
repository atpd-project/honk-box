//! Health probes of the applied configuration: which members they cover, and how they are sent.

use std::collections::HashSet;

use honk_config::node::{Group, GroupPolicy};
use honk_group::alive::{ResolveHook, UrlProbeMember};
use tokio::sync::RwLock;

use super::*;
use crate::control::probers::http::ProxyHttpProber;
use crate::control::probers::{ProxyUdpProber, UdpDnsProbeTarget};
use crate::group_health::idle_groups;

/// Tells `alive` which groups have their own check URL and interval, and which nodes rest
/// while their groups are unused. The URL of a selector is ignored, as in sing-box.
pub(super) fn sync_groups(
    alive: &AliveDialerSet,
    groups: &[Group],
    nodes: &[Node],
    check_interval: Duration,
) {
    let urls: Vec<(String, String)> = groups
        .iter()
        .filter(|group| group.policy != GroupPolicy::Selector)
        .filter_map(|group| Some((group.name.clone(), group.check_url.clone()?)))
        .collect();
    alive.sync_idle_groups(&idle_groups(groups, nodes));
    alive.sync_group_check_urls(&urls);
    alive.sync_probe_intervals(check_interval, groups);
}

/// A lookup through the DNS servers of `state`.
fn resolver(state: &UserspaceState, fallback: bool) -> ResolveHook {
    let service = state.dns_resolver.service().clone();
    Arc::new(move |host, port| {
        let service = service.clone();
        Box::pin(async move {
            let resolved = if fallback {
                service.resolve_name(&host).await?
            } else {
                service.resolve_name_without_fallback(&host).await?
            };
            let ips = resolved.into_addrs().into_iter();
            Ok(ips.map(|ip| SocketAddr::new(ip, port)).collect())
        })
    })
}

/// The configuration the probers find their nodes in. An exit may be reachable only through
/// the group in front of it, so a direct probe says nothing about it.
/// shortcut: an exit that is also a member of a `urltest` group is not measured there, probe
/// it for that group alone when someone needs it.
fn without_exits(config: &Config) -> Config {
    let mut probed = config.clone();
    let exits: HashSet<&str> = config.groups().filter_map(|g| g.exit.as_deref()).collect();
    probed.outbounds.retain(|outbound| {
        outbound
            .as_node()
            .is_none_or(|node| !exits.contains(node.name.as_str()))
    });
    probed
}

/// Sends the probes of `alive` through the outbounds of `state` from now on. A probe of the
/// replaced state keeps the outbounds it started with.
pub(super) fn install_probers(
    state: &UserspaceState,
    alive: &AliveDialerSet,
    registry: &Arc<ProxyRegistry>,
    stats: &Arc<StatsManager>,
) {
    let runtime = state.config.runtime();
    let config = Arc::new(RwLock::new(Arc::new(without_exits(&state.config))));
    let runtimes = Arc::new(parking_lot::RwLock::new(Arc::clone(&state.runtimes)));
    let groups = Arc::new(parking_lot::RwLock::new(Arc::clone(&state.groups)));
    let method = match runtime.tcp_check_http_method.as_str() {
        "" => "HEAD",
        method => method,
    };

    alive.set_resolver(resolver(state, true));
    let members = Arc::clone(&state.groups);
    alive.set_url_member_resolver(Some(Arc::new(move |group: &str| {
        let members = members.delay_test_members(group).into_iter();
        members
            .map(|(tag, node)| UrlProbeMember {
                tag,
                leaf: node.id,
                native: None,
            })
            .collect()
    })));

    let http = Arc::new(
        ProxyHttpProber::new(
            Arc::clone(&config),
            Arc::clone(registry),
            Arc::clone(&runtimes),
            method.to_owned(),
            Arc::clone(&groups),
        )
        .with_udp_recovery_resolver(resolver(state, false)),
    );
    alive.set_route_http_probe(http.clone());
    // Also without a global URL: a group can have its own.
    let url = runtime.tcp_check_url.first().cloned().unwrap_or_default();
    alive.set_http_probe(http, url, method.to_owned());

    alive.set_udp_probe(Arc::new(ProxyUdpProber::new(
        config,
        Arc::clone(registry),
        runtimes,
        Arc::clone(stats),
        UdpDnsProbeTarget::new(
            runtime.effective_udp_check_dns().to_vec(),
            Some(resolver(state, true)),
        ),
        // shortcut: Score groups get no QUIC probes here, add the target when they need them.
        None,
        groups,
    )));
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const WAIT: Duration = Duration::from_secs(5);

    type Paths = Arc<parking_lot::Mutex<std::collections::BTreeSet<String>>>;

    /// An HTTP server that answers 204, and the paths it was asked for.
    async fn origin() -> (SocketAddr, Paths) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let paths = Paths::default();
        let seen = Arc::clone(&paths);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let seen = Arc::clone(&seen);
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    while let Ok(byte) = stream.read_u8().await {
                        request.push(byte);
                        if !request.ends_with(b"\r\n\r\n") {
                            continue;
                        }
                        let text = String::from_utf8(std::mem::take(&mut request)).unwrap();
                        let path = text.split(' ').nth(1).unwrap().to_owned();
                        seen.lock().insert(path);
                        let reply = b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n";
                        if stream.write_all(reply).await.is_err() {
                            return;
                        }
                    }
                });
            }
        });
        (addr, paths)
    }

    /// #321
    #[tokio::test]
    async fn probes_go_through_the_nodes_of_the_applied_configuration() {
        let relay = crate::test_support::socks5_relay().await;
        let (origin, paths) = origin().await;
        let config = |global: &str, group: &str| {
            let url = |path: &str| format!("http://{origin}{path}");
            let config = serde_json::json!({
                "outbounds": [
                    { "tag": "node", "type": "socks",
                      "server": "127.0.0.1", "server_port": relay.addr.port() },
                    { "tag": "auto", "type": "urltest", "outbounds": ["node"], "url": url(group) },
                    { "tag": "pick", "type": "selector", "outbounds": ["node"], "url": url("/pick") }
                ],
                "route": { "final": "auto" },
                "experimental": { "runtime": { "tcp_check_url": [url(global)] } }
            });
            Config::from_json_str(&config.to_string()).unwrap()
        };
        let asked = || {
            std::mem::take(&mut *paths.lock())
                .into_iter()
                .collect::<Vec<_>>()
        };
        let router =
            UserspaceRouter::from_config(&config("/global", "/group"), None, None).unwrap();
        let alive = router.alive_set();

        let meta = InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "mixed",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        // The URL of a group is asked for once the group was used.
        drop(
            router
                .open_tcp(&meta, &TargetAddr::Ip(origin))
                .await
                .unwrap(),
        );
        alive.run_health_check_cycle(WAIT).await;
        assert_eq!(asked(), ["/global", "/group"]);
        assert!(relay.requests.lock().iter().all(|target| *target == origin));
        let url = format!("http://{origin}/group");
        assert!(alive.get_avg_latency_for_url("node", &url).is_some());

        router.reload(&config("/global2", "/group2")).unwrap();
        alive.run_health_check_cycle(WAIT).await;
        assert_eq!(asked(), ["/global2", "/group2"]);
    }

    #[tokio::test]
    async fn an_exit_is_never_probed_without_its_front() {
        let relay = crate::test_support::socks5_relay().await;
        let land = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (origin, paths) = origin().await;
        let node = |tag: &str, port: u16| {
            serde_json::json!({ "tag": tag, "type": "socks",
                "server": "127.0.0.1", "server_port": port })
        };
        let config = serde_json::json!({
            "outbounds": [
                node("front", relay.addr.port()),
                node("land", land.local_addr().unwrap().port()),
                { "tag": "through", "type": "selector", "outbounds": ["front"], "exit": "land" }
            ],
            "experimental": { "runtime": { "tcp_check_url": [format!("http://{origin}/global")] } }
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        router.alive_set().run_health_check_cycle(WAIT).await;
        assert!(paths.lock().contains("/global"));
        let probe = tokio::time::timeout(Duration::from_millis(100), land.accept()).await;
        assert!(probe.is_err());
    }

    #[tokio::test]
    async fn the_nodes_of_an_unused_group_are_not_probed() {
        let relay = crate::test_support::socks5_relay().await;
        let (origin, paths) = origin().await;
        let config = serde_json::json!({
            "outbounds": [
                { "tag": "node", "type": "socks",
                  "server": "127.0.0.1", "server_port": relay.addr.port() },
                { "tag": "auto", "type": "urltest", "outbounds": ["node"],
                  "url": format!("http://{origin}/group") }
            ],
            "experimental": { "runtime": { "tcp_check_url": [format!("http://{origin}/global")] } }
        });
        let config = Config::from_json_str(&config.to_string()).unwrap();
        let router = UserspaceRouter::from_config(&config, None, None).unwrap();
        router.alive_set().run_health_check_cycle(WAIT).await;
        assert!(paths.lock().is_empty());
    }
}
