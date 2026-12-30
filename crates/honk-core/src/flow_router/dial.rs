//! TCP/UDP dialing, member failover, connection tracking hooks, and health reporting.

use super::{FlowRouter, decide::*, source::*};
use crate::{bridged, connection_tracker::FlowPath};
use honk_group::{alive::IpVersion, group::OwnedTarget};
use honk_inbound::{InboundMeta, TargetAddr};
use honk_outbound::proxy::*;
use std::{borrow::Cow, io, net::IpAddr, net::SocketAddr, sync::Arc, time::Duration};
use tokio::net::{TcpStream, UdpSocket};

fn node_fault(s: &FlowSnapshot, e: &anyhow::Error) -> bool {
    let scope = dial_failure_scope(e.as_ref());
    !s.runtimes.is_shutdown()
        && !matches!(
            scope,
            DialFailureScope::Target | DialFailureScope::LocalRejection
        )
}

fn dial_io_err(e: anyhow::Error) -> io::Error {
    let k = e
        .chain()
        .find_map(|c| c.downcast_ref::<io::Error>())
        .map_or(io::ErrorKind::Other, io::Error::kind);
    io::Error::new(k, e)
}

#[cfg(not(target_os = "windows"))]
async fn connect_direct_any(addrs: &[SocketAddr], to: Duration) -> io::Result<TcpStream> {
    if let [a] = addrs {
        return tokio::time::timeout(to, honk_transport::util::connect_direct(*a))
            .await
            .map_err(|_| {
                io::Error::new(io::ErrorKind::TimedOut, "direct TCP connect timed out")
            })?;
    }
    let dl = tokio::time::Instant::now() + to;
    let mut last = empty_dns();
    for (i, &a) in addrs.iter().enumerate() {
        let share = dl.saturating_duration_since(tokio::time::Instant::now())
            / u32::try_from(addrs.len() - i).unwrap_or(u32::MAX);
        match tokio::time::timeout(share, honk_transport::util::connect_direct(a)).await {
            Ok(Ok(s)) => return Ok(s),
            Ok(Err(e)) => last = e,
            Err(_) => {
                last = io::Error::new(io::ErrorKind::TimedOut, "direct TCP connect timed out")
            }
        }
    }
    Err(last)
}

#[cfg(target_os = "windows")]
async fn connect_direct_any(addrs: &[SocketAddr], to: Duration) -> io::Result<TcpStream> {
    honk_transport::util::connect_marked_resolved(addrs, None, to).await
}

/// Bind an unconnected, marked direct UDP socket for the first reachable address in `addrs`.
///
/// Reachability is probed with `connect()` on a throwaway socket (no datagram is emitted),
/// while the returned socket remains unconnected so multi-target sends via
/// `MultiTargetTransport::send_to` reach their requested destination rather than being
/// pinned to the initial address.
pub(super) async fn connect_direct_udp(
    addrs: &[SocketAddr],
) -> io::Result<Arc<UdpSocketTransport>> {
    connect_direct_udp_with(addrs, probe_direct_udp).await
}

async fn probe_direct_udp(a: SocketAddr) -> io::Result<SocketAddr> {
    let bind_addr = honk_transport::util::udp_bind_addr(a)?;
    let probe = UdpSocket::bind(bind_addr).await?;
    honk_transport::util::mark_direct_udp(&probe)?;
    probe.connect(a).await?;
    Ok(bind_addr)
}

pub(super) async fn connect_direct_udp_with<F, Fut>(
    addrs: &[SocketAddr],
    mut probe: F,
) -> io::Result<Arc<UdpSocketTransport>>
where
    F: FnMut(SocketAddr) -> Fut,
    Fut: std::future::Future<Output = io::Result<SocketAddr>>,
{
    let mut last = empty_dns();
    for &a in addrs {
        let bind_addr = match probe(a).await {
            Ok(addr) => addr,
            Err(err) => {
                last = err;
                continue;
            }
        };
        let sock = UdpSocket::bind(bind_addr).await?;
        honk_transport::util::mark_direct_udp(&sock)?;
        return Ok(Arc::new(UdpSocketTransport::new(Arc::new(sock), a)));
    }
    Err(last)
}

