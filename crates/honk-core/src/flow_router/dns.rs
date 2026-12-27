//! DNS lookup policy and system fallback seam for [`super::FlowRouter`].

use std::{io, net::IpAddr, net::SocketAddr, sync::Arc};

use honk_dns::planner::PlanError;
use honk_inbound::TargetAddr;
use honk_router::Sniffed;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SystemDnsFallback {
    MarkedBootstrap,
    UserspaceHostOrBesideTun,
}

#[async_trait::async_trait]
pub(crate) trait SystemResolver: Send + Sync + 'static {
    async fn resolve_system(&self, mode: SystemDnsFallback, host: &str) -> io::Result<Vec<IpAddr>>;
}

struct DefaultSystemResolver;

#[async_trait::async_trait]
impl SystemResolver for DefaultSystemResolver {
    async fn resolve_system(&self, mode: SystemDnsFallback, host: &str) -> io::Result<Vec<IpAddr>> {
        use honk_transport::{bootstrap, system_dns};
        let mode = if mode == SystemDnsFallback::UserspaceHostOrBesideTun
            && system_dns::nameservers_beside_tun().is_some()
        {
            SystemDnsFallback::MarkedBootstrap
        } else {
            mode
        };
        let ips = match mode {
            SystemDnsFallback::MarkedBootstrap => {
                bootstrap::resolve_with(bootstrap::global(), host).await?
            }
            SystemDnsFallback::UserspaceHostOrBesideTun => tokio::net::lookup_host((host, 0))
                .await?
                .map(|a| a.ip())
                .collect(),
        };
        non_empty(ips, host)
    }
}

fn non_empty(ips: Vec<IpAddr>, host: &str) -> io::Result<Vec<IpAddr>> {
    if ips.is_empty() {
        Err(io::Error::new(
            io::ErrorKind::AddrNotAvailable,
            format!("DNS lookup empty for '{host}'"),
        ))
    } else {
        Ok(ips)
    }
}

#[derive(Clone)]
pub(crate) struct FlowDns {
    pub(crate) service: Option<honk_dns::DnsService>,
    pub(crate) reverse: Option<honk_dns::ReverseMapping>,
    pub(crate) default_dns_fallback: bool,
    pub(crate) system_fallback: SystemDnsFallback,
    pub(crate) system_resolver: Arc<dyn SystemResolver>,
}

pub(crate) fn parse_host_ip(h: &str) -> Option<IpAddr> {
    h.parse()
        .ok()
        .or_else(|| h.strip_prefix('[')?.strip_suffix(']')?.parse().ok())
}

impl FlowDns {
    pub(crate) fn default_system_resolver() -> Arc<dyn SystemResolver> {
        Arc::new(DefaultSystemResolver)
    }
    pub(crate) fn or_dns_name(&self, s: Sniffed, t: &TargetAddr) -> Sniffed {
        self.reverse
            .as_ref()
            .map_or(s.clone(), |r| crate::flow_sniff::or_dns_name(s, r, t))
    }

    pub(crate) async fn resolve_for_source(
        &self,
        h: &str,
        src: SocketAddr,
    ) -> io::Result<Vec<IpAddr>> {
        if let Some(ip) = parse_host_ip(h) {
            return Ok(vec![ip]);
        }
        if let Some(svc) = &self.service {
            match svc.resolve_name_for_source(h, src).await {
                Ok(ans) => return non_empty(ans.into_addrs(), h),
                Err(e)
                    if self.default_dns_fallback
                        || e.chain().any(|c| {
                            c.downcast_ref::<PlanError>()
                                == Some(&PlanError::MissingOriginalDestination)
                        }) => {}
                Err(e) => {
                    return Err(io::Error::other(format!(
                        "configured DNS failed for '{h}': {e:#}"
                    )));
                }
            }
        }
        self.system_resolver
            .resolve_system(self.system_fallback, h)
            .await
    }

    pub(crate) async fn resolve_through(&self, h: &str, srv: &str) -> io::Result<Vec<IpAddr>> {
        if let Some(ip) = parse_host_ip(h) {
            return Ok(vec![ip]);
        }
        let svc = self
            .service
            .as_ref()
            .ok_or_else(|| io::Error::other(format!("no DNS service for '{srv}'")))?;
        non_empty(
            svc.resolve_name_through(h, srv).await.map_err(|e| {
                io::Error::other(format!("DNS server '{srv}' failed for '{h}': {e:#}"))
            })?,
            h,
        )
    }

    pub(crate) async fn answer_client(
        &self,
        q: &[u8],
        src: SocketAddr,
        stream: bool,
    ) -> Option<Vec<u8>> {
        let ans = self
            .service
            .as_ref()?
            .answer_client(q, src, stream)
            .await
            .ok()?;
        if let Some(r) = &self.reverse {
            r.record(&ans);
        }
        Some(ans)
    }
}
