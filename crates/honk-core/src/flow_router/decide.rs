//! Routing evaluation, explicit `resolve` rules, and DNS-safe generation refreshes.

use super::{FlowRouter, source::*};
use honk_inbound::{InboundMeta, TargetAddr};
use honk_router::{CompiledPredicate, ConnectionInfo, ResolvedName, Router, Sniffed, dial_addrs};
use std::{borrow::Cow, io, net::IpAddr, net::SocketAddr, ops::Deref, sync::Arc};

/// Stack-inline address list avoiding per-connection `Vec` allocations on the
/// single-IP direct fast path while remaining slice-compatible.
#[derive(Debug)]
pub(crate) enum DialAddrs {
    Empty,
    One(SocketAddr),
    Many(Vec<SocketAddr>),
}

impl DialAddrs {
    fn from_ips(ips: &[IpAddr], port: u16) -> Self {
        match ips {
            [] => Self::Empty,
            [ip] => Self::One(SocketAddr::new(*ip, port)),
            many => Self::Many(map_ips(many, port)),
        }
    }
}

impl Deref for DialAddrs {
    type Target = [SocketAddr];

    fn deref(&self) -> &[SocketAddr] {
        match self {
            Self::Empty => &[],
            Self::One(addr) => std::slice::from_ref(addr),
            Self::Many(addrs) => addrs.as_slice(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct RouteReq<'a>(
    pub(crate) &'a InboundMeta,
    pub(crate) &'a TargetAddr,
    pub(crate) &'static str,
    pub(crate) Option<&'a str>,
    pub(crate) &'a Sniffed,
);

pub(crate) struct FlowDecision {
    pub(crate) snapshot: Arc<FlowSnapshot>,
    pub(crate) reloads: u64,
    pub(crate) outbound: ResolvedOutbound,
    pub(crate) rule_desc: Option<Cow<'static, str>>,
    pub(crate) selection_chain: Vec<String>,
    pub(crate) resolved: Vec<ResolvedName>,
    pub(crate) pre_resolved: Option<Vec<IpAddr>>,
    pub(crate) dial_target: TargetAddr,
}

pub(crate) fn rule_desc_cow(m: Option<&honk_router::RouteMatch<'_>>) -> Cow<'static, str> {
    m.map_or(Cow::Borrowed("Fallback"), |r| {
        Cow::Owned(format!("{}:{}", r.rule_type, r.rule_payload))
    })
}

pub(crate) fn rule_desc(m: Option<&honk_router::RouteMatch<'_>>) -> String {
    rule_desc_cow(m).into_owned()
}

pub(crate) fn build_info(
    RouteReq(m, t, proto, pn, sn): RouteReq<'_>,
    dom: Option<&str>,
    ip: Option<IpAddr>,
    mode: u8,
    res: &[ResolvedName],
) -> ConnectionInfo {
    let dst_ip = if res.is_empty() {
        ip.unwrap_or([0, 0, 0, 0].into())
    } else {
        [0, 0, 0, 0].into()
    };
    ConnectionInfo {
        domain: dom.map(str::to_owned).or_else(|| sn.domain.clone()),
        dst_ip,
        dst_port: t.port(),
        src_ip: m.src_addr.ip(),
        src_port: m.src_addr.port(),
        protocol: proto,
        sniffed_protocol: sn.protocol,
        sniffed_by_rule: sn.by_rule,
        dns_name: sn.dns_name.clone(),
        domain_is_ech: sn.is_ech,
        process_name: pn.map(|n| n.trim().to_owned()),
        clash_mode: mode,
        inbound: Some(m.inbound_name.clone()),
        inbound_type: Some(m.inbound_type.to_owned()),
        auth_user: m.auth_user.clone(),
        resolved: res.to_vec(),
        ..Default::default()
    }
}

fn uses_ip(p: &CompiledPredicate) -> bool {
    use CompiledPredicate as P;
    match p {
        P::DestinationIp(_) | P::IpVersion(_) | P::RuleSet { .. } => true,
        P::Logical { children, .. } => children
            .iter()
            .flat_map(|c| &c.conditions)
            .any(|c| uses_ip(&c.predicate)),
        _ => false,
    }
}

fn needs_ip(r: &Router, hit: Option<u32>) -> bool {
    let rs = r.compiled_routes();
    let end = hit
        .and_then(|id| rs.iter().position(|x| x.id == id))
        .map_or(rs.len(), |i| i + 1);
    rs[..end]
        .iter()
        .flat_map(|x| &x.conditions)
        .any(|c| uses_ip(&c.predicate))
}

fn out_needs_ip(out: &ResolvedOutbound, s: &FlowSnapshot, udp: bool) -> io::Result<bool> {
    use ResolvedOutbound as O;
    match out {
        O::Block => Err(blocked()),
        O::Direct | O::Endpoint(_) => Ok(true),
        O::Node(n) => Ok(needs_pre_resolve(terminal_node(n, s), udp)),
    }
}

fn map_ips(ips: &[IpAddr], port: u16) -> Vec<SocketAddr> {
    ips.iter().map(|&ip| SocketAddr::new(ip, port)).collect()
}
pub(super) fn changed_err(h: &str) -> io::Error {
    io::Error::other(format!(
        "the routing rules changed while '{h}' was being looked up"
    ))
}

impl FlowSnapshot {
    fn finalize(
        self: Arc<Self>,
        reloads: u64,
        req: RouteReq<'_>,
        res: Vec<ResolvedName>,
        pre: Option<Vec<IpAddr>>,
        fail: bool,
        need_rule_desc: bool,
    ) -> io::Result<FlowDecision> {
        let (dom, base) = match req.1 {
            TargetAddr::Domain(h, _) => (Some(h.as_str()), None),
            TargetAddr::Ip(a) => (None, Some(a.ip())),
        };
        let (port, dips) = (req.1.port(), dial_addrs(&res));
        let ip = base
            .or_else(|| dips.and_then(<[_]>::first).copied())
            .or_else(|| pre.as_deref().and_then(<[_]>::first).copied());
        let (act, hit) =
            self.router
                .route_action(&build_info(req, dom, ip, self.mode.mode_id, &res));
        let (outbound, selection_chain) =
            self.resolve_outbound(self.mode_override(act, hit.is_some()), dom, ip, port, req.2);
        let direct = matches!(&outbound, ResolvedOutbound::Direct)
            || matches!(&outbound, ResolvedOutbound::Node(t) if t.route.is_none() && t.node.protocol().dials_target());
        if fail
            && dom.is_some()
            && res.is_empty()
            && direct
            && needs_ip(&self.router, hit.as_ref().map(|m| m.rule_id))
        {
            let host = req.1.host_string();
            return Err(io::Error::other(format!(
                "domain '{host}' did not resolve; refusing direct past IP rules"
            )));
        }
        let dial_target = dips.and_then(<[_]>::first).map_or_else(
            || req.1.clone(),
            |&i| TargetAddr::Ip(SocketAddr::new(i, port)),
        );
        let rule = need_rule_desc.then(|| rule_desc_cow(hit.as_ref()));
        Ok(FlowDecision {
            snapshot: self,
            reloads,
            outbound,
            rule_desc: rule,
            selection_chain,
            resolved: res,
            pre_resolved: pre,
            dial_target,
        })
    }
}

impl FlowRouter {
    async fn run_resolve(
        &self,
        s: Arc<FlowSnapshot>,
        rel: u64,
        req: RouteReq<'_>,
    ) -> io::Result<(Arc<FlowSnapshot>, u64, Vec<ResolvedName>)> {
        let TargetAddr::Domain(host, _) = req.1 else {
            return Ok((s, rel, Vec::new()));
        };
        let mut info = build_info(req, Some(host), None, s.mode.mode_id, &[]);
        let (mut from, mut queried) = (0, false);
        while let Some((idx, rule)) = s.router.next_resolve(&info, from) {
            queried = true;
            let a = match rule.server() {
                Some(srv) => s.dns.resolve_through(host, srv).await?,
                None => s.dns.resolve_for_source(host, req.0.src_addr).await?,
            };
            info.resolved.push(rule.found(a));
            from = idx + 1;
        }
        if !queried {
            return Ok((s, rel, info.resolved));
        }
        let (r, latest) = (self.reloads(), self.source.snapshot());
        if latest.stamp != s.stamp {
            return Err(changed_err(host));
        }
        Ok((latest, r, info.resolved))
    }

    #[cfg(test)]
    pub(super) async fn decide_flow(&self, req: RouteReq<'_>) -> io::Result<FlowDecision> {
        self.decide_flow_with(self.source.snapshot(), self.reloads(), req)
            .await
    }

    pub(super) async fn decide_flow_with(
        &self,
        mut s: Arc<FlowSnapshot>,
        mut r: u64,
        req: RouteReq<'_>,
    ) -> io::Result<FlowDecision> {
        let (mut sn, mut pre, mut fail) = (s.dns.or_dns_name(req.4.clone(), req.1), None, false);
        if let TargetAddr::Domain(h, _) = req.1
            && !s.router.has_resolve_rules()
        {
            let info = build_info(
                RouteReq(req.0, req.1, req.2, req.3, &sn),
                Some(h),
                None,
                s.mode.mode_id,
                &[],
            );
            let hit = s.router.route_action(&info).1.as_ref().map(|m| m.rule_id);
            if needs_ip(&s.router, hit) {
                pre = s
                    .dns
                    .resolve_for_source(h, req.0.src_addr)
                    .await
                    .ok()
                    .filter(|i| !i.is_empty());
                (fail, r, s) = (pre.is_none(), self.reloads(), self.source.snapshot());
                sn = s.dns.or_dns_name(sn, req.1);
            }
        }
        let req = RouteReq(req.0, req.1, req.2, req.3, &sn);
        let res = if matches!(req.1, TargetAddr::Domain(..)) && s.router.has_resolve_rules() {
            let (ns, nr, found) = self.run_resolve(s, r, req).await?;
            (s, r) = (ns, nr);
            found
        } else {
            Vec::new()
        };
        let fail_unresolved = fail && res.is_empty();
        s.finalize(
            r,
            req,
            res,
            pre,
            fail_unresolved,
            self.enabled_tracker().is_some(),
        )
    }

    pub(super) async fn upgrade_stale(
        &self,
        old: &FlowSnapshot,
        resolved: &[ResolvedName],
        req: RouteReq<'_>,
        ips: &[IpAddr],
        udp: bool,
    ) -> io::Result<Option<(Box<FlowDecision>, DialAddrs)>> {
        if self.source.is_current(old) {
            return Ok(None);
        }
        let (r, latest) = (self.reloads(), self.source.snapshot());
        let changed = latest.stamp != old.stamp;
        if !changed && Arc::ptr_eq(&latest.runtimes, &old.runtimes) {
            return Ok(None);
        }
        if changed && !resolved.is_empty() {
            return Err(changed_err(&req.1.host_string()));
        }
        let sn = latest.dns.or_dns_name(req.4.clone(), req.1);
        let rq = RouteReq(req.0, req.1, req.2, req.3, &sn);
        let need_res = latest.router.has_resolve_rules() && resolved.is_empty();
        let (ns, nr, res) = if need_res {
            self.run_resolve(latest, r, rq).await?
        } else {
            (latest, r, resolved.to_vec())
        };
        let pre = (!ips.is_empty()).then(|| ips.to_vec());
        let next = ns.finalize(nr, rq, res, pre, false, self.enabled_tracker().is_some())?;
        let (need, dips) = (
            out_needs_ip(&next.outbound, &next.snapshot, udp)?,
            dial_addrs(&next.resolved),
        );
        // After a stale upgrade to a domain-capable outbound (or `route_only`), keep `domain_opt`.
        let addrs = if !need && dips.is_none() {
            DialAddrs::Empty
        } else if let Some(d) = dips {
            DialAddrs::from_ips(d, req.1.port())
        } else if !ips.is_empty() {
            DialAddrs::from_ips(ips, req.1.port())
        } else if let TargetAddr::Ip(a) = next.dial_target {
            DialAddrs::One(a)
        } else {
            let h = next.dial_target.host_string();
            let resolved_ips = next
                .snapshot
                .dns
                .resolve_for_source(&h, req.0.src_addr)
                .await?;
            DialAddrs::from_ips(&resolved_ips, req.1.port())
        };
        Ok(Some((Box::new(next), addrs)))
    }

    pub(super) async fn prepare_dial(
        &self,
        dec: FlowDecision,
        req: RouteReq<'_>,
        udp: bool,
    ) -> io::Result<(FlowDecision, DialAddrs)> {
        let p = req.1.port();
        if !out_needs_ip(&dec.outbound, &dec.snapshot, udp)? {
            if self.source.is_current(&dec.snapshot) {
                return Ok((dec, DialAddrs::Empty));
            }
            let known: Vec<IpAddr> = match (&dec.dial_target, &dec.pre_resolved) {
                (TargetAddr::Ip(a), _) => vec![a.ip()],
                (_, Some(ips)) => ips.clone(),
                _ => Vec::new(),
            };
            if let Some((next, addrs)) = self
                .upgrade_stale(&dec.snapshot, &dec.resolved, req, &known, udp)
                .await?
            {
                return Ok((*next, addrs));
            }
            return Ok((dec, DialAddrs::Empty));
        }
        if let TargetAddr::Ip(a) = dec.dial_target
            && dial_addrs(&dec.resolved).is_none()
        {
            if self.source.is_current(&dec.snapshot) {
                return Ok((dec, DialAddrs::One(a)));
            }
            let ip = [a.ip()];
            if let Some((next, addrs)) = self
                .upgrade_stale(&dec.snapshot, &dec.resolved, req, &ip, udp)
                .await?
            {
                return Ok((*next, addrs));
            }
            return Ok((dec, DialAddrs::One(a)));
        }
        let ips = if let TargetAddr::Ip(a) = dec.dial_target {
            dial_addrs(&dec.resolved).map_or_else(|| vec![a.ip()], |i| i.to_vec())
        } else if let Some(ips) = &dec.pre_resolved {
            ips.clone()
        } else {
            let h = dec.dial_target.host_string();
            dec.snapshot
                .dns
                .resolve_for_source(&h, req.0.src_addr)
                .await?
        };
        if let Some((next, addrs)) = self
            .upgrade_stale(&dec.snapshot, &dec.resolved, req, &ips, udp)
            .await?
        {
            return Ok((*next, addrs));
        }
        let addrs = DialAddrs::from_ips(dial_addrs(&dec.resolved).unwrap_or(&ips), p);
        Ok((dec, addrs))
    }
}
