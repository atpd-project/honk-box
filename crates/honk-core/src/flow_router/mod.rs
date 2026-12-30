//! Unified cross-platform [`InboundRouter`] backed by coherent [`FlowSnapshot`]s.

use crate::{bridged, connection_tracker::*, flow_sniff::FlowSniffer};
use async_trait::async_trait;
use honk_inbound::{BridgeGrant, BridgeVia, InboundMeta, InboundRouter, InboundStatus, TargetAddr};
use honk_outbound::proxy::{AsyncReadWrite, PacketTransport, ProxyRegistry};
use honk_router::{SniffPlan, Sniffed};
use std::{future::Future, io, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{io::AsyncRead, sync::mpsc::Receiver};

mod decide;
mod dial;
pub(crate) mod dns;
mod observe;
pub(crate) mod source;
use decide::{RouteReq, build_info, rule_desc};
use source::{FlowSnapshot, FlowStateSource, ResolvedOutbound};

/// Optional platform hook resolving a client socket's owning process name.
pub type ProcessLookupFn = Arc<dyn Fn(SocketAddr, bool) -> Option<String> + Send + Sync>;

pub struct FlowRouter {
    source: Arc<dyn FlowStateSource>,
    proxy_registry: Arc<ProxyRegistry>,
    tracker: Option<Arc<ConnectionTracker>>,
    process_lookup: Option<ProcessLookupFn>,
    sniffer: FlowSniffer,
    inbounds: parking_lot::Mutex<Vec<Arc<InboundStatus>>>,
    supports_dns: bool,
}

impl FlowRouter {
    pub(crate) fn new(
        source: Arc<dyn FlowStateSource>,
        proxy_registry: Arc<ProxyRegistry>,
    ) -> Self {
        Self {
            source,
            proxy_registry,
            tracker: None,
            process_lookup: None,
            sniffer: Default::default(),
            inbounds: Default::default(),
            supports_dns: false,
        }
    }
    pub(crate) fn with_tracker(mut self, t: Option<Arc<ConnectionTracker>>) -> Self {
        self.tracker = t;
        self
    }
    pub(crate) fn with_process_lookup(mut self, l: Option<ProcessLookupFn>) -> Self {
        self.process_lookup = l;
        self
    }
    pub(crate) fn with_supports_dns(mut self, on: bool) -> Self {
        self.supports_dns = on;
        self
    }
    pub fn inbounds(&self) -> Vec<Arc<InboundStatus>> {
        self.inbounds.lock().clone()
    }
    fn reloads(&self) -> u64 {
        self.tracker.as_ref().map_or(0, |t| t.reloads())
    }
    fn enabled_tracker(&self) -> Option<&Arc<ConnectionTracker>> {
        self.tracker.as_ref().filter(|t| t.is_enabled())
    }

    fn group_ids(&self, s: &FlowSnapshot, chain: &[String]) -> Vec<String> {
        if chain.is_empty() || self.enabled_tracker().is_none() {
            return Vec::new();
        }
        let ids = s.native_catalog.as_ref().map(|c| &c.groups);
        captured_groups(
            chain,
            chain.last().map_or("", String::as_str),
            &s.config,
            ids,
        )
    }

    async fn within_limit<T>(
        to: Duration,
        f: impl Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        tokio::time::timeout((to * 4).max(Duration::from_secs(10)), f)
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "connection setup timed out"))?
    }

    fn refresh_if_stale(&self, snap: Arc<FlowSnapshot>, rel: u64) -> (Arc<FlowSnapshot>, u64) {
        if self.source.is_current(&snap) {
            (snap, rel)
        } else {
            (self.source.snapshot(), self.reloads())
        }
    }

    async fn prepare_with(
        &self,
        s: &FlowSnapshot,
        m: &InboundMeta,
        udp: bool,
    ) -> io::Result<(Option<String>, bool)> {
        let Some(l) = self
            .process_lookup
            .clone()
            .filter(|_| s.needs_process_lookup)
        else {
            return Ok((None, false));
        };
        let (to, src) = (s.connect_timeout, m.src_addr);
        Ok((
            Self::within_limit(to, async move {
                tokio::task::spawn_blocking(move || l(src, udp))
                    .await
                    .map_err(io::Error::other)
            })
            .await?,
            true,
        ))
    }

    fn sniff_plan_with(
        &self,
        s: &FlowSnapshot,
        m: &InboundMeta,
        p: &'static str,
        dst: SocketAddr,
        pn: Option<&str>,
    ) -> Option<SniffPlan> {
        if !s.router.may_sniff_userspace() {
            return None;
        }
        let t = TargetAddr::Ip(dst);
        let sn = s.dns.or_dns_name(Sniffed::default(), &t);
        s.router.userspace_sniff_plan(&build_info(
            RouteReq(m, &t, p, pn, &sn),
            None,
            Some(dst.ip()),
            s.mode.mode_id,
            &[],
        ))
    }

    async fn tcp_flow(
        &self,
        snap: Arc<FlowSnapshot>,
        rel: u64,
        m: &InboundMeta,
        t: &TargetAddr,
        pn: Option<String>,
        sn: &Sniffed,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        let to = snap.connect_timeout;
        let mut record = observe::FlowRecord::begin(&snap, false, m.src_addr, t);
        let r = RouteReq(m, t, "tcp", pn.as_deref(), sn);
        let res = if matches!(t, TargetAddr::Ip(_)) {
            match self.decide_flow_with(snap, rel, r).await {
                Ok(dec) if matches!(dec.outbound, ResolvedOutbound::Direct) => {
                    // `dial_tcp` -> `connect_direct_any` already enforces `connect_timeout`
                    // (<= `within_limit`), avoiding a redundant outer timer-wheel entry per CPS.
                    self.dial_tcp(dec, r, pn.clone(), &record).await
                }
                Ok(dec) => Self::within_limit(to, self.dial_tcp(dec, r, pn.clone(), &record)).await,
                Err(err) => Err(err),
            }
        } else {
            Self::within_limit(to, async {
                self.dial_tcp(
                    self.decide_flow_with(snap, rel, r).await?,
                    r,
                    pn.clone(),
                    &record,
                )
                .await
            })
            .await
        };
        match res {
            Ok(stream) => Ok(record.wrap_stream(stream)),
            Err(err) => {
                record.finish_err(&err);
                Err(err)
            }
        }
    }

    async fn udp_flow(
        &self,
        m: &InboundMeta,
        t: &TargetAddr,
        held: &mut Vec<Vec<u8>>,
        more: Option<&mut Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        let (rel, snap) = (self.reloads(), self.source.snapshot());
        let (pn, looked_up) = self.prepare_with(&snap, m, true).await?;
        let mut record = observe::FlowRecord::begin(&snap, true, m.src_addr, t);
        let (sn, sniffed) = match t {
            TargetAddr::Ip(dst) => {
                let plan = self.sniff_plan_with(&snap, m, "udp", *dst, pn.as_deref());
                let has_plan = plan.is_some();
                let sn = self.sniffer.udp(plan, m.src_addr, *dst, held, more).await;
                (sn, has_plan)
            }
            TargetAddr::Domain(..) => (Sniffed::default(), false),
        };
        let (snap, rel) = if looked_up || sniffed {
            self.refresh_if_stale(snap, rel)
        } else {
            (snap, rel)
        };
        let to = snap.connect_timeout;
        let r = RouteReq(m, t, "udp", pn.as_deref(), &sn);
        let res = Self::within_limit(to, async {
            self.dial_udp(
                self.decide_flow_with(snap, rel, r).await?,
                r,
                pn.clone(),
                &record,
            )
            .await
        })
        .await;
        match res {
            Ok(tp) => Ok(record.wrap_packets(tp)),
            Err(err) => {
                record.finish_err(&err);
                Err(err)
            }
        }
    }
}

