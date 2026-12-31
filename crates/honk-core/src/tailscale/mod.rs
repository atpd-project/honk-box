//! Process-scoped Tailscale/Headscale supervisor for `honk-core`.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context as _;
use honk_config::Config;
use honk_config::tailscale::TailscaleConfig;
use honk_outbound::proxy::ProxyRegistry;
use honk_provider::download_route::SharedOutbounds;
use honk_provider::state::{
    PriorDbEvidence, StateDb, StateError, TailscaleIdentityFileError, has_prior_db_evidence,
    load_tailscale_identity_file, load_tailscale_identity_record,
    recover_tailscale_identity_from_backups, save_tailscale_identity_file,
    save_tailscale_identity_with_timestamp, tailscale_identity_path,
};
use honk_tailscale::control::ControlConfig;
use honk_tailscale::disco::PeerRoute;
use honk_tailscale::engine::{
    ExitNodeUpdateError, IdentityRotationCallback, TailscaleEngine, TailscaleHandle,
    TailscaleInboundHandler,
};
use honk_tailscale::keys::NodeIdentity;
use honk_tailscale::transport::TailscaleTransport;
use parking_lot::Mutex;
use tokio::task::JoinHandle;
use tracing::{info, warn};

mod inbound;
mod transport;

use inbound::CoreInboundForwarder;
pub use transport::CoreTailscaleTransport;

#[cfg(all(unix, feature = "ebpf", test))]
mod tests;

/// Runtime peer summary included in [`TailscaleStatusSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TailscalePeerStatus {
    pub id: u64,
    pub name: String,
    pub online: bool,
    pub addresses: Vec<String>,
    pub allowed_ips: Vec<String>,
    pub route: Option<String>,
    pub direct_rtt_ms: Option<u64>,
}

/// Runtime status snapshot of one `tailscale { ... }` instance.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TailscaleStatusSnapshot {
    pub name: String,
    pub control_url: String,
    pub ephemeral: bool,
    pub accept_routes: bool,
    pub detour: Option<String>,
    pub exit_node: Option<String>,
    pub exit_node_active: bool,
    pub advertise_exit_node: bool,
    pub advertise_routes: Vec<String>,
    pub advertise_tags: Vec<String>,
    pub ready: bool,
    pub auth_url: Option<String>,
    pub self_ips: Vec<IpAddr>,
    pub observed_endpoints: Vec<SocketAddr>,
    pub peers: Vec<TailscalePeerStatus>,
}

/// Typed runtime mutation error returned by [`TailscaleManager`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TailscaleControlError {
    NotFound(String),
    InvalidInput(String),
    Conflict(String),
    Unavailable(String),
}

