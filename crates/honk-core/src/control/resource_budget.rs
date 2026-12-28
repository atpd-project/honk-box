//! Immutable process-wide descriptor partitioning for the control plane.

#[cfg(test)]
use crate::engine::budget::{
    DNS_UDP_QUERY_MEMORY_BYTES, MAX_ACTIVE_TCP_FLOWS, MAX_ENDPOINTS,
    MAX_REPLY_SOCKETS_PER_ENDPOINT, MAX_TRANSIENT_DIALS, MAX_UDP_CLIENT_QUERIES, MAX_UDP_SLOW_PATH,
    MAX_VLESS_CARRIERS, TCP_FLOW_DESCRIPTOR_COST, UDP_ENDPOINT_DESCRIPTOR_COST,
};
pub(crate) use crate::engine::budget::{MAX_EFFECTIVE_NOFILE, ResourceBudget};
#[cfg(test)]
use crate::pool::MAX_TOTAL_ENTRIES;
#[cfg(test)]
use honk_dns::transport::DEFAULT_DNS_SOCKET_LIMIT;

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = {
        assert!(MAX_UDP_CLIENT_QUERIES == crate::control::dns_control::MAX_UDP_CLIENT_QUERIES);
        assert!(MAX_ENDPOINTS == crate::control::udp_endpoint::MAX_ENDPOINTS);
        assert!(
            MAX_REPLY_SOCKETS_PER_ENDPOINT
                == crate::control::udp_endpoint::MAX_REPLY_SOCKETS_PER_ENDPOINT
        );
    };

    #[test]
    fn partitions_never_exceed_effective_limit() {
        for nofile in [
            0,
            1,
            16,
            64,
            256,
            1_024,
            4_096,
            MAX_EFFECTIVE_NOFILE,
            usize::MAX,
        ] {
            let budget = ResourceBudget::for_nofile(nofile);
            assert_eq!(budget.effective_nofile, nofile.min(MAX_EFFECTIVE_NOFILE));
            assert!(budget.accounted_descriptors() <= budget.effective_nofile);
            assert!(budget.active_tcp_flows <= MAX_ACTIVE_TCP_FLOWS);
            assert!(budget.tcp_pool_entries <= MAX_TOTAL_ENTRIES);
            assert!(budget.transient_dials <= MAX_TRANSIENT_DIALS);
            assert!(budget.vless_carriers <= MAX_VLESS_CARRIERS);
            assert!(budget.udp_endpoints <= MAX_ENDPOINTS);
            assert!(budget.udp_slow_path <= budget.udp_endpoints);
            assert!(budget.dns_sockets <= DEFAULT_DNS_SOCKET_LIMIT);
            assert!(budget.dns_udp_queries <= MAX_UDP_CLIENT_QUERIES);
        }
    }

    #[test]
    fn udp_endpoints_stay_within_a_quarter_of_memory() {
        const GIB: u64 = 1 << 30;
        let unbounded = ResourceBudget::for_nofile(MAX_EFFECTIVE_NOFILE);
        for (memory, endpoints) in [
            (GIB / 2, 2_048),
            (2 * GIB, 8_192),
            (16 * GIB, MAX_ENDPOINTS),
        ] {
            let budget = unbounded.with_memory(memory);
            assert_eq!(budget.udp_endpoints, endpoints);
            assert_eq!(budget.udp_slow_path, endpoints.min(MAX_UDP_SLOW_PATH));
        }
        let fd_bound = ResourceBudget::for_nofile(4_096);
        assert_eq!(fd_bound.with_memory(16 * GIB), fd_bound);
    }

    #[test]
    fn dns_client_admission_is_memory_sized_not_descriptor_sized() {
        const MIB: u64 = 1024 * 1024;
        for (memory, clients) in [
            (0, 0),
            (128 * MIB, 128),
            (256 * MIB, 256),
            (1536 * MIB, 1536),
            (16384 * MIB, 1536),
        ] {
            for nofile in [64, 1024, MAX_EFFECTIVE_NOFILE] {
                let budget = ResourceBudget::for_nofile(nofile).with_memory(memory);
                assert_eq!(budget.dns_udp_queries, clients);
                assert!(budget.dns_udp_queries < 2048);
                assert!(budget.dns_udp_queries as u64 * DNS_UDP_QUERY_MEMORY_BYTES <= memory / 4);
            }
        }
    }

    #[cfg(not(feature = "rprx"))]
    #[test]
    fn udp_endpoints_reclaim_disabled_vless_partition() {
        for nofile in [256, 1_024, 4_096] {
            let budget = ResourceBudget::for_nofile(nofile);
            let available = budget.effective_nofile
                - budget.fixed_reserve
                - budget.active_tcp_flows * TCP_FLOW_DESCRIPTOR_COST
                - budget.tcp_pool_entries
                - budget.transient_dials
                - budget.dns_sockets;
            assert_eq!(
                budget.udp_endpoints,
                available / UDP_ENDPOINT_DESCRIPTOR_COST
            );
        }
    }

    #[test]
    fn worst_case_udp_endpoint_max_fits_descriptor_partition() {
        for nofile in [64, 1_024, 4_096, usize::MAX] {
            let budget = ResourceBudget::for_nofile(nofile);
            let non_udp_descriptors = budget.fixed_reserve
                + budget.active_tcp_flows * TCP_FLOW_DESCRIPTOR_COST
                + budget.tcp_pool_entries
                + budget.transient_dials
                + budget.dns_sockets
                + budget.vless_carriers;
            let endpoint_descriptors = budget.udp_endpoints * (2 + MAX_REPLY_SOCKETS_PER_ENDPOINT);

            assert!(non_udp_descriptors + endpoint_descriptors <= budget.effective_nofile);
        }
    }

    #[test]
    fn elastic_tcp_flows_borrow_only_idle_non_tcp_headroom() {
        let budget = ResourceBudget::for_nofile(4_096);
        let tcp_only_fds =
            budget.fixed_reserve + budget.active_tcp_flows * TCP_FLOW_DESCRIPTOR_COST;
        let fully_reserved_fds = tcp_only_fds
            + budget.tcp_pool_entries
            + budget.transient_dials
            + budget.dns_sockets
            + budget.vless_carriers
            + budget.udp_endpoints * UDP_ENDPOINT_DESCRIPTOR_COST;

        let borrowed = budget.elastic_tcp_flows(budget.active_tcp_flows, tcp_only_fds);
        assert!(borrowed > budget.active_tcp_flows);
        assert!(borrowed <= budget.active_tcp_flows * 2);
        assert_eq!(
            budget.elastic_tcp_flows(0, fully_reserved_fds),
            budget.active_tcp_flows
        );
        assert_eq!(budget.elastic_tcp_flows(300, fully_reserved_fds), 300);

        let cap = ResourceBudget::for_nofile(usize::MAX);
        let cap_tcp_only_fds = cap.fixed_reserve + cap.active_tcp_flows * TCP_FLOW_DESCRIPTOR_COST;
        let cap_borrowed = cap.elastic_tcp_flows(cap.active_tcp_flows, cap_tcp_only_fds);
        assert!(cap_borrowed >= cap.active_tcp_flows);
        assert!(cap_borrowed <= cap.active_tcp_flows * 2);
    }
    #[test]
    fn configured_dials_are_clamped_to_reserved_ceiling() {
        let budget = ResourceBudget::for_nofile(1_024);
        assert_eq!(budget.clamp_dials(0), 1);
        assert_eq!(budget.clamp_dials(32), 32);
        assert_eq!(budget.clamp_dials(usize::MAX), 56);
    }
}