#[async_trait]
impl InboundRouter for FlowRouter {
    async fn open_tcp(
        &self,
        m: &InboundMeta,
        t: &TargetAddr,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        let (rel, snap) = (self.reloads(), self.source.snapshot());
        let (p, looked_up) = self.prepare_with(&snap, m, false).await?;
        let (snap, rel) = if looked_up {
            self.refresh_if_stale(snap, rel)
        } else {
            (snap, rel)
        };
        self.tcp_flow(snap, rel, m, t, p, &Sniffed::default()).await
    }
    async fn open_udp(
        &self,
        m: &InboundMeta,
        t: &TargetAddr,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.udp_flow(m, t, &mut Vec::new(), None).await
    }
    async fn open_tcp_with_sniff(
        &self,
        m: &InboundMeta,
        t: &TargetAddr,
        st: &mut (dyn AsyncRead + Unpin + Send),
    ) -> io::Result<(Box<dyn AsyncReadWrite>, Vec<u8>)> {
        let (rel, snap) = (self.reloads(), self.source.snapshot());
        let (p, looked_up) = self.prepare_with(&snap, m, false).await?;
        let (sn, buf, sniffed) = match t {
            TargetAddr::Ip(d) => {
                let plan = self.sniff_plan_with(&snap, m, "tcp", *d, p.as_deref());
                let has_plan = plan.is_some();
                let (sn, buf) = self.sniffer.tcp(plan, m, *d, st).await;
                (sn, buf, has_plan)
            }
            _ => (Sniffed::default(), Vec::new(), false),
        };
        let (snap, rel) = if looked_up || sniffed {
            self.refresh_if_stale(snap, rel)
        } else {
            (snap, rel)
        };
        Ok((self.tcp_flow(snap, rel, m, t, p, &sn).await?, buf))
    }
    async fn open_udp_with_sniff(
        &self,
        m: &InboundMeta,
        t: &TargetAddr,
        h: &mut Vec<Vec<u8>>,
        more: Option<&mut Receiver<Vec<u8>>>,
    ) -> io::Result<Arc<dyn PacketTransport>> {
        self.udp_flow(m, t, h, more).await
    }
    fn bridges(&self) -> Option<Arc<[BridgeVia]>> {
        self.source.bridges_hint()
    }
    async fn bridge_flow(
        &self,
        m: &InboundMeta,
        net: &'static str,
        dst: SocketAddr,
        first: &[u8],
    ) -> Option<BridgeGrant> {
        let (rel, snap) = (self.reloads(), self.source.snapshot());
        let (p, sn, awaited) = if net == "icmp" {
            (None, Sniffed::default(), false)
        } else {
            let (p, looked_up) = self.prepare_with(&snap, m, net == "udp").await.ok()?;
            let plan = self.sniff_plan_with(&snap, m, net, dst, p.as_deref());
            let has_plan = plan.is_some();
            let sn = bridged::sniff_first(&self.sniffer, plan, m, net, dst, first).await?;
            (p, sn, looked_up || has_plan)
        };
        let (s, rel) = if awaited {
            self.refresh_if_stale(snap, rel)
        } else {
            (snap, rel)
        };
        let t = TargetAddr::Ip(dst);
        let sn = s.dns.or_dns_name(sn, &t);
        let req = RouteReq(m, &t, net, p.as_deref(), &sn);
        let info = build_info(req, None, Some(dst.ip()), s.mode.mode_id, &[]);
        let (act, hit) = s.router.route_action(&info);
        let sel = s.mode_override(act, hit.is_some());
        if !s.allows_bridge(&sel) {
            return None;
        }
        let (ResolvedOutbound::Node(n), ch) =
            s.resolve_outbound(sel, None, Some(dst.ip()), dst.port(), net)
        else {
            return None;
        };
        let via = bridged::via(&n)?;
        let Some(tr) = &self.tracker else {
            return Some(BridgeGrant::unlisted(via));
        };
        let (rule, g, fp) = (
            rule_desc(hit.as_ref()),
            self.group_ids(&s, &ch),
            FlowPath {
                dial: Some(n.key()),
                reloads: rel,
            },
        );
        Some(tr.track_bridged(
            net,
            m.src_addr,
            dst.to_string(),
            n.node.name.clone(),
            rule,
            p,
            g,
            fp,
            via,
        ))
    }
    fn inbound_started(&self, s: InboundStatus) {
        let mut l = self.inbounds.lock();
        l.retain(|k| (k.kind, &k.tag, k.listen) != (s.kind, &s.tag, s.listen));
        l.push(Arc::new(s));
    }
    fn inbound_stopped(&self, tag: &str) {
        self.inbounds.lock().retain(|k| k.tag != tag);
    }
    fn supports_dns(&self) -> bool {
        self.supports_dns
    }
    async fn handle_dns(&self, q: &[u8], src: SocketAddr, st: bool) -> Option<Vec<u8>> {
        if let Some((svc, rev)) = self.source.dns_handles() {
            let ans = svc.answer_client(q, src, st).await.ok()?;
            if let Some(r) = rev {
                r.record(&ans);
            }
            return Some(ans);
        }
        self.source.snapshot().dns.answer_client(q, src, st).await
    }
}

#[cfg(test)]
mod tests;
