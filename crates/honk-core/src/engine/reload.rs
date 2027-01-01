//! Transactional reload, subscription rebasing/merge, and shared fingerprint predicates.
use super::build::{PrevGeneration, build_generation, servable_dns, with_tailnet_nodes};
use super::{ControlMutationCommand, EngineCore};
use crate::box_runtime::PreparedBoxReload;
use crate::reload_policy::{groups_changed, normalize_reload_metadata};
use honk_adapter::{PostCommitReport, ReloadOutcome};
use honk_config::{
    Config,
    diagnostic::{DetailedDiagnostic, DiagnosticSources, SafeValue, SettingPath},
    error::{DetailedConfigError, ErrorCategory},
    node::Node,
};
use honk_dns::{forwarder::HostsSourceSet, routing::DnsRouter};
use honk_provider::config_diagnostics::DiagnosticUpdate;
use honk_provider::subscription::{
    SubscriptionMergeReply, drop_nodes_published_elsewhere, same_subscription_fetch_identity,
};
use honk_router::{Router, SharedMatchers};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak, atomic::Ordering};
use tracing::{debug, info, warn};
pub fn effective_config_unchanged(current: &Config, candidate: &mut Config) -> bool {
    normalize_reload_metadata(current, candidate);
    current.log == candidate.log
        && current.inbounds == candidate.inbounds
        && current.nodes().eq(candidate.nodes())
        && current.groups().eq(candidate.groups())
        && current.endpoints == candidate.endpoints
        && current.subscriptions == candidate.subscriptions
        && current.routing == candidate.routing
        && current.dns == candidate.dns
        && current.experimental == candidate.experimental
        && current.http_clients == candidate.http_clients
        && current.services == candidate.services
        && current.certificate_providers == candidate.certificate_providers
        && current.certificate == candidate.certificate
        && current.ntp == candidate.ntp
        && current.network_namespaces == candidate.network_namespaces
}

pub(crate) fn declaring_sources_replaced(current: &Config, candidate: &Config) -> bool {
    current
        .subscriptions
        .iter()
        .zip(&candidate.subscriptions)
        .any(|(c, n)| match (&c.source, &n.source) {
            (Some(c), Some(n)) => !c.0.same_source(&n.0),
            (c, n) => c.is_some() != n.is_some(),
        })
}

pub(crate) fn dns_routing_state_reusable(current: &Config, candidate: &Config) -> bool {
    !candidate.dns.routing.request.uses_preferred_by()
        && current.dns.routing == candidate.dns.routing
        && current.dns.fixed_domain_ttl == candidate.dns.fixed_domain_ttl
        && current.dns.default_reject_rcode == candidate.dns.default_reject_rcode
        && current.routing.rule_set == candidate.routing.rule_set
}

pub(crate) fn subscription_nodes_unchanged(
    current: &Config,
    subscription_id: uuid::Uuid,
    candidate: &mut [Node],
) -> bool {
    let existing = || {
        current
            .nodes()
            .filter(|n| n.subscription_id == Some(subscription_id))
    };
    if existing().count() != candidate.len() {
        return false;
    }
    let unchanged = existing().zip(candidate.iter_mut()).all(|(prev, node)| {
        let (c, u) = (node.created_at, node.updated_at);
        (node.created_at, node.updated_at) = (prev.created_at, prev.updated_at);
        let ok = prev == node;
        (node.created_at, node.updated_at) = (c, u);
        ok
    });
    if unchanged {
        for (prev, node) in existing().zip(candidate) {
            (node.created_at, node.updated_at) = (prev.created_at, prev.updated_at);
        }
    }
    unchanged
}

pub(crate) fn routing_state_reusable(current: &Config, candidate: &Config) -> bool {
    current.routing == candidate.routing
        && current.ebpf_inbound().dial_mode == candidate.ebpf_inbound().dial_mode
        && current
            .groups()
            .map(|g| &g.name)
            .eq(candidate.groups().map(|g| &g.name))
}

pub(crate) fn routing_policy_changed(
    current: &Config,
    candidate: &Config,
    survives: impl Fn(&uuid::Uuid) -> bool,
) -> bool {
    current.routing != candidate.routing
        || current.ebpf_inbound().dial_mode != candidate.ebpf_inbound().dial_mode
        || groups_changed(&current.groups_vec(), &candidate.groups_vec(), survives)
}

