//! RFC 9484 CONNECT-IP (MASQUE) outbound trait adapter delegating to `honk-proto-masque`.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use honk_config::node::Node;

use super::{
    PacketOutbound, PacketTransport, ProbeableOutbound, ProxyStream, TcpOutbound, WarmRequirement,
    WarmableOutbound,
};

#[cfg(feature = "wireguard")]
pub use honk_proto_masque::MasqueRuntime;

/// Stub MASQUE runtime when the `wireguard` feature is disabled.
#[cfg(not(feature = "wireguard"))]
#[derive(Debug)]
pub struct MasqueRuntime;

#[cfg(not(feature = "wireguard"))]
impl MasqueRuntime {
    pub fn from_node(_node: &Node) -> Self {
        Self
    }
    pub fn retire(&self) {}
    pub fn shutdown(&self) {}
    pub async fn close(&self) {}
    pub fn live_session_count(&self) -> usize {
        0
    }
    pub fn is_ready(&self) -> bool {
        false
    }
}

/// MASQUE (`CONNECT-IP`, RFC 9484) outbound handler supporting TCP and UDP.
#[derive(Default)]
pub struct MasqueHandler;

impl MasqueHandler {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl TcpOutbound for MasqueHandler {
    async fn dial(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        #[cfg(feature = "wireguard")]
        {
            honk_proto_masque::dial_ephemeral(node, target, target_domain, connect_timeout).await
        }
        #[cfg(not(feature = "wireguard"))]
        {
            let _ = (node, target, target_domain, connect_timeout);
            anyhow::bail!(
                "masque is not included in this build (shares the wireguard feature for the netstack/Noise engine), rebuild with --features wireguard"
            )
        }
    }

    async fn dial_runtime(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        #[cfg(feature = "wireguard")]
        {
            if let crate::runtime::ProtocolRuntime::Masque(masque_rt) = &runtime.runtime {
                return masque_rt.dial(target, target_domain, connect_timeout).await;
            }
        }
        self.dial(
            runtime.node.as_ref(),
            target,
            target_domain,
            connect_timeout,
        )
        .await
    }
}

#[async_trait]
impl PacketOutbound for MasqueHandler {
    async fn dial_udp_transport(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<dyn PacketTransport>> {
        #[cfg(feature = "wireguard")]
        {
            honk_proto_masque::dial_udp_ephemeral(node, target, target_domain, connect_timeout)
                .await
        }
        #[cfg(not(feature = "wireguard"))]
        {
            let _ = (node, target, target_domain, connect_timeout);
            anyhow::bail!(
                "masque is not included in this build (shares the wireguard feature for the netstack/Noise engine), rebuild with --features wireguard"
            )
        }
    }

    async fn dial_udp_transport_runtime(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<Arc<dyn PacketTransport>> {
        #[cfg(feature = "wireguard")]
        {
            if let crate::runtime::ProtocolRuntime::Masque(masque_rt) = &runtime.runtime {
                return masque_rt
                    .dial_udp(target, target_domain, connect_timeout)
                    .await;
            }
        }
        self.dial_udp_transport(
            runtime.node.as_ref(),
            target,
            target_domain,
            connect_timeout,
        )
        .await
    }
}

#[async_trait]
impl WarmableOutbound for MasqueHandler {
    async fn warm(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        connect_timeout: Duration,
        _requirement: WarmRequirement,
    ) -> anyhow::Result<()> {
        #[cfg(feature = "wireguard")]
        {
            if let crate::runtime::ProtocolRuntime::Masque(masque_rt) = &runtime.runtime {
                return masque_rt.warm(connect_timeout).await;
            }
            let _ = connect_timeout;
            Ok(())
        }
        #[cfg(not(feature = "wireguard"))]
        {
            let _ = (runtime, connect_timeout);
            anyhow::bail!(
                "masque is not included in this build (shares the wireguard feature for the netstack/Noise engine), rebuild with --features wireguard"
            )
        }
    }
}

#[async_trait]
impl ProbeableOutbound for MasqueHandler {
    async fn test_connectivity(&self, node: &Node) -> bool {
        #[cfg(feature = "wireguard")]
        {
            honk_proto_masque::test_connectivity(node).await
        }
        #[cfg(not(feature = "wireguard"))]
        {
            let _ = node;
            false
        }
    }
}
