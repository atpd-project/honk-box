//! Startup bootstrap of the state db: opening it, and claiming it once the
//! instance lock is held.

use std::path::PathBuf;
use std::sync::Arc;

use honk_config::Config;
#[cfg(all(unix, feature = "ebpf"))]
use honk_ebpf_runtime::degradations;
use tracing::{debug, error, warn};

use crate::{state, subscription};

/// Structured persistence degradation reported when non-strict startup continues
/// without the state database.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersistenceDegradation {
    pub code: &'static str,
    pub message: &'static str,
    pub reason: &'static str,
    pub rule: Option<&'static str>,
}

/// Shared callback receiving persistence degradations without tying
/// `honk-provider` to `honk-ebpf-runtime::degradations` on non-Unix targets.
pub type PersistenceDegradationReporter = Arc<dyn Fn(PersistenceDegradation) + Send + Sync>;

type ReporterRef<'a> = Option<&'a (dyn Fn(PersistenceDegradation) + Send + Sync)>;

#[cfg(all(unix, feature = "ebpf"))]
fn report_to(degradations: &degradations::Degradations, entry: PersistenceDegradation) {
    degradations.set_with_rule(
        degradations::Component::Persistence,
        degradations::Issue {
            code: entry.code,
            message: entry.message,
            reason: entry.reason,
        },
        entry.rule,
    );
}

/// Opens the state db in file mode; db mode opened it with its revisions.
/// Returns `(db, reset)`: `reset` asks for a corrupt, non-strict db to be
/// moved aside once the instance lock is held.
///
/// Unless the db is strict, a db that is unavailable, unsafe or locked by
/// `admin reset` leaves honk running without persistence; a newer schema or a
/// foreign file still refuses startup, because only that binary can use it.
fn state_db_requirement(db_store: bool, config: &Config) -> (bool, bool) {
    let strict = db_store || config.experimental.native_api.password_auth;
    let needed = !db_store
        && (config.experimental.cache_file.stores_selections()
            || config.runtime().store_subscribe
            || config.experimental.native_api.enabled
            || config.experimental.native_api.password_auth);
    (strict, needed)
}

fn open_state_db_inner(
    strict: bool,
    needed: bool,
    data_dir: &std::path::Path,
    reporter: ReporterRef<'_>,
) -> anyhow::Result<(Option<Arc<state::StateDb>>, bool)> {
    if !needed {
        return Ok((None, false));
    }
    match state::StateDb::open(data_dir) {
        Ok(db) => Ok((Some(Arc::new(db)), false)),
        Err(state::StateError::Corrupt) if !strict => {
            debug!("state database is corrupt; it is moved aside once the instance lock is held");
            Ok((None, true))
        }
        Err(
            error @ (state::StateError::Unavailable
            | state::StateError::Unsafe(_)
            | state::StateError::Locked),
        ) if !strict => {
            debug!(%error, "continuing without persistence");
            persistence_lost(data_dir, reporter, error);
            Ok((None, false))
        }
        Err(error) => Err(anyhow::anyhow!("state database: {error}")),
    }
}

/// Opens the state database cross-platform, forwarding any non-strict loss to `reporter`.
pub fn open_state_db_with_reporter(
    db_store: bool,
    config: &Config,
    data_dir: &std::path::Path,
    reporter: ReporterRef<'_>,
) -> anyhow::Result<(Option<Arc<state::StateDb>>, bool)> {
    let (strict, needed) = state_db_requirement(db_store, config);
    open_state_db_inner(strict, needed, data_dir, reporter)
}

#[cfg(all(unix, feature = "ebpf", any(test, feature = "test_support")))]
pub fn open_state_db(
    db_store: bool,
    config: &Config,
    data_dir: &std::path::Path,
    degradations: &degradations::Degradations,
) -> anyhow::Result<(Option<Arc<state::StateDb>>, bool)> {
    open_state_db_with_reporter(
        db_store,
        config,
        data_dir,
        Some(&|entry| report_to(degradations, entry)),
    )
}

pub type StateDbOpenTask =
    std::thread::JoinHandle<anyhow::Result<(Option<Arc<state::StateDb>>, bool)>>;