impl std::fmt::Display for TailscaleControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(msg)
            | Self::InvalidInput(msg)
            | Self::Conflict(msg)
            | Self::Unavailable(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for TailscaleControlError {}

struct InstanceEntry {
    control_url: String,
    ephemeral: bool,
    accept_routes: bool,
    detour: Option<String>,
    advertise_exit_node: bool,
    advertise_routes: Vec<String>,
    advertise_tags: Vec<String>,
    engine: Mutex<Option<TailscaleEngine>>,
    handle: TailscaleHandle,
    #[cfg(test)]
    identity: NodeIdentity,
}

/// Callback invoked whenever a Tailscale instance changes readiness state.
pub type LivenessCallback = Arc<dyn Fn(&str) + Send + Sync>;

/// Factory building a [`TailscaleTransport`] for each configured instance.
pub type TransportFactory =
    Arc<dyn Fn(&TailscaleConfig) -> Arc<dyn TailscaleTransport> + Send + Sync>;

/// Process-owned supervisor managing every configured `tailscale { ... }` instance.
pub struct TailscaleManager {
    instances: HashMap<String, InstanceEntry>,
    watchers: Mutex<Vec<JoinHandle<()>>>,
}

impl TailscaleManager {
    /// A manager of one instance whose engine the test drives itself.
    #[cfg(test)]
    pub(crate) fn with_engine_for_test(
        name: &str,
        engine: TailscaleEngine,
        handle: TailscaleHandle,
    ) -> Arc<Self> {
        let entry = InstanceEntry {
            control_url: String::new(),
            ephemeral: true,
            accept_routes: false,
            detour: None,
            advertise_exit_node: false,
            advertise_routes: Vec::new(),
            advertise_tags: Vec::new(),
            engine: Mutex::new(Some(engine)),
            handle,
            identity: NodeIdentity::generate(),
        };
        Arc::new(Self {
            instances: HashMap::from([(name.to_owned(), entry)]),
            watchers: Mutex::default(),
        })
    }

    /// Start all configured Tailscale instances with optional [`SharedOutbounds`] for `detour` dialing.
    pub(crate) async fn start_all_with_outbounds(
        config: &Config,
        state: Option<Arc<StateDb>>,
        outbounds: Option<SharedOutbounds>,
        notify_liveness: LivenessCallback,
    ) -> anyhow::Result<Arc<Self>> {
        let factory_outbounds = outbounds.clone();
        Self::start_all_with_transport(
            config,
            state,
            outbounds,
            notify_liveness,
            Arc::new(move |ts| match &factory_outbounds {
                Some(shared) => Arc::new(CoreTailscaleTransport::with_outbounds(
                    ts.detour.clone(),
                    shared.clone(),
                )),
                None => Arc::new(CoreTailscaleTransport::new(ts.detour.clone())),
            }),
        )
        .await
    }

    /// Start all instances with an explicit transport factory (used by unit/loopback tests).
    pub async fn start_all_with_transport(
        config: &Config,
        state: Option<Arc<StateDb>>,
        outbounds: Option<SharedOutbounds>,
        notify_liveness: LivenessCallback,
        transport_factory: TransportFactory,
    ) -> anyhow::Result<Arc<Self>> {
        let tailscales: Vec<_> = config.tailscales().collect();
        let mut instances = HashMap::with_capacity(tailscales.len());
        let mut watchers = Vec::with_capacity(tailscales.len());

        // Load every identity before starting any engine, so a failure leaves none running.
        let data_dir = honk_config::paths::state_dir_for(&config.runtime().data_dir);
        let shared = open_shared_root(&tailscales, &data_dir, state);
        let instance_roots = instance_roots(&tailscales, &data_dir, &shared);
        let identities = tailscales
            .iter()
            .zip(&instance_roots)
            .map(|(ts, own)| load_or_create_identity(ts, own, &shared))
            .collect::<anyhow::Result<Vec<_>>>()?;
        for ((ts, identity), own) in tailscales.into_iter().zip(identities).zip(instance_roots) {
            let hostname = ts
                .hostname
                .clone()
                .unwrap_or_else(|| default_hostname(&ts.name));
            let control_url = ts.effective_control_url().to_owned();
            let ctrl_cfg = ControlConfig {
                control_url: control_url.clone(),
                auth_key: ts.auth_key.clone(),
                hostname,
                ephemeral: ts.ephemeral,
                accept_routes: ts.accept_routes,
                exit_node: ts.exit_node.clone(),
                advertise_exit_node: ts.advertise_exit_node,
                advertise_routes: ts.advertise_routes.clone(),
                advertise_tags: ts.advertise_tags.clone(),
                client_version: Some(env!("HONK_VERSION").to_owned()),
            };
            let transport = transport_factory(ts);
            let native_api_forward = (config.experimental.native_api.enabled
                && config.experimental.native_api.allow_tailscale)
                .then(|| {
                    config
                        .experimental
                        .native_api
                        .listen
                        .parse::<SocketAddr>()
                        .ok()
                        .filter(|addr| addr.port() != 0)
                        .map(|addr| {
                            let ip = if addr.ip().is_unspecified() {
                                if addr.is_ipv6() {
                                    IpAddr::V6(Ipv6Addr::LOCALHOST)
                                } else {
                                    IpAddr::V4(Ipv4Addr::LOCALHOST)
                                }
                            } else {
                                addr.ip()
                            };
                            SocketAddr::new(ip, addr.port())
                        })
                })
                .flatten();
            let inbound_handler: Option<Arc<dyn TailscaleInboundHandler>> = (ts
                .advertise_exit_node
                || !ts.advertise_routes.is_empty()
                || native_api_forward.is_some())
            .then(|| {
                Arc::new(
                    CoreInboundForwarder::new(
                        ts.name.clone(),
                        ts.advertise_exit_node,
                        ts.advertise_routes.clone(),
                        outbounds.clone(),
                    )
                    .with_native_api_forward(native_api_forward),
                ) as Arc<dyn TailscaleInboundHandler>
            });
            let identity_cb: Option<IdentityRotationCallback> = (!ts.ephemeral).then(|| {
                build_identity_rotation_cb(own.root.clone(), own.db.clone(), ts.name.clone())
            });
            let engine_opts = honk_tailscale::engine::EngineOptions {
                accept_routes: ctrl_cfg.accept_routes,
                exit_node: ctrl_cfg.exit_node.clone(),
                advertise_exit_node: ctrl_cfg.advertise_exit_node,
                advertise_routes: ctrl_cfg.advertise_routes.clone(),
                inbound_handler,
                relay_server_port: ts.relay_server_port,
                taildrop_dir: ts.taildrop_dir.as_ref().map(std::path::PathBuf::from),
                ssh: ts.ssh,
                system_interface: ts.system_interface,
                system_interface_name: ts.system_interface_name.clone(),
            };
            let (engine, handle) = TailscaleEngine::start_with_options(
                ctrl_cfg,
                identity.clone(),
                transport,
                engine_opts,
                identity_cb,
            );

            let watch_name = ts.name.clone();
            let watch_handle = handle.clone();
            let watch_notify = Arc::clone(&notify_liveness);
            watchers.push(tokio::spawn(async move {
                watch_instance(watch_name, watch_handle, watch_notify).await;
            }));

            info!(tailscale = %ts.name, control_url = %control_url, "Started Tailscale instance");
            instances.insert(
                ts.name.clone(),
                InstanceEntry {
                    control_url,
                    ephemeral: ts.ephemeral,
                    accept_routes: ts.accept_routes,
                    detour: ts.detour.clone(),
                    advertise_exit_node: ts.advertise_exit_node,
                    advertise_routes: ts
                        .advertise_routes
                        .iter()
                        .map(ToString::to_string)
                        .collect(),
                    advertise_tags: ts.advertise_tags.clone(),
                    engine: Mutex::new(Some(engine)),
                    handle,
                    #[cfg(test)]
                    identity,
                },
            );
        }

        Ok(Arc::new(Self {
            instances,
            watchers: Mutex::new(watchers),
        }))
    }

    /// Register all active Tailscale handles into [`ProxyRegistry`] for outbound dialing.
    pub fn register_outbounds(&self, registry: &ProxyRegistry) {
        for (name, entry) in &self.instances {
            registry.register_tailscale_backend(name.clone(), Arc::new(entry.handle.clone()));
        }
    }

    /// Retrieve a clonable handle for a named instance.
    pub fn get(&self, name: &str) -> Option<TailscaleHandle> {
        self.instances.get(name).map(|entry| entry.handle.clone())
    }

    /// Snapshot live status for one named instance.
    pub fn snapshot(&self, name: &str) -> Option<TailscaleStatusSnapshot> {
        self.instances
            .get(name)
            .map(|entry| snapshot_entry(name, entry))
    }

    /// Update an instance's active `exit_node` selector at runtime and return the updated snapshot.
    pub fn set_exit_node(
        &self,
        name: &str,
        exit_node: Option<String>,
    ) -> Result<TailscaleStatusSnapshot, TailscaleControlError> {
        let entry = self.instances.get(name).ok_or_else(|| {
            TailscaleControlError::NotFound(format!("unknown tailscale instance '{name}'"))
        })?;
        entry
            .handle
            .set_exit_node(exit_node)
            .map_err(|err| match err {
                ExitNodeUpdateError::InvalidSelector(msg) => {
                    TailscaleControlError::InvalidInput(msg)
                }
                ExitNodeUpdateError::PeerNotAvailable(sel) => TailscaleControlError::InvalidInput(
                    format!("exit_node '{sel}' matches no unique peer advertising a default route"),
                ),
                ExitNodeUpdateError::Conflict(msg) => {
                    TailscaleControlError::Conflict(msg.to_owned())
                }
            })?;
        Ok(snapshot_entry(name, entry))
    }

    /// Request immediate NodeKey rotation and control-plane re-registration on one instance.
    pub async fn trigger_reauth(&self, name: &str) -> Result<(), TailscaleControlError> {
        let handle = self.get(name).ok_or_else(|| {
            TailscaleControlError::NotFound(format!("unknown tailscale instance '{name}'"))
        })?;
        handle
            .trigger_reauth()
            .await
            .map_err(|err| TailscaleControlError::Unavailable(err.to_string()))
    }

    /// Snapshot live status, readiness, and pending `AuthURL` for every running instance.
    pub fn snapshots(&self) -> Vec<TailscaleStatusSnapshot> {
        let mut names: Vec<&String> = self.instances.keys().collect();
        names.sort();
        names
            .into_iter()
            .filter_map(|name| self.snapshot(name))
            .collect()
    }

    /// Snapshot the loaded/generated [`NodeIdentity`] for `name`.
    #[cfg(test)]
    pub fn identity(&self, name: &str) -> Option<&NodeIdentity> {
        self.instances.get(name).map(|entry| &entry.identity)
    }

    /// Stop background watchers and cleanly shut down all running Tailscale engines.
    pub async fn shutdown(&self) {
        let handles: Vec<JoinHandle<()>> = {
            let mut guard = self.watchers.lock();
            std::mem::take(&mut *guard)
        };
        for handle in handles {
            handle.abort();
            let _ = handle.await;
        }
        let engines: Vec<TailscaleEngine> = self
            .instances
            .values()
            .filter_map(|entry| entry.engine.lock().take())
            .collect();
        for engine in engines {
            engine.shutdown().await;
        }
    }
}

fn snapshot_entry(name: &str, entry: &InstanceEntry) -> TailscaleStatusSnapshot {
    let peers = entry
        .handle
        .peer_summaries()
        .into_iter()
        .map(|p| TailscalePeerStatus {
            id: p.id,
            name: p.name,
            online: p.online,
            addresses: p.addresses.into_iter().map(|n| n.to_string()).collect(),
            allowed_ips: p.allowed_ips.into_iter().map(|n| n.to_string()).collect(),
            route: p.route.map(|r| match r {
                PeerRoute::Direct(addr) => format!("direct:{addr}"),
                PeerRoute::Derp(region) => format!("derp:{region}"),
            }),
            direct_rtt_ms: p.direct_rtt.map(|d| d.as_millis() as u64),
        })
        .collect();
    TailscaleStatusSnapshot {
        name: name.to_owned(),
        control_url: entry.control_url.clone(),
        ephemeral: entry.ephemeral,
        accept_routes: entry.accept_routes,
        detour: entry.detour.clone(),
        exit_node: entry.handle.exit_node(),
        exit_node_active: entry.handle.exit_node_active(),
        advertise_exit_node: entry.advertise_exit_node,
        advertise_routes: entry.advertise_routes.clone(),
        advertise_tags: entry.advertise_tags.clone(),
        ready: entry.handle.is_ready(),
        auth_url: entry.handle.auth_url(),
        self_ips: entry.handle.self_ips(),
        observed_endpoints: entry.handle.observed_endpoints(),
        peers,
    }
}

fn default_hostname(instance_name: &str) -> String {
    #[cfg(unix)]
    {
        let mut buf = [0u8; 256];
        // SAFETY: POSIX `gethostname` writes a NUL-terminated string within `buf.len()`.
        let rc = unsafe { libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len()) };
        if rc == 0 {
            let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            if let Ok(s) = std::str::from_utf8(&buf[..end]) {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return format!("{trimmed}-{instance_name}");
                }
            }
        }
    }
    #[cfg(windows)]
    if let Ok(computer) = std::env::var("COMPUTERNAME")
        && !computer.is_empty()
    {
        return format!("{computer}-{instance_name}");
    }
    format!("honk-{instance_name}")
}