enum DialOutcome<T> {
    Connected(T, Box<OwnedTarget>, Vec<String>),
    Stale(Box<FlowDecision>, DialAddrs),
}

struct TcpAddrs<'a> {
    addrs: Vec<SocketAddr>,
    dom: Option<&'a str>,
    ips: Option<Vec<IpAddr>>,
}

fn addr_family(addrs: &[SocketAddr], fallback: IpVersion) -> IpVersion {
    addrs
        .first()
        .filter(|a| !a.ip().is_unspecified())
        .map_or(fallback, |a| ip_version(a.ip()))
}

fn refuse_host_addrs(
    m: &InboundMeta,
    node: &honk_config::node::Node,
    dt: &TargetAddr,
    addrs: &[SocketAddr],
) -> io::Result<()> {
    // Refuse host addresses before health reporting or failover can touch them.
    for &addr in addrs {
        let chk = if addr.ip().is_unspecified() {
            dt.clone()
        } else {
            TargetAddr::Ip(addr)
        };
        bridged::refuse_host(m, node, &chk)?;
    }
    Ok(())
}

async fn resolve_tcp_addrs<'a>(
    s: &FlowSnapshot,
    t: &OwnedTarget,
    dt: &'a TargetAddr,
    res: &[SocketAddr],
    m: &InboundMeta,
) -> io::Result<TcpAddrs<'a>> {
    use TargetAddr as T;
    let pre = needs_pre_resolve(terminal_node(t, s), false);
    let (mut addrs, dom, ips) = match (res.is_empty(), dt) {
        (true, T::Ip(a)) => (vec![*a], None, None),
        (true, T::Domain(h, p)) if pre => {
            let ips = s.dns.resolve_for_source(h, m.src_addr).await?;
            let addrs = ips.iter().map(|&i| (i, *p).into()).collect();
            (addrs, None, Some(ips))
        }
        (true, T::Domain(h, p)) => (vec![([0, 0, 0, 0], *p).into()], Some(h.as_str()), None),
        (false, T::Domain(h, _)) if !pre => (res.to_vec(), Some(h.as_str()), None),
        (false, _) => (res.to_vec(), None, None),
    };
    if !t.node.protocol().dials_target() {
        addrs.truncate(1);
    }
    Ok(TcpAddrs { addrs, dom, ips })
}

impl FlowRouter {
    async fn dial_tcp_once(
        &self,
        s: &FlowSnapshot,
        t: &OwnedTarget,
        (addrs, dom): (Vec<SocketAddr>, Option<&str>),
        fam: IpVersion,
    ) -> anyhow::Result<ProxyStream> {
        let mut last = Err(anyhow::anyhow!("no address to dial"));
        let res = tokio::time::timeout(s.connect_timeout * 2, async {
            for a in addrs {
                let rt = Arc::clone(&s.runtimes);
                match self
                    .proxy_registry
                    .dial_ref(rt, t.dial_ref(), a, dom, s.connect_timeout)
                    .await
                {
                    Ok(st) => return Ok(st),
                    Err(e) => last = Err(e),
                }
            }
            last
        })
        .await
        .unwrap_or_else(|_| {
            Err(io::Error::new(io::ErrorKind::TimedOut, "proxy dial timed out").into())
        });
        let report = match &res {
            Ok(_) => !s.runtimes.is_shutdown(),
            Err(e) => node_fault(s, e),
        };
        if report {
            s.groups.report_tcp_dial(t, res.as_ref().map(|_| ()), fam);
        }
        res
    }

