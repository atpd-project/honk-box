use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use honk_config::dns::DnsConfig;
use tokio::sync::Mutex;

use super::cache::DnsCache;
use super::forwarder::DnsForwarder;
use super::routing::DnsRouter;
use super::service::DnsService;
use super::upstream_pool::UpstreamPool;

#[derive(Debug, Clone)]
pub struct ResolvedAddr {
    pub ipv4: Vec<IpAddr>,
    pub ipv6: Vec<IpAddr>,
    pub min_ttl: u32,
    /// `dns.strategy` is `prefer_ipv6`.
    pub ipv6_first: bool,
}

impl ResolvedAddr {
    /// Every address, the preferred family first.
    pub fn into_addrs(self) -> Vec<IpAddr> {
        let (mut first, second) = if self.ipv6_first {
            (self.ipv6, self.ipv4)
        } else {
            (self.ipv4, self.ipv6)
        };
        first.extend(second);
        first
    }
}

pub struct DnsResolver {
    service: DnsService,
}

impl DnsResolver {
    pub fn new(config: &DnsConfig) -> anyhow::Result<Self> {
        let router = Arc::new(DnsRouter::new_from_dns_config(config)?);
        let pool = UpstreamPool::new(&config.upstreams(), Arc::clone(&router))?
            .with_client_subnet(config.effective_client_subnet()?);
        Self::with_upstream_pool(config, router, Arc::new(pool))
    }

    pub fn with_upstream_pool(
        config: &DnsConfig,
        router: Arc<DnsRouter>,
        pool: Arc<UpstreamPool>,
    ) -> anyhow::Result<Self> {
        let forwarder = build_forwarder(config, router, pool)?;
        Ok(Self {
            service: DnsService::with_forwarder(forwarder),
        })
    }

    pub fn with_forwarder(
        config: &DnsConfig,
        forwarder: Arc<DnsForwarder>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            service: DnsService::with_forwarder(Arc::new(
                forwarder
                    .as_ref()
                    .clone()
                    .with_strategy(config.strategy)
                    .with_policy_from_config(config)?,
            )),
        })
    }

    /// Claim the server hosts of `config`'s nodes; see [`DnsForwarder::with_nodes_of`].
    pub fn with_nodes_of(self, config: &honk_config::Config) -> Self {
        let forwarder = self.forwarder().as_ref().clone().with_nodes_of(config);
        Self::with_service(DnsService::with_forwarder(Arc::new(forwarder)))
    }

    pub fn service(&self) -> &DnsService {
        &self.service
    }

    pub fn with_service(service: DnsService) -> Self {
        Self { service }
    }

    pub fn forwarder(&self) -> Arc<DnsForwarder> {
        self.service.forwarder()
    }

    /// See [`DnsService::answer_client`].
    pub async fn answer_client(
        &self,
        raw_query: &[u8],
        source: SocketAddr,
        stream: bool,
    ) -> anyhow::Result<Vec<u8>> {
        self.service.answer_client(raw_query, source, stream).await
    }

    pub async fn resolve(&self, domain: &str) -> anyhow::Result<ResolvedAddr> {
        self.service.resolve_name(domain).await
    }
    /// Resolve through configured DNS without a post-query bootstrap fallback.
    pub async fn resolve_without_fallback(&self, domain: &str) -> anyhow::Result<ResolvedAddr> {
        self.service.resolve_name_without_fallback(domain).await
    }

    pub async fn resolve_for_source(
        &self,
        domain: &str,
        source: SocketAddr,
    ) -> anyhow::Result<ResolvedAddr> {
        self.service.resolve_name_for_source(domain, source).await
    }

    /// See [`DnsService::resolve_name_through`].
    pub async fn resolve_through(&self, domain: &str, server: &str) -> anyhow::Result<Vec<IpAddr>> {
        self.service.resolve_name_through(domain, server).await
    }
}

fn build_forwarder(
    config: &DnsConfig,
    router: Arc<DnsRouter>,
    pool: Arc<UpstreamPool>,
) -> anyhow::Result<Arc<DnsForwarder>> {
    let dns_cache = Arc::new(Mutex::new(
        DnsCache::new(config.cache.max_size).with_disable_expire(config.disable_expire),
    ));
    let mut forwarder = DnsForwarder::new(pool, dns_cache, router)
        .with_strategy(config.strategy)
        .with_cache_enabled(config.cache.enabled)
        .with_cache_ttl(config.cache.ttl.min(u64::from(u32::MAX)) as u32)
        .with_stale_reply_ttl(config.cache.stale_reply_ttl)
        .with_policy_from_config(config)?;
    if let Some(timeout) = config.query_timeout() {
        forwarder = forwarder.with_timeouts(timeout, std::time::Duration::from_secs(10));
    }
    Ok(Arc::new(forwarder))
}

#[cfg(all(unix, test))]
mod tests;
