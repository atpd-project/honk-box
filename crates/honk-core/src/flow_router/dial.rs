//! TCP/UDP dialing, member failover, connection tracking hooks, and health reporting.

use super::{FlowRouter, decide::*, source::*};
use crate::{bridged, connection_tracker::FlowPath};
use honk_group::{alive::IpVersion, group::OwnedTarget};
use honk_inbound::{InboundMeta, TargetAddr};
use honk_outbound::proxy::*;
use std::{io, net::IpAddr, net::SocketAddr, sync::Arc, time::Duration};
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

struct TcpAddrs<'a> {
    addrs: Vec<SocketAddr>,
    dom: Option<&'a str>,
    ips: Option<Vec<IpAddr>>,
}

enum TcpDialOutcome {
    Connected(Box<dyn AsyncReadWrite>, Box<OwnedTarget>, Vec<String>),
    Stale(Box<FlowDecision>, Vec<SocketAddr>),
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
    ) -> io::Result<TcpDialOutcome> {
        let (s, dt) = (&dec.snapshot, &dec.dial_target);
        let p = resolve_tcp_addrs(s, &n, dt, res, req.0).await?;
        if let Some(ips) = &p.ips
            && let Some((next, next_res)) = self
                .upgrade_stale(s, &dec.resolved, req, ips, false)
                .await?
        {
            return Ok(TcpDialOutcome::Stale(next, next_res));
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
                        return Ok(Some(TcpDialOutcome::Stale(next, next_res)));
                    }
                    refuse_host_addrs(req.0, &cand.node, dt, &p.addrs)?;
                    let cand_fam = addr_family(&p.addrs, fam);
                    if let Ok(st) = self
                        .dial_tcp_once(s, &cand, (p.addrs, p.dom), cand_fam)
                        .await
                    {
                        return Ok(Some(TcpDialOutcome::Connected(
                            st.stream,
                            Box::new(cand),
                            path,
                        )));
                    }
                }
                Ok::<Option<TcpDialOutcome>, io::Error>(None)
            })
            .await
            .unwrap_or(Ok(None))?;
            if let Some(outcome) = hit {
                return Ok(outcome);
            }
        }
        Ok(TcpDialOutcome::Connected(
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
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        let (mut dec, mut res) = self.prepare_dial(dec, req, false).await?;
        let mut stale_upgrades = 0u8;
        let (dec, st, proxy, dial): (FlowDecision, Box<dyn AsyncReadWrite>, String, _) = loop {
            match std::mem::replace(&mut dec.outbound, ResolvedOutbound::Block) {
                ResolvedOutbound::Block => return Err(blocked()),
                ResolvedOutbound::Direct => {
                    let st = connect_direct_any(&res, dec.snapshot.connect_timeout).await?;
                    let _ = st.set_nodelay(true);
                    break (dec, Box::new(st), "direct".into(), None);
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
                    break (dec, st, ep.tag().into(), None);
                }
                ResolvedOutbound::Node(n) => {
                    let ch = std::mem::take(&mut dec.selection_chain);
                    match self.dial_tcp_node(&dec, n, ch, &res, req).await? {
                        TcpDialOutcome::Connected(st, n, ch) => {
                            dec.selection_chain = ch;
                            let k = n.key();
                            break (dec, st, n.node.name, Some(k));
                        }
                        TcpDialOutcome::Stale(next, next_res) => {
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
            proxy,
            dec.rule_desc,
            pn,
            self.group_ids(&dec.snapshot, &dec.selection_chain),
            FlowPath {
                dial,
                reloads: dec.reloads,
            },
        ))
    }

    pub(super) async fn dial_udp(
        &self,
        dec: FlowDecision,
        req: RouteReq<'_>,
        pn: Option<String>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        let (dec, res) = self.prepare_dial(dec, req, true).await?;
        let (s, rel, ch) = (dec.snapshot, dec.reloads, dec.selection_chain);
        let (tp, proxy, dial): (Arc<dyn PacketTransport>, String, _) = match dec.outbound {
            ResolvedOutbound::Block => return Err(blocked()),
            ResolvedOutbound::Direct => {
                let a = *res.first().ok_or_else(empty_dns)?;
                let sock = UdpSocket::bind(honk_transport::util::udp_bind_addr(a)?).await?;
                honk_transport::util::mark_direct_udp(&sock)?;
                sock.connect(a).await?;
                (
                    Arc::new(UdpSocketTransport::new(Arc::new(sock), a)),
                    "direct".into(),
                    None,
                )
            }
            ResolvedOutbound::Endpoint(ep) => {
                let a = *res.first().ok_or_else(empty_dns)?;
                (
                    ep.dial_udp(a).await.map_err(io::Error::other)?,
                    ep.tag().into(),
                    None,
                )
            }
            ResolvedOutbound::Node(n) => {
                let (a, dom) = match (res.first().copied(), &dec.dial_target) {
                    (Some(a), _) => (a, None),
                    (None, TargetAddr::Ip(a)) => (*a, None),
                    (None, TargetAddr::Domain(h, p)) => {
                        (([0, 0, 0, 0], *p).into(), Some(h.as_str()))
                    }
                };
                let chk = if a.ip().is_unspecified() {
                    dec.dial_target.clone()
                } else {
                    TargetAddr::Ip(a)
                };
                bridged::refuse_host(req.0, &n.node, &chk)?;
                let (rt, to, fam) = (
                    Arc::clone(&s.runtimes),
                    s.connect_timeout,
                    ip_version(a.ip()),
                );
                let reg = &self.proxy_registry;
                let r = match n.dial_ref() {
                    DialRef::Node(id) => reg.dial_udp_transport_runtime(rt, id, a, dom, to).await,
                    DialRef::Route(r) => reg.dial_udp_route(rt, r, a, dom, to).await,
                };
                let t = r.map_err(|e| {
                    if node_fault(&s, &e) {
                        s.groups.report_udp_dial_failure(&n, &e, fam);
                    }
                    dial_io_err(e)
                })?;
                let k = n.key();
                (t, n.node.name, Some(k))
            }
        };
        let Some(tr) = self.enabled_tracker() else {
            return Ok(tp);
        };
        Ok(tr.track_packets(
            tp,
            req.0.src_addr,
            req.1,
            proxy,
            dec.rule_desc,
            pn,
            self.group_ids(&s, &ch),
            FlowPath { dial, reloads: rel },
        ))
    }
}