    async fn dial_tcp_node(
        &self,
        dec: &FlowDecision,
        n: Box<OwnedTarget>,
        c: Vec<String>,
        res: &[SocketAddr],
        req: RouteReq<'_>,
    ) -> io::Result<DialOutcome<Box<dyn AsyncReadWrite>>> {
        let (s, dt) = (dec.snapshot.as_ref(), &dec.dial_target);
        let p = resolve_tcp_addrs(s, &n, dt, res, req.0).await?;
        if let Some(ips) = &p.ips
            && let Some((next, next_res)) = self
                .upgrade_stale(s, &dec.resolved, req, ips, false)
                .await?
        {
            return Ok(DialOutcome::Stale(next, next_res));
        }
        refuse_host_addrs(req.0, &n.node, dt, &p.addrs)?;
        let fam = addr_family(&p.addrs, IpVersion::V4);
        let out = self.dial_tcp_once(s, &n, (p.addrs, p.dom), fam).await;
        if out.as_ref().is_err_and(|e| node_fault(s, e)) {
            let hit = tokio::time::timeout(s.connect_timeout * 3, async {
                for (cand, path) in s.groups.other_members(&n, &c, fam) {
                    let Ok(p) = resolve_tcp_addrs(s, &cand, dt, res, req.0).await else {
                        continue;
                    };
                    if let Some(ips) = &p.ips
                        && let Some((next, next_res)) = self
                            .upgrade_stale(s, &dec.resolved, req, ips, false)
                            .await?
                    {
                        return Ok(Some(DialOutcome::Stale(next, next_res)));
                    }
                    refuse_host_addrs(req.0, &cand.node, dt, &p.addrs)?;
                    let cand_fam = addr_family(&p.addrs, fam);
                    if let Ok(st) = self
                        .dial_tcp_once(s, &cand, (p.addrs, p.dom), cand_fam)
                        .await
                    {
                        return Ok(Some(DialOutcome::Connected(
                            st.stream,
                            Box::new(cand),
                            path,
                        )));
                    }
                }
                Ok::<Option<DialOutcome<Box<dyn AsyncReadWrite>>>, io::Error>(None)
            })
            .await
            .unwrap_or(Ok(None))?;
            if let Some(outcome) = hit {
                return Ok(outcome);
            }
        }
        Ok(DialOutcome::Connected(
            out.map_err(dial_io_err)?.stream,
            n,
            c,
        ))
    }

    pub(super) async fn dial_tcp(
        &self,
        dec: FlowDecision,
        req: RouteReq<'_>,
        pn: Option<String>,
        record: &super::observe::FlowRecord,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        let (mut dec, mut res) = self.prepare_dial(dec, req, false).await?;
        let mut stale_upgrades = 0u8;
        let (dec, st, proxy, dial): (FlowDecision, Box<dyn AsyncReadWrite>, Cow<'static, str>, _) = loop {
            match std::mem::replace(&mut dec.outbound, ResolvedOutbound::Block) {
                ResolvedOutbound::Block => return Err(blocked()),
                ResolvedOutbound::Direct => {
                    let st = connect_direct_any(&res, dec.snapshot.connect_timeout).await?;
                    let _ = st.set_nodelay(true);
                    break (dec, Box::new(st), Cow::Borrowed("direct"), None);
                }
                ResolvedOutbound::Endpoint(ep) => {
                    let st = ep
                        .dial_tcp(
                            *res.first().ok_or_else(empty_dns)?,
                            dec.snapshot.connect_timeout,
                        )
                        .await
                        .map_err(io::Error::other)?
                        .stream;
                    break (dec, st, Cow::Owned(ep.tag().into()), None);
                }
                ResolvedOutbound::Node(n) => {
                    let ch = std::mem::take(&mut dec.selection_chain);
                    match self.dial_tcp_node(&dec, n, ch, &res, req).await? {
                        DialOutcome::Connected(st, n, ch) => {
                            dec.selection_chain = ch;
                            let k = n.key();
                            break (dec, st, Cow::Owned(n.node.name), Some(k));
                        }
                        DialOutcome::Stale(next, next_res) => {
                            if stale_upgrades >= 2 {
                                return Err(changed_err(&dec.dial_target.host_string()));
                            }
                            stale_upgrades += 1;
                            (dec, res) = (*next, next_res);
                        }
                    }
                }
            }
        };
        record.record_decision(&dec, &proxy);
        let Some(tr) = self.enabled_tracker() else {
            return Ok(st);
        };
        let (dst, dom) = match req.1 {
            TargetAddr::Ip(a) => (a.to_string(), None),
            TargetAddr::Domain(h, p) => (format!("{h}:{p}"), Some(h.clone())),
        };
        Ok(tr.track_stream(
            st,
            req.0.src_addr,
            dst,
            dom,
            proxy.into_owned(),
            dec.rule_desc
                .map_or_else(|| "Fallback".into(), Cow::into_owned),
            pn,
            self.group_ids(&dec.snapshot, &dec.selection_chain),
            FlowPath {
                dial,
                reloads: dec.reloads,
            },
        ))
    }

