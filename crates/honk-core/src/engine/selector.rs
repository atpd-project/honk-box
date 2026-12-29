//! Shared group selector & mode mutation types and locked execution for `EngineCore` and `ControlPlane`.

use honk_group::group::SelectorMember;
use honk_group::group::SelectorNetworks;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnginePhase {
    Starting,
    Running,
    Draining,
    Failed,
}

#[derive(Debug)]
pub enum ModeRequest {
    ClashMode(String),
    #[cfg(feature = "clash_api")]
    ClashSelection(String),
}

#[derive(Debug)]
pub enum SelectionRequest {
    #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
    Name { group: String, member: String },
    Native {
        group_id: String,
        member_id: String,
        networks: SelectorNetworks,
    },
    ClearOverride {
        group_id: String,
        networks: SelectorNetworks,
    },
}

#[derive(Debug)]
pub struct SelectionResult {
    pub revision: u64,
    pub interrupted: bool,
    /// The group is automatic, so the choice is a runtime pin.
    pub overridden: bool,
    /// A cleared group's selections, read under the same reload lock as the
    /// clear so they match `revision`.
    pub selection: Option<serde_json::Value>,
}

#[derive(Clone, Copy, Debug, thiserror::Error)]
pub enum ControlError {
    #[error("resource not found")]
    NotFound,
    #[error("selection is unsupported")]
    Unsupported,
    #[error("a selector has no override to clear")]
    Conflict,
    #[error("control owner is unavailable")]
    Unavailable,
    #[error("transport interruption could not be confirmed")]
    InterruptionFailed,
}

fn native_group_name(
    catalog: &crate::observe::catalog::CatalogIdentity,
    group_id: &str,
) -> Result<String, ControlError> {
    catalog
        .groups
        .iter()
        .find(|(_, id)| **id == group_id)
        .map(|(name, _)| name.clone())
        .ok_or(ControlError::NotFound)
}

fn selection_error(error: honk_group::group::SelectorError) -> ControlError {
    match error {
        honk_group::group::SelectorError::GroupNotFound => ControlError::NotFound,
        honk_group::group::SelectorError::RevisionExhausted => ControlError::Unavailable,
        honk_group::group::SelectorError::IsSelector => ControlError::Conflict,
        _ => ControlError::Unsupported,
    }
}

impl super::EngineCore {
    /// Apply a group selector / override mutation while the caller already holds `reload_lock`.
    pub(crate) async fn apply_selector_locked(
        &self,
        request: SelectionRequest,
    ) -> Result<SelectionResult, ControlError> {
        let config = self.state.config.read().await;
        let manager = self.state.group_manager.read().clone();
        let native = self.state.native.read().clone();
        let (name, member, networks) = match request {
            #[cfg(any(feature = "clash_api", feature = "v2ray_api"))]
            SelectionRequest::Name { group, member } => {
                let selected = manager
                    .selector_member_by_name(&group, &member)
                    .map_err(selection_error)?;
                (group, Some(selected), SelectorNetworks::Both)
            }
            SelectionRequest::Native {
                group_id,
                member_id,
                networks,
            } => {
                let catalog = native
                    .as_ref()
                    .ok_or(ControlError::Unavailable)?
                    .catalog
                    .snapshot();
                let name = native_group_name(&catalog, &group_id)?;
                let selected = manager
                    .group_members(&name)
                    .find_map(|member| match member {
                        honk_group::group::GroupMember::Node(node)
                            if node.id.to_string() == member_id =>
                        {
                            Some(SelectorMember::Node(node.id))
                        }
                        honk_group::group::GroupMember::Group(group)
                            if catalog.groups.get(&group.name) == Some(&member_id) =>
                        {
                            Some(SelectorMember::Group(group.name.clone()))
                        }
                        _ => None,
                    })
                    .ok_or(ControlError::Unsupported)?;
                (name, Some(selected), networks)
            }
            SelectionRequest::ClearOverride { group_id, networks } => {
                let catalog = native
                    .as_ref()
                    .ok_or(ControlError::Unavailable)?
                    .catalog
                    .snapshot();
                let name = native_group_name(&catalog, &group_id)?;
                (name, None, networks)
            }
        };
        let group = config
            .groups()
            .filter(|group| group.name == name)
            .last()
            .ok_or(ControlError::NotFound)?;
        let group_id = group.id.to_string();
        let group_id = if let Some(obs) = &native {
            obs.catalog
                .snapshot()
                .groups
                .get(&name)
                .cloned()
                .ok_or(ControlError::NotFound)?
        } else {
            group_id
        };
        let mut selected = Vec::new();
        if group.interrupt_connections {
            for (network, label) in [
                (honk_group::group::SelectionNetwork::Tcp, "tcp"),
                (honk_group::group::SelectionNetwork::Udp, "udp"),
            ] {
                if networks.contains(network) {
                    selected.push((
                        network,
                        self.connection_tracker
                            .snapshot_group(&group_id, Some(label)),
                    ));
                }
            }
        }
        let overridden = group.policy != honk_config::group::GroupPolicy::Selector;
        let update = match &member {
            Some(member) if overridden => manager.publish_override(&name, member, networks),
            Some(member) => manager.publish_selector_choice(&name, member, networks),
            None => manager.clear_override(&name, networks),
        }
        .map_err(selection_error)?;
        let revision = update.revision;
        let selection = match (&member, &native) {
            (None, Some(obs)) => Some(crate::observe::catalog::runtime_selection(
                &manager,
                &obs.catalog.snapshot(),
                &name,
            )),
            _ => None,
        };
        let changed = update.changed_networks.clone();
        drop(config);
        update.run_callbacks_without_interrupt();
        use futures::StreamExt;
        let mut pending: futures::stream::FuturesUnordered<_> = selected
            .into_iter()
            .filter(|(network, _)| changed.contains(network))
            .flat_map(|(_, connections)| connections)
            .map(|connection| self.connection_tracker.start_close(connection).wait())
            .collect();
        let mut interrupted = false;
        let mut uncertain = false;
        while let Some(outcome) = pending.next().await {
            match outcome {
                crate::connection_tracker::CloseOutcome::Closed => {
                    interrupted = true;
                }
                crate::connection_tracker::CloseOutcome::Gone => {}
                _ => uncertain = true,
            }
        }
        if uncertain {
            return Err(ControlError::InterruptionFailed);
        }
        Ok(SelectionResult {
            revision,
            interrupted,
            overridden,
            selection,
        })
    }

    /// Execute a selector / override mutation through the sole serialized owner (`ControlPlane`
    /// when attached, or `EngineCore`'s daemon mutation tracker in pure userspace).
    pub async fn apply_selector(
        self: &std::sync::Arc<Self>,
        request: SelectionRequest,
    ) -> Result<SelectionResult, ControlError> {
        let tx = self.datapath_executor.read().clone();
        if let Some(tx) = tx {
            let (result, rx) = tokio::sync::oneshot::channel();
            if tx
                .send(super::ControlMutationCommand::SelectGroup { request, result })
                .await
                .is_err()
            {
                return Err(ControlError::Unavailable);
            }
            return rx.await.unwrap_or(Err(ControlError::Unavailable));
        }
        let core = std::sync::Arc::clone(self);
        self.run_daemon_mutation(async move {
            let _reload = core.reload_lock.lock().await;
            if core.state.native.read().is_some() && *core.phase.borrow() != EnginePhase::Running {
                return Err(ControlError::Unavailable);
            }
            core.apply_selector_locked(request).await
        })
        .await
        .unwrap_or(Err(ControlError::Unavailable))
    }
}