#[derive(Clone)]
struct InstanceRoot {
    root: PathBuf,
    db: Option<Arc<StateDb>>,
    db_open_error: Option<StateError>,
}

fn unix_now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn same_root(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

/// Resolves the shared `data_dir` state root. When the caller did not pass an already-open
/// `StateDb` and any non-ephemeral instance exists, opens `honk.db` only if it already exists on
/// disk (recording any open error instead of silently downgrading to throwaway keys).
fn open_shared_root(
    tailscales: &[&TailscaleConfig],
    data_dir: &Path,
    state: Option<Arc<StateDb>>,
) -> InstanceRoot {
    if let Some(db) = state {
        return InstanceRoot {
            root: data_dir.to_path_buf(),
            db: Some(db),
            db_open_error: None,
        };
    }
    let has_persistent = tailscales.iter().any(|ts| !ts.ephemeral);
    if !has_persistent {
        return InstanceRoot {
            root: data_dir.to_path_buf(),
            db: None,
            db_open_error: None,
        };
    }
    match has_prior_db_evidence(data_dir) {
        Ok(evidence) if evidence.has_db_file => match StateDb::open(data_dir) {
            Ok(db) => InstanceRoot {
                root: data_dir.to_path_buf(),
                db: Some(Arc::new(db)),
                db_open_error: None,
            },
            Err(error) => InstanceRoot {
                root: data_dir.to_path_buf(),
                db: None,
                db_open_error: Some(error),
            },
        },
        Ok(_) => InstanceRoot {
            root: data_dir.to_path_buf(),
            db: None,
            db_open_error: None,
        },
        Err(error) => InstanceRoot {
            root: data_dir.to_path_buf(),
            db: None,
            db_open_error: Some(error),
        },
    }
}

/// The state root and optional database of each instance: its `state_directory`, else `shared`.
///
/// Database open failures are captured on [`InstanceRoot::db_open_error`] instead of aborting
/// early, so an instance whose dedicated identity file is intact can still start independently
/// when `honk.db` is unavailable or unsupported.
fn instance_roots(
    tailscales: &[&TailscaleConfig],
    data_dir: &Path,
    shared: &InstanceRoot,
) -> Vec<InstanceRoot> {
    // One process must not open a database twice, so each directory is opened once.
    let mut opened: HashMap<PathBuf, (Option<Arc<StateDb>>, Option<StateError>)> = HashMap::new();
    if let Ok(dir) = data_dir.canonicalize() {
        opened.insert(dir, (shared.db.clone(), shared.db_open_error));
    }
    let mut own = |ts: &TailscaleConfig| -> InstanceRoot {
        if ts.ephemeral {
            return InstanceRoot {
                root: data_dir.to_path_buf(),
                db: None,
                db_open_error: None,
            };
        }
        let Some(dir) = ts.own_state_dir(data_dir) else {
            return shared.clone();
        };
        if let Err(err) = std::fs::create_dir_all(&dir) {
            warn!(
                tailscale = %ts.name,
                dir = %dir.display(),
                error = %err,
                "failed to create Tailscale state_directory"
            );
            return InstanceRoot {
                root: dir,
                db: None,
                db_open_error: Some(StateError::Unavailable),
            };
        }
        let canonical = dir.canonicalize().unwrap_or_else(|_| dir.clone());
        if let Some((db, err)) = opened.get(&canonical) {
            return InstanceRoot {
                root: dir,
                db: db.clone(),
                db_open_error: *err,
            };
        }
        let (db, open_error) = match StateDb::open(&dir) {
            Ok(state) => (Some(Arc::new(state)), None),
            Err(err) => (None, Some(err)),
        };
        opened.insert(canonical, (db.clone(), open_error));
        InstanceRoot {
            root: dir,
            db,
            db_open_error: open_error,
        }
    };
    tailscales.iter().map(|ts| own(ts)).collect()
}

fn parse_identity(name: &str, raw: &[u8]) -> anyhow::Result<NodeIdentity> {
    NodeIdentity::from_json_bytes(raw)
        .map_err(|err| anyhow::anyhow!("corrupt persisted Tailscale identity for '{name}': {err}"))
}

fn mirror_identity_to_db(db: Option<&StateDb>, name: &str, updated_at: i64, encoded: &[u8]) {
    if let Some(db) = db
        && let Err(err) = save_tailscale_identity_with_timestamp(db, name, updated_at, encoded)
    {
        warn!(
            tailscale = %name,
            error = %err,
            "Failed to mirror Tailscale NodeIdentity to honk.db"
        );
    }
}

fn build_identity_rotation_cb(
    instance_root: PathBuf,
    mirror_db: Option<Arc<StateDb>>,
    instance_name: String,
) -> IdentityRotationCallback {
    Arc::new(move |next: &NodeIdentity| match next.to_json_bytes() {
        Ok(encoded) => {
            let now = unix_now_secs();
            if let Err(err) =
                save_tailscale_identity_file(&instance_root, &instance_name, now, &encoded)
            {
                warn!(
                    tailscale = %instance_name,
                    error = %err,
                    "Failed to persist rotated Tailscale NodeIdentity to identity file"
                );
            }
            mirror_identity_to_db(mirror_db.as_deref(), &instance_name, now, &encoded);
        }
        Err(err) => {
            warn!(
                tailscale = %instance_name,
                error = %err,
                "Failed to serialize rotated Tailscale NodeIdentity"
            );
        }
    })
}

/// Loads or creates the persistent identity for `ts`:
/// 1. Dedicated identity file in `own.root` (primary store; wins on ties, syncs rollback drift).
/// 2. Legacy `tailscale_state` row in `own.db` (one-time migration to file, row retained).
/// 3. Shared-root takeover (`shared` file / `shared.db` row) when `state_directory` is set.
/// 4. Read-only `.bak` recovery (`honk.db.v*.bak`, newest version first, own root then shared).
/// 5. Fail closed if any prior-state evidence or DB/file error exists; generate only on a genuinely
///    fresh install.
fn load_or_create_identity(
    ts: &TailscaleConfig,
    own: &InstanceRoot,
    shared: &InstanceRoot,
) -> anyhow::Result<NodeIdentity> {
    if ts.ephemeral {
        return Ok(NodeIdentity::generate());
    }

    let distinct_shared = !same_root(&own.root, &shared.root);
    let mut file_corrupt_reason: Option<String> = None;
    let mut shared_file_corrupt_reason: Option<String> = None;

    // 1. Primary store: dedicated identity file under <own.root>/state/tailscale/.
    match load_tailscale_identity_file(&own.root, &ts.name) {
        Ok(Some(file_rec)) => match parse_identity(&ts.name, &file_rec.record) {
            Ok(file_identity) => {
                if let Some(db) = own.db.as_deref() {
                    match load_tailscale_identity_record(db, &ts.name) {
                        Ok(Some(db_rec)) => match NodeIdentity::from_json_bytes(&db_rec.record) {
                            Ok(db_identity) if db_identity != file_identity => {
                                if db_rec.updated_at > file_rec.updated_at {
                                    warn!(
                                        tailscale = %ts.name,
                                        file_updated_at = file_rec.updated_at,
                                        db_updated_at = db_rec.updated_at,
                                        "Tailscale identity in honk.db is newer than identity file; re-syncing identity file from honk.db"
                                    );
                                    save_tailscale_identity_file(
                                        &own.root,
                                        &ts.name,
                                        db_rec.updated_at,
                                        &db_rec.record,
                                    )
                                    .with_context(|| {
                                        format!(
                                            "failed to re-sync Tailscale identity file for '{}' from newer honk.db row",
                                            ts.name
                                        )
                                    })?;
                                    return Ok(db_identity);
                                }
                                warn!(
                                    tailscale = %ts.name,
                                    file_updated_at = file_rec.updated_at,
                                    db_updated_at = db_rec.updated_at,
                                    "Tailscale identity file differs from honk.db row; keeping identity file and re-syncing honk.db"
                                );
                                mirror_identity_to_db(
                                    Some(db),
                                    &ts.name,
                                    file_rec.updated_at,
                                    &file_rec.record,
                                );
                                return Ok(file_identity);
                            }
                            Ok(_) => return Ok(file_identity),
                            Err(_) => {
                                warn!(
                                    tailscale = %ts.name,
                                    "Legacy honk.db Tailscale row is corrupt; keeping valid identity file and re-syncing honk.db"
                                );
                                mirror_identity_to_db(
                                    Some(db),
                                    &ts.name,
                                    file_rec.updated_at,
                                    &file_rec.record,
                                );
                                return Ok(file_identity);
                            }
                        },
                        Ok(None) => {
                            // DB row missing (e.g. honk.db rebuilt empty): mirror file back for rollback parity.
                            mirror_identity_to_db(
                                Some(db),
                                &ts.name,
                                file_rec.updated_at,
                                &file_rec.record,
                            );
                            return Ok(file_identity);
                        }
                        Err(err) => {
                            warn!(
                                tailscale = %ts.name,
                                error = %err,
                                "Failed to read legacy honk.db Tailscale row; proceeding with dedicated identity file"
                            );
                            return Ok(file_identity);
                        }
                    }
                }
                if let Some(err) = own.db_open_error {
                    warn!(
                        tailscale = %ts.name,
                        error = %err,
                        "State database is unavailable; proceeding independently with dedicated Tailscale identity file"
                    );
                }
                return Ok(file_identity);
            }
            Err(err) => {
                file_corrupt_reason = Some(err.to_string());
            }
        },
        Ok(None) => {}
        Err(TailscaleIdentityFileError::Unsafe(refusal)) => {
            let path = tailscale_identity_path(&own.root, &ts.name);
            anyhow::bail!(
                "refusing to start Tailscale '{}': identity path {} failed security check ({refusal}); \
                 not consuming auth_key or registering a duplicate node — fix permissions/remove symlink \
                 or restore a valid private identity file",
                ts.name,
                path.display()
            );
        }
        Err(TailscaleIdentityFileError::Corrupt(reason)) => {
            file_corrupt_reason = Some(reason);
        }
        Err(TailscaleIdentityFileError::Io(reason)) => {
            let path = tailscale_identity_path(&own.root, &ts.name);
            anyhow::bail!(
                "refusing to start Tailscale '{}': could not read identity file {} ({reason}); \
                 not consuming auth_key or registering a duplicate node — restore access to the state directory \
                 or explicitly wipe it to re-register",
                ts.name,
                path.display()
            );
        }
    }

    // 2. Legacy tailscale_state row in the instance's own DB (one-time migration; retain row).
    if let Some(db) = own.db.as_deref()
        && let Some(db_rec) = load_tailscale_identity_record(db, &ts.name)?
    {
        let identity = parse_identity(&ts.name, &db_rec.record)?;
        save_tailscale_identity_file(&own.root, &ts.name, db_rec.updated_at, &db_rec.record)
            .with_context(|| {
                format!(
                    "failed to migrate Tailscale '{}' identity from honk.db to dedicated identity file",
                    ts.name
                )
            })?;
        if file_corrupt_reason.is_some() {
            warn!(
                tailscale = %ts.name,
                "Repaired corrupt Tailscale identity file from legacy honk.db row"
            );
        }
        return Ok(identity);
    }

    // 3. Shared-root takeover when state_directory points away from data_dir.
    if distinct_shared {
        let shared_file = match load_tailscale_identity_file(&shared.root, &ts.name) {
            Ok(Some(rec)) => match parse_identity(&ts.name, &rec.record) {
                Ok(id) => Some((rec, id)),
                Err(err) => {
                    shared_file_corrupt_reason = Some(err.to_string());
                    None
                }
            },
            Ok(None) => None,
            Err(TailscaleIdentityFileError::Unsafe(refusal)) => {
                let path = tailscale_identity_path(&shared.root, &ts.name);
                anyhow::bail!(
                    "refusing to start Tailscale '{}': shared identity path {} failed security check ({refusal}); \
                     not consuming auth_key or registering a duplicate node",
                    ts.name,
                    path.display()
                );
            }
            Err(TailscaleIdentityFileError::Corrupt(reason)) => {
                shared_file_corrupt_reason = Some(reason);
                None
            }
            Err(TailscaleIdentityFileError::Io(reason)) => {
                let path = tailscale_identity_path(&shared.root, &ts.name);
                anyhow::bail!(
                    "refusing to start Tailscale '{}': could not read shared identity file {} ({reason}); \
                     not consuming auth_key or registering a duplicate node",
                    ts.name,
                    path.display()
                );
            }
        };
        let shared_row = match shared.db.as_deref() {
            Some(db) => match load_tailscale_identity_record(db, &ts.name)? {
                Some(rec) => Some((rec.clone(), parse_identity(&ts.name, &rec.record)?)),
                None => None,
            },
            None => None,
        };
        let chosen = match (shared_file, shared_row) {
            (Some((f_rec, f_id)), Some((d_rec, d_id))) => {
                if d_rec.updated_at > f_rec.updated_at {
                    Some((d_rec, d_id))
                } else {
                    Some((f_rec, f_id))
                }
            }
            (Some(f), None) => Some(f),
            (None, Some(d)) => Some(d),
            (None, None) => None,
        };
        if let Some((rec, identity)) = chosen {
            save_tailscale_identity_file(&own.root, &ts.name, rec.updated_at, &rec.record)
                .with_context(|| {
                    format!(
                        "failed to copy Tailscale '{}' identity into state_directory identity file",
                        ts.name
                    )
                })?;
            mirror_identity_to_db(own.db.as_deref(), &ts.name, rec.updated_at, &rec.record);
            return Ok(identity);
        }
    }

    // 4. Read-only recovery from honk.db.v*.bak (newest version first, own root then shared root).
    let mut found_any_backup = false;
    let mut backup_scan_error: Option<StateError> = None;
    let search_roots: Vec<&Path> = if distinct_shared {
        vec![own.root.as_path(), shared.root.as_path()]
    } else {
        vec![own.root.as_path()]
    };
    for root in &search_roots {
        match recover_tailscale_identity_from_backups(root, &ts.name, |raw| {
            NodeIdentity::from_json_bytes(raw).is_ok()
        }) {
            Ok(res) => {
                found_any_backup |= res.found_any_backup;
                if let Some((bak_name, rec)) = res.recovered {
                    let identity = parse_identity(&ts.name, &rec.record)?;
                    save_tailscale_identity_file(&own.root, &ts.name, rec.updated_at, &rec.record)
                        .with_context(|| {
                            format!(
                                "failed to materialize recovered Tailscale '{}' identity from {bak_name}",
                                ts.name
                            )
                        })?;
                    mirror_identity_to_db(own.db.as_deref(), &ts.name, rec.updated_at, &rec.record);
                    warn!(
                        tailscale = %ts.name,
                        backup = %bak_name,
                        "Recovered Tailscale NodeIdentity from pre-migration backup and materialized identity file"
                    );
                    return Ok(identity);
                }
            }
            Err(StateError::Unsafe(refusal)) => {
                anyhow::bail!(
                    "refusing to start Tailscale '{}': state directory {} failed security check during backup recovery ({refusal}); \
                     not consuming auth_key or registering a duplicate node",
                    ts.name,
                    root.display()
                );
            }
            Err(err) => {
                backup_scan_error.get_or_insert(err);
            }
        }
    }

    // 5. Fail closed if there is any evidence of prior state or storage error.
    let mut blockers: Vec<String> = Vec::new();
    if let Some(reason) = file_corrupt_reason {
        blockers.push(format!(
            "corrupt identity file at {} ({reason}) with no usable DB or .bak fallback",
            tailscale_identity_path(&own.root, &ts.name).display()
        ));
    }
    if let Some(reason) = shared_file_corrupt_reason {
        blockers.push(format!(
            "corrupt shared identity file at {} ({reason}) with no usable DB or .bak fallback",
            tailscale_identity_path(&shared.root, &ts.name).display()
        ));
    }
    if let Some(err) = own.db_open_error {
        blockers.push(format!(
            "state database in {} could not be opened cleanly ({err})",
            own.root.display()
        ));
    }
    if distinct_shared && let Some(err) = shared.db_open_error {
        blockers.push(format!(
            "shared state database in {} could not be opened cleanly ({err})",
            shared.root.display()
        ));
    }
    if found_any_backup {
        blockers.push(format!(
            "pre-migration backup(s) (honk.db.v*.bak) exist but hold no usable identity row for '{}'",
            ts.name
        ));
    }
    if let Some(err) = backup_scan_error {
        blockers.push(format!("failed to scan pre-migration backups ({err})"));
    }

    let check_evidence = |root: &Path,
                          db_open: bool,
                          db_open_error: Option<StateError>,
                          blockers: &mut Vec<String>| {
        match has_prior_db_evidence(root) {
            Ok(PriorDbEvidence {
                has_db_file,
                has_corrupt_copy,
                has_schema_backup,
            }) => {
                if has_corrupt_copy {
                    blockers.push(format!(
                        "corrupt database archive {}/state/honk.db.corrupt exists",
                        root.display()
                    ));
                }
                if has_schema_backup && !found_any_backup {
                    blockers.push(format!(
                        "pre-migration backup(s) exist in {}/state/ with no usable row",
                        root.display()
                    ));
                }
                if has_db_file && !db_open && db_open_error.is_none() {
                    blockers.push(format!(
                        "state database {}/state/honk.db exists on disk but is not open",
                        root.display()
                    ));
                }
            }
            Err(err) => {
                blockers.push(format!(
                    "could not inspect state directory {} ({err})",
                    root.display()
                ));
            }
        }
    };
    check_evidence(
        &own.root,
        own.db.is_some(),
        own.db_open_error,
        &mut blockers,
    );
    if distinct_shared {
        check_evidence(
            &shared.root,
            shared.db.is_some(),
            shared.db_open_error,
            &mut blockers,
        );
    }

    if !blockers.is_empty() {
        anyhow::bail!(
            "refusing to generate a new Tailscale identity for '{}' (state root {}): {}; \
             refusing to silently consume auth_key and register a duplicate node/IP — \
             restore the identity file, honk.db, or a honk.db.v*.bak containing '{}', \
             or explicitly wipe the state directory to re-register a new node",
            ts.name,
            own.root.display(),
            blockers.join("; "),
            ts.name
        );
    }

    // 6. Genuinely fresh install: generate, persist primary identity file (verified), and mirror.
    let identity = NodeIdentity::generate();
    let encoded = identity.to_json_bytes()?;
    let now = unix_now_secs();
    save_tailscale_identity_file(&own.root, &ts.name, now, &encoded).with_context(|| {
        format!(
            "failed to persist new Tailscale identity file for '{}' in {}",
            ts.name,
            own.root.display()
        )
    })?;
    mirror_identity_to_db(own.db.as_deref(), &ts.name, now, &encoded);
    Ok(identity)
}

async fn watch_instance(name: String, handle: TailscaleHandle, notify_liveness: LivenessCallback) {
    let mut ready_rx = handle.readiness_watcher();
    let mut last_logged_url: Option<String> = None;
    let mut auth_poll = tokio::time::interval(Duration::from_millis(250));
    auth_poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        if let Some(url) = handle.auth_url()
            && last_logged_url.as_deref() != Some(url.as_str())
        {
            warn!(
                tailscale = %name,
                auth_url = %url,
                "Tailscale authentication required: open AuthURL to authorize node"
            );
            last_logged_url = Some(url);
        }

        tokio::select! {
            changed = ready_rx.changed() => {
                if changed.is_err() {
                    return;
                }
                let ready = *ready_rx.borrow();
                info!(tailscale = %name, ready, "Tailscale readiness changed");
                notify_liveness(&name);
            }
            _ = auth_poll.tick() => {}
        }
    }
}
