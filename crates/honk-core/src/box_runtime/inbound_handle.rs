//! Cycle-free inbound handle and factory traits shared across `BoxRuntime` and platform datapaths.

use std::sync::Arc;

use honk_adapter::InboundRouter;
use honk_config::inbound::InboundConfig;

/// Generic lifecycle handle for a prepared inbound (socket, TUN, or singleton eBPF datapath).
#[async_trait::async_trait]
pub trait InboundHandle: Send + Sync {
    fn tag(&self) -> &str;
    fn kind(&self) -> &'static str;
    /// Finish opening the inbound and publish its status into `router`.
    async fn open(&self, router: &Arc<dyn InboundRouter>) -> anyhow::Result<()>;
    /// Drain active work prior to reverse `close()` (may run outside the 10s close cap).
    async fn pre_close_drain(&self, fatal: bool) -> anyhow::Result<()>;
    /// Release remaining resources idempotently.
    async fn close(&self) -> anyhow::Result<()>;
}

/// Platform factory that constructs and prepares a specialized inbound (e.g. singleton eBPF).
#[async_trait::async_trait]
pub trait InboundFactory: Send + Sync {
    async fn create_and_prepare(
        &self,
        cfg: &InboundConfig,
        router: &Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Arc<dyn InboundHandle>>;

    /// Prepare the platform control plane when no `ebpf` inbound is configured
    /// (Linux gateway `userspace_only` mode). Default returns `Ok(None)`.
    async fn prepare_control_fallback(
        &self,
        _router: &Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Option<Arc<dyn InboundHandle>>> {
        Ok(None)
    }
}
