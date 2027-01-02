use super::*;
use honk_provider::config_diagnostics::DiagnosticUpdate;

#[cfg(test)]
pub(in crate::control) struct PreDnsPublicationHookGuard<'a> {
    hook: &'a parking_lot::Mutex<Option<PreDnsPublicationHook>>,
}

#[cfg(test)]
impl Drop for PreDnsPublicationHookGuard<'_> {
    fn drop(&mut self) {
        self.hook.lock().take();
    }
}

pub use crate::engine::reload::rebase_subscription_nodes;

struct BoxReloadGuard(Option<crate::box_runtime::PreparedBoxReload>);

impl BoxReloadGuard {
    fn new(prepared: Option<crate::box_runtime::PreparedBoxReload>) -> Self {
        Self(prepared)
    }
    fn commit(mut self) -> Option<honk_adapter::PostCommitTask> {
        self.0
            .take()
            .and_then(crate::box_runtime::PreparedBoxReload::commit)
    }
    async fn rollback(mut self) {
        if let Some(prepared) = self.0.take() {
            prepared.rollback().await;
        }
    }
}

impl Drop for BoxReloadGuard {
    fn drop(&mut self) {
        debug_assert!(
            self.0.is_none(),
            "PreparedBoxReload dropped without commit() or rollback()"
        );
    }
}

