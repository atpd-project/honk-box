#[cfg(all(unix, feature = "ebpf"))]
use super::ControlPlane;
use honk_config::{Config, node::GroupPolicy};
use honk_dns::persist::unix_now;
use honk_group::alive::AliveDialerSet;
use honk_provider::state::StateDb;
use honk_provider::state::cache::{
    CacheDb, DELAY_SAMPLE_MAX_AGE_SECS, Live, Maintenance, Missing, TickOwners, maintenance_tick,
};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{info, warn};
const STATE_TICK_STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// The state db maintenance tick, every 60 s while the cache is open.
#[derive(Default)]
pub(crate) struct StateTick {
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    task: Option<tokio::task::JoinHandle<()>>,
}

impl StateTick {
    /// Stops at the next wait; a maintenance write in flight finishes first.
    pub(crate) async fn stop_and_join(&mut self) -> anyhow::Result<()> {
        self.stop.take();
        let Some(handle) = self.task.as_mut() else {
            return Ok(());
        };
        let result = match tokio::time::timeout(STATE_TICK_STOP_TIMEOUT, &mut *handle).await {
            Ok(result) => result,
            Err(_) => {
                warn!("state maintenance exceeded its stop deadline; waiting for blocking work");
                handle.await
            }
        };
        self.task.take();
        result.map_err(anyhow::Error::from)
    }
}

impl Drop for StateTick {
    fn drop(&mut self) {
        // The outer task retains its blocking write until it finishes.
        self.stop.take();
    }
}

pub(crate) fn open_state_cache_sync(
    cfg: &Config,
    manager: &Arc<honk_group::group::GroupManager>,
    alive_set: &Arc<AliveDialerSet>,
    state: Option<&Arc<StateDb>>,
    legacy: Option<&honk_provider::state::import::LegacyCache>,
    reporter: Option<&crate::engine::DegradationReporter>,
) -> (Option<Arc<CacheDb>>, Option<Arc<CacheDb>>) {
    let cache_cfg = &cfg.experimental.cache_file;
    let Some(state) = state.filter(|_| cache_cfg.stores_selections()) else {
        return (None, None);
    };
    #[cfg(unix)]
    if let Some(legacy) = legacy {
        let scope = honk_provider::state::import::ImportScope {
            selector_groups: cfg
                .groups()
                .filter(|g| g.policy == GroupPolicy::Selector)
                .map(|g| g.name.clone())
                .collect(),
            nodes: cfg.nodes().map(|n| n.name.clone()).collect(),
            clash: honk_provider::state::startup::clash_owner_active(cfg),
        };
        honk_provider::state::import::import_cache_db(state, legacy, &scope);
    }
    #[cfg(not(unix))]
    let _ = legacy;
    let db = match CacheDb::open(Arc::clone(state)) {
        Ok(db) => Arc::new(db),
        Err(error) => {
            warn!(%error, "state cache unavailable; continuing without persistence");
            if let Some(report) = reporter {
                report("state_cache_unavailable", error.reason().to_owned());
            }
            return (None, None);
        }
    };
    for group in cfg.groups().filter(|g| g.policy == GroupPolicy::Selector) {
        for network in [
            honk_group::group::SelectionNetwork::Tcp,
            honk_group::group::SelectionNetwork::Udp,
        ] {
            if let Some(Ok(member)) = db.load_network_selector(&group.name, network)
                && let Ok(update) =
                    manager.publish_selector_choice(&group.name, &member, network.into())
            {
                update
                    .without_probe_wake()
                    .run_callbacks_without_interrupt();
            }
        }
    }
    let db_cb = Arc::clone(&db);
    manager.set_persist_callback(Some(Arc::new(move |g, n, m| {
        db_cb.save_network_selector(g, n, m)
    })));
    let id_by_name: std::collections::HashMap<_, _> =
        cfg.nodes().map(|n| (n.name.as_str(), n.id)).collect();
    let mut restored = 0usize;
    for (node, delay_ms, measured_at) in
        db.load_delay_samples(unix_now(), DELAY_SAMPLE_MAX_AGE_SECS)
    {
        if let Some(node_id) = id_by_name.get(node.as_str()).copied() {
            alive_set.restore_latency(
                node_id,
                Duration::from_millis(delay_ms),
                std::time::UNIX_EPOCH + Duration::from_secs(measured_at),
            );
            restored += 1;
        }
    }
    if restored > 0 {
        info!("state db: restored {restored} persisted delay sample(s)");
    }
    (
        Some(Arc::clone(&db)),
        honk_provider::state::startup::clash_owner_active(cfg).then_some(db),
    )
}