/// Spawns [`open_state_db_with_reporter`] on a dedicated worker thread when needed.
pub fn spawn_open_state_db_with_reporter(
    db_store: bool,
    config: &Config,
    data_dir: PathBuf,
    reporter: Option<PersistenceDegradationReporter>,
) -> Option<StateDbOpenTask> {
    let (strict, needed) = state_db_requirement(db_store, config);
    if !needed {
        return None;
    }
    Some(
        std::thread::Builder::new()
            .name("honk-state-db".into())
            .spawn(move || open_state_db_inner(strict, true, &data_dir, reporter.as_deref()))
            .unwrap_or_else(|error| {
                std::thread::spawn(move || Err(anyhow::anyhow!("spawn state db thread: {error}")))
            }),
    )
}

#[cfg(all(unix, feature = "ebpf"))]
pub fn spawn_open_state_db(
    db_store: bool,
    config: &Config,
    data_dir: PathBuf,
    degradations: Arc<degradations::Degradations>,
) -> Option<StateDbOpenTask> {
    let reporter: PersistenceDegradationReporter =
        Arc::new(move |entry| report_to(&degradations, entry));
    spawn_open_state_db_with_reporter(db_store, config, data_dir, Some(reporter))
}

/// Moves a corrupt, non-strict state db aside; any failure, including another
/// process still holding the db, leaves honk running without persistence.
pub fn reset_non_strict_with_reporter(
    data_dir: &std::path::Path,
    reporter: ReporterRef<'_>,
) -> Option<Arc<state::StateDb>> {
    // `Ok(None)`: an earlier corrupt copy blocks the move, so the db stays corrupt.
    let error = match state::reset_corrupt(data_dir) {
        Ok(Some(db)) => return Some(Arc::new(db)),
        Ok(None) => state::StateError::Corrupt,
        Err(error) => {
            debug!(%error, "state database could not be reset; continuing without persistence");
            error
        }
    };
    persistence_lost(data_dir, reporter, error);
    None
}

#[cfg(all(unix, feature = "ebpf"))]
pub fn reset_non_strict(
    data_dir: &std::path::Path,
    degradations: &degradations::Degradations,
) -> Option<Arc<state::StateDb>> {
    reset_non_strict_with_reporter(data_dir, Some(&|entry| report_to(degradations, entry)))
}

/// The single report of lost persistence, whatever the cause.
fn persistence_lost(
    data_dir: &std::path::Path,
    reporter: ReporterRef<'_>,
    error: state::StateError,
) {
    let rule = match error {
        state::StateError::Unsafe(refusal) => {
            let path = data_dir.join(refusal.target.relative_path());
            error!(
                path = %path.display(),
                rule = refusal.rule.as_str(),
                fix = %refusal.fix(&path),
                "state database path is unsafe"
            );
            Some(refusal.rule.as_str())
        }
        // reset_corrupt already named the earlier copy that blocks the move.
        state::StateError::Corrupt => None,
        _ => {
            error!(%error, "continuing without persistence");
            None
        }
    };
    if let Some(report) = reporter {
        report(PersistenceDegradation {
            code: "persistence_unavailable",
            message: "The state database is unavailable; runtime state is not kept across restarts.",
            reason: error.reason(),
            rule,
        });
    }
}

/// The state db and subscription store for this run.
pub struct ClaimedState {
    pub state_db: Option<Arc<state::StateDb>>,
    pub subscriptions: Option<subscription::SubscriptionStore>,
}

pub struct DeferredClaimSpec {
    owners: state::ActiveOwners,
    store_subscribe: bool,
    subscriptions: Vec<honk_config::subscription::Subscription>,
}

impl DeferredClaimSpec {
    pub fn from_config(config: &Config) -> Self {
        let experimental = &config.experimental;
        Self {
            owners: state::ActiveOwners {
                cache: experimental.cache_file.stores_selections(),
                dns: experimental.cache_file.stores_dns(),
                clash: clash_owner_active(config),
                subscriptions: config.runtime().store_subscribe,
            },
            store_subscribe: config.runtime().store_subscribe,
            subscriptions: config.subscriptions.clone(),
        }
    }
}

/// Whether the Clash API owns the persisted mode and GLOBAL rows.
pub fn clash_owner_active(config: &Config) -> bool {
    let experimental = &config.experimental;
    experimental.cache_file.stores_mode()
        && cfg!(feature = "clash_api")
        && !(cfg!(feature = "native_api") && experimental.native_api.enabled)
        && !experimental.clash_api.external_controller.is_empty()
}

