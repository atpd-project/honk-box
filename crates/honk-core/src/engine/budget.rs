//! Cross-platform process-wide descriptor and memory partitioning for [`super::EngineCore`].

use crate::pool::MAX_TOTAL_ENTRIES;
use honk_dns::transport::DEFAULT_DNS_SOCKET_LIMIT;

pub(crate) const MAX_UDP_CLIENT_QUERIES: usize = 1536;
pub(crate) const MAX_ENDPOINTS: usize = 32_768;
pub(crate) const MAX_REPLY_SOCKETS_PER_ENDPOINT: usize = 4;
pub(crate) const MAX_EFFECTIVE_NOFILE: usize = 1_048_576;
pub(crate) const WINDOWS_EQUIVALENT_NOFILE: usize = 8_192;
pub(crate) const MAX_FIXED_RESERVE: usize = 256;
pub(crate) const MAX_ACTIVE_TCP_FLOWS: usize = 16_384;
pub(crate) const MAX_TRANSIENT_DIALS: usize = 1_024;
pub(crate) const MAX_UDP_SLOW_PATH: usize = 256;
pub(crate) const DNS_UDP_QUERY_MEMORY_BYTES: u64 = 256 * 1024;
pub(crate) const MAX_VLESS_CARRIERS: usize = 8_192;
pub(crate) const UDP_ENDPOINT_MEMORY_BYTES: u64 = 64 * 1024;
pub(crate) const TCP_FLOW_DESCRIPTOR_COST: usize = 6;
pub(crate) const UDP_ENDPOINT_DESCRIPTOR_COST: usize = 2 + MAX_REPLY_SOCKETS_PER_ENDPOINT;
const ELASTIC_NON_TCP_RESERVE_DIVISOR: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudget {
    pub effective_nofile: usize,
    pub fixed_reserve: usize,
    pub active_tcp_flows: usize,
    pub tcp_pool_entries: usize,
    pub transient_dials: usize,
    pub vless_carriers: usize,
    pub udp_endpoints: usize,
    pub udp_slow_path: usize,
    pub dns_sockets: usize,
    pub dns_udp_queries: usize,
}

impl ResourceBudget {
    pub(crate) fn for_host() -> Self {
        #[cfg(unix)]
        let nofile = crate::runtime::raise_nofile_rlimit().unwrap_or_else(|error| {
            tracing::warn!(%error, "failed to read NOFILE rlimit; using fallback budget");
            WINDOWS_EQUIVALENT_NOFILE
        });
        #[cfg(not(unix))]
        let nofile = WINDOWS_EQUIVALENT_NOFILE;
        let budget = Self::for_nofile(nofile);
        #[cfg(unix)]
        if let Some(bytes) = crate::runtime::total_memory_bytes() {
            return budget.with_memory(bytes);
        }
        budget
    }

