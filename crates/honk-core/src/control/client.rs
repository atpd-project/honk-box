//! Shared command client for state changes that must serialize with reload.

pub use crate::engine::selector::{ControlError, ModeRequest, SelectionRequest, SelectionResult};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

#[derive(Clone)]
pub struct ControlClient {
    sender: mpsc::Sender<super::ControlCommand>,
}

impl ControlClient {
    pub async fn shutdown(&self) -> anyhow::Result<()> {
        self.sender
            .send(super::ControlCommand::Shutdown)
            .await
            .map_err(|_| anyhow::anyhow!("control command owner is unavailable"))
    }
    pub fn new(sender: mpsc::Sender<super::ControlCommand>) -> Self {
        Self { sender }
    }

    pub async fn select(&self, request: SelectionRequest) -> Result<SelectionResult, ControlError> {
        const CONTROL_REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
        let (reply, response) = oneshot::channel();
        self.sender
            .try_send(super::ControlCommand::SetSelector { request, reply })
            .map_err(|_| ControlError::Unavailable)?;
        tokio::time::timeout(CONTROL_REPLY_TIMEOUT, response)
            .await
            .map_err(|_| ControlError::Unavailable)?
            .map_err(|_| ControlError::Unavailable)?
    }

    pub async fn mode(&self, request: ModeRequest) -> Result<crate::mode::ModeState, ControlError> {
        const CONTROL_REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
        let (reply, response) = oneshot::channel();
        self.sender
            .try_send(super::ControlCommand::SetRuntimeMode { request, reply })
            .map_err(|_| ControlError::Unavailable)?;
        tokio::time::timeout(CONTROL_REPLY_TIMEOUT, response)
            .await
            .map_err(|_| ControlError::Unavailable)?
            .map_err(|_| ControlError::Unavailable)?
    }
}

impl super::ControlPlane {
    /// Drive mutations for an embedded engine whose caller owns ingress and shutdown.
    pub async fn serve_control_commands(&mut self) -> anyhow::Result<()> {
        let mut receiver = self
            .lifecycle
            .command_rx
            .take()
            .ok_or_else(|| anyhow::anyhow!("control command receiver is already owned"))?;
        let mut authorizations = honk_provider::subscription::SubscriptionAuthorizations::new(
            &self.core.state.config.read().await.subscriptions,
        )?;
        let drain = Arc::clone(&self.flows.drain_tracker);
        while let Some(command) = receiver.recv().await {
            if !self
                .dispatch_control_command(command, &drain, &mut authorizations)
                .await
            {
                break;
            }
        }
        Ok(())
    }
    pub(super) async fn apply_selector_request(
        &self,
        request: SelectionRequest,
    ) -> Result<SelectionResult, ControlError> {
        let _reload = self.core.reload_lock.lock().await;
        if self.core.observation().is_some() {
            match *self.core.phase.borrow() {
                super::EnginePhase::Running if self.is_datapath_healthy() => {}
                _ => return Err(ControlError::Unavailable),
            }
        }
        self.core.apply_selector_locked(request).await
    }

    pub fn runtime_control(&self) -> Arc<dyn honk_adapter::RuntimeControlPort> {
        Arc::new(ControlPlaneRuntimeControl {
            client: ControlClient::new(self.command_sender()),
            flags: self.datapath_flags_handle(),
        })
    }
}

struct ControlPlaneRuntimeControl {
    client: ControlClient,
    flags: Option<crate::mode::DatapathFlagsHandle>,
}

fn mode_snapshot(state: &crate::mode::ModeState) -> honk_adapter::RuntimeModeSnapshot {
    honk_adapter::RuntimeModeSnapshot {
        mode: state.mode.clone(),
        mode_list: state.modes().to_vec(),
    }
}

#[async_trait::async_trait]
impl honk_adapter::RuntimeControlPort for ControlPlaneRuntimeControl {
    fn runtime_mode(&self) -> Option<honk_adapter::RuntimeModeSnapshot> {
        self.flags
            .as_ref()
            .map(|flags| mode_snapshot(&flags.snapshot()))
    }

    async fn set_runtime_mode(
        &self,
        mode: String,
    ) -> Result<honk_adapter::RuntimeModeSnapshot, honk_adapter::ControlError> {
        self.client
            .mode(ModeRequest::ClashMode(mode))
            .await
            .map(|state| mode_snapshot(&state))
    }

    async fn select_native_group(
        &self,
        group_id: String,
        member_id: String,
        networks: honk_adapter::SelectionNetworkScope,
    ) -> Result<honk_adapter::SelectionResult, honk_adapter::ControlError> {
        self.client
            .select(SelectionRequest::Native {
                group_id,
                member_id,
                networks: crate::engine::selector::selector_networks(networks),
            })
            .await
    }

    async fn clear_group_override(
        &self,
        group_id: String,
        networks: honk_adapter::SelectionNetworkScope,
    ) -> Result<honk_adapter::SelectionResult, honk_adapter::ControlError> {
        self.client
            .select(SelectionRequest::ClearOverride {
                group_id,
                networks: crate::engine::selector::selector_networks(networks),
            })
            .await
    }
}
