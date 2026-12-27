//! Bridges `honk-inbound` server listeners into `honk-core`'s routing & outbound stack.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, Weak};
use std::task::{Context, Poll};
use std::time::Duration;

use async_trait::async_trait;
use honk_inbound::{BridgeGrant, BridgeVia, InboundMeta, InboundRouter, TargetAddr};
use honk_outbound::proxy::{
    AsyncReadWrite, DialFailureScope, PacketTransport, UdpSocketTransport, dial_failure_scope,
};
use honk_outbound::runtime::EphemeralRuntimeGuard;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::UdpSocket;

use crate::bridged::{self, Bridges};
use crate::connection_tracker::FlowPath;
use crate::flow_sniff::{FlowSniffer, or_dns_name};
use honk_group::group::OwnedTarget;
use honk_provider::download_route::{
    Decision, DownloadProxy, InboundRoutingContext, Route, SharedOutbounds,
};
use honk_router::Sniffed;

/// Routes accepted inbound connections through `honk-core`'s `Router`,
/// `GroupManager`, `EndpointManager`, `ConnectionTracker`, and `ProxyRegistry`.
pub struct CoreInboundRouter {
    outbounds: SharedOutbounds,
    dns_service: Option<honk_dns::DnsService>,
    endpoints: Option<Arc<honk_endpoint::EndpointManager>>,
    tracker: Option<Arc<crate::connection_tracker::ConnectionTracker>>,
    #[cfg_attr(not(feature = "native_api"), allow(dead_code))]
    native: Option<Arc<crate::observe::Observation>>,
    connect_timeout: Duration,
    sniffer: FlowSniffer,
    /// The bridges of this configuration.
    bridges: parking_lot::Mutex<(Weak<honk_config::Config>, Arc<Bridges>)>,
}

fn routing_context<'a>(
    meta: &'a InboundMeta,
    protocol: &'static str,
    sniffed: Sniffed,
) -> InboundRoutingContext<'a> {
    InboundRoutingContext {
        inbound: &meta.inbound_name,
        inbound_type: meta.inbound_type,
        auth_user: meta.auth_user.as_deref(),
        src_addr: meta.src_addr,
        protocol,
        sniffed,
    }
}

/// The addresses a `resolve` rule found to dial; empty without one.
fn resolved_addrs(decision: &Decision, port: u16) -> Vec<SocketAddr> {
    decision
        .dial_addrs
        .iter()
        .flatten()
        .map(|ip| SocketAddr::new(*ip, port))
        .collect()
}

fn dial_target(resolved: &[SocketAddr], target: &TargetAddr) -> TargetAddr {
    resolved
        .first()
        .map_or_else(|| target.clone(), |addr| TargetAddr::Ip(*addr))
}

impl CoreInboundRouter {
    pub(crate) fn new(outbounds: SharedOutbounds) -> Self {
        Self {
            outbounds,
            dns_service: None,
            endpoints: None,
            tracker: None,
            native: None,
            connect_timeout: Duration::from_secs(10),
            sniffer: FlowSniffer::default(),
            bridges: Default::default(),
        }
    }

    pub(crate) fn with_dns_service(mut self, dns_service: honk_dns::DnsService) -> Self {
        self.dns_service = Some(dns_service);
        self
    }

    pub(crate) fn with_endpoints(mut self, endpoints: Arc<honk_endpoint::EndpointManager>) -> Self {
        self.endpoints = Some(endpoints);
        self
    }

    pub(crate) fn with_connection_tracker(
        mut self,
        tracker: Arc<crate::connection_tracker::ConnectionTracker>,
        native: Option<Arc<crate::observe::Observation>>,
    ) -> Self {
        self.tracker = Some(tracker);
        self.native = native;
        self
    }

    /// Ids of the groups in `chain`, as a group's interruption looks them up.
    async fn group_ids(&self, chain: &[String]) -> Vec<String> {
        if chain.is_empty() || !self.tracker.as_ref().is_some_and(|t| t.is_enabled()) {
            return Vec::new();
        }
        let config = self.outbounds.config.read().await.clone();
        #[cfg(feature = "native_api")]
        let catalog = self.native.as_ref().map(|native| native.catalog.snapshot());
        #[cfg(feature = "native_api")]
        let native_ids = catalog.as_ref().map(|catalog| &catalog.groups);
        #[cfg(not(feature = "native_api"))]
        let native_ids = None;
        let leaf = chain.last().map(String::as_str).unwrap_or_default();
        crate::connection_tracker::captured_groups(chain, leaf, &config, native_ids)
    }

    fn bridges_now(&self) -> Arc<Bridges> {
        let mut known = self.bridges.lock();
        // A reload that holds the lock is seen the next time.
        if let Ok(config) = self.outbounds.config.try_read()
            && !std::ptr::eq(known.0.as_ptr(), Arc::as_ptr(&config))
        {
            let bridges = Bridges::of(config.nodes(), config.groups());
            *known = (Arc::downgrade(&config), Arc::new(bridges));
        }
        Arc::clone(&known.1)
    }

