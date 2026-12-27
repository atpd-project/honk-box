//! Shared configuration activation; native HTTP only projects its typed completion.

#[cfg(feature = "native_api")]
mod accepted;
#[cfg(feature = "native_api")]
pub use accepted::*;
mod operator;
pub use operator::load_operator_config;
#[cfg(feature = "native_api")]
pub use operator::{admit_operator_config, load_operator_config_captured};

use honk_config::{Config, diagnostic::DetailedDiagnostic};
use tokio::sync::{mpsc, oneshot};

#[cfg(unix)]
use crate::control::{ControlCommand, ReloadReply};
use honk_adapter::ReloadOutcome;
#[cfg(unix)]
use honk_provider::subscription::SubscriptionSupervisorHandle;

pub struct ActivationRequest {
    pub candidate: Config,
    pub diagnostics: Vec<DetailedDiagnostic>,
    #[cfg(feature = "native_api")]
    pub sources: Option<SourceUpdate>,
    #[cfg(feature = "native_api")]
    pub expected_group_revision: Option<String>,
    #[cfg(feature = "native_api")]
    pub deferred_provider: Option<uuid::Uuid>,
}

#[cfg(unix)]
pub struct PendingActivation {
    reply: oneshot::Receiver<ReloadReply>,
    #[cfg(feature = "native_api")]
    deferred_provider: Option<uuid::Uuid>,
}

#[derive(Clone, Copy, Debug)]
pub enum ActivationFailure {
    EngineUnavailable,
    Unconfirmed,
    Rejected,
    Degraded(u64),
    Reconciliation(Option<u64>),
}

pub type ActivationCompletion = Result<ReloadOutcome, ActivationFailure>;

/// Receives the outcome of a requested reload.
pub type ReloadAnswer = oneshot::Sender<ActivationCompletion>;

/// Reloads the running configuration file as SIGHUP does, and reports the outcome.
#[derive(Clone)]
pub struct ReloadRequester {
    config: Option<std::path::PathBuf>,
    requests: mpsc::Sender<ReloadAnswer>,
}

impl ReloadRequester {
    /// `config` is `None` if the running file is a merged copy, which no reload updates.
    pub fn new(config: Option<std::path::PathBuf>) -> (Self, mpsc::Receiver<ReloadAnswer>) {
        let (requests, receiver) = mpsc::channel(1);
        (Self { config, requests }, receiver)
    }

    pub fn config(&self) -> Option<&std::path::Path> {
        self.config.as_deref()
    }

    pub async fn reload(&self) -> ActivationCompletion {
        let (answer, completion) = oneshot::channel();
        self.requests
            .send(answer)
            .await
            .map_err(|_| ActivationFailure::EngineUnavailable)?;
        completion
            .await
            .unwrap_or(Err(ActivationFailure::Unconfirmed))
    }
}

#[cfg(unix)]
pub struct Activation {
    commands: mpsc::Sender<ControlCommand>,
    subscriptions: SubscriptionSupervisorHandle,
    request_id: u64,
}

#[cfg(unix)]
impl Activation {
    pub fn new(
        commands: mpsc::Sender<ControlCommand>,
        subscriptions: SubscriptionSupervisorHandle,
    ) -> Self {
        Self {
            commands,
            subscriptions,
            request_id: 0,
        }
    }

    pub async fn dispatch(
        &mut self,
        request: ActivationRequest,
    ) -> Result<PendingActivation, ActivationFailure> {
        self.request_id += 1;
        let (result, reply) = oneshot::channel();
        self.commands
            .send(ControlCommand::ReloadConfig {
                request_id: self.request_id,
                config: Box::new(request.candidate),
                diagnostics: request.diagnostics,
                result,
                #[cfg(feature = "native_api")]
                sources: request.sources.map(std::sync::Arc::new),
                #[cfg(feature = "native_api")]
                expected_group_revision: request.expected_group_revision,
            })
            .await
            .map_err(|_| ActivationFailure::EngineUnavailable)?;
        Ok(PendingActivation {
            reply,
            #[cfg(feature = "native_api")]
            deferred_provider: request.deferred_provider,
        })
    }

    pub async fn complete(&self, pending: PendingActivation) -> ActivationCompletion {
        let reply = pending
            .reply
            .await
            .map_err(|_| ActivationFailure::Unconfirmed)?;
        if reply.outcome.accepted() {
            #[cfg(feature = "native_api")]
            let reconciliation = match pending.deferred_provider {
                Some(provider) => {
                    self.subscriptions
                        .reconcile_managed(reply.authorized, provider)
                        .await
                }
                None => self.subscriptions.reconcile(reply.authorized).await,
            };
            #[cfg(not(feature = "native_api"))]
            let reconciliation = self.subscriptions.reconcile(reply.authorized).await;
            if reconciliation.is_err() {
                let _ = self.commands.send(ControlCommand::Shutdown).await;
                return Err(ActivationFailure::Reconciliation(
                    reply.outcome.generation(),
                ));
            }
        }
        match reply.outcome {
            ReloadOutcome::Rejected => Err(ActivationFailure::Rejected),
            ReloadOutcome::CommittedDegraded { generation } => {
                Err(ActivationFailure::Degraded(generation))
            }
            outcome => Ok(outcome),
        }
    }

    pub async fn activate(&mut self, request: ActivationRequest) -> ActivationCompletion {
        let pending = self.dispatch(request).await?;
        self.complete(pending).await
    }
}

#[cfg(feature = "native_api")]
pub use crate::digest::{digest, encode_digest};
