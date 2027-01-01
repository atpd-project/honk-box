//! The outbound side of the DNS dial contract.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use honk_adapter::{AsyncReadWrite, DnsDialer, OutboundLifetime, PacketTransport};

use crate::proxy::{DialRef, ProxyRegistry};
use crate::runtime::{OutboundRuntimeRegistry, RuntimeRegistryError};

/// Dials DNS upstreams on a private fork of a traffic generation, so admitted
/// DNS work outlives that generation's retirement.
pub struct DnsOutbound {
    registry: Arc<ProxyRegistry>,
    generation: Arc<OutboundRuntimeRegistry>,
}

impl DnsOutbound {
    pub fn new(
        registry: Arc<ProxyRegistry>,
        traffic: &OutboundRuntimeRegistry,
    ) -> Result<Self, RuntimeRegistryError> {
        Ok(Self {
            registry,
            generation: Arc::new(traffic.fork_for_dns()?),
        })
    }
}

#[async_trait::async_trait]
impl DnsDialer for DnsOutbound {
    async fn dial_stream(
        &self,
        dial: DialRef<'_>,
        target: SocketAddr,
        connect_timeout: Duration,
    ) -> anyhow::Result<Box<dyn AsyncReadWrite>> {
        let generation = Arc::clone(&self.generation);
        self.registry
            .dial_ref(generation, dial, target, None, connect_timeout)
            .await
            .map(|proxied| proxied.stream)
    }

    async fn dial_packet(
        &self,
        node: uuid::Uuid,
        target: SocketAddr,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<dyn PacketTransport>> {
        let generation = Arc::clone(&self.generation);
        self.registry
            .dial_udp_transport_runtime(generation, node, target, None, connect_timeout)
            .await
    }

    fn reap_idle(&self) -> usize {
        self.generation.reap_idle_resources()
    }
}

#[async_trait::async_trait]
impl OutboundLifetime for DnsOutbound {
    async fn retire_reusable_state(&self) {
        self.generation.retire_reusable_state().await;
    }

    async fn shutdown(&self) {
        self.generation.shutdown().await;
    }

    fn tasks_failed(&self) -> bool {
        self.generation.tasks_failed()
    }
}

#[async_trait::async_trait]
impl OutboundLifetime for OutboundRuntimeRegistry {
    async fn retire_reusable_state(&self) {
        OutboundRuntimeRegistry::retire_reusable_state(self).await;
    }

    async fn shutdown(&self) {
        OutboundRuntimeRegistry::shutdown(self).await;
    }

    fn tasks_failed(&self) -> bool {
        OutboundRuntimeRegistry::tasks_failed(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proxy::vless::cool;

    fn traffic() -> (OutboundRuntimeRegistry, uuid::Uuid) {
        let mut node = honk_config::node::Node::from_share_link(
            "vless://b5bc10a6-5c72-4fd0-9f62-15c2b9f8a7d3@127.0.0.1:1#n",
        )
        .unwrap();
        node.vless_mut().unwrap().multiplex = honk_config::node::VlessMultiplex::Xray {
            tcp: std::num::NonZeroU16::new(8),
            udp: honk_config::node::VlessUdpMux::SharedTcp,
            udp443: honk_config::node::Udp443Policy::Reject,
        };
        node.id = node.derive_id();
        let id = node.id;
        (OutboundRuntimeRegistry::build(&[node]).unwrap(), id)
    }

    async fn fail_a_task(generation: &OutboundRuntimeRegistry) {
        generation.spawn_background(async { panic!("planted") });
        tokio::time::timeout(Duration::from_secs(1), async {
            while !generation.tasks_failed() {
                generation.reap_idle_resources();
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the planted failure is recorded");
    }

    #[tokio::test]
    async fn the_dns_fork_reaps_fails_and_ends_apart_from_traffic() {
        let (traffic, node) = traffic();
        let registry = Arc::new(ProxyRegistry::default_resolver().unwrap());
        let retired = DnsOutbound::new(Arc::clone(&registry), &traffic).unwrap();
        retired.retire_reusable_state().await;
        assert!(retired.generation.is_shutdown());

        let dns = DnsOutbound::new(registry, &traffic).unwrap();
        let pool = dns
            .generation
            .get(&node)
            .unwrap()
            .vless_shared_cool_pool()
            .unwrap();
        let (client, _peer) = tokio::io::duplex(1 << 16);
        pool.insert(&cool::connect(Box::new(client), 8));
        assert_eq!(dns.reap_idle(), 1);

        fail_a_task(&dns.generation).await;
        assert!(OutboundLifetime::tasks_failed(&dns));
        assert!(!traffic.tasks_failed());
        OutboundLifetime::shutdown(&dns).await;
        assert!(dns.generation.is_shutdown());
        assert!(!traffic.is_shutdown());
    }

    #[tokio::test]
    async fn a_traffic_generation_reports_and_ends_through_its_lifetime() {
        let (generation, _) = traffic();
        let lifetime: &dyn OutboundLifetime = &generation;
        assert!(!lifetime.tasks_failed());
        fail_a_task(&generation).await;
        assert!(lifetime.tasks_failed());
        lifetime.shutdown().await;
        assert!(generation.is_shutdown());
    }
}
