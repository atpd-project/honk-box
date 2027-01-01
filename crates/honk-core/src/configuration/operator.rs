//! What this build of the engine admits from an operator, at startup and through the control APIs.

use std::path::Path;

use honk_adapter::activation::OperatorConfigPort;
use honk_config::Config;
use honk_config::diagnostic::{DetailedDiagnostic, SettingPath, SourceRef, finish_attempt};
use honk_config::error::{DetailedConfigError, ErrorCategory};
use honk_config::reload_policy::{LogFiles, RestartField, StartupDowngrades};

use super::SourceUpdate;
use honk_provider::subscription;

pub struct OperatorConfig;

impl OperatorConfigPort for OperatorConfig {
    fn admit(
        &self,
        config: Config,
        source: SourceRef,
        diagnostics: &mut Vec<DetailedDiagnostic>,
    ) -> Result<Config, DetailedConfigError> {
        config.append_diagnostics(source.clone(), diagnostics);
        let result = config.validate_detailed().and_then(|()| {
            subscription::validate_subscription_ids(&config.subscriptions).map_err(|_| {
                DetailedConfigError::new(
                    ErrorCategory::Validation,
                    "invalid-subscription-id",
                    source.clone(),
                    SettingPath::new("subscriptions").field("id"),
                    "subscription IDs must be non-nil and unique",
                )
            })?;
            crate::box_runtime::admit_clash_api(&config).map_err(|error| {
                DetailedConfigError::new(
                    ErrorCategory::Validation,
                    "feature-not-included",
                    source.clone(),
                    SettingPath::new("experimental").field("clash_api"),
                    error.to_string(),
                )
            })
        });
        let result = result.map_err(|mut error| {
            error.diagnostic.source = source.clone();
            error
        });
        let config = finish_attempt(result.map(|()| config), diagnostics)?;
        config.append_unresolved_routing_target_warnings(&source, true, diagnostics);
        Ok(config)
    }

    #[cfg(all(unix, feature = "ebpf"))]
    fn restart_required(
        &self,
        active: &Config,
        candidate: &Config,
        log_files: &LogFiles,
        startup_downgrades: &StartupDowngrades,
    ) -> Vec<RestartField> {
        crate::control::restart_required_fields(active, candidate, log_files, startup_downgrades)
    }

    #[cfg(not(all(unix, feature = "ebpf")))]
    fn restart_required(
        &self,
        active: &Config,
        candidate: &Config,
        _log_files: &LogFiles,
        _startup_downgrades: &StartupDowngrades,
    ) -> Vec<RestartField> {
        crate::reload_policy::restart_required_fields(active, candidate)
    }
}

pub fn load_operator_config(
    path: &str,
    diagnostics: &mut Vec<DetailedDiagnostic>,
) -> Result<Config, DetailedConfigError> {
    OperatorConfig.load(path, diagnostics)
}

pub fn load_operator_config_captured(
    path: &Path,
    diagnostics: &mut Vec<DetailedDiagnostic>,
) -> Result<(Config, Option<SourceUpdate>), DetailedConfigError> {
    OperatorConfig.load_captured(path, diagnostics)
}
