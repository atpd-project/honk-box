//! Shared configuration activation; native HTTP only projects its typed completion.

mod operator;
pub use honk_config::accepted::*;
pub use honk_config::digest::{digest, encode_digest};
pub use operator::load_operator_config;
pub use operator::{admit_operator_config, load_operator_config_captured};

use honk_config::{Config, diagnostic::DetailedDiagnostic};
use tokio::sync::{mpsc, oneshot};

#[cfg(all(unix, feature = "ebpf"))]
use crate::control::{ControlCommand, ReloadReply};
use honk_adapter::ReloadOutcome;
#[cfg(all(unix, feature = "ebpf"))]
use honk_provider::subscription::SubscriptionSupervisorHandle;
use std::sync::Arc;

pub struct ActivationRequest {
    pub candidate: Config,
    pub diagnostics: Vec<DetailedDiagnostic>,
    pub sources: Option<SourceUpdate>,
    pub expected_group_revision: Option<String>,
    pub deferred_provider: Option<uuid::Uuid>,
}

pub enum PendingActivation {
    #[cfg(all(unix, feature = "ebpf"))]
    ControlPlane {
        reply: oneshot::Receiver<ReloadReply>,
        deferred_provider: Option<uuid::Uuid>,
    },
    Engine {
        reply: oneshot::Receiver<Result<ReloadOutcome, honk_config::error::DetailedConfigError>>,
    },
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

enum ActivationBackend {
    #[cfg(all(unix, feature = "ebpf"))]
    ControlPlane {
        commands: mpsc::Sender<ControlCommand>,
        subscriptions: SubscriptionSupervisorHandle,
        request_id: u64,
    },
    Engine {
        core: Arc<crate::engine::EngineCore>,
    },
}

pub struct Activation {
    backend: ActivationBackend,
}

impl Activation {
    #[cfg(all(unix, feature = "ebpf"))]
    pub fn new(
        commands: mpsc::Sender<ControlCommand>,
        subscriptions: SubscriptionSupervisorHandle,
    ) -> Self {
        Self {
            backend: ActivationBackend::ControlPlane {
                commands,
                subscriptions,
                request_id: 0,
            },
        }
    }

    pub fn from_engine(core: Arc<crate::engine::EngineCore>) -> Self {
        Self {
            backend: ActivationBackend::Engine { core },
        }
    }

    pub async fn dispatch(
        &mut self,
        request: ActivationRequest,
    ) -> Result<PendingActivation, ActivationFailure> {
        match &mut self.backend {
            #[cfg(all(unix, feature = "ebpf"))]
            ActivationBackend::ControlPlane {
                commands,
                request_id,
                ..
            } => {
                *request_id += 1;
                let (result, reply) = oneshot::channel();
                commands
                    .send(ControlCommand::ReloadConfig {
                        request_id: *request_id,
                        config: Box::new(request.candidate),
                        diagnostics: request.diagnostics,
                        result,
                        sources: request.sources.map(Arc::new),
                        expected_group_revision: request.expected_group_revision,
                    })
                    .await
                    .map_err(|_| ActivationFailure::EngineUnavailable)?;
                Ok(PendingActivation::ControlPlane {
                    reply,
                    deferred_provider: request.deferred_provider,
                })
            }
            ActivationBackend::Engine { core } => {
                let core = Arc::clone(core);
                let (tx, rx) = oneshot::channel();
                tokio::spawn(async move {
                    let sources = request.sources;
                    let mut candidate = request.candidate;
                    let prepared = async {
                        crate::box_runtime::admit_compiled_features(&candidate)?;
                        honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut candidate)
                            .await
                    }
                    .await;
                    let res = match prepared {
                        Ok(()) => core
                            .reload_config(candidate, request.diagnostics)
                            .await
                            .inspect_err(|error| tracing::warn!(%error, "reload rejected")),
                        Err(error) => {
                            tracing::warn!(%error, "reload rejected: failed to prepare");
                            Ok(ReloadOutcome::Rejected)
                        }
                    };
                    if let Ok(outcome) = res
                        && let Some(generation) = outcome.generation()
                        && let Some(obs) = core.observation()
                    {
                        if let Some(update) = sources {
                            let prepared = obs.sources.prepare_accept(&update);
                            obs.sources.accept(prepared, generation);
                        }
                        let cfg = Arc::clone(&core.view().config);
                        obs.sources.generation_committed(
                            &crate::observe::catalog::revision_for(&cfg),
                            generation,
                        );
                    }
                    let _ = tx.send(res);
                });
                Ok(PendingActivation::Engine { reply: rx })
            }
        }
    }

    pub async fn complete(&self, pending: PendingActivation) -> ActivationCompletion {
        match (&self.backend, pending) {
            #[cfg(all(unix, feature = "ebpf"))]
            (
                ActivationBackend::ControlPlane {
                    commands,
                    subscriptions,
                    ..
                },
                PendingActivation::ControlPlane {
                    reply,
                    deferred_provider,
                },
            ) => {
                let reply = reply.await.map_err(|_| ActivationFailure::Unconfirmed)?;
                if reply.outcome.accepted() {
                    let reconciliation = match deferred_provider {
                        Some(provider) => {
                            subscriptions
                                .reconcile_managed(reply.authorized, provider)
                                .await
                        }
                        None => subscriptions.reconcile(reply.authorized).await,
                    };
                    if reconciliation.is_err() {
                        let _ = commands.send(ControlCommand::Shutdown).await;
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
            (ActivationBackend::Engine { .. }, PendingActivation::Engine { reply }) => {
                let outcome = reply
                    .await
                    .map_err(|_| ActivationFailure::Unconfirmed)?
                    .map_err(|_| ActivationFailure::Rejected)?;
                match outcome {
                    ReloadOutcome::Rejected => Err(ActivationFailure::Rejected),
                    ReloadOutcome::CommittedDegraded { generation } => {
                        Err(ActivationFailure::Degraded(generation))
                    }
                    outcome => Ok(outcome),
                }
            }
            #[cfg(all(unix, feature = "ebpf"))]
            _ => Err(ActivationFailure::EngineUnavailable),
        }
    }

    pub async fn activate(&mut self, request: ActivationRequest) -> ActivationCompletion {
        let pending = self.dispatch(request).await?;
        self.complete(pending).await
    }
}

/// Read, validate, synthesize CLI TUN options, check compiled features, and prepare remote rule sets for a file reload.
pub async fn load_and_prepare_file_reload(
    path: &std::path::Path,
    cli_tun: Option<&honk_config::inbound::CliTunOptions>,
    check_placeholders: bool,
) -> anyhow::Result<Config> {
    let path_str = path
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("config path is not valid UTF-8: {}", path.display()))?;
    if check_placeholders {
        let raw = std::fs::read_to_string(path)?;
        honk_adapter::refuse_placeholder(&raw).map_err(|msg| anyhow::anyhow!(msg))?;
    }
    let mut new_cfg = Config::from_file(path_str)?;
    honk_config::inbound::synthesize_cli_tun(&mut new_cfg, cli_tun)?;
    crate::box_runtime::admit_compiled_features(&new_cfg)?;
    honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut new_cfg).await?;
    Ok(new_cfg)
}