    pub(crate) fn for_nofile(nofile: usize) -> Self {
        let effective_nofile = nofile.min(MAX_EFFECTIVE_NOFILE);
        let fixed_reserve = (effective_nofile / 8).min(MAX_FIXED_RESERVE);
        let allocatable = effective_nofile.saturating_sub(fixed_reserve);
        let active_tcp_descriptors = (allocatable / 4)
            .min(MAX_ACTIVE_TCP_FLOWS * TCP_FLOW_DESCRIPTOR_COST)
            / TCP_FLOW_DESCRIPTOR_COST
            * TCP_FLOW_DESCRIPTOR_COST;
        let active_tcp_flows = active_tcp_descriptors / TCP_FLOW_DESCRIPTOR_COST;
        let after_active_tcp = allocatable.saturating_sub(active_tcp_descriptors);
        let tcp_pool_entries = (allocatable / 8)
            .min(MAX_TOTAL_ENTRIES)
            .min(after_active_tcp);
        let after_tcp_pool = after_active_tcp.saturating_sub(tcp_pool_entries);
        let transient_dials = if allocatable == 0 {
            0
        } else {
            allocatable
                .div_ceil(16)
                .min(MAX_TRANSIENT_DIALS)
                .min(after_tcp_pool)
        };
        let after_dials = after_tcp_pool.saturating_sub(transient_dials);
        let dns_sockets = transient_dials
            .min(DEFAULT_DNS_SOCKET_LIMIT)
            .min(after_dials);
        let after_dns = after_dials.saturating_sub(dns_sockets);
        let vless_carriers = if cfg!(feature = "rprx") {
            (after_dns / 8).min(MAX_VLESS_CARRIERS)
        } else {
            0
        };
        let udp_endpoints = (after_dns.saturating_sub(vless_carriers)
            / UDP_ENDPOINT_DESCRIPTOR_COST)
            .min(MAX_ENDPOINTS);
        Self {
            effective_nofile,
            fixed_reserve,
            active_tcp_flows,
            tcp_pool_entries,
            transient_dials,
            vless_carriers,
            udp_endpoints,
            udp_slow_path: udp_endpoints.min(MAX_UDP_SLOW_PATH),
            dns_sockets,
            dns_udp_queries: MAX_UDP_CLIENT_QUERIES,
        }
    }

    pub(crate) fn with_memory(mut self, total_bytes: u64) -> Self {
        let cap = total_bytes / 4 / UDP_ENDPOINT_MEMORY_BYTES;
        self.udp_endpoints = self
            .udp_endpoints
            .min(usize::try_from(cap).unwrap_or(usize::MAX));
        self.udp_slow_path = self.udp_endpoints.min(MAX_UDP_SLOW_PATH);
        let dns_cap = total_bytes / 4 / DNS_UDP_QUERY_MEMORY_BYTES;
        self.dns_udp_queries = self
            .dns_udp_queries
            .min(usize::try_from(dns_cap).unwrap_or(usize::MAX));
        self
    }

    pub(crate) fn clamp_dials(self, requested: usize) -> usize {
        requested.max(1).min(self.transient_dials)
    }

    pub(crate) fn elastic_tcp_flows(self, active_permits: usize, open_fds: usize) -> usize {
        let floor = self.active_tcp_flows;
        if floor == 0 {
            return active_permits;
        }
        let non_tcp_budget = self.tcp_pool_entries
            + self.transient_dials
            + self.dns_sockets
            + self.vless_carriers
            + self.udp_endpoints * UDP_ENDPOINT_DESCRIPTOR_COST;
        let non_tcp_used = open_fds
            .saturating_sub(self.fixed_reserve)
            .saturating_sub(active_permits.saturating_mul(TCP_FLOW_DESCRIPTOR_COST));
        let idle_non_tcp = non_tcp_budget
            .saturating_sub(non_tcp_budget / ELASTIC_NON_TCP_RESERVE_DIVISOR)
            .saturating_sub(non_tcp_used);
        floor
            .saturating_add(idle_non_tcp / TCP_FLOW_DESCRIPTOR_COST)
            .min(floor.saturating_mul(2))
            .max(active_permits)
    }

    #[cfg(test)]
    pub(crate) fn accounted_descriptors(self) -> usize {
        self.fixed_reserve
            + self.active_tcp_flows * TCP_FLOW_DESCRIPTOR_COST
            + self.tcp_pool_entries
            + self.transient_dials
            + self.dns_sockets
            + self.vless_carriers
            + self.udp_endpoints * UDP_ENDPOINT_DESCRIPTOR_COST
    }
}

#[cfg(test)]
#[cfg(unix)]
const _: () = {
    assert!(MAX_UDP_CLIENT_QUERIES == crate::control::dns_control::MAX_UDP_CLIENT_QUERIES);
    assert!(MAX_ENDPOINTS == crate::control::udp_endpoint::MAX_ENDPOINTS);
    assert!(
        MAX_REPLY_SOCKETS_PER_ENDPOINT
            == crate::control::udp_endpoint::MAX_REPLY_SOCKETS_PER_ENDPOINT
    );
};