    async fn grant_bridge(
        &self,
        meta: &InboundMeta,
        network: &'static str,
        dst: SocketAddr,
        first: &[u8],
    ) -> Option<BridgeGrant> {
        let bridges = self.bridges_now();
        let reloads = self.reloads();
        let sniffed = if network == "icmp" {
            Sniffed::default()
        } else {
            let plan = self.sniff_plan(meta, network, dst).await;
            bridged::sniff_first(&self.sniffer, plan, meta, network, dst, first).await?
        };
        let sniffed = self.or_dns_name(sniffed, &TargetAddr::Ip(dst));
        let context = || routing_context(meta, network, sniffed.clone());
        let outbounds = self.outbounds.outbounds();
        if !bridges.may_take(&outbounds.inbound_outbound(&context(), dst).await) {
            return None;
        }
        let host = dst.ip().to_string();
        let decision = outbounds.decide_inbound(context(), (&host, dst.port()), None);
        let decision = decision.await.ok()?;
        let Route::Proxy { proxy, .. } = &decision.route else {
            return None;
        };
        let via = bridged::via(&proxy.target)?;
        let Some(tracker) = &self.tracker else {
            return Some(BridgeGrant::unlisted(via));
        };
        Some(tracker.track_bridged(
            network,
            meta.src_addr,
            dst.to_string(),
            proxy.target.node.name.clone(),
            decision.rule_desc,
            None,
            self.group_ids(&decision.selection_chain).await,
            FlowPath {
                dial: Some(proxy.target.key()),
                reloads,
            },
            via,
        ))
    }

    fn reloads(&self) -> u64 {
        self.tracker.as_ref().map_or(0, |tracker| tracker.reloads())
    }

    #[allow(clippy::too_many_arguments)]
    fn track_tcp(
        &self,
        stream: Box<dyn AsyncReadWrite>,
        meta: &InboundMeta,
        effective_target: &TargetAddr,
        proxy: String,
        rule: String,
        groups: Vec<String>,
        path: FlowPath,
    ) -> Box<dyn AsyncReadWrite> {
        let Some(tracker) = &self.tracker else {
            return stream;
        };
        let (destination, domain) = match effective_target {
            TargetAddr::Ip(addr) => (addr.to_string(), None),
            TargetAddr::Domain(host, port) => (format!("{host}:{port}"), Some(host.clone())),
        };
        tracker.track_stream(
            stream,
            meta.src_addr,
            destination,
            domain,
            proxy,
            rule,
            None,
            groups,
            path,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn track_udp(
        &self,
        transport: Arc<dyn PacketTransport>,
        meta: &InboundMeta,
        target: &TargetAddr,
        proxy: String,
        rule: String,
        groups: Vec<String>,
        path: FlowPath,
    ) -> Arc<dyn PacketTransport> {
        match &self.tracker {
            Some(tracker) => tracker.track_packets(
                transport,
                meta.src_addr,
                target,
                proxy,
                rule,
                None,
                groups,
                path,
            ),
            None => transport,
        }
    }
}

type OpenTunnel = (Box<dyn AsyncReadWrite>, Option<EphemeralRuntimeGuard>);

fn blames_no_node(error: &anyhow::Error) -> bool {
    matches!(
        dial_failure_scope(error.as_ref()),
        DialFailureScope::Target | DialFailureScope::LocalRejection
    )
}

struct GuardedStream {
    inner: Box<dyn AsyncReadWrite>,
    _guard: Option<EphemeralRuntimeGuard>,
}

impl std::fmt::Debug for GuardedStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GuardedStream").finish_non_exhaustive()
    }
}

impl AsyncRead for GuardedStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(self.inner.as_mut()).poll_read(cx, buf)
    }
}

impl AsyncWrite for GuardedStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(self.inner.as_mut()).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(self.inner.as_mut()).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(self.inner.as_mut()).poll_shutdown(cx)
    }
}

impl CoreInboundRouter {
    fn or_dns_name(&self, sniffed: Sniffed, target: &TargetAddr) -> Sniffed {
        match &self.dns_service {
            Some(dns) => or_dns_name(sniffed, &dns.reverse, target),
            None => sniffed,
        }
    }

    async fn sniff_plan(
        &self,
        meta: &InboundMeta,
        protocol: &'static str,
        dst: SocketAddr,
    ) -> Option<honk_router::SniffPlan> {
        let known = self.or_dns_name(Sniffed::default(), &TargetAddr::Ip(dst));
        self.outbounds
            .outbounds()
            .inbound_sniff_plan(&routing_context(meta, protocol, known), dst)
            .await
    }