    async fn dial_udp_once(
        &self,
        s: &FlowSnapshot,
        t: &OwnedTarget,
        (a, dom): (SocketAddr, Option<&str>),
        fam: IpVersion,
    ) -> anyhow::Result<Arc<dyn PacketTransport>> {
        let (rt, to) = (Arc::clone(&s.runtimes), s.connect_timeout);
        let reg = &self.proxy_registry;
        let res = match t.dial_ref() {
            DialRef::Node(id) => reg.dial_udp_transport_runtime(rt, id, a, dom, to).await,
            DialRef::Route(r) => reg.dial_udp_route(rt, r, a, dom, to).await,
        };
        if let Err(e) = &res
            && node_fault(s, e)
        {
            s.groups.report_udp_dial_failure(t, e, fam);
        }
        res
    }

    async fn resolve_udp_target<'a>(
        &self,
        s: &FlowSnapshot,
        t: &OwnedTarget,
        dt: &'a TargetAddr,
        res: &[SocketAddr],
        m: &InboundMeta,
    ) -> io::Result<(SocketAddr, Option<&'a str>, Option<Vec<IpAddr>>)> {
        let pre = needs_pre_resolve(terminal_node(t, s), true);
        match (res.first().copied(), dt) {
            (Some(a), TargetAddr::Domain(h, _)) if !pre => Ok((a, Some(h.as_str()), None)),
            (Some(a), _) => Ok((a, None, None)),
            (None, TargetAddr::Ip(a)) => Ok((*a, None, None)),
            (None, TargetAddr::Domain(h, p)) if pre => {
                let ips = s.dns.resolve_for_source(h, m.src_addr).await?;
                let a = SocketAddr::new(*ips.first().ok_or_else(empty_dns)?, *p);
                Ok((a, None, Some(ips)))
            }
            (None, TargetAddr::Domain(h, p)) => {
                Ok((([0, 0, 0, 0], *p).into(), Some(h.as_str()), None))
            }
        }
    }

    /// Establish a UDP session on `n`, failing over across `other_members` strictly on
    /// pre-establishment node faults (before any client datagram is delivered).
    async fn dial_udp_node(
        &self,
        dec: &FlowDecision,
        n: Box<OwnedTarget>,
        c: Vec<String>,
        res: &[SocketAddr],
        req: RouteReq<'_>,
    ) -> io::Result<DialOutcome<Arc<dyn PacketTransport>>> {
        let (s, dt) = (dec.snapshot.as_ref(), &dec.dial_target);
        let (a, dom, ips) = self.resolve_udp_target(s, &n, dt, res, req.0).await?;
        if let Some(ips) = &ips
            && let Some((next, next_res)) =
                self.upgrade_stale(s, &dec.resolved, req, ips, true).await?
        {
            return Ok(DialOutcome::Stale(next, next_res));
        }
        refuse_host_addrs(req.0, &n.node, dt, &[a])?;
        let fam = addr_family(&[a], IpVersion::V4);
        let out = self.dial_udp_once(s, &n, (a, dom), fam).await;
        if out.as_ref().is_err_and(|e| node_fault(s, e)) {
            let hit = tokio::time::timeout(s.connect_timeout * 3, async {
                for (cand, path) in s.groups.other_members(&n, &c, fam) {
                    let Ok((ca, cdom, cips)) =
                        self.resolve_udp_target(s, &cand, dt, res, req.0).await
                    else {
                        continue;
                    };
                    if let Some(ips) = &cips
                        && let Some((next, next_res)) =
                            self.upgrade_stale(s, &dec.resolved, req, ips, true).await?
                    {
                        return Ok(Some(DialOutcome::Stale(next, next_res)));
                    }
                    refuse_host_addrs(req.0, &cand.node, dt, &[ca])?;
                    let cfam = addr_family(&[ca], fam);
                    if let Ok(tp) = self.dial_udp_once(s, &cand, (ca, cdom), cfam).await {
                        return Ok(Some(DialOutcome::Connected(tp, Box::new(cand), path)));
                    }
                }
                Ok::<Option<DialOutcome<Arc<dyn PacketTransport>>>, io::Error>(None)
            })
            .await
            .unwrap_or(Ok(None))?;
            if let Some(outcome) = hit {
                return Ok(outcome);
            }
        }
        Ok(DialOutcome::Connected(out.map_err(dial_io_err)?, n, c))
    }

    pub(super) async fn dial_udp(
        &self,
        dec: FlowDecision,
        req: RouteReq<'_>,
        pn: Option<String>,
        record: &super::observe::FlowRecord,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        let (mut dec, mut res) = self.prepare_dial(dec, req, true).await?;
        let mut stale_upgrades = 0u8;
        let (dec, tp, proxy, dial): (FlowDecision, Arc<dyn PacketTransport>, Cow<'static, str>, _) = loop {
            match std::mem::replace(&mut dec.outbound, ResolvedOutbound::Block) {
                ResolvedOutbound::Block => return Err(blocked()),
                ResolvedOutbound::Direct => {
                    let tp = connect_direct_udp(&res).await?;
                    break (dec, tp, Cow::Borrowed("direct"), None);
                }
                ResolvedOutbound::Endpoint(ep) => {
                    let a = *res.first().ok_or_else(empty_dns)?;
                    let tp = ep.dial_udp(a).await.map_err(io::Error::other)?;
                    break (dec, tp, Cow::Owned(ep.tag().into()), None);
                }
                ResolvedOutbound::Node(n) => {
                    let ch = std::mem::take(&mut dec.selection_chain);
                    match self.dial_udp_node(&dec, n, ch, &res, req).await? {
                        DialOutcome::Connected(tp, n, ch) => {
                            dec.selection_chain = ch;
                            let k = n.key();
                            break (dec, tp, Cow::Owned(n.node.name), Some(k));
                        }
                        DialOutcome::Stale(next, next_res) => {
                            if stale_upgrades >= 2 {
                                return Err(changed_err(&dec.dial_target.host_string()));
                            }
                            stale_upgrades += 1;
                            (dec, res) = (*next, next_res);
                        }
                    }
                }
            }
        };
        record.record_decision(&dec, &proxy);
        let Some(tr) = self.enabled_tracker() else {
            return Ok(tp);
        };
        Ok(tr.track_packets(
            tp,
            req.0.src_addr,
            req.1,
            proxy.into_owned(),
            dec.rule_desc
                .map_or_else(|| "Fallback".into(), Cow::into_owned),
            pn,
            self.group_ids(&dec.snapshot, &dec.selection_chain),
            FlowPath {
                dial,
                reloads: dec.reloads,
            },
        ))
    }
}