/// Preserves in-memory subscription nodes and IDs when fetch identity and `override_dialer` match.
pub fn rebase_subscription_nodes(current: &Config, candidate: &mut Config) -> HashSet<uuid::Uuid> {
    let (mut static_nodes, mut candidate_sub_nodes, mut remaining) = (
        Vec::with_capacity(candidate.node_count()),
        HashMap::<uuid::Uuid, Vec<Node>>::new(),
        Vec::with_capacity(candidate.outbounds.len()),
    );
    for item in std::mem::take(&mut candidate.outbounds) {
        match item {
            honk_config::OutboundItem::Node(node) => match node.subscription_id {
                Some(id) => candidate_sub_nodes.entry(id).or_default().push(*node),
                None => static_nodes.push(*node),
            },
            group => remaining.push(group),
        }
    }
    candidate.outbounds = remaining;
    let (mut matched, mut retained) = (HashSet::new(), HashSet::new());
    for sub in candidate.subscriptions.iter_mut().filter(|s| s.enabled) {
        let candidate_id = sub.id;
        if let Some(prev) = current
            .subscriptions
            .iter()
            .find(|p| same_subscription_fetch_identity(p, sub) && !matched.contains(&p.id))
        {
            matched.insert(prev.id);
            sub.id = prev.id;
            let same_dialer = prev.override_dialer == sub.override_dialer;
            let cur: Vec<_> = current
                .nodes()
                .filter(|n| same_dialer && n.subscription_id == Some(prev.id))
                .cloned()
                .collect();
            if !cur.is_empty() {
                retained.insert(prev.id);
                static_nodes.extend(cur);
                continue;
            }
        }
        if let Some(mut nodes) = candidate_sub_nodes.remove(&candidate_id) {
            for node in &mut nodes {
                node.subscription_id = Some(sub.id);
            }
            static_nodes.extend(nodes);
        }
    }
    candidate.extend_nodes(static_nodes);
    retained
}

pub(crate) fn config_with_subscription_nodes(
    current: &Config,
    subscription_id: uuid::Uuid,
    mut nodes: Vec<Node>,
) -> Result<Config, DetailedConfigError> {
    if nodes.is_empty() {
        return Ok(current.clone());
    }
    let has_chain = nodes.iter().any(|n| n.chain_hops().is_some());
    if has_chain {
        let prior: HashMap<_, _> = current
            .nodes()
            .filter(|n| n.subscription_id == Some(subscription_id))
            .filter_map(|n| Some(((n.name.as_str(), n.chain_hops()?), n.id)))
            .collect();
        for node in &mut nodes {
            if let Some(hops) = node.chain_hops() {
                node.id = prior
                    .get(&(node.name.as_str(), hops))
                    .copied()
                    .unwrap_or_default();
            }
        }
    }
    let mut config = current.clone();
    let mut preserve = has_chain || config.groups().any(|g| g.exit.is_some());
    config.retain_nodes(|n| {
        preserve = preserve || n.chain_hops().is_some();
        n.subscription_id != Some(subscription_id)
    });
    config.extend_nodes(nodes);
    config.assemble(|groups, nodes, subs| {
        let live: HashSet<_> = nodes.iter().map(|n| n.id).collect();
        for g in &mut *groups {
            g.nodes.retain(|id| live.contains(id));
        }
        if preserve {
            honk_config::resolve_programmatic_groups(groups, nodes, subs);
        } else {
            honk_config::resolve_group_filters(groups, nodes, subs);
        }
    })
}

pub(crate) fn prepare_subscription_nodes(
    current: &Config,
    subscription_id: uuid::Uuid,
    mut nodes: Vec<Node>,
) -> Result<Vec<Node>, DetailedConfigError> {
    honk_config::node::validate_partial_node_collection(&nodes)?;
    if let Some(i) = nodes
        .iter()
        .position(|n| n.subscription_id.is_some_and(|p| p != subscription_id))
    {
        let mut err = cfg_err(
            "invalid-subscription-provenance",
            "nodes",
            "subscription node provenance does not match the authorized provider",
        );
        err.diagnostic.setting = SettingPath::new("nodes").index(i + 1);
        err.diagnostic.value = SafeValue::Ordinal(i + 1);
        err.diagnostic.entry_index = Some(i + 1);
        return Err(err);
    }
    for node in &mut nodes {
        if node.subscription_id.is_none() {
            node.subscription_id = Some(subscription_id);
        }
    }
    drop_nodes_published_elsewhere(
        &current.nodes_vec(),
        &current.subscriptions,
        subscription_id,
        &mut nodes,
    );
    Ok(nodes)
}