    async fn dial_tunnel(
        &self,
        proxy: &DownloadProxy,
        target: (&str, u16),
    ) -> anyhow::Result<OpenTunnel> {
        let tunnel = proxy.tunnel(&self.outbounds.proxy_registry, target)?;
        let dialed = tunnel.dial_with_guard().await;
        // A refused destination or a local refusal says nothing about the node.
        if !dialed.as_ref().is_err_and(blames_no_node) {
            proxy.report_dial(dialed.as_ref().map(|_| ()));
        }
        dialed
    }

    /// Dials the alternatives to `failed`, which was selected through `chain`. Returns the
    /// member and its selection chain. No application byte was sent yet, so another
    /// member can take the connection.
    async fn dial_other_member(
        &self,
        failed: &DownloadProxy,
        chain: &[String],
        target: (&str, u16),
    ) -> Option<(OwnedTarget, Vec<String>, OpenTunnel)> {
        let dials = async {
            for (proxy, chain) in failed.alternatives(chain) {
                if let Ok(tunnel) = self.dial_tunnel(&proxy, target).await {
                    return Some((proxy.target, chain, tunnel));
                }
            }
            None
        };
        tokio::time::timeout(self.connect_timeout * 3, dials)
            .await
            .ok()
            .flatten()
    }

    async fn connect_tcp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        sniffed: Sniffed,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        let effective_target = target;
        let host = effective_target.host_string();
        let port = effective_target.port();
        let reloads = self.reloads();
        let decision = self
            .outbounds
            .outbounds()
            .decide_inbound(
                routing_context(meta, "tcp", self.or_dns_name(sniffed, target)),
                (&host, port),
                self.dns_service.as_ref(),
            )
            .await
            .map_err(io::Error::other)?;
        let addrs = resolved_addrs(&decision, port);
        let dial_target = dial_target(&addrs, target);
        let groups = self.group_ids(&decision.selection_chain).await;

