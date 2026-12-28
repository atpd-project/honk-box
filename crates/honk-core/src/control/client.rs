//! Shared command client for state changes that must serialize with reload.

#[cfg(any(feature = "native_api", feature = "clash_api"))]
pub use crate::engine::selector::{ControlError, ModeRequest, SelectionRequest, SelectionResult};
use std::sync::Arc;
use tokio::sync::mpsc;
#[cfg(any(feature = "native_api", feature = "clash_api"))]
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

    #[cfg(any(feature = "native_api", feature = "clash_api"))]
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

    #[cfg(any(feature = "native_api", feature = "clash_api"))]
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
            .command_rx
            .take()
            .ok_or_else(|| anyhow::anyhow!("control command receiver is already owned"))?;
        let mut authorizations = honk_provider::subscription::SubscriptionAuthorizations::new(
            &self.config.read().await.subscriptions,
        )?;
        let drain = Arc::clone(&self.drain_tracker);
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
    #[cfg(any(feature = "native_api", feature = "clash_api"))]
    pub(super) async fn apply_selector_request(
        &self,
        request: SelectionRequest,
    ) -> Result<SelectionResult, ControlError> {
        let _reload = self.reload_lock.lock().await;
        #[cfg(feature = "native_api")]
        if self.native.is_some() {
            match self.phase.as_ref().map(|phase| *phase.borrow()) {
                Some(super::EnginePhase::Running) if self.is_datapath_healthy() => {}
                _ => return Err(ControlError::Unavailable),
            }
        }
        self.core.apply_selector_locked(request).await
    }
}