pub(crate) async fn restore_dns_cache_and_prune(
    cfg: &Config,
    db: &Arc<CacheDb>,
    dns_cache: Option<Arc<tokio::sync::Mutex<honk_dns::cache::DnsCache>>>,
    dns_policy: Option<honk_dns::policy::PolicyId>,
) {
    let stores_dns = cfg.experimental.cache_file.stores_dns();
    if stores_dns && let Some(dns_cache) = dns_cache {
        let persister = honk_dns::persist::DnsCachePersister::spawn(
            Arc::clone(db) as Arc<dyn honk_adapter::DnsCacheStore>
        );
        match persister.restore_cache(&dns_cache, dns_policy).await {
            Ok(n) if n > 0 => info!("state db: restored {n} persisted DNS answer(s)"),
            Ok(_) => {}
            Err(error) => warn!(%error, "state db DNS restore failed"),
        }
        dns_cache.lock().await.set_persister(Some(persister));
    }
    if let Err(error) = db.maintain(Maintenance {
        delay_cutoff: unix_now().saturating_sub(DELAY_SAMPLE_MAX_AGE_SECS),
        dns_expired_at: stores_dns.then(unix_now),
        ..Maintenance::default()
    }) {
        warn!(%error, "state db startup prune failed");
    }
}

pub(crate) fn start_state_tick(
    state: Arc<StateDb>,
    db: Option<Arc<CacheDb>>,
    alive: Arc<AliveDialerSet>,
    config: Arc<RwLock<Arc<Config>>>,
) -> StateTick {
    let (stop_tx, mut stop) = tokio::sync::oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        let mut missing = Missing::default();
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        interval.tick().await;
        loop {
            let (live, owners, names) = {
                let config = config.read().await;
                (
                    Live::of(&config),
                    TickOwners {
                        store_dns: config.experimental.cache_file.stores_dns(),
                        store_subscribe: config.runtime().store_subscribe,
                    },
                    config
                        .nodes()
                        .map(|n| (n.id, n.name.clone()))
                        .collect::<std::collections::HashMap<uuid::Uuid, String>>(),
                )
            };
            let samples = if db.is_some() {
                alive
                    .latency_snapshot()
                    .into_iter()
                    .filter_map(|(node_id, latency, at)| {
                        let measured_at = at
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0);
                        Some((
                            names.get(&node_id)?.clone(),
                            latency.as_millis() as u64,
                            measured_at,
                        ))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let (state, db) = (Arc::clone(&state), db.clone());
            missing = tokio::task::spawn_blocking(move || {
                maintenance_tick(
                    &state,
                    db.as_deref(),
                    &live,
                    samples,
                    &mut missing,
                    owners,
                    unix_now(),
                );
                missing
            })
            .await
            .unwrap_or_default();
            tokio::select! {
                _ = &mut stop => break,
                _ = interval.tick() => {}
            }
        }
    });
    StateTick {
        stop: Some(stop_tx),
        task: Some(task),
    }
}

