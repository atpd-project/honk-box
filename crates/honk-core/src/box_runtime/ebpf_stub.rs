//! Cross-platform stub rejecting explicit `ebpf` inbounds on non-eBPF builds.

use honk_adapter::{Lifecycle, StartStage};

pub struct EbpfInboundStub;

#[async_trait::async_trait]
impl Lifecycle for EbpfInboundStub {
    fn name(&self) -> &str {
        "ebpf_inbound"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage == StartStage::Initialize {
            anyhow::bail!("eBPF inbound is not included in this build");
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        Ok(())
    }
}
