//! Process-scoped Tailscale/Headscale supervisor for `honk-core`.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context as _;
use honk_config::Config;
use honk_config::tailscale::TailscaleConfig;
use honk_outbound::proxy::ProxyRegistry;
use honk_provider::download_route::SharedOutbounds;
use honk_provider::state::{StateDb, load_tailscale_identity, save_tailscale_identity};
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
        // Without the shared database a new identity could replace one that is only there.
        let moves = tailscales.iter().any(|ts| ts.state_directory.is_some());
        let (state, keep_new) = match state {
            None if moves && data_dir.join("state/honk.db").exists() => {
                match StateDb::open(&data_dir) {
                    Ok(shared) => (Some(Arc::new(shared)), true),
                    Err(error) => {
                        warn!(%error, "cannot look for the keys Tailscale used before state_directory; new keys last until honk stops");
                        (None, false)
                    }
                }
            }
            state => (state, true),
        };
        let states = instance_states(&tailscales, &data_dir, state.as_ref())?;
        let identities = tailscales
            .iter()
            .zip(&states)
            .map(|(ts, own)| {
                load_or_create_identity(ts, own.as_deref(), state.as_deref(), keep_new)
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        for ((ts, identity), state) in tailscales.into_iter().zip(identities).zip(states) {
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
            let identity_cb: Option<IdentityRotationCallback> = (!ts.ephemeral)
                .then(|| {
                    state.as_ref().map(|db| {
                        let db = Arc::clone(db);
                        let instance_name = ts.name.clone();
                        Arc::new(move |next: &NodeIdentity| match next.to_json_bytes() {
                            Ok(encoded) => {
                                if let Err(err) =
                                    save_tailscale_identity(&db, &instance_name, &encoded)
                                {
                                    warn!(
                                        tailscale = %instance_name,
                                        error = %err,
                                        "Failed to persist rotated Tailscale NodeIdentity"
                                    );
                                }
                            }
                            Err(err) => {
                                warn!(
                                    tailscale = %instance_name,
                                    error = %err,
                                    "Failed to serialize rotated Tailscale NodeIdentity"
                                );
                            }
                        }) as IdentityRotationCallback
                    })
                })
                .flatten();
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

/// The database of each instance: the one in its `state_directory`, else `shared`.
fn instance_states(
    tailscales: &[&TailscaleConfig],
    data_dir: &std::path::Path,
    shared: Option<&Arc<StateDb>>,
) -> anyhow::Result<Vec<Option<Arc<StateDb>>>> {
    // One process must not open a database twice, so each directory is opened once.
    let mut opened = HashMap::new();
    if let Some(shared) = shared
        && let Ok(dir) = data_dir.canonicalize()
    {
        opened.insert(dir, Arc::clone(shared));
    }
    let mut own = |ts: &TailscaleConfig| -> anyhow::Result<Option<Arc<StateDb>>> {
        let Some(dir) = ts.own_state_dir(data_dir).filter(|_| !ts.ephemeral) else {
            return Ok(shared.cloned());
        };
        std::fs::create_dir_all(&dir)?;
        let same = dir.canonicalize()?;
        if let Some(state) = opened.get(&same) {
            return Ok(Some(Arc::clone(state)));
        }
        let state = Arc::new(StateDb::open(&dir)?);
        opened.insert(same, Arc::clone(&state));
        Ok(Some(state))
    };
    tailscales
        .iter()
        .map(|ts| own(ts).with_context(|| format!("state_directory of Tailscale '{}'", ts.name)))
        .collect()
}

/// `shared` holds the identity from before the instance had a `state_directory`.
fn load_or_create_identity(
    ts: &TailscaleConfig,
    state: Option<&StateDb>,
    shared: Option<&StateDb>,
    keep_new: bool,
) -> anyhow::Result<NodeIdentity> {
    let Some(db) = state.filter(|_| !ts.ephemeral) else {
        return Ok(NodeIdentity::generate());
    };
    let parse = |raw: Vec<u8>| {
        NodeIdentity::from_json_bytes(&raw).map_err(|err| {
            anyhow::anyhow!(
                "corrupt persisted Tailscale identity for '{}': {err}",
                ts.name
            )
        })
    };
    if let Some(raw) = load_tailscale_identity(db, &ts.name)? {
        return parse(raw);
    }
    if let Some(shared) = shared.filter(|shared| !std::ptr::eq(*shared, db))
        && let Some(raw) = load_tailscale_identity(shared, &ts.name)?
    {
        save_tailscale_identity(db, &ts.name, &raw)?;
        return parse(raw);
    }
    let identity = NodeIdentity::generate();
    if keep_new {
        save_tailscale_identity(db, &ts.name, &identity.to_json_bytes()?)?;
    }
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