#[cfg(all(unix, feature = "ebpf"))]
impl ControlPlane {
    /// Open the cache tables of the state database, import a legacy
    /// `cache.db`, restore and persist Selector choices and delay samples, and
    /// start the maintenance tick. `cache_file.enabled: true` also keeps the
    /// Clash mode and, with `store_dns`, DNS answers; `enabled: false` starts
    /// only the tick, for subscription bodies. No-op when there is no state
    /// database. Called once from `run()`, with the instance lock held.
    pub async fn init_cache_db(
        &mut self,
        state: Option<Arc<StateDb>>,
        legacy: Option<honk_provider::state::import::LegacyCache>,
    ) {
        let Some(state) = state else {
            return;
        };
        self.core.set_state_db(Some(Arc::clone(&state)));
        let dns_cache = if self
            .core
            .state
            .config
            .read()
            .await
            .experimental
            .cache_file
            .stores_dns()
        {
            Some(self.dns_controller.cache().await)
        } else {
            None
        };
        let dns_policy = self.dns_controller.forwarder().policy_id();
        let degradations = Arc::clone(&self.degradations);
        let reporter: crate::engine::DegradationReporter = Arc::new(move |code, reason| {
            let reason = [
                "open_failed",
                "identity_changed",
                "schema_failed",
                "corrupt",
                "unsafe",
            ]
            .into_iter()
            .find(|&k| k == reason)
            .unwrap_or("unavailable");
            degradations.set(
                honk_ebpf_runtime::degradations::Component::StateCache,
                honk_ebpf_runtime::degradations::Issue {
                    code,
                    message: "The state cache could not be opened; Selector choices and delay history are not kept across restarts.",
                    reason,
                },
            );
        });
        let cfg = Arc::clone(&*self.core.state.config.read().await);
        let manager = Arc::clone(&self.core.state.group_manager.read());
        let (cache_db, mode_db) = open_state_cache_sync(
            &cfg,
            &manager,
            &self.core.alive_set,
            Some(&state),
            legacy.as_ref(),
            Some(&reporter),
        );
        if let Some(ref db) = cache_db {
            restore_dns_cache_and_prune(&cfg, db, dns_cache, dns_policy).await;
        }
        *self.core.persistence.state_tick.lock() = Some(start_state_tick(
            state,
            cache_db.clone(),
            Arc::clone(&self.core.alive_set),
            Arc::clone(&self.core.state.config),
        ));
        if self.datapath_flags.is_none() && !self.mode_state_initialized {
            self.core
                .state
                .mode_controller
                .restore_from_cache(&cfg, mode_db.clone());
        }
        self.core.set_mode_db(mode_db);
        self.core.set_cache_db(cache_db);
    }
    /// The state database, when `init_cache_db` had one.
    pub fn state_db(&self) -> Option<Arc<StateDb>> {
        self.core.state_db()
    }
    /// Shared handle to the persistent cache database (clash API, etc.).
    pub fn cache_db(&self) -> Option<Arc<honk_provider::state::cache::CacheDb>> {
        self.core.cache_db()
    }
    /// The cache database when it also keeps the Clash mode and GLOBAL selection.
    pub fn mode_db(&self) -> Option<Arc<honk_provider::state::cache::CacheDb>> {
        self.core.mode_db()
    }
}

#[cfg(test)]
#[cfg(all(unix, feature = "ebpf"))]
mod tests {
    use super::*;
    use crate::control::tests::support::{canonical_socks5, control_plane};
    use honk_config::node::Group;
    use honk_group::alive::{IpVersion, ProbeDomain};

    #[tokio::test(start_paused = true)]
    async fn blocking_tick_survives_cancelled_join_and_owner_drop() {
        for drop_owner in [false, true] {
            let (release, blocked) = std::sync::mpsc::channel();
            let (entered, started) = tokio::sync::oneshot::channel();
            let (finished, completion) = tokio::sync::oneshot::channel();
            let (stop, mut stopped) = tokio::sync::oneshot::channel();
            let task = tokio::spawn(async move {
                tokio::task::spawn_blocking(move || {
                    entered.send(()).unwrap();
                    blocked.recv().unwrap();
                })
                .await
                .unwrap();
                let _ = (&mut stopped).await;
                finished.send(()).unwrap();
            });
            let mut tick = StateTick {
                stop: Some(stop),
                task: Some(task),
            };
            started.await.unwrap();
            {
                let waiting = tick.stop_and_join();
                tokio::pin!(waiting);
                assert!(futures::poll!(&mut waiting).is_pending());
                tokio::time::advance(Duration::from_secs(11)).await;
                assert!(futures::poll!(&mut waiting).is_pending());
            }
            assert!(tick.task.is_some());
            if drop_owner {
                drop(tick);
            } else {
                let waiting = tick.stop_and_join();
                tokio::pin!(waiting);
                assert!(futures::poll!(&mut waiting).is_pending());
                release.send(()).unwrap();
                waiting.await.unwrap();
                completion.await.unwrap();
                continue;
            }
            release.send(()).unwrap();
            completion.await.unwrap();
        }
    }