        if let Some(ep) = self
            .endpoints
            .as_ref()
            .and_then(|mgr| mgr.get(&decision.outbound_tag))
        {
            let target_addr = match &dial_target {
                TargetAddr::Ip(addr) => *addr,
                TargetAddr::Domain(domain, p) => tokio::net::lookup_host((domain.as_str(), *p))
                    .await?
                    .next()
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::AddrNotAvailable, "DNS lookup empty")
                    })?,
            };
            let ps = ep
                .dial_tcp(target_addr, self.connect_timeout)
                .await
                .map_err(io::Error::other)?;
            return Ok(self.track_tcp(
                ps.stream,
                meta,
                effective_target,
                ep.tag().to_owned(),
                decision.rule_desc,
                groups,
                FlowPath {
                    dial: None,
                    reloads,
                },
            ));
        }

        match decision.route {
            Route::Block => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "blocked by routing rule",
            )),
            Route::Direct { .. } => {
                #[cfg(not(target_os = "windows"))]
                let stream = {
                    let connect_timeout = self.connect_timeout;
                    let stream = match &dial_target {
                        TargetAddr::Ip(_) if !addrs.is_empty() => tokio::time::timeout(
                            connect_timeout,
                            honk_transport::util::connect_direct(addrs.as_slice()),
                        )
                        .await
                        .map_err(|_| {
                            io::Error::new(io::ErrorKind::TimedOut, "direct TCP connect timed out")
                        })??,
                        TargetAddr::Ip(addr) => tokio::time::timeout(
                            connect_timeout,
                            honk_transport::util::connect_direct(*addr),
                        )
                        .await
                        .map_err(|_| {
                            io::Error::new(io::ErrorKind::TimedOut, "direct TCP connect timed out")
                        })??,
                        TargetAddr::Domain(domain, p) => tokio::time::timeout(
                            connect_timeout,
                            honk_transport::util::connect_direct((domain.as_str(), *p)),
                        )
                        .await
                        .map_err(|_| {
                            io::Error::new(io::ErrorKind::TimedOut, "direct TCP connect timed out")
                        })??,
                    };
                    let _ = stream.set_nodelay(true);
                    stream
                };
                #[cfg(target_os = "windows")]
                let stream = match &dial_target {
                    TargetAddr::Ip(_) if !addrs.is_empty() => {
                        honk_transport::util::connect_marked_resolved(
                            &addrs,
                            None,
                            Duration::from_secs(10),
                        )
                        .await?
                    }
                    TargetAddr::Ip(addr) => {
                        honk_transport::util::connect_marked_addr(
                            *addr,
                            None,
                            Duration::from_secs(10),
                        )
                        .await?
                    }
                    TargetAddr::Domain(domain, p) => {
                        let addrs: Vec<SocketAddr> = tokio::net::lookup_host((domain.as_str(), *p))
                            .await?
                            .collect();
                        honk_transport::util::connect_marked_resolved(
                            &addrs,
                            None,
                            Duration::from_secs(10),
                        )
                        .await?
                    }
                };
                Ok(self.track_tcp(
                    Box::new(stream),
                    meta,
                    effective_target,
                    "direct".to_owned(),
                    decision.rule_desc,
                    groups,
                    FlowPath {
                        dial: None,
                        reloads,
                    },
                ))
            }
            Route::Proxy { proxy, .. } => {
                bridged::refuse_host(meta, &proxy.target.node, &dial_target)?;
                let mut proxy_name = proxy.target.node.name.clone();
                let mut dial = proxy.target.key();
                let mut groups = groups;
                let host = dial_target.host_string();
                let mut dialed = self.dial_tunnel(&proxy, (&host, port)).await;
                let replaceable = dialed.as_ref().is_err_and(|error| !blames_no_node(error));
                if replaceable
                    && let Some((member, chain, tunnel)) = self
                        .dial_other_member(&proxy, &decision.selection_chain, (&host, port))
                        .await
                {
                    groups = self.group_ids(&chain).await;
                    dial = member.key();
                    proxy_name = member.node.name;
                    dialed = Ok(tunnel);
                }
                let (stream, guard) = dialed.map_err(io::Error::other)?;
                let stream: Box<dyn AsyncReadWrite> = if guard.is_some() {
                    Box::new(GuardedStream {
                        inner: stream,
                        _guard: guard,
                    })
                } else {
                    stream
                };
                Ok(self.track_tcp(
                    stream,
                    meta,
                    effective_target,
                    proxy_name,
                    decision.rule_desc,
                    groups,
                    FlowPath {
                        dial: Some(dial),
                        reloads,
                    },
                ))
            }
        }
    }

    async fn connect_udp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        sniffed: Sniffed,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        let host = target.host_string();
        let port = target.port();
        let reloads = self.reloads();
        let decision = self
            .outbounds
            .outbounds()
            .decide_inbound(
                routing_context(meta, "udp", self.or_dns_name(sniffed, target)),
                (&host, port),
                self.dns_service.as_ref(),
            )
            .await
            .map_err(io::Error::other)?;
        let dial_target = dial_target(&resolved_addrs(&decision, port), target);
        let groups = self.group_ids(&decision.selection_chain).await;

        if let Some(ep) = self
            .endpoints
            .as_ref()
            .and_then(|mgr| mgr.get(&decision.outbound_tag))
        {
            let resolved_addr = match &dial_target {
                TargetAddr::Ip(addr) => *addr,
                TargetAddr::Domain(domain, p) => tokio::net::lookup_host((domain.as_str(), *p))
                    .await?
                    .next()
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::AddrNotAvailable, "UDP DNS lookup empty")
                    })?,
            };
            let transport = ep.dial_udp(resolved_addr).await.map_err(io::Error::other)?;
            return Ok(self.track_udp(
                transport,
                meta,
                target,
                ep.tag().to_owned(),
                decision.rule_desc,
                groups,
                FlowPath {
                    dial: None,
                    reloads,
                },
            ));
        }

        match decision.route {
            Route::Block => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "blocked by routing rule",
            )),
            Route::Direct { .. } => {
                let resolved_addr = match &dial_target {
                    TargetAddr::Ip(addr) => *addr,
                    TargetAddr::Domain(domain, p) => tokio::net::lookup_host((domain.as_str(), *p))
                        .await?
                        .next()
                        .ok_or_else(|| {
                            io::Error::new(io::ErrorKind::AddrNotAvailable, "UDP DNS lookup empty")
                        })?,
                };
                let bind_addr = match resolved_addr.ip() {
                    IpAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
                    IpAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
                };
                let sock = Arc::new(UdpSocket::bind(bind_addr).await?);
                honk_transport::util::mark_direct_udp(&sock)?;
                Ok(self.track_udp(
                    Arc::new(UdpSocketTransport::new(sock, resolved_addr)),
                    meta,
                    target,
                    "direct".to_owned(),
                    decision.rule_desc,
                    groups,
                    FlowPath {
                        dial: None,
                        reloads,
                    },
                ))
            }
            Route::Proxy { proxy, .. } => {
                let resolved_addr = match &dial_target {
                    TargetAddr::Ip(addr) => *addr,
                    TargetAddr::Domain(domain, p) => tokio::net::lookup_host((domain.as_str(), *p))
                        .await?
                        .next()
                        .ok_or_else(|| {
                            io::Error::new(io::ErrorKind::AddrNotAvailable, "UDP DNS lookup empty")
                        })?,
                };
                let dialed = TargetAddr::Ip(resolved_addr);
                bridged::refuse_host(meta, &proxy.target.node, &dialed)?;
                let domain_opt = match &dial_target {
                    TargetAddr::Domain(d, _) => Some(d.as_str()),
                    TargetAddr::Ip(_) => None,
                };
                let proxy_name = proxy.target.node.name.clone();
                let dial = Some(proxy.target.key());
                let transport = proxy
                    .dial_udp(
                        &self.outbounds.proxy_registry,
                        resolved_addr,
                        domain_opt,
                        Duration::from_secs(10),
                    )
                    .await
                    .map_err(io::Error::other)?;
                Ok(self.track_udp(
                    transport,
                    meta,
                    target,
                    proxy_name,
                    decision.rule_desc,
                    groups,
                    FlowPath { dial, reloads },
                ))
            }
        }
    }
}

