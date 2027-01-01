//! How a control API admits an operator's configuration and activates it in the engine.

use std::path::Path;
use std::pin::Pin;

use async_trait::async_trait;
use honk_config::Config;
use honk_config::accepted::SourceUpdate;
use honk_config::diagnostic::{DetailedDiagnostic, DiagnosticSources, SourceRef};
use honk_config::error::DetailedConfigError;
use honk_config::reload_policy::{LogFiles, RestartField, StartupDowngrades};
use honk_config::sources::{LoadedConfig, SourceLimits};
use tokio::sync::oneshot;

use crate::ReloadOutcome;

pub struct ActivationRequest {
    pub candidate: Config,
    pub diagnostics: Vec<DetailedDiagnostic>,
    pub sources: Option<SourceUpdate>,
    pub expected_group_revision: Option<String>,
    pub deferred_provider: Option<uuid::Uuid>,
}

#[derive(Clone, Copy, Debug)]
pub enum ActivationFailure {
    EngineUnavailable,
    /// The engine stopped before it answered: whether the candidate took effect is unknown.
    Unconfirmed,
    Rejected,
    Degraded(u64),
    Reconciliation(Option<u64>),
}

pub type ActivationCompletion = Result<ReloadOutcome, ActivationFailure>;

/// Receives the outcome of a requested reload.
pub type ReloadAnswer = oneshot::Sender<ActivationCompletion>;

/// The rest of an activation the engine took. It runs only while awaited: subscription workers
/// are reconciled after the engine answers, by whoever awaits it. Dropping it before it completes
/// can stop the engine or leave the workers unreconciled.
pub type PendingActivation = Pin<Box<dyn Future<Output = ActivationCompletion> + Send>>;

/// Activates candidates in the running engine.
#[async_trait]
pub trait ActivationPort: Send + Sync {
    /// Hands `request` to the engine. `Ok` means the engine took it, not that it succeeded.
    async fn dispatch(
        &mut self,
        request: ActivationRequest,
    ) -> Result<PendingActivation, ActivationFailure>;

    async fn activate(&mut self, request: ActivationRequest) -> ActivationCompletion {
        self.dispatch(request).await?.await
    }
}

/// What this build of the engine admits from an operator through the gateway and the native API.
pub trait OperatorConfigPort: Send + Sync {
    /// Validates a parsed configuration, and appends what the operator should know about it.
    fn admit(
        &self,
        config: Config,
        source: SourceRef,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Config, DetailedConfigError>;

    /// The settings `candidate` changes that only a restart applies.
    fn restart_required(
        &self,
        active: &Config,
        candidate: &Config,
        log_files: &LogFiles,
        startup_downgrades: &StartupDowngrades,
    ) -> Vec<RestartField>;

    fn load(
        &self,
        path: &str,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Config, DetailedConfigError> {
        let start = diagnostics.len();
        // The file loader already owns parse failures; only validation finishes here.
        let config = Config::from_file_with_detailed_diagnostics(path, diagnostics)?;
        let source = diagnostics.get(start).map_or_else(
            || DiagnosticSources::new(Some(path.into())).root(),
            |diagnostic| diagnostic.source.sources().root(),
        );
        self.admit(config, source, diagnostics)
    }

    /// As [`Self::load`], with the source tree of a JSON configuration.
    fn load_captured(
        &self,
        path: &Path,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<(Config, Option<SourceUpdate>), DetailedConfigError> {
        if !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            return self
                .load(path.to_str().unwrap_or(""), diagnostics)
                .map(|config| (config, None));
        }
        let start = diagnostics.len();
        let LoadedConfig { config, sources } = match Config::from_json_file_with_sources(
            path,
            &std::collections::HashMap::new(),
            SourceLimits::default(),
            diagnostics,
        ) {
            Ok(loaded) => loaded,
            Err(captured_error) => {
                diagnostics.truncate(start);
                let config = self.load(path.to_str().unwrap_or(""), diagnostics)?;
                if config.experimental.native_api.config_write {
                    return Err(captured_error);
                }
                return Ok((config, None));
            }
        };
        let config = self.admit(config, sources[0].source.clone(), diagnostics)?;
        Ok((
            config,
            Some(SourceUpdate {
                sources,
                dependencies: Vec::new(),
            }),
        ))
    }
}