    #[tokio::test]
    async fn a_default_config_keeps_the_selection_across_a_restart() {
        let directory = tempfile::tempdir().unwrap();
        let state = Arc::new(StateDb::open(directory.path()).unwrap());
        let config = |members: &[(&str, u16)]| {
            let mut config = Config::default();
            config.ensure_builtin_nodes();
            let nodes: Vec<_> = members
                .iter()
                .map(|&(name, port)| canonical_socks5(name, "127.0.0.1", port, None))
                .collect();
            config.set_groups(vec![Group {
                name: "proxy".into(),
                nodes: nodes.iter().map(|node| node.id).collect(),
                policy: GroupPolicy::Selector,
                ..Default::default()
            }]);
            config.extend_nodes(nodes);
            config
        };
        let restart = |config| {
            let state = Arc::clone(&state);
            async move {
                let mut plane = control_plane(config);
                plane.init_cache_db(Some(state), None).await;
                plane
            }
        };
        // A real restart comes after the writer's 100 ms flush.
        let stop = |plane: ControlPlane| {
            if let Some(db) = plane.cache_db() {
                db.maintain(Maintenance::default()).unwrap();
            }
        };
        let selected = |plane: &ControlPlane| {
            plane
                .core
                .state
                .group_manager
                .read()
                .select_node("proxy")
                .map(|node| node.name.clone())
        };

        let plane = restart(config(&[("a", 9), ("b", 10)])).await;
        plane
            .core
            .state
            .group_manager
            .read()
            .set_selector_choice("proxy", "b", honk_group::group::SelectorNetworks::Both)
            .unwrap();
        stop(plane);

        let plane = restart(config(&[("a", 9), ("b", 10)])).await;
        assert_eq!(selected(&plane).as_deref(), Some("b"));
        stop(plane);

        let plane = restart(config(&[("a", 9), ("c", 11)])).await;
        assert_eq!(selected(&plane).as_deref(), Some("a"));
    }

    #[tokio::test]
    async fn a_state_cache_that_cannot_open_is_reported() {
        let mut config = Config::default();
        config.ensure_builtin_nodes();
        config.experimental.cache_file.enabled = Some(true);
        let directory = tempfile::tempdir().unwrap();
        let state = Arc::new(StateDb::open(directory.path()).unwrap());
        // A new inode under the same name fails the identity check.
        let file = directory
            .path()
            .join(honk_provider::state::STATE_DIR)
            .join(honk_provider::state::DB_FILE);
        std::fs::remove_file(&file).unwrap();
        std::fs::write(&file, b"").unwrap();
        let mut plane = control_plane(config);
        plane.init_cache_db(Some(state), None).await;
        assert!(plane.cache_db().is_none());
        assert!(
            plane
                .degradations
                .get(honk_ebpf_runtime::degradations::Component::StateCache)
                .is_some()
        );
    }

    /// A cached Clash mode still in `modes`, else `default_mode`, else `Rule`.
    #[cfg(feature = "clash_api")]
    fn startup_clash_mode(
        mode_db: Option<&CacheDb>,
        modes: &[String],
        default_mode: &str,
    ) -> String {
        let known = |mode: &str| honk_config::experimental::clash_mode_id(modes, mode).is_some();
        mode_db
            .and_then(|db| db.load_clash_mode())
            .filter(|mode| known(mode))
            .or_else(|| known(default_mode).then(|| default_mode.to_owned()))
            .unwrap_or_else(|| "Rule".to_owned())
    }

    #[cfg(feature = "clash_api")]
    #[tokio::test]
    async fn a_cached_clash_mode_is_restored_only_when_enabled_explicitly() {
        let directory = tempfile::tempdir().unwrap();
        let state = Arc::new(StateDb::open(directory.path()).unwrap());
        CacheDb::open(Arc::clone(&state))
            .unwrap()
            .save_clash_mode("Global");
        for (enabled, mode) in [(None, "Direct"), (Some(true), "Global")] {
            let mut config = Config::default();
            config.ensure_builtin_nodes();
            config.experimental.cache_file.enabled = enabled;
            config.experimental.clash_api.external_controller = "127.0.0.1:9090".into();
            let mut plane = control_plane(config);
            plane.init_cache_db(Some(Arc::clone(&state)), None).await;
            assert!(plane.cache_db().is_some());
            assert_eq!(
                startup_clash_mode(
                    plane.mode_db().as_deref(),
                    &honk_router::builtin_clash_modes(),
                    "Direct"
                ),
                mode
            );
        }
    }