#[async_trait]
impl InboundRouter for CoreInboundRouter {
    async fn open_tcp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        self.connect_tcp(meta, target, Sniffed::default()).await
    }

    async fn open_udp(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.connect_udp(meta, target, Sniffed::default()).await
    }

    async fn open_tcp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        stream: &mut (dyn AsyncRead + Unpin + Send),
    ) -> io::Result<(Box<dyn AsyncReadWrite>, Vec<u8>)> {
        let (sniffed, buffered) = match target {
            TargetAddr::Ip(dst) => {
                let plan = self.sniff_plan(meta, "tcp", *dst).await;
                self.sniffer.tcp(plan, meta, *dst, stream).await
            }
            TargetAddr::Domain(..) => Default::default(),
        };
        Ok((self.connect_tcp(meta, target, sniffed).await?, buffered))
    }

    async fn open_udp_with_sniff(
        &self,
        meta: &InboundMeta,
        target: &TargetAddr,
        held: &mut Vec<Vec<u8>>,
        more: Option<&mut tokio::sync::mpsc::Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        let sniffed = match target {
            TargetAddr::Ip(dst) => {
                let plan = self.sniff_plan(meta, "udp", *dst).await;
                self.sniffer
                    .udp(plan, meta.src_addr, *dst, held, more)
                    .await
            }
            TargetAddr::Domain(..) => Sniffed::default(),
        };
        self.connect_udp(meta, target, sniffed).await
    }

    fn bridges(&self) -> Option<Arc<[BridgeVia]>> {
        self.bridges_now().vias.clone()
    }

    async fn bridge_flow(
        &self,
        meta: &InboundMeta,
        network: &'static str,
        dst: SocketAddr,
        first: &[u8],
    ) -> Option<BridgeGrant> {
        self.grant_bridge(meta, network, dst, first).await
    }

    fn supports_dns(&self) -> bool {
        self.dns_service.is_some()
    }

    async fn handle_dns(
        &self,
        query: &[u8],
        src_addr: SocketAddr,
        stream: bool,
    ) -> Option<Vec<u8>> {
        let dns = self.dns_service.as_ref()?;
        let answer = dns.answer_client(query, src_addr, stream).await.ok()?;
        dns.reverse.record(&answer);
        Some(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow_sniff::test_packets::{quic_hello, tls_hello};
    use crate::test_support::routed_udp::{PASSWORD, Peer, dns_reply, front, trojan_peer};
    use honk_config::{Config, group::Group, node::Node};
    use honk_group::alive::{AliveDialerSet, IpVersion, ProbeDomain};
    use honk_group::group::GroupManager;
    use honk_outbound::{proxy::ProxyRegistry, runtime::OutboundRuntimeRegistry};
    use tokio::io::AsyncWriteExt;
    use tokio::net::TcpListener;

    /// UDP accepted by a server inbound leaves through every hop of its outbound.
    #[tokio::test]
    async fn inbound_udp_crosses_every_hop_of_its_outbound() {
        for case in ["detour", "chain", "group exit", "TCP-only first member"] {
            let dns = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let target = dns.local_addr().unwrap();
            let server = tokio::spawn(async move {
                let mut query = [0; 512];
                let (len, peer) = dns.recv_from(&mut query).await.unwrap();
                dns.send_to(&dns_reply(&query[..len]), peer).await.unwrap();
            });
            let exit = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let exit_addr = exit.local_addr().unwrap();
            let exit = Peer::start(exit, move |stream, _| async move {
                trojan_peer(stream, &[target], target).await
            });
            let entry = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let entry_addr = entry.local_addr().unwrap();
            let entry = Peer::start(entry, move |stream, _| front(stream, exit_addr, false));

            let front_node =
                Node::from_share_link(&format!("socks5://{entry_addr}#front")).unwrap();
            let mut land =
                Node::from_share_link(&format!("trojan://{PASSWORD}@{exit_addr}#land")).unwrap();
            land.tls_mut().unwrap().enabled = false;
            if matches!(case, "detour" | "TCP-only first member") {
                land.dialer.detour = Some("front".into());
            }
            land.id = land.derive_id();
            let mut nodes = vec![front_node, land];
            if case == "chain" {
                nodes.push(Node::chain_from_nodes("via", &[&nodes[0], &nodes[1]]).unwrap());
            }
            if case == "TCP-only first member" {
                // SOCKS5 frames no UDP over another hop's stream.
                let mut mute =
                    Node::from_share_link(&format!("socks5://{exit_addr}#mute")).unwrap();
                mute.dialer.detour = Some("front".into());
                mute.id = mute.derive_id();
                nodes.push(mute);
            }
            honk_config::node::bind_node_collection(&mut nodes).unwrap();
            let (members, group_exit) = match case {
                "detour" => (vec![nodes[1].id], None),
                "chain" => (vec![nodes[2].id], None),
                "group exit" => (vec![nodes[0].id], Some("land".into())),
                _ => (vec![nodes[2].id, nodes[1].id], None),
            };
            let mut config = Config::default();
            config.push_group(Group {
                name: "proxy".into(),
                policy: honk_config::group::GroupPolicy::Fallback,
                nodes: members,
                exit: group_exit,
                ..Default::default()
            });
            config.extend_nodes(nodes.clone());
            let router = CoreInboundRouter::new(SharedOutbounds {
                router: Arc::new(tokio::sync::RwLock::new(
                    honk_router::Router::new(&[], "proxy").unwrap(),
                )),
                group_manager: Arc::new(parking_lot::RwLock::new(Arc::new(GroupManager::new(
                    &config.groups_vec(),
                    &nodes,
                )))),
                runtime_registry: Arc::new(parking_lot::RwLock::new(Arc::new(
                    OutboundRuntimeRegistry::build(&nodes).unwrap(),
                ))),
                config: Arc::new(tokio::sync::RwLock::new(Arc::new(config))),
                proxy_registry: Arc::new(ProxyRegistry::default_resolver().unwrap()),
            });
            let meta = InboundMeta {
                inbound_name: "in".into(),
                inbound_type: "socks",
                protocol: "socks",
                auth_user: None,
                src_addr: "127.0.0.1:50000".parse().unwrap(),
            };

            let exchange = async {
                let transport = router
                    .open_udp(&meta, &TargetAddr::Ip(target))
                    .await
                    .unwrap_or_else(|error| panic!("{case}: {error}"));
                honk_dns::forwarder::udp_dns_probe(&*transport)
                    .await
                    .unwrap_or_else(|error| panic!("{case}: {error:#}"));
            };
            tokio::time::timeout(Duration::from_secs(5), exchange)
                .await
                .unwrap_or_else(|_| panic!("{case}: no UDP answer"));
            entry.finish(1).await;
            exit.finish(1).await;
            server.await.unwrap();
        }
    }

    fn shared_outbounds(config: Config) -> SharedOutbounds {
        SharedOutbounds {
            router: Arc::new(tokio::sync::RwLock::new(
                honk_router::Router::from_config(&config.routing).unwrap(),
            )),
            group_manager: Arc::new(parking_lot::RwLock::new(Arc::new(GroupManager::new(
                &[],
                &[],
            )))),
            runtime_registry: Arc::new(parking_lot::RwLock::new(Arc::new(
                OutboundRuntimeRegistry::build(&[]).unwrap(),
            ))),
            config: Arc::new(tokio::sync::RwLock::new(Arc::new(config))),
            proxy_registry: Arc::new(ProxyRegistry::default_resolver().unwrap()),
        }
    }

    #[tokio::test]
    async fn another_member_takes_a_connection_the_first_could_not_open() {
        let closed = {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            listener.local_addr().unwrap()
        };
        let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let destination = echo.local_addr().unwrap();
        let live = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let live_addr = live.local_addr().unwrap();
        let _live = Peer::start(live, move |stream, _| front(stream, destination, false));
        let node = |tag: &str, addr: SocketAddr| {
            serde_json::json!({
                "tag": tag, "type": "socks", "server": addr.ip(), "server_port": addr.port()
            })
        };
        let meta = InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "mixed",
            protocol: "mixed",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        for (policy, last, replaced) in [
            ("fallback", "proxy", true),
            ("fallback", "outer", true),
            ("urltest", "proxy", true),
            ("selector", "proxy", false),
        ] {
            let config = Config::from_json_str(
                &serde_json::json!({
                    "outbounds": [
                        node("dead", closed),
                        node("live", live_addr),
                        { "tag": "proxy", "type": policy, "outbounds": ["dead", "live"] },
                        { "tag": "outer", "type": "selector", "outbounds": ["proxy"] }
                    ],
                    "route": { "final": last }
                })
                .to_string(),
            )
            .unwrap();
            let nodes = config.nodes_vec();
            let mut outbounds = shared_outbounds(config.clone());
            let alive = Arc::new(AliveDialerSet::new());
            let id = |tag: &str| nodes.iter().find(|node| node.name == tag).unwrap().id;
            // URLTest prefers the dead one too.
            for (tag, latency) in [("dead", 1), ("live", 500)] {
                let latency = Duration::from_millis(latency);
                alive.restore_latency(id(tag), latency, std::time::SystemTime::now());
            }
            outbounds.group_manager = Arc::new(parking_lot::RwLock::new(Arc::new(
                GroupManager::with_alive_set(
                    &config.groups_vec(),
                    &nodes,
                    Some(Arc::clone(&alive)),
                ),
            )));
            outbounds.runtime_registry = Arc::new(parking_lot::RwLock::new(Arc::new(
                OutboundRuntimeRegistry::build(&nodes).unwrap(),
            )));
            let router = CoreInboundRouter::new(outbounds);
            let demoted =
                |tag: &str| alive.is_failure_demoted(id(tag), ProbeDomain::Tcp, IpVersion::V4);
            // One failure may be chance; the second in a row counts against the member.
            for repeated in [false, true] {
                let opened = router.open_tcp(&meta, &TargetAddr::Ip(destination)).await;
                assert_eq!(opened.is_ok(), replaced, "{policy}, {last}");
                assert_eq!(demoted("dead"), repeated, "{policy}, {last}");
            }
            assert!(!demoted("live"));
        }
    }

    #[tokio::test]
    async fn a_tun_flow_leaves_by_the_bridge_its_rule_names_until_a_reload() {
        let config = |route: &str| {
            let text = format!(
                r#"{{"outbounds":[{{"type":"bridge","tag":"lan","interface":"eth7"}},{{"type":"direct"}}],
                "route":{{"rules":[{{"port":53,"outbound":"direct"}}],"final":"{route}"}}}}"#
            );
            Config::from_json_str(&text).unwrap()
        };
        let router = CoreInboundRouter::new(shared_outbounds(config("lan")));
        let meta = InboundMeta {
            inbound_name: "tun-in".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: "10.0.0.2:50000".parse().unwrap(),
        };
        let [web, dns] = ["192.0.2.1:443", "192.0.2.1:53"].map(|dst| dst.parse().unwrap());
        for network in ["tcp", "udp", "icmp"] {
            let grant = router.bridge_flow(&meta, network, web, b"x").await.unwrap();
            assert_eq!(grant.via.interface.as_deref(), Some("eth7"));
            assert!(
                router
                    .bridge_flow(&meta, network, dns, b"x")
                    .await
                    .is_none()
            );
        }
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let host = TargetAddr::Ip(listener.local_addr().unwrap());
        let refused = |error: io::Error| error.kind() == io::ErrorKind::ConnectionRefused;
        assert!(router.open_tcp(&meta, &host).await.is_err_and(refused));
        assert!(router.open_udp(&meta, &host).await.is_err_and(refused));

        let before = router.bridges().unwrap();
        assert!(Arc::ptr_eq(&before, &router.bridges().unwrap()));
        *router.outbounds.config.write().await = Arc::new(Config::default());
        assert!(router.bridges().is_none());
    }

    #[tokio::test]
    async fn tun_flows_are_routed_by_the_name_they_start_with() {
        let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let meta = InboundMeta {
            inbound_name: "tun-in".into(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        for (name, blocked) in [("www.blocked.example", true), ("www.other.example", false)] {
            let config = Config::from_json_str(
                r#"{"route":{"rules":[{"domain_suffix":["blocked.example"],"outbound":"block"}],"final":"direct"}}"#,
            )
            .unwrap();
            let router = CoreInboundRouter::new(shared_outbounds(config));

            let hello = tls_hello(name, &[]);
            let (mut client, mut server) = tokio::io::duplex(4096);
            client.write_all(&hello).await.unwrap();
            let target = TargetAddr::Ip(tcp.local_addr().unwrap());
            match router
                .open_tcp_with_sniff(&meta, &target, &mut server)
                .await
            {
                Ok((_, buffered)) => assert!(!blocked && buffered == hello, "{name}"),
                Err(error) => assert!(blocked, "{name}: {error}"),
            }

            let [first, second] = quic_hello(name, &[]);
            let (sender, mut more) = tokio::sync::mpsc::channel(1);
            sender.send(second.clone()).await.unwrap();
            let mut held = vec![first.clone()];
            let target = TargetAddr::Ip(udp.local_addr().unwrap());
            let opened = router
                .open_udp_with_sniff(&meta, &target, &mut held, Some(&mut more))
                .await;
            assert_eq!(opened.is_err(), blocked, "{name}");
            assert_eq!(held, [first, second], "{name}");
        }
    }

    #[tokio::test]
    async fn resolve_rules_route_and_dial_what_they_found() {
        let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = tcp.local_addr().unwrap().port();
        let meta = InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "socks",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        let block = |cidr: &str| serde_json::json!({ "ip_cidr": cidr, "outbound": "block" });
        let resolve = serde_json::json!({ "action": "resolve" });
        let other = serde_json::json!({
            "action": "resolve", "server": "other", "route_only": true
        });
        // No system resolver knows the name, so only the rule's answer can be dialed.
        for (rules, name, outcome) in [
            (serde_json::json!([resolve]), "site.invalid", Ok(())),
            (
                serde_json::json!([block("127.0.0.0/8"), resolve]),
                "site.invalid",
                Ok(()),
            ),
            (
                serde_json::json!([resolve, block("127.0.0.0/8")]),
                "site.invalid",
                Err("blocked"),
            ),
            (
                serde_json::json!([other, block("192.0.2.0/24")]),
                "site.invalid",
                Err("blocked"),
            ),
            (
                serde_json::json!([resolve]),
                "unknown.invalid",
                Err("unknown.invalid"),
            ),
        ] {
            let config = Config::from_json_str(
                &serde_json::json!({
                    "dns": {
                        "servers": [
                            { "tag": "main", "type": "hosts",
                              "predefined": { "site.invalid": "127.0.0.1" } },
                            { "tag": "other", "type": "hosts",
                              "predefined": { "site.invalid": "192.0.2.7" } }
                        ],
                        "final": "main"
                    },
                    "route": { "rules": rules, "final": "direct" }
                })
                .to_string(),
            )
            .unwrap();
            let dns = honk_dns::DnsResolver::new(&config.dns).unwrap();
            let router = CoreInboundRouter::new(shared_outbounds(config))
                .with_dns_service(honk_dns::DnsService::with_forwarder(dns.forwarder()));
            let target = TargetAddr::Domain(name.into(), port);
            for opened in [
                router.open_tcp(&meta, &target).await.map(drop),
                router.open_udp(&meta, &target).await.map(drop),
            ] {
                match (opened, outcome) {
                    (Ok(()), Ok(())) => {}
                    (Err(error), Err(expected)) => {
                        assert!(error.to_string().contains(expected), "{rules}: {error}");
                    }
                    (opened, _) => panic!("{rules}: {opened:?}"),
                }
            }
        }
    }

    #[tokio::test]
    async fn an_address_is_routed_by_the_name_dns_answered_it_for() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let config = Config::from_json_str(
            r#"{
                "dns": { "servers": [{ "tag": "h", "type": "hosts",
                    "predefined": { "site.invalid": "127.0.0.1" } }] },
                "route": { "rules": [{ "domain": "site.invalid", "outbound": "block" }],
                    "final": "direct" }
            }"#,
        )
        .unwrap();
        let dns = honk_dns::DnsResolver::new(&config.dns).unwrap();
        let service = honk_dns::DnsService::with_forwarder(dns.forwarder());
        service.reverse.set_enabled(true);
        let router = CoreInboundRouter::new(shared_outbounds(config)).with_dns_service(service);
        let meta = InboundMeta {
            inbound_name: "in".into(),
            inbound_type: "socks",
            protocol: "socks",
            auth_user: None,
            src_addr: "127.0.0.1:50000".parse().unwrap(),
        };
        let target = TargetAddr::Ip(listener.local_addr().unwrap());
        assert!(router.open_tcp(&meta, &target).await.is_ok());
        assert!(router.open_udp(&meta, &target).await.is_ok());
        let query = honk_dns::forwarder::build_dns_query("site.invalid", 1);
        router
            .handle_dns(&query, meta.src_addr, false)
            .await
            .unwrap();
        assert!(router.open_tcp(&meta, &target).await.is_err());
        assert!(router.open_udp(&meta, &target).await.is_err());
    }

    /// A name that resolves nowhere must not slip past the IP rules to `direct`.
    #[tokio::test]
    async fn an_unresolved_domain_goes_direct_only_when_no_ip_rule_was_skipped() {
        // RFC 6761 reserves `.invalid`: no resolver has an address for it.
        let host = "name.invalid";
        let ip_rule = serde_json::json!({ "ip_cidr": ["10.0.0.0/8"], "outbound": "block" });
        let port_rule = serde_json::json!({ "port": [443], "outbound": "direct" });
        for (rules, direct) in [
            (serde_json::json!([]), true),
            (serde_json::json!([ip_rule]), false),
            (serde_json::json!([ip_rule, port_rule]), false),
            (serde_json::json!([port_rule, ip_rule]), true),
        ] {
            let config = Config::from_json_str(
                &serde_json::json!({ "route": { "rules": rules, "final": "direct" } }).to_string(),
            )
            .unwrap();
            let outbounds = shared_outbounds(config);
            let decision = outbounds
                .outbounds()
                .decide_inbound(
                    honk_provider::download_route::InboundRoutingContext {
                        inbound: "in",
                        inbound_type: "socks",
                        auth_user: None,
                        src_addr: "127.0.0.1:50000".parse().unwrap(),
                        protocol: "tcp",
                        sniffed: Sniffed::default(),
                    },
                    (host, 443),
                    None,
                )
                .await;
            match decision {
                Ok(decision) => {
                    assert!(direct, "{rules}");
                    assert!(matches!(decision.route, Route::Direct { .. }), "{rules}");
                }
                Err(error) => {
                    assert!(!direct, "{rules}: {error:#}");
                    assert!(error.to_string().contains("did not resolve"), "{error:#}");
                }
            }
        }
    }

    crate::proxy_sniff_tests::proxy_sniff_tests!(|config: Config| {
        Arc::new(CoreInboundRouter::new(shared_outbounds(config))) as Arc<dyn InboundRouter>
    });
}
