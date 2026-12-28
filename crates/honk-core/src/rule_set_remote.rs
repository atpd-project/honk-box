//! Remote `sing-box` rule-set fetcher and background updater bridge.
//!
//! The implementation lives in [`honk_provider::rule_set_remote`]; this thin
//! module adapts the background updater's reload callback to
//! [`crate::control::ControlCommand`].

#[cfg(all(unix, feature = "ebpf"))]
use honk_adapter::ReloadOutcome;
#[cfg(all(unix, feature = "ebpf"))]
use honk_provider::download_route::SharedOutbounds;
#[cfg(all(unix, feature = "ebpf"))]
use honk_provider::rule_set_remote::RuleSetReloadResult;
#[cfg(all(unix, feature = "ebpf"))]
use tokio::sync::mpsc;
#[cfg(all(unix, feature = "ebpf"))]
use tracing::{info, warn};

#[cfg(all(unix, feature = "ebpf"))]
use crate::control::ControlCommand;

/// Spawn the background rule-set updater task backed by `honk_provider`,
/// forwarding updates into the control plane via `ControlCommand::ReloadConfig`.
#[cfg(all(unix, feature = "ebpf"))]
pub(crate) fn spawn_rule_set_updater(
    outbounds: SharedOutbounds,
    cmd_tx: mpsc::Sender<ControlCommand>,
) -> tokio::task::JoinHandle<()> {
    let closed_tx = cmd_tx.clone();
    honk_provider::rule_set_remote::spawn_rule_set_updater(
        outbounds,
        move || closed_tx.is_closed(),
        move |request_id, latest_cfg| {
            let cmd_tx = cmd_tx.clone();
            async move {
                let (tx, rx) = tokio::sync::oneshot::channel();
                let cmd = ControlCommand::ReloadConfig {
                    request_id,
                    config: Box::new(latest_cfg),
                    diagnostics: Vec::new(),
                    #[cfg(feature = "native_api")]
                    sources: None,
                    #[cfg(feature = "native_api")]
                    expected_group_revision: None,
                    result: tx,
                };
                if cmd_tx.send(cmd).await.is_err() {
                    return RuleSetReloadResult::Closed;
                }
                match rx.await {
                    Ok(reply) => {
                        if reply.outcome == ReloadOutcome::Rejected {
                            warn!(
                                outcome = ?reply.outcome,
                                "rule-set update reload rejected; will retry on next updater tick"
                            );
                            RuleSetReloadResult::Retry
                        } else {
                            info!(outcome = ?reply.outcome, "reloaded runtime after rule-set update");
                            RuleSetReloadResult::Applied
                        }
                    }
                    Err(_) => RuleSetReloadResult::Closed,
                }
            }
        },
    )
}