/// Startup changes to the state db, made with the instance lock held: the
/// reset of a corrupt non-strict db, clearing disabled owners' tables, and the
/// legacy `.sub` import and removal. The previous instance has exited, so a
/// legacy body it wrote last is copied before its store is removed.
pub fn claim_state_with_reporter(
    state_db: Option<Arc<state::StateDb>>,
    reset: bool,
    config: &Config,
    data_dir: &std::path::Path,
    legacy_roots: impl IntoIterator<Item = PathBuf>,
    reporter: ReporterRef<'_>,
) -> ClaimedState {
    let spec = DeferredClaimSpec::from_config(config);
    claim_state_with_spec_and_reporter(state_db, reset, &spec, data_dir, legacy_roots, reporter)
}

#[cfg(all(unix, feature = "ebpf"))]
pub fn claim_state(
    state_db: Option<Arc<state::StateDb>>,
    reset: bool,
    config: &Config,
    data_dir: &std::path::Path,
    legacy_roots: impl IntoIterator<Item = PathBuf>,
    degradations: &degradations::Degradations,
) -> ClaimedState {
    claim_state_with_reporter(
        state_db,
        reset,
        config,
        data_dir,
        legacy_roots,
        Some(&|entry| report_to(degradations, entry)),
    )
}

pub fn claim_state_with_spec_and_reporter(
    state_db: Option<Arc<state::StateDb>>,
    reset: bool,
    spec: &DeferredClaimSpec,
    data_dir: &std::path::Path,
    legacy_roots: impl IntoIterator<Item = PathBuf>,
    reporter: ReporterRef<'_>,
) -> ClaimedState {
    let state_db = if reset {
        reset_non_strict_with_reporter(data_dir, reporter)
    } else {
        state_db
    };
    if let Some(state) = state_db.as_ref()
        && let Err(error) = state::clear_inactive(state, spec.owners)
    {
        warn!(%error, "state database: clearing tables of disabled owners failed");
    }
    let subscriptions = match state_db.as_ref().filter(|_| spec.store_subscribe) {
        Some(state) => {
            if let Some(legacy) = subscription::LegacySubscriptionStore::import(
                state,
                legacy_roots,
                &spec.subscriptions,
            ) {
                legacy.remove();
            }
            Some(subscription::SubscriptionStore::new(Arc::clone(state)))
        }
        None => {
            if spec.store_subscribe {
                debug!("Subscription store unavailable; continuing without persistence");
            }
            None
        }
    };
    ClaimedState {
        state_db,
        subscriptions,
    }
}

#[cfg(all(unix, feature = "ebpf"))]
pub fn claim_state_with_spec(
    state_db: Option<Arc<state::StateDb>>,
    reset: bool,
    spec: &DeferredClaimSpec,
    data_dir: &std::path::Path,
    legacy_roots: impl IntoIterator<Item = PathBuf>,
    degradations: &degradations::Degradations,
) -> ClaimedState {
    claim_state_with_spec_and_reporter(
        state_db,
        reset,
        spec,
        data_dir,
        legacy_roots,
        Some(&|entry| report_to(degradations, entry)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use parking_lot::Mutex;

    #[test]
    fn open_and_claim_with_reporter_works_cross_platform() {
        let root = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config.runtime_mut().store_subscribe = true;
        let reported = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&reported);
        let reporter = move |entry: PersistenceDegradation| {
            sink.lock().push(entry);
        };

        let (db, reset) =
            open_state_db_with_reporter(false, &config, root.path(), Some(&reporter)).unwrap();
        assert!(db.is_some());
        assert!(!reset);
        assert!(reported.lock().is_empty());

        let claimed = claim_state_with_reporter(
            db,
            reset,
            &config,
            root.path(),
            std::iter::empty(),
            Some(&reporter),
        );
        assert!(claimed.state_db.is_some());
        assert!(reported.lock().is_empty());
        drop(claimed);

        let missing = root.path().join("does-not-exist");
        let (db, reset) =
            open_state_db_with_reporter(false, &config, &missing, Some(&reporter)).unwrap();
        assert!(db.is_none());
        assert!(!reset);
        let events = reported.lock();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].code, "persistence_unavailable");
        assert_eq!(events[0].reason, "unavailable");
    }
}