impl ControlPlane {
    #[cfg(test)]
    pub(in crate::control) fn set_pre_dns_publication_hook(
        &self,
        hook: impl FnOnce(&Arc<GroupManager>) + Send + 'static,
    ) -> PreDnsPublicationHookGuard<'_> {
        *self.routing.pre_dns_publication_hook.lock() = Some(Box::new(hook));
        PreDnsPublicationHookGuard {
            hook: &self.routing.pre_dns_publication_hook,
        }
    }
    /// Atomically publish a rebuilt router, config, group manager, outbound
    /// runtime generation, DNS runtime, and exact eBPF routing plan. Build
    /// failures leave the current generation untouched; an eBPF publication
    /// failure retains the active plan without replay. SIGHUP,
    /// subscription merges, and public callers share this serialized path.
    pub(in crate::control) async fn apply_runtime_config(
        &self,
        mut new_config: Config,
        diagnostics: honk_provider::config_diagnostics::DiagnosticBuckets,
        drain: &DrainTracker,
    ) -> ReloadOutcome {
        let _reload = self.core.reload_lock.lock().await;
        // The previous subnet only lets ECS log a change rather than every re-resolution.
        new_config.dns.resolved_client_subnet = self
            .core
            .state
            .config
            .read()
            .await
            .dns
            .resolved_client_subnet;
        honk_dns::ecs::resolve_client_subnet(&mut new_config.dns).await;
        let update = DiagnosticUpdate::Replace(diagnostics);
        match Box::pin(
            self.apply_resolved_runtime_config_locked(new_config, drain, update, None, None),
        )
        .await
        {
            Ok(applied) => {
                crate::reclaim_memory();
                applied
            }
            Err(error) => {
                crate::report_runtime_admission_error(&error);
                ReloadOutcome::Rejected
            }
        }
    }
    pub(in crate::control) async fn apply_sighup_config(
        &self,
        mut new_config: Config,
        mut diagnostics: Vec<honk_config::diagnostic::DetailedDiagnostic>,
        drain: &DrainTracker,
        authorizations: &mut honk_provider::subscription::SubscriptionAuthorizations,
        sources: Option<&crate::configuration::SourceUpdate>,
        expected_group_revision: Option<&str>,
    ) -> Result<ReloadOutcome, honk_config::error::DetailedConfigError> {
        let _reload = self.core.reload_lock.lock().await;
        if let Some(expected) = expected_group_revision
            && self
                .lifecycle
                .configuration
                .as_ref()
                .and_then(|configuration| configuration.revision())
                .as_deref()
                != Some(expected)
        {
            return Ok(ReloadOutcome::Rejected);
        }
        let current_guard = self.core.state.config.read().await;
        let current = Arc::clone(&current_guard);
        let retained_providers = rebase_subscription_nodes(&current, &mut new_config);
        drop(current_guard);
        let source = diagnostics.first().map_or_else(
            || honk_config::diagnostic::DiagnosticSources::new(None).root(),
            |d| d.source.clone(),
        );
        if !new_config.awaiting_subscription_body() {
            new_config.reject_unknown_routing_targets(&source)?;
        } else {
            new_config.sync_unresolved_routing_target_warnings(&source, true, &mut diagnostics);
        }
        // The previous subnet only lets ECS log a change rather than every re-resolution.
        new_config.dns.resolved_client_subnet = current.dns.resolved_client_subnet;
        honk_dns::ecs::resolve_client_subnet(&mut new_config.dns).await;
        let declared = new_config
            .subscriptions
            .iter()
            .filter(|subscription| retained_providers.contains(&subscription.id))
            .filter_map(|subscription| {
                Some((subscription.id, subscription.source.as_ref()?.0.clone()))
            })
            .collect();
        let result = Box::pin(self.apply_resolved_runtime_config_locked(
            new_config,
            drain,
            DiagnosticUpdate::Rebase {
                static_diagnostics: diagnostics,
                retained_provider_ids: retained_providers,
                declared,
            },
            Some(authorizations),
            sources,
        ))
        .await;
        if result.is_ok() {
            crate::reclaim_memory();
        }
        result
    }

    /// Validate and publish an explicit runtime configuration through the serialized
    /// transaction used by SIGHUP and subscription refreshes.
    ///
    /// Operator-document restrictions apply here, not to provider nodes admitted by
    /// subscription merges. Direct callers cannot reconcile process-owned workers;
    /// use SIGHUP to add, remove, or change subscription worker specifications.
    ///
    /// The supplied diagnostics are the candidate's full provenance and replace
    /// the active provenance only when the candidate is committed.
    pub async fn reload_runtime_config(
        &self,
        new_config: Config,
        diagnostics: honk_provider::config_diagnostics::DiagnosticBuckets,
    ) -> bool {
        // A candidate equal to the admitted active configuration has already
        // passed exactly these checks; re-deriving 512 node identities on an
        // identical SIGHUP is the cost the reload benchmark guards against.
        let unchanged = *self.core.state.config.read().await.as_ref() == new_config;
        if !unchanged && let Err(error) = new_config.validate_detailed() {
            crate::report_runtime_admission_error(&error);
            return false;
        }
        let drain = Arc::clone(&self.flows.drain_tracker);
        self.apply_runtime_config(new_config, diagnostics, &drain)
            .await
            .accepted()
    }

    pub(in crate::control) async fn apply_resolved_runtime_config_locked(
        &self,
        mut new_config: Config,
        drain: &DrainTracker,
        diagnostic_update: DiagnosticUpdate,
        authorizations: Option<&mut honk_provider::subscription::SubscriptionAuthorizations>,
        sources: Option<&crate::configuration::SourceUpdate>,
    ) -> Result<ReloadOutcome, honk_config::error::DetailedConfigError> {
        if let Err(error) = self
            .datapath
            .ebpf
            .read()
            .await
            .validate_runtime_config(&new_config)
        {
            warn!(%error, "reload rejected: unsupported datapath configuration");
            return Ok(ReloadOutcome::Rejected);
        }
        let native = self.core.observation();
        let _reloading = native
            .as_deref()
            .map(crate::observe::Observation::begin_reload);
        let replaces_sources = matches!(
            &diagnostic_update,
            DiagnosticUpdate::Replace(_) | DiagnosticUpdate::Rebase { .. }
        );
        if let DiagnosticUpdate::Replace(buckets) = &diagnostic_update
            && buckets.providers.len() > 1
        {
            let mut provider_ids =
                std::collections::HashSet::with_capacity(buckets.providers.len());
            if buckets
                .providers
                .iter()
                .any(|(id, _)| !provider_ids.insert(*id))
            {
                warn!("reload rejected: duplicate provider diagnostic buckets");
                return Ok(ReloadOutcome::Rejected);
            }
        }
        if let Err(error) =
            honk_provider::subscription::validate_subscription_ids(&new_config.subscriptions)
        {
            warn!(%error, "reload rejected: invalid subscription ids");
            return Ok(ReloadOutcome::Rejected);
        }
        self.diagnostics.startup_downgrades.apply(&mut new_config);
        let current_router = self.core.state.router.read().await.clone();
        let current_config = self.core.state.config.read().await.clone();
        let admitted_udp_check_dns = self.core.alive_set.admitted_udp_check_dns();
        let admitted_udp_check_dns = admitted_udp_check_dns.as_deref();
        let udp_recovery_unchanged =
            admitted_udp_check_dns == new_config.runtime().udp_check_dns.as_deref();
        let prepared_sources = sources.and_then(|sources| {
            self.lifecycle
                .configuration
                .as_ref()
                .map(|configuration| configuration.prepare_accept(sources))
        });
        if authorizations.is_none()
            && !honk_provider::subscription::same_subscription_worker_set(
                &current_config.subscriptions,
                &new_config.subscriptions,
            )
        {
            warn!("reload rejected: subscription worker changes require the control command path");
            return Ok(ReloadOutcome::Rejected);
        }
        // Equality covers the private chain binding as well as the public node ID.
        let (old_plan, manager_matches_config) = {
            let active = self.routing.active_routing_plan.read();
            (
                Arc::clone(&active.plan),
                active.manager_matches(&current_config),
            )
        };
        if new_config != *current_config.as_ref()
            || !udp_recovery_unchanged
            || !manager_matches_config
        {
            match &diagnostic_update {
                DiagnosticUpdate::Rebase { .. } => {
                    new_config = new_config.assemble(honk_config::resolve_group_filters)?;
                }
                DiagnosticUpdate::Replace(_)
                    if new_config.nodes().any(|node| node.chain_hops().is_some()) =>
                {
                    new_config = new_config.assemble(honk_config::resolve_programmatic_groups)?;
                }
                DiagnosticUpdate::Replace(_)
                | DiagnosticUpdate::Preserve
                | DiagnosticUpdate::ReplaceProvider { .. } => {
                    new_config.validate_assembled()?;
                }
            }
        }

        let config_unchanged = effective_config_unchanged(current_config.as_ref(), &mut new_config);
        let new_config_groups = new_config.groups_vec();
        let group_slots_reusable = plan_matches_effective_slots(&old_plan, &new_config);
        let prepare_manager = |config: &Config| {
            let score = self.core.state.group_manager.read().score_state();
            Arc::new(GroupManager::with_alive_set_and_score_state(
                &config.groups_vec(),
                &config.nodes_vec(),
                Some(Arc::clone(&self.core.alive_set)),
                score,
            ))
        };
        let mut prewritten_manager = None;
        let mut uncommitted_composition = false;
        if config_unchanged && group_slots_reusable && !manager_matches_config {
            // The public config handle may have been edited without rebuilding a manager.
            let manager = prepare_manager(&new_config);
            let capable = routing_matcher::ActiveRoutingPlan::composition(&old_plan, |name| {
                manager.group_can_compose_udp(name)
            });
            uncommitted_composition = self
                .routing
                .active_routing_plan
                .read()
                .needs_udp_publication(&capable);
            prewritten_manager = Some(manager);
        }
        let prepared_catalog = native
            .as_ref()
            .map(|native| native.catalog.prepare(&new_config));
        let current_dns_forwarder = self.dns.dns_controller.forwarder();
        let current_dns_router = current_dns_forwarder.routing_snapshot();
        let box_rt = self.core.box_runtime();
        let box_reload_degraded = box_rt
            .as_ref()
            .is_some_and(|rt| rt.has_reload_degradation());
        if !box_reload_degraded
            && config_unchanged
            && udp_recovery_unchanged
            && group_slots_reusable
            && !uncommitted_composition
            && self.is_datapath_healthy()
        {
            let rule_set_fingerprint =
                honk_router::rule_set_files_fingerprint(&new_config.routing.rule_set);
            let hosts_fingerprint =
                match honk_dns::forwarder::HostsSourceSet::probe_fingerprint(&new_config.dns) {
                    Ok(fingerprint) => fingerprint,
                    Err(error) => {
                        warn!(%error, "Failed to fingerprint DNS hosts snapshot");
                        self.stop_reload_rejection_if_healthy(drain);
                        return Ok(ReloadOutcome::Rejected);
                    }
                };
            let mut config = self.core.state.config.write().await;
            if Arc::ptr_eq(&config, &current_config)
                && current_router.rule_set_fingerprint() == rule_set_fingerprint
                && current_dns_forwarder
                    .policy_id()
                    .is_some_and(|policy| policy.matches_artifacts(&hosts_fingerprint))
                && !self
                    .routing
                    .active_routing_plan
                    .read()
                    .rebind_requires_commit()
            {
                if let Some(prepared) = &prepared_sources
                    && self
                        .lifecycle
                        .configuration
                        .as_ref()
                        .is_some_and(|configuration| !configuration.can_accept(prepared))
                {
                    return Ok(ReloadOutcome::Rejected);
                }
                if replaces_sources && let Some(flags) = &self.datapath.datapath_flags {
                    let mut mode = flags.publication().await;
                    let mut backend = self.datapath.ebpf.write().await;
                    if let Err(error) = mode.reset_for_activation(backend.as_mut()) {
                        warn!(%error, "reload rejected: runtime mode reset failed");
                        return Ok(ReloadOutcome::Rejected);
                    }
                }
                let generation = self.core.diagnostics.read().generation;
                if !matches!(&diagnostic_update, DiagnosticUpdate::Preserve) {
                    let mut active_diagnostics = self.core.diagnostics.write();
                    active_diagnostics.buckets.apply(diagnostic_update);
                    sync_active_routing_target_warnings(&config, &mut active_diagnostics.buckets);
                    if let Some(native) = &native {
                        native
                            .catalog
                            .install_prepared(prepared_catalog.expect("native candidate catalog"));
                    }
                }
                if let Some(configuration) = &self.lifecycle.configuration {
                    if let Some(prepared) = prepared_sources {
                        configuration.accept(prepared, generation);
                    } else if replaces_sources {
                        configuration.invalidate();
                    }
                }
                if let Some(owner) = &self.diagnostics.native_owner
                    && replaces_sources
                {
                    owner.activate(&new_config);
                }
                let sources_replaced =
                    declaring_sources_replaced(current_config.as_ref(), &new_config);
                if sources_replaced {
                    *config = Arc::new(new_config);
                }
                if sources_replaced || !manager_matches_config {
                    self.routing
                        .active_routing_plan
                        .write()
                        .note_manager_config(&config);
                }
                let group_manager = self.core.state.group_manager.read().clone();
                if sources_replaced || !manager_matches_config {
                    let runtime_guard = self.core.state.runtime_registry.read();
                    let endpoints_guard = self.core.state.endpoints.read();
                    let mut published_guard = self.core.state.published_view.write();
                    self.core.publish_sync_view(
                        &mut published_guard,
                        Arc::clone(&config),
                        current_router.clone(),
                        Arc::clone(&group_manager),
                        Arc::clone(&runtime_guard),
                        Arc::clone(&endpoints_guard),
                        generation,
                    );
                }
                let cleared: Vec<_> = config
                    .groups()
                    // An unpinned group needs no write lock or update; this keeps the
                    // identical reload allocation-free.
                    .filter(|group| {
                        [
                            honk_group::group::SelectionNetwork::Tcp,
                            honk_group::group::SelectionNetwork::Udp,
                        ]
                        .into_iter()
                        .any(|network| group_manager.has_override(&group.name, network))
                    })
                    .filter_map(|group| {
                        group_manager
                            .clear_override(&group.name, honk_group::group::SelectorNetworks::Both)
                            .ok()
                    })
                    .collect();
                drop(config);
                for update in cleared {
                    update.run_callbacks_without_interrupt();
                }
                info!(message = "Configuration unchanged — retaining active runtime generation");
                return Ok(ReloadOutcome::Noop { generation });
            }
        }
        let restart_required =
            if current_config.runtime().udp_check_dns.as_deref() == admitted_udp_check_dns {
                restart_required_fields(
                    &current_config,
                    &new_config,
                    &self.diagnostics.log_files,
                    &self.diagnostics.startup_downgrades,
                )
            } else {
                // A caller may prewrite Config before a manager-only rebind. The
                // effective ordinary probe target still belongs to the accepted runtime.
                super::policy::restart_required_fields_with_udp_dns(
                    &current_config,
                    &new_config,
                    &self.diagnostics.log_files,
                    &self.diagnostics.startup_downgrades,
                    admitted_udp_check_dns.unwrap_or_default(),
                )
            };
        if !restart_required.is_empty() {
            warn!(
                fields = ?restart_required.iter().map(|field| field.path).collect::<Vec<_>>(),
                "reload rejected: changed fields require process restart"
            );
            return Ok(ReloadOutcome::Rejected);
        }

        #[cfg(feature = "reload_bench_counters")]
        self.routing
            .reload_slow_path_entries
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        if let Err(error) =
            honk_provider::rule_set_remote::prepare_remote_rule_sets(&mut new_config).await
        {
            warn!(%error, "reload rejected: failed to prepare remote rule_sets");
            self.stop_reload_rejection_if_healthy(drain);
            return Ok(ReloadOutcome::Rejected);
        }

        let candidate_rule_set_fingerprint =
            honk_router::rule_set_files_fingerprint(&new_config.routing.rule_set);
        let rule_sets_unchanged =
            current_router.rule_set_fingerprint() == candidate_rule_set_fingerprint;

        let Some((hosts_sources, candidate_dns_policy)) =
            super::dns::load_hosts_and_policy(&new_config)
        else {
            self.stop_reload_rejection_if_healthy(drain);
            return Ok(ReloadOutcome::Rejected);
        };
        let reuse_routing_state = group_slots_reusable
            && routing_state_reusable(&current_config, &new_config)
            && rule_sets_unchanged;
        // Build the candidate completely before mutating live state. Network lists
        // the live traffic router already holds keep its matchers, even when only
        // the DNS router rebuilds.
        let mut shared = honk_router::SharedMatchers::default();
        shared.offer(current_router.ip_matchers());
        let new_router = if reuse_routing_state {
            current_router
        } else {
            match Router::from_config_sharing(
                &new_config.routing_for_router(),
                &new_config.experimental.clash_api.effective_modes(),
                &mut shared,
            ) {
                Ok(router) => router,
                Err(error) => {
                    warn!(%error, "Failed to build new router");
                    self.stop_reload_rejection_if_healthy(drain);
                    return Ok(ReloadOutcome::Rejected);
                }
            }
        };
        let pinned_router = Arc::new(new_router.clone());
        let old_group_manager = self.core.state.group_manager.read().clone();
        let new_group_manager = prewritten_manager.unwrap_or_else(|| prepare_manager(&new_config));
        new_group_manager.migrate_selector_choices_from(&old_group_manager);
        // Build the outbound generation before DNS so every new runtime
        // snapshot captures its own immutable node/session ownership.
        // Nodes whose config survived the reload unchanged reuse the
        // current generation's runtime (live sessions stay up); the
        // transfer is recorded on the old generation only at the commit
        // point below, so an aborted build leaves its ownership untouched.
        let dial_limit = self
            .core
            .resource_budget
            .clamp_dials(new_config.runtime().max_concurrent_dials);
        let (new_runtime_registry, reused_runtime_ids) =
            match honk_outbound::runtime::OutboundRuntimeRegistry::build_reusing_with_dial_ceiling(
                &new_config.nodes_vec(),
                dial_limit,
                self.core.resource_budget.transient_dials,
                self.core.resource_budget.vless_carriers,
                new_config.experimental.native_api.enabled,
                Some(&self.core.state.runtime_registry.read()),
            ) {
                Ok((registry, reused)) => (Arc::new(registry), reused),
                Err(e) => {
                    warn!("Failed to build runtime registry (reload aborted): {}", e);
                    self.stop_reload_rejection_if_healthy(drain);
                    return Ok(ReloadOutcome::Rejected);
                }
            };
        new_group_manager.bind_transport_quality(&new_runtime_registry);
        let Some(dns_router) = super::dns::reuse_or_build_dns_router(
            &current_config,
            &new_config,
            current_dns_router,
            rule_sets_unchanged,
            &mut shared,
        ) else {
            self.stop_reload_rejection_if_healthy(drain);
            return Ok(ReloadOutcome::Rejected);
        };
        let Some(hosts_snapshot) =
            super::dns::reuse_or_parse_hosts(hosts_sources, current_dns_forwarder.hosts_snapshot())
        else {
            self.stop_reload_rejection_if_healthy(drain);
            return Ok(ReloadOutcome::Rejected);
        };
        let (new_dns_forwarder, new_upstream_pool) = match self
            .build_dns_forwarder(
                &new_config,
                Arc::clone(&pinned_router),
                Arc::clone(&new_group_manager),
                Arc::clone(&new_runtime_registry),
                candidate_dns_policy,
                dns_router,
                hosts_snapshot,
            )
            .await
        {
            Ok(runtime) => runtime,
            Err(e) => {
                warn!("Failed to build DNS forwarder: {}", e);
                self.stop_reload_rejection_if_healthy(drain);
                return Ok(ReloadOutcome::Rejected);
            }
        };
        let new_plan = if reuse_routing_state {
            Arc::clone(&old_plan)
        } else {
            match Self::compile_routing_plan_with_previous(
                &new_config,
                &new_router,
                Some(&old_plan),
            ) {
                Ok(plan) => Arc::new(plan),
                Err(error) => {
                    warn!(%error, "Failed to compile routing publication");
                    self.stop_reload_rejection_if_healthy(drain);
                    return Ok(ReloadOutcome::Rejected);
                }
            }
        };
        let next_s1_owners = compute_s1_slot_owners(&new_config, &new_plan);
        let mut new_outbound_id_map = build_outbound_id_map_with_plan(&new_config, &new_plan);
        let health_targets = health_registrations(&new_config, &new_outbound_id_map);
        let idle_groups = idle_group_registrations(&new_config);
        let check_urls = group_check_url_registrations(&new_config);
        extend_route_health_dependencies(&new_config, &new_group_manager, &mut new_outbound_id_map);
        let bootstrap = match new_config.resolve_default_domain_resolver() {
            Ok(resolved) => resolved,
            Err(error) => {
                warn!(%error, "Rejected reload with invalid route.default_domain_resolver");
                self.stop_reload_rejection_if_healthy(drain);
                return Ok(ReloadOutcome::Rejected);
            }
        };
        let direct_target = super::direct_check_addr(bootstrap.as_deref().unwrap_or(""));
        let bootstrap_resolver = match bootstrap.as_deref() {
            Some(endpoint) => match honk_transport::bootstrap::BootstrapResolver::parse(endpoint) {
                Some(resolver) => Some(resolver),
                None => {
                    warn!(
                        endpoint,
                        "Rejected reload with unparseable resolved route.default_domain_resolver"
                    );
                    self.stop_reload_rejection_if_healthy(drain);
                    return Ok(ReloadOutcome::Rejected);
                }
            },
            None => None,
        };
        let policy_changed = !rule_sets_unchanged || {
            let previous = self.core.state.runtime_registry.read().clone();
            routing_policy_changed(&current_config, &new_config, |id| {
                new_runtime_registry.retains_dial_path(&previous, id)
            })
        };
        let new_composition = routing_matcher::ActiveRoutingPlan::composition(&new_plan, |name| {
            new_group_manager.group_can_compose_udp(name)
        });
        let generation = honk_dns::runtime::RuntimeGeneration::new(
            self.dns
                .dns_controller
                .runtime_provider()
                .current_generation()
                .get()
                .saturating_add(1),
        );
        #[cfg(feature = "ebpf")]
        let prepared_dictionary = native.as_ref().and_then(|native| {
            let trace_config = config_with_s1_trace_groups(&new_config, &new_plan);
            honk_ebpf_runtime::kernel::KernelTraceDictionary::prepare(
                &native.instance_id,
                generation.get(),
                &new_router,
                &trace_config,
                &new_plan,
            )
        });
        let old_projection_snapshot = {
            let current = self.dns.dns_controller.runtime_provider().current();
            Arc::clone(current.routing_projection())
        };
        let projection_snapshot = Arc::new(honk_dns::runtime::RoutingProjectionSnapshot::new(
            generation.get(),
            Arc::clone(&pinned_router),
        ));
        let next_dns_pool = Arc::clone(&new_upstream_pool);
        let new_runtime = honk_dns::runtime::DnsRuntime::new(honk_dns::runtime::DnsRuntimeParts {
            generation,
            forwarder: Arc::clone(&new_dns_forwarder),
            routing_projection: Arc::clone(&projection_snapshot),
            outbound_runtime: Some(Arc::clone(&new_runtime_registry) as _),
            transport: new_upstream_pool,
        });
        if let Some(identity) = &prepared_catalog {
            new_runtime.bind_flow_catalog(Arc::clone(identity));
        }

        let prepared_box = BoxReloadGuard::new(match &box_rt {
            Some(rt) => match rt.prepare_reload(&current_config, &new_config).await {
                Ok(prepared) => Some(prepared),
                Err(error) => {
                    warn!(%error, "reload rejected: BoxRuntime prepare failed");
                    self.stop_reload_rejection_if_healthy(drain);
                    return Ok(ReloadOutcome::Rejected);
                }
            },
            None => None,
        });
        let route_count = new_router.route_count();
        let datapath_flags = if let Some(handle) = self.datapath.datapath_flags.clone() {
            handle
        } else {
            if current_config.ebpf_inbound().nfqueue_enable
                || new_config.ebpf_inbound().nfqueue_enable
            {
                error!("datapath flags writer is unavailable during NFQUEUE reload");
                prepared_box.rollback().await;
                return Ok(ReloadOutcome::Rejected);
            }
            let mode_state = self.mode_state_handle();
            let handle =
                crate::mode::DatapathFlagsHandle::new(Arc::clone(&self.datapath.ebpf), mode_state);
            if let Err(error) = handle
                .initialize(
                    false,
                    false,
                    current_config.ebpf_inbound().vpn_server_bypass.enabled,
                )
                .await
            {
                error!(%error, "failed to initialize reload-scoped datapath flags writer");
                prepared_box.rollback().await;
                return Ok(ReloadOutcome::Rejected);
            }
            handle
        };
        #[cfg(test)]
        self.datapath
            .ebpf
            .write()
            .await
            .mark_datapath_flags_write_origin(
                honk_ebpf_runtime::ebpf::DatapathFlagsWriteOrigin::FenceNfqueue,
            );
        if let Err(error) = datapath_flags.fence_nfqueue().await {
            error!(error = %format_args!("{error:#}"), "failed to fence NFQUEUE before reload");
            self.close_and_drain_pending_udp_admission().await;
            prepared_box.rollback().await;
            self.restore_datapath_flags_after_rejected_reload(&datapath_flags, drain)
                .await;
            return Ok(ReloadOutcome::Rejected);
        }
        drain.start_rejecting();
        #[cfg(feature = "ebpf")]
        if let Some(pending) = self.datapath.pending_udp_verdicts.as_ref() {
            pending.cancel_all().await;
        }
        if !self.flows.udp_pool.cancel_initializers_and_wait().await {
            warn!("UDP initializers did not drain before reload commit");
            prepared_box.rollback().await;
            self.restore_datapath_flags_after_rejected_reload(&datapath_flags, drain)
                .await;
            return Ok(ReloadOutcome::Rejected);
        }
        #[cfg(feature = "ebpf")]
        if let Some(pending) = self.datapath.pending_udp_verdicts.as_ref()
            && tokio::time::timeout(PENDING_UDP_VERDICT_DRAIN_TIMEOUT, pending.wait_empty())
                .await
                .is_err()
        {
            warn!("pending UDP verdicts did not drain before reload commit");
            prepared_box.rollback().await;
            self.restore_datapath_flags_after_rejected_reload(&datapath_flags, drain)
                .await;
            return Ok(ReloadOutcome::Rejected);
        }
        if !self.flows.udp_pool.wait_for_retirements().await {
            warn!("UDP endpoint retirements did not drain before reload commit");
            prepared_box.rollback().await;
            self.restore_datapath_flags_after_rejected_reload(&datapath_flags, drain)
                .await;
            return Ok(ReloadOutcome::Rejected);
        }
        let mut mode_reset_failed = false;
        let old_registry_result = {
            #[cfg(any(test, feature = "test_support"))]
            let _after_unlock = self.routing.publication_pause.lock().take();
            let mut router_guard = self.core.state.router.write().await;
            let mut config_guard = self.core.state.config.write().await;
            let mut mode_publication = if replaces_sources {
                Some(datapath_flags.publication().await)
            } else {
                None
            };
            let mut ebpf = self.datapath.ebpf.write().await;
            let projection_publication = self.dns.dns_controller.prepare_projection_publication();
            let mut group_guard = self.core.state.group_manager.write();
            let mut outbound_guard = self.routing.outbound_id_map.write();
            let mut plan_guard = self.routing.active_routing_plan.write();
            let mut runtime_guard = self.core.state.runtime_registry.write();
            let endpoints_guard = self.core.state.endpoints.write();
            let mut published_guard = self.core.state.published_view.write();
            'publication: {
                if let Some(prepared) = &prepared_sources
                    && self
                        .lifecycle
                        .configuration
                        .as_ref()
                        .is_some_and(|configuration| !configuration.can_accept(prepared))
                {
                    break 'publication Err(());
                }
                let transition_group_count = plan_guard
                    .plan
                    .group_slots
                    .len()
                    .max(new_plan.group_slots.len());
                // A manager-only rebind can change liveness without writing the slots.
                // Restore the installed values on rejection, even when names match.
                let old_connectivity = match super::connectivity::installed_group_connectivity(
                    ebpf.as_ref(),
                    transition_group_count,
                ) {
                    Ok(snapshot) => snapshot,
                    Err(error) => {
                        warn!(%error, "Failed to snapshot committed group connectivity");
                        break 'publication Err(());
                    }
                };
                let old_projection = projection_publication.project(&old_projection_snapshot);
                let new_projection = projection_publication.project(&projection_snapshot);
                let s1_owners_changed = *self.routing.s1_slot_owners.read() != next_s1_owners;
                // Recover a degraded runtime with a complete generation before reopening admission.
                let routing_publication_needed = !self.is_datapath_healthy()
                    || plan_guard.needs_udp_publication(&new_composition)
                    || !old_plan.semantically_eq(&new_plan)
                    || s1_owners_changed
                    || !old_projection
                        .iter()
                        .map(|(ip, bitmap)| (ip, &bitmap.bitmap))
                        .eq(new_projection
                            .iter()
                            .map(|(ip, bitmap)| (ip, &bitmap.bitmap)));
                drop(old_projection);
                let provider = self.dns.dns_controller.runtime_provider();

                if let Err(error) = open_group_connectivity(ebpf.as_mut(), transition_group_count) {
                    let restore = publish_group_connectivity(ebpf.as_mut(), &old_connectivity);
                    error!(%error, ?restore, "Failed to open group connectivity for reload transition");
                    break 'publication Err(());
                }
                if routing_publication_needed {
                    let mut new_domain_routes = new_projection
                        .iter()
                        .map(|(ip, bitmap)| {
                            (
                                honk_ebpf_runtime::ebpf::maps::ip_addr_to_lpm_key(*ip),
                                *bitmap,
                            )
                        })
                        .collect::<Vec<_>>();
                    new_domain_routes.sort_unstable_by_key(|(key, _)| {
                        honk_ebpf_runtime::ebpf::maps::lpm_key_bytes(key)
                    });
                    if let Err(error) = ebpf.publish_routing_plan(&new_plan, &new_domain_routes) {
                        match publish_group_connectivity(ebpf.as_mut(), &old_connectivity) {
                            Ok(()) => error!(
                                %error,
                                "Compiled routing publication failed; active generation retained"
                            ),
                            Err(restore_error) => {
                                error!(
                                    %error,
                                    %restore_error,
                                    "Routing publication rejected but health restoration failed"
                                );
                                self.datapath
                                    .datapath_healthy
                                    .store(false, std::sync::atomic::Ordering::Release);
                                self.flows.drain_tracker.start_rejecting();
                                drain.start_rejecting();
                            }
                        }
                        break 'publication Err(());
                    }
                }
                if let Some(mode) = &mut mode_publication
                    && let Err(error) = mode.reset_for_activation(ebpf.as_mut())
                {
                    error!(%error, "configuration committed but runtime mode reset failed");
                    mode_reset_failed = true;
                }

                // Fence DNS admission for authority changes, not the preceding map staging.
                let publication = provider.prepare_publication(new_runtime);
                let old_registry =
                    std::mem::replace(&mut *runtime_guard, Arc::clone(&new_runtime_registry));
                new_runtime_registry.activate_background_dial_admission();
                // A node can retain its runtime while leaving all health-checked groups.
                // Publish its idle/probe state and registration under the same fence as
                // the runtime swap so newly registered idle nodes are suspended at once.
                let probe_wake = publish_group_probe_state(
                    &self.core.alive_set,
                    &new_group_manager,
                    &new_config,
                    &idle_groups,
                    &check_urls,
                );
                self.core.alive_set.sync_registrations_retaining_routes(
                    health_targets,
                    |id| reused_runtime_ids.contains(id),
                    |id| {
                        new_outbound_id_map.contains_key(id)
                            || new_group_manager.retains_udp_route_health_node(*id)
                    },
                );
                // Commit point for runtime reuse: only now, with the successor
                // published, does the old generation record the transfer and
                // skip those runtimes at drain/shutdown.
                old_registry.mark_moved_out(reused_runtime_ids);
                install_interrupt_callback(
                    &new_group_manager,
                    &new_config_groups,
                    &self.core.connection_tracker,
                    &self.core.diagnostics,
                    generation.get(),
                    native.as_ref(),
                );
                install_selector_warm_callback(
                    &new_group_manager,
                    &self.warm.selector_warm_notify,
                    &self.core.alive_set,
                );
                if let Some(db) = self.core.cache_db() {
                    new_group_manager.set_persist_callback(Some(Arc::new(
                        move |group, network, member| {
                            db.save_network_selector(group, network, member);
                        },
                    )));
                }
                new_group_manager.publish_score_membership();
                new_group_manager
                    .publish_route_health_with_udp(new_config.runtime().udp_check_dns.as_deref());
                let new_connectivity = routing_plan_connectivity_snapshot(
                    &new_config,
                    &new_plan,
                    &new_group_manager,
                    &self.core.alive_set,
                );
                if let Err(error) = publish_group_connectivity(ebpf.as_mut(), &new_connectivity) {
                    warn!(
                        %error,
                        "Failed to publish exact group connectivity after reload; remaining slots stay fail-open"
                    );
                }
                #[cfg(test)]
                if let Some(hook) = {
                    let mut hook = self.routing.pre_dns_publication_hook.lock();
                    hook.take()
                } {
                    hook(&new_group_manager);
                }
                publication.commit();
                self.dns
                    .dns_controller
                    .dns_service()
                    .reverse
                    .set_enabled(new_config.dns.reverse_mapping);
                *router_guard = new_router;
                honk_ebpf_runtime::ebpf::record_pname_routing(
                    &router_guard,
                    &**ebpf,
                    &self.diagnostics.degradations,
                );
                *config_guard = Arc::new(new_config);
                honk_transport::tls::set_tls_fragment(
                    config_guard.runtime().tls_fragment,
                    &config_guard.runtime().tls_fragment_length,
                    &config_guard.runtime().tls_fragment_interval,
                );
                match self.core.quic_score_target() {
                    Some(target) => {
                        target.set_needed(crate::control::probers::needs_quic_probe(&config_guard))
                    }
                    None => crate::control::probers::report_quic_probe_restart(
                        &self.diagnostics.degradations,
                        &config_guard,
                    ),
                }
                {
                    let mut active_diagnostics = self.core.diagnostics.write();
                    let previous_generation = active_diagnostics.generation;
                    active_diagnostics.generation = generation.get();
                    if let Some(configuration) = &self.lifecycle.configuration {
                        if let Some(prepared) = prepared_sources {
                            configuration.accept(prepared, generation.get());
                        } else if replaces_sources {
                            configuration.invalidate();
                        }
                    }
                    active_diagnostics.buckets.apply(diagnostic_update);
                    sync_active_routing_target_warnings(
                        &config_guard,
                        &mut active_diagnostics.buckets,
                    );
                    if let Some(native) = &native {
                        self.core.alive_set.invalidate_group_health_observations();
                        if replaces_sources && let Some(owner) = &self.diagnostics.native_owner {
                            owner.activate(&config_guard);
                        }
                        native.committed(
                            prepared_catalog.expect("native candidate catalog"),
                            previous_generation,
                            generation.get(),
                        );
                    }
                }
                if let Some(authorizations) = authorizations {
                    authorizations
                        .publish(&current_config.subscriptions, &config_guard.subscriptions);
                }
                *group_guard = Arc::clone(&new_group_manager);
                *outbound_guard = new_outbound_id_map;
                let new_routing_generation = ebpf.routing_policy_generation();
                plan_guard.publish(
                    routing_publication_needed.then_some(&new_plan),
                    &new_composition,
                    new_routing_generation,
                    &config_guard,
                );
                if s1_owners_changed || routing_publication_needed {
                    let mut owners = self.routing.s1_slot_owners.write();
                    let mut fences = self.routing.s1_slot_fences.write();
                    for (idx, (old_owner, new_owner)) in
                        owners.iter().zip(next_s1_owners.iter()).enumerate()
                    {
                        let involves_s1 = matches!(old_owner, Some((_, Some(_))))
                            || matches!(new_owner, Some((_, Some(_))));
                        if old_owner != new_owner && involves_s1 {
                            fences[idx] = new_routing_generation;
                        }
                    }
                    *owners = next_s1_owners;
                }
                #[cfg(feature = "ebpf")]
                if routing_publication_needed && let Some(dictionary) = prepared_dictionary {
                    ebpf.bind_kernel_trace_dictionary(dictionary);
                }
                // The projection worker takes eBPF before its generation fence;
                // publish under both locks so an old batch cannot enter this snapshot.
                projection_publication.commit(
                    projection_snapshot,
                    routing_publication_needed.then_some(new_projection),
                );
                let live_nodes: std::collections::HashSet<&str> =
                    config_guard.nodes().map(|n| n.name.as_str()).collect();
                let live_groups: std::collections::HashSet<&str> =
                    config_guard.groups().map(|g| g.name.as_str()).collect();
                self.core
                    .stats
                    .prune_inactive_outbounds(&live_nodes, &live_groups);
                self.core
                    .generation
                    .store(generation.get(), std::sync::atomic::Ordering::Relaxed);
                *self.core.dns.pool.write() = next_dns_pool;
                self.core.publish_sync_view(
                    &mut published_guard,
                    Arc::clone(&config_guard),
                    router_guard.clone(),
                    Arc::clone(&group_guard),
                    Arc::clone(&runtime_guard),
                    Arc::clone(&endpoints_guard),
                    generation.get(),
                );
                Ok((old_registry, probe_wake))
            }
        };
        let (old_registry, probe_wake) = match old_registry_result {
            Ok(committed) => committed,
            Err(()) => {
                prepared_box.rollback().await;
                self.restore_datapath_flags_after_rejected_reload(&datapath_flags, drain)
                    .await;
                return Ok(ReloadOutcome::Rejected);
            }
        };
        let post_box_task = prepared_box.commit();
        probe_wake.wake();
        // Neither a relay nor a UDP session re-reads the rules, so what the old
        // configuration allowed ends here. Nothing below waits for it.
        self.flows.tcp_flow_pins.reloads.committed(policy_changed);
        let closed_udp = self
            .flows
            .udp_pool
            .close_after_reload(policy_changed, |key| {
                super::super::connection::dial_survives(key, &new_runtime_registry, &old_registry)
            });
        let closed_inbound =
            self.core
                .connection_tracker
                .close_after_reload(policy_changed, |key| {
                    super::super::connection::dial_survives(
                        key,
                        &new_runtime_registry,
                        &old_registry,
                    )
                });
        if policy_changed || closed_udp + closed_inbound != 0 {
            info!(
                policy_changed,
                udp = closed_udp as u64,
                inbound = closed_inbound as u64,
                "Closing connections the new configuration no longer covers"
            );
        }

        honk_transport::bootstrap::set_global(bootstrap_resolver);
        self.core.alive_set.set_direct_check_addr(direct_target);
        // No new generation-owned work may start on the old snapshot. Its
        // DNS runtime still owns it until old leases and transports retire;
        // only then do the pools enter graceful session drain.
        old_registry.begin_retirement();
        self.core
            .connection_pool
            .retire_generation(old_registry.generation());
        self.stop_udp_warm_coordinator().await;
        self.stop_selector_warm_coordinator().await;
        self.start_udp_warm_coordinator(Arc::clone(&new_runtime_registry))
            .await;
        self.start_selector_warm_coordinator(new_runtime_registry)
            .await;
        let post_report = match post_box_task {
            Some(task) => task.await,
            None => honk_adapter::PostCommitReport::default(),
        };
        let box_degraded = !post_report.degradations.is_empty();
        for (code, message) in &post_report.degradations {
            warn!(code, %message, "BoxRuntime reload committed with degradation");
        }
        if mode_reset_failed {
            self.datapath
                .datapath_healthy
                .store(false, std::sync::atomic::Ordering::Release);
            drain.start_rejecting();
            self.flows.drain_tracker.start_rejecting();
            return Ok(ReloadOutcome::CommittedDegraded {
                generation: generation.get(),
            });
        }
        self.open_pending_udp_admission();
        #[cfg(test)]
        self.datapath
            .ebpf
            .write()
            .await
            .mark_datapath_flags_write_origin(
                honk_ebpf_runtime::ebpf::DatapathFlagsWriteOrigin::ReopenNfqueue,
            );
        if let Err(error) = datapath_flags.reopen_nfqueue().await {
            error!(%error, message = "failed to reopen NFQUEUE after reload");
            self.close_and_drain_pending_udp_admission().await;
            self.datapath
                .datapath_healthy
                .store(false, std::sync::atomic::Ordering::Release);
            drain.start_rejecting();
            self.flows.drain_tracker.start_rejecting();
            return Ok(ReloadOutcome::CommittedDegraded {
                generation: generation.get(),
            });
        }
        info!(
            routes = route_count as u64,
            message = "Configuration applied"
        );
        #[cfg(feature = "ebpf")]
        if !reuse_routing_state {
            self.warn_lan_self_protection().await;
        }

        // A completed slow path has republished everything a latch could
        // have torn; re-arm.
        self.datapath
            .datapath_healthy
            .store(true, std::sync::atomic::Ordering::Release);
        self.stop_reload_rejection_if_healthy(drain);
        honk_platform::reclaim_heap_pages();
        Ok(if box_degraded {
            ReloadOutcome::CommittedDegraded {
                generation: generation.get(),
            }
        } else {
            ReloadOutcome::Committed {
                generation: generation.get(),
            }
        })
    }

    async fn restore_datapath_flags_after_rejected_reload(
        &self,
        datapath_flags: &crate::mode::DatapathFlagsHandle,
        drain: &DrainTracker,
    ) {
        if !self.is_datapath_healthy() {
            drain.start_rejecting();
            self.flows.drain_tracker.start_rejecting();
            return;
        }
        self.open_pending_udp_admission();
        #[cfg(test)]
        self.datapath
            .ebpf
            .write()
            .await
            .mark_datapath_flags_write_origin(
                honk_ebpf_runtime::ebpf::DatapathFlagsWriteOrigin::ReopenNfqueue,
            );
        if let Err(error) = datapath_flags.reopen_nfqueue().await {
            error!(%error, "failed to reopen NFQUEUE after rejected reload");
            self.close_and_drain_pending_udp_admission().await;
            self.datapath
                .datapath_healthy
                .store(false, std::sync::atomic::Ordering::Release);
            drain.start_rejecting();
            self.flows.drain_tracker.start_rejecting();
            return;
        }
        drain.stop_rejecting();
    }

    fn open_pending_udp_admission(&self) {
        #[cfg(feature = "ebpf")]
        if let Some(pending) = self.datapath.pending_udp_verdicts.as_ref() {
            pending.open_admission();
        }
    }

    async fn close_and_drain_pending_udp_admission(&self) {
        #[cfg(feature = "ebpf")]
        if let Some(pending) = self.datapath.pending_udp_verdicts.as_ref() {
            pending.cancel_all().await;
        }
        if !self.flows.udp_pool.cancel_initializers_and_wait().await {
            warn!("UDP initializers did not drain during admission teardown");
        }
        #[cfg(feature = "ebpf")]
        if let Some(pending) = self.datapath.pending_udp_verdicts.as_ref()
            && tokio::time::timeout(PENDING_UDP_VERDICT_DRAIN_TIMEOUT, pending.wait_empty())
                .await
                .is_err()
        {
            warn!("pending UDP verdicts did not drain during admission teardown");
        }
        if !self.flows.udp_pool.wait_for_retirements().await {
            warn!("UDP endpoint retirements did not drain during admission teardown");
        }
    }

    /// End reload admission once the datapath is known healthy.
    fn stop_reload_rejection_if_healthy(&self, drain: &DrainTracker) {
        if self.is_datapath_healthy() {
            drain.stop_rejecting();
            self.flows.drain_tracker.stop_rejecting();
        } else {
            drain.start_rejecting();
            self.flows.drain_tracker.start_rejecting();
        }
    }
}

#[cfg(feature = "ebpf")]
const PENDING_UDP_VERDICT_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

#[cfg(test)]
mod tests;