pub(crate) fn stage_subscription_merge(
    current: &Config,
    subscription_id: uuid::Uuid,
    nodes: Vec<Node>,
    mut diagnostics: Vec<DetailedDiagnostic>,
) -> Result<(Config, DiagnosticUpdate, bool), DetailedConfigError> {
    let next_cfg = config_with_subscription_nodes(current, subscription_id, nodes)?;
    if let Some(sub) = current
        .subscriptions
        .iter()
        .find(|s| s.id == subscription_id)
    {
        honk_provider::config_diagnostics::declare_provider_diagnostics(sub, &mut diagnostics);
    }
    let update = DiagnosticUpdate::ReplaceProvider {
        id: subscription_id,
        diagnostics,
    };
    let mut sub_nodes: Vec<_> = next_cfg
        .nodes()
        .filter(|n| n.subscription_id == Some(subscription_id))
        .cloned()
        .collect();
    let unchanged = subscription_nodes_unchanged(current, subscription_id, &mut sub_nodes);
    Ok((next_cfg, update, unchanged))
}

fn cfg_err(code: &'static str, setting: &'static str, msg: impl ToString) -> DetailedConfigError {
    DetailedConfigError::new(
        ErrorCategory::Validation,
        code,
        DiagnosticSources::new(None).root(),
        SettingPath::new(setting),
        msg.to_string(),
    )
}

fn reject_merge(code: &'static str) -> SubscriptionMergeReply {
    SubscriptionMergeReply {
        outcome: ReloadOutcome::Rejected,
        node_count: 0,
        authorized: Vec::new(),
        rejection: Some(code),
    }
}