    #[cfg(feature = "clash_api")]
    #[tokio::test]
    async fn a_cached_clash_mode_restores_only_while_declared() {
        let directory = tempfile::tempdir().unwrap();
        let state = Arc::new(StateDb::open(directory.path()).unwrap());
        CacheDb::open(Arc::clone(&state))
            .unwrap()
            .save_clash_mode("google vpn");
        let mut config = Config::default();
        config.ensure_builtin_nodes();
        config.experimental.cache_file.enabled = Some(true);
        config.experimental.clash_api.external_controller = "127.0.0.1:9090".into();
        let mut plane = control_plane(config);
        plane.init_cache_db(Some(Arc::clone(&state)), None).await;
        let db = plane.mode_db();
        let declared = ["Rule", "Global", "Direct", "Google VPN"].map(str::to_owned);
        let restored = startup_clash_mode(db.as_deref(), &declared, "Direct");
        // ModeState resolves the cached spelling to the declared one.
        let state = crate::mode::ModeState::with_modes(declared.into(), &restored, "");
        assert_eq!((state.mode.as_str(), state.mode_id), ("Google VPN", 3));
        // A removed custom mode falls back to default_mode.
        assert_eq!(
            startup_clash_mode(db.as_deref(), &honk_router::builtin_clash_modes(), "Direct"),
            "Direct"
        );
    }

    #[allow(clippy::await_holding_lock)]
    #[tokio::test]
    async fn shutdown_waits_for_a_blocked_maintenance_write() {
        let mut config = Config::default();
        config.ensure_builtin_nodes();
        config.runtime_mut().store_subscribe = true;
        let directory = tempfile::tempdir().unwrap();
        let state = Arc::new(StateDb::open(directory.path()).unwrap());
        let connection = state.strict();
        let mut plane = control_plane(config);
        plane.init_cache_db(Some(Arc::clone(&state)), None).await;
        // Let the first tick reach its maintenance write, which waits on `connection`.
        tokio::time::sleep(Duration::from_millis(50)).await;

        let mut tick = plane
            .core
            .persistence
            .state_tick
            .lock()
            .take()
            .expect("state tick started");
        assert!(
            tokio::time::timeout(Duration::from_secs(11), tick.stop_and_join())
                .await
                .is_err(),
            "shutdown finished while a maintenance write was in flight"
        );
        assert!(tick.task.is_some());
        drop(connection);
        tick.stop_and_join().await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn startup_failure_and_drop_stop_delay_persistence() -> anyhow::Result<()> {
        for fail_startup in [false, true] {
            let directory = tempfile::tempdir()?;
            let occupied = std::net::TcpListener::bind("127.0.0.1:0")?;
            let node = canonical_socks5("cache-peer", "127.0.0.1", 9, None);
            let node_id = node.id;
            let mut config = Config::default();
            config.ensure_builtin_nodes();
            config.push_node(node);
            config.dns.bind = format!("tcp://{}", occupied.local_addr()?);
            config.experimental.cache_file.enabled = Some(true);
            let state = Arc::new(honk_provider::state::StateDb::open(directory.path())?);
            let mut plane = control_plane(config);
            plane.init_cache_db(Some(state), None).await;
            let db = plane.cache_db().unwrap();
            let alive = plane.alive_set();
            let record = |delay| {
                alive.record_probe_latency(
                    node_id,
                    ProbeDomain::Tcp,
                    IpVersion::V4,
                    Duration::from_millis(delay),
                );
            };
            let persisted = || {
                db.load_delay_samples(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    24 * 3600,
                )
                .into_iter()
                .find(|(name, _, _)| name == "cache-peer")
                .map(|(_, delay, _)| delay)
            };
            record(13);
            tokio::time::advance(Duration::from_secs(60)).await;
            tokio::time::timeout(Duration::from_secs(1), async {
                while persisted() != Some(13) {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            })
            .await?;
            if fail_startup {
                plane.run().await.expect_err("occupied DNS listener");
            } else {
                drop(plane);
            }
            record(29);
            tokio::time::advance(Duration::from_secs(120)).await;
            tokio::time::sleep(Duration::from_millis(1)).await;
            assert_eq!(
                persisted(),
                Some(13),
                "stopped cache writer must not snapshot again"
            );
        }
        Ok(())
    }
}