impl EngineCore {
    pub async fn reload_config(
        self: &Arc<Self>,
        config: Config,
        diagnostics: Vec<DetailedDiagnostic>,
    ) -> Result<ReloadOutcome, DetailedConfigError> {
        let remote = config.clone();
        let remote_diags = diagnostics.clone();
        self.dispatch_mutation(
            |result| ControlMutationCommand::ReloadConfig {
                config: Box::new(remote),
                diagnostics: remote_diags,
                result,
            },
            move |core| async move { core.reload_config_local(config, diagnostics).await },
            |msg| Err(cfg_err("engine-unavailable", "config", msg)),
        )
        .await
    }
    pub async fn reload_and_persist<E>(
        &self,
        candidate: Config,
        persist: impl FnOnce() -> Result<(), E>,
    ) -> Result<Result<ReloadOutcome, E>, DetailedConfigError> {
        let _reload = self.reload_lock.lock().await;
        let previous = self.state.config.read().await.as_ref().clone();
        let outcome = self.reload_config_locked(candidate, Vec::new()).await?;
        if let Err(err) = persist() {
            if let Err(rb) = self.reload_config_locked(previous, Vec::new()).await {
                tracing::error!(error = %rb, "rollback after persist failure failed");
            }
            return Ok(Err(err));
        }
        Ok(Ok(outcome))
    }
    async fn reload_config_local(
        &self,
        candidate: Config,
        diagnostics: Vec<DetailedDiagnostic>,
    ) -> Result<ReloadOutcome, DetailedConfigError> {
        let _reload = self.reload_lock.lock().await;
        self.reload_config_locked(candidate, diagnostics).await
    }
    async fn reload_config_locked(
        &self,
        candidate: Config,
        mut diagnostics: Vec<DetailedDiagnostic>,
    ) -> Result<ReloadOutcome, DetailedConfigError> {
        let current_cfg = Arc::clone(&*self.state.config.read().await);
        let mut next_cfg = with_tailnet_nodes(&candidate);
        let retained = rebase_subscription_nodes(&current_cfg, &mut next_cfg);
        normalize_reload_metadata(&current_cfg, &mut next_cfg);
        if let Some(f) = crate::reload_policy::restart_required_fields(&current_cfg, &next_cfg)
            .into_iter()
            .next()
        {
            return Err(cfg_err("restart-required", f.path, f.message));
        }
        let source = diagnostics
            .first()
            .map_or_else(|| DiagnosticSources::new(None).root(), |d| d.source.clone());
        next_cfg = next_cfg.assemble(honk_config::resolve_group_filters)?;
        if !next_cfg.awaiting_subscription_body() {
            next_cfg.reject_unknown_routing_targets(&source)?;
        } else {
            next_cfg.sync_unresolved_routing_target_warnings(&source, true, &mut diagnostics);
        }
        if self.state.has_ebpf_inbound {
            next_cfg.validate_s1_slot_limit(&source)?;
        }
        next_cfg.dns.resolved_client_subnet = current_cfg.dns.resolved_client_subnet;
        honk_dns::ecs::resolve_client_subnet(&mut next_cfg.dns).await;
        let declared = next_cfg
            .subscriptions
            .iter()
            .filter(|s| retained.contains(&s.id))
            .filter_map(|s| Some((s.id, s.source.as_ref()?.0.clone())))
            .collect();
        self.commit_candidate_locked(
            current_cfg,
            next_cfg,
            DiagnosticUpdate::Rebase {
                static_diagnostics: diagnostics,
                retained_provider_ids: retained.clone(),
                declared,
            },
            true,
            Some(retained),
            None,
        )
        .await
    }
    pub async fn merge_authorized_subscription(
        self: &Arc<Self>,
        subscription_id: uuid::Uuid,
        revision: u64,
        nodes: Vec<Node>,
        diagnostics: Vec<DetailedDiagnostic>,
    ) -> SubscriptionMergeReply {
        let remote_nodes = nodes.clone();
        let remote_diags = diagnostics.clone();
        self.dispatch_mutation(
            |result| ControlMutationCommand::MergeAuthorizedSubscription {
                subscription_id,
                revision,
                nodes: remote_nodes,
                diagnostics: remote_diags,
                result,
            },
            move |core| async move {
                core.merge_subscription_local(subscription_id, revision, nodes, diagnostics)
                    .await
            },
            |_| reject_merge("engine_unavailable"),
        )
        .await
    }
    async fn merge_subscription_local(
        &self,
        subscription_id: uuid::Uuid,
        revision: u64,
        nodes: Vec<Node>,
        diagnostics: Vec<DetailedDiagnostic>,
    ) -> SubscriptionMergeReply {
        let _reload = self.reload_lock.lock().await;
        let rejected = |error: DetailedConfigError| {
            let code = error.diagnostic.code;
            warn!(%subscription_id, code, %error, "Subscription merge rejected; keeping active nodes");
            reject_merge(code)
        };
        if !self
            .subscriptions
            .authorizations
            .lock()
            .authorizes(subscription_id, revision)
        {
            debug!(%subscription_id, revision, "discarding stale subscription refresh");
            return reject_merge("provider_replaced");
        }
        let current_cfg = Arc::clone(&*self.state.config.read().await);
        let nodes = match prepare_subscription_nodes(&current_cfg, subscription_id, nodes) {
            Ok(n) => n,
            Err(e) => return rejected(e),
        };
        let node_count = nodes.len();
        let authorized = || self.committed_subscriptions(&current_cfg.subscriptions);
        if nodes.is_empty() {
            return SubscriptionMergeReply {
                outcome: ReloadOutcome::Noop {
                    generation: self.generation(),
                },
                node_count: 0,
                authorized: authorized(),
                rejection: None,
            };
        }
        let (mut next_cfg, update, unchanged) =
            match stage_subscription_merge(&current_cfg, subscription_id, nodes, diagnostics) {
                Ok(staged) => staged,
                Err(e) => return rejected(e),
            };
        if unchanged && !self.has_reload_degradation() {
            self.subscriptions.delivered.lock().insert(subscription_id);
            self.diagnostics.write().buckets.apply(update);
            return SubscriptionMergeReply {
                outcome: ReloadOutcome::Noop {
                    generation: self.generation(),
                },
                node_count,
                authorized: authorized(),
                rejection: None,
            };
        }
        honk_dns::ecs::resolve_client_subnet(&mut next_cfg.dns).await;
        match self
            .commit_candidate_locked(
                current_cfg,
                next_cfg,
                update,
                false,
                None,
                Some(subscription_id),
            )
            .await
        {
            Ok(outcome) => SubscriptionMergeReply {
                outcome,
                node_count,
                authorized: self
                    .committed_subscriptions(&self.state.config.read().await.subscriptions),
                rejection: None,
            },
            Err(err) => rejected(err),
        }
    }
    async fn commit_candidate_locked(
        &self,
        current_cfg: Arc<Config>,
        mut next_cfg: Config,
        diagnostic_update: DiagnosticUpdate,
        replaces_sources: bool,
        retained_providers: Option<HashSet<uuid::Uuid>>,
        delivered_provider: Option<uuid::Uuid>,
    ) -> Result<ReloadOutcome, DetailedConfigError> {
        let current_router = self.state.router.read().await.clone();
        let box_rt = self.box_runtime.read().as_ref().and_then(Weak::upgrade);
        let degraded = box_rt
            .as_ref()
            .is_some_and(|rt| rt.has_reload_degradation());
        let current_dns_fwd = self.dns.provider.current().forwarder().clone();
        let rule_sets_unchanged = current_router.rule_set_fingerprint()
            == honk_router::rule_set_files_fingerprint(&next_cfg.routing.rule_set);
        // C2: Never take the Noop fast path while any reloadable component is degraded.
        if !degraded
            && rule_sets_unchanged
            && effective_config_unchanged(&current_cfg, &mut next_cfg)
            && HostsSourceSet::probe_fingerprint(&next_cfg.dns)
                .ok()
                .zip(current_dns_fwd.policy_id())
                .is_some_and(|(fp, p)| p.matches_artifacts(&fp))
        {
            let router_guard = self.state.router.write().await;
            let mut config_guard = self.state.config.write().await;
            let mode_pub = self
                .state
                .mode_controller
                .prepare_publication(replaces_sources)
                .await;
            let (group_guard, runtime_guard, endpoints_guard) = (
                self.state.group_manager.read(),
                self.state.runtime_registry.read(),
                self.state.endpoints.read(),
            );
            let mut published_guard = self.state.published_view.write();
            let generation = self.generation();
            let mode_failed = mode_pub.commit().is_err();
            if declaring_sources_replaced(&current_cfg, &next_cfg) {
                *config_guard = Arc::new(next_cfg);
                self.publish_sync_view(
                    &mut published_guard,
                    Arc::clone(&config_guard),
                    router_guard.clone(),
                    Arc::clone(&group_guard),
                    Arc::clone(&runtime_guard),
                    Arc::clone(&endpoints_guard),
                    generation,
                );
            }
            self.commit_metadata_locked(
                &current_cfg,
                &config_guard,
                replaces_sources,
                None,
                delivered_provider,
                None,
                diagnostic_update,
            );
            return Ok(if mode_failed {
                ReloadOutcome::CommittedDegraded { generation }
            } else {
                ReloadOutcome::Noop { generation }
            });
        }
        let next_bootstrap = crate::resolve_bootstrap_resolver(&next_cfg).map_err(|e| {
            cfg_err(
                "invalid-default-domain-resolver",
                "route.default_domain_resolver",
                e,
            )
        })?;
        // Phase 1: Prepare reloadable BoxRuntime components; roll back on any later failure (N3).
        let mut prepared_box: Option<PreparedBoxReload> = match &box_rt {
            Some(rt) => Some(
                rt.prepare_reload(&current_cfg, &next_cfg)
                    .await
                    .map_err(|e| cfg_err("reload-prepare-failed", "config", e))?,
            ),
            None => None,
        };
        let modes = self.state.mode_controller.snapshot().modes().to_vec();
        #[cfg(feature = "tailscale")]
        let ts = self.tailscale.read().clone();
        let native_obs = self.state.native.read().clone();
        let built = build_generation(
            &next_cfg,
            self.state.has_ebpf_inbound,
            &modes,
            self.resource_budget,
            &self.alive_set,
            &self.proxy_registry,
            &self.dns.cache,
            &self.dns.socket_budget,
            Some(PrevGeneration {
                cfg: &current_cfg,
                router: &current_router,
                dns_router: current_dns_fwd.routing_snapshot(),
                groups: Arc::clone(&self.state.group_manager.read()),
                runtimes: Arc::clone(&self.state.runtime_registry.read()),
                hosts: current_dns_fwd.hosts_snapshot(),
                rule_sets_unchanged,
                generation: self.generation(),
                #[cfg(feature = "tailscale")]
                tailscale: ts,
                native: native_obs.as_ref(),
            }),
        )
        .map_err(|e| cfg_err("reload-build-failed", "config", e));
        let b = match built {
            Ok(b) => b,
            Err(err) => {
                if let Some(prep) = prepared_box.take() {
                    prep.rollback().await;
                }
                return Err(err);
            }
        };
        let old_runtimes = b
            .old_runtimes
            .expect("prev generation supplies old_runtimes");
        let policy_changed = !rule_sets_unchanged
            || routing_policy_changed(&current_cfg, &next_cfg, |id| {
                b.runtimes.dials_like(&old_runtimes, id)
            });
        // Phase 3: Strict lock order 1 -> 2 -> 3 -> 6 -> 9 -> 10 -> 11, zero .await under 6..=11.
        let mut router_guard = self.state.router.write().await;
        let mut config_guard = self.state.config.write().await;
        let mode_pub = self
            .state
            .mode_controller
            .prepare_publication(replaces_sources)
            .await;
        let next_cfg_arc = Arc::new(next_cfg);
        let mode_reset_failed = {
            let mut group_guard = self.state.group_manager.write();
            let mut runtime_guard = self.state.runtime_registry.write();
            let endpoints_guard = self.state.endpoints.write();
            let mut published_guard = self.state.published_view.write();
            let prev_gen = self.generation.swap(b.generation, Ordering::Relaxed);
            if let Some(identity) = &b.prepared_catalog {
                b.dns_runtime.bind_flow_catalog(Arc::clone(identity));
            }
            self.dns
                .provider
                .prepare_publication(b.dns_runtime)
                .commit();
            self.state
                .dns_service
                .reverse
                .set_enabled(next_cfg_arc.dns.reverse_mapping);
            *self.dns.pool.write() = b.dns_pool;
            *runtime_guard = Arc::clone(&b.runtimes);
            old_runtimes.mark_moved_out(b.reused_ids);
            b.runtimes.activate_background_dial_admission();
            if let Some(db) = self.cache_db() {
                b.groups.set_persist_callback(Some(Arc::new(move |g, n, m| {
                    db.save_network_selector(g, n, m)
                })));
            }
            if let Some(target) = self.quic_score_target() {
                target.set_needed(crate::control::probers::needs_quic_probe(&next_cfg_arc));
            }
            self.wire_generation(
                &next_cfg_arc,
                &b.cfg_nodes,
                &b.cfg_groups,
                &b.groups,
                &b.runtimes,
            );
            b.groups.publish_score_membership();
            *router_guard = b.router.clone();
            *config_guard = Arc::clone(&next_cfg_arc);
            *group_guard = Arc::clone(&b.groups);
            self.commit_metadata_locked(
                &current_cfg,
                &next_cfg_arc,
                replaces_sources,
                retained_providers,
                delivered_provider,
                Some(b.generation),
                diagnostic_update,
            );
            if let (Some(native), Some(identity)) = (&native_obs, b.prepared_catalog) {
                native.committed(identity, prev_gen, b.generation);
            }
            let mode_reset_failed = mode_pub.commit().is_err();
            self.publish_sync_view(
                &mut published_guard,
                Arc::clone(&next_cfg_arc),
                b.router,
                Arc::clone(&b.groups),
                Arc::clone(&b.runtimes),
                Arc::clone(&endpoints_guard),
                b.generation,
            );
            mode_reset_failed
        };
        let post_box_task = prepared_box.take().and_then(PreparedBoxReload::commit);
        drop((config_guard, router_guard));
        // Phase 4: Async post-commit reconciliation outside all locks.
        honk_transport::bootstrap::set_global(next_bootstrap);
        let post_report = match post_box_task {
            Some(task) => task.await,
            None => PostCommitReport::default(),
        };
        let closed = self
            .connection_tracker
            .close_after_reload(policy_changed, |d| {
                d.hops()
                    .iter()
                    .all(|id| b.runtimes.dials_like(&old_runtimes, id))
            });
        if closed != 0 {
            info!(
                policy_changed,
                closed, "Closing connections the new configuration no longer covers"
            );
        }
        old_runtimes.begin_retirement();
        self.connection_pool
            .retire_generation(old_runtimes.generation());
        let supervisor_handle = self.subscriptions.supervisor_handle.read().clone();
        if let Some(handle) = supervisor_handle
            && let Err(error) = handle
                .reconcile(self.committed_subscriptions(&next_cfg_arc.subscriptions))
                .await
        {
            warn!(%error, "subscription supervisor reconcile failed after reload");
        }
        Ok(
            if mode_reset_failed || !post_report.degradations.is_empty() {
                ReloadOutcome::CommittedDegraded {
                    generation: b.generation,
                }
            } else {
                ReloadOutcome::Committed {
                    generation: b.generation,
                }
            },
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn commit_metadata_locked(
        &self,
        current_cfg: &Config,
        next_cfg: &Config,
        replaces_sources: bool,
        retained_providers: Option<HashSet<uuid::Uuid>>,
        delivered_provider: Option<uuid::Uuid>,
        sync_generation: Option<u64>,
        diagnostic_update: DiagnosticUpdate,
    ) {
        if replaces_sources {
            // D1: SubscriptionAuthorizations::publish uses same_worker_spec verbatim.
            self.subscriptions
                .authorizations
                .lock()
                .publish(&current_cfg.subscriptions, &next_cfg.subscriptions);
        }
        let mut delivered = self.subscriptions.delivered.lock();
        if let Some(retained) = retained_providers {
            delivered.retain(|id| retained.contains(id));
        }
        if let Some(id) = delivered_provider {
            delivered.insert(id);
        }
        drop(delivered);
        let mut diags = self.diagnostics.write();
        diags.buckets.apply(diagnostic_update);
        if let Some(generation) = sync_generation {
            diags.generation = generation;
            let source = diags
                .buckets
                .static_diagnostics
                .first()
                .map_or_else(|| DiagnosticSources::new(None).root(), |d| d.source.clone());
            next_cfg.sync_unresolved_routing_target_warnings(
                &source,
                next_cfg.awaiting_subscription_body(),
                &mut diags.buckets.static_diagnostics,
            );
        }
    }
    /// Validates `candidate` without applying it; returns `Ok(false)` if a remote rule_set lacks a local cache.
    pub async fn check_config(&self, candidate: &Config) -> anyhow::Result<bool> {
        let _ = crate::resolve_bootstrap_resolver(candidate)?;
        if let Some(cert) = &candidate.certificate {
            honk_transport::tls::configured_roots(cert)?;
        }
        let current_cfg = Arc::clone(&*self.state.config.read().await);
        let mut merged = with_tailnet_nodes(candidate);
        let _ = rebase_subscription_nodes(&current_cfg, &mut merged);
        if !merged.awaiting_subscription_body() {
            merged.reject_unknown_routing_targets(&DiagnosticSources::new(None).root())?;
        }
        let _ = honk_config::node::bind_node_collection(&mut merged.nodes_vec())?;
        for set in &mut merged.routing.rule_set {
            if !set.kind.eq_ignore_ascii_case("remote") {
                continue;
            }
            let Some(known) = current_cfg
                .routing
                .rule_set
                .iter()
                .find(|k| k.tag == set.tag && k.url == set.url && !k.path.is_empty())
            else {
                return Ok(false);
            };
            set.path.clone_from(&known.path);
            set.initial_path.clear();
        }
        let modes = self.state.mode_controller.snapshot().modes().to_vec();
        let mut shared = SharedMatchers::default();
        Router::from_config_sharing(&merged.routing_for_router(), &modes, &mut shared)?;
        DnsRouter::new_sharing(
            &servable_dns(&merged, self.state.has_ebpf_inbound),
            &modes,
            &mut shared,
        )?;
        Ok(true)
    }
}
