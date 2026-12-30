//! One mode/target owner for routing and composed datapath flags.
//! Native-enabled processes use transient identities; legacy Clash-only
//! processes continue restoring and persisting their name-based selection.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(all(unix, feature = "ebpf"))]
use anyhow::Context;
#[cfg(all(unix, feature = "ebpf"))]
type SharedEbpfBackend = Arc<tokio::sync::RwLock<Box<dyn honk_ebpf_runtime::ebpf::EbpfBackend>>>;

/// Shared outbound mode; native targets retain identity rather than display names.
#[derive(Debug, Clone)]
pub struct ModeState {
    /// Canonical clash mode: a built-in (`Rule`, `Global`, `Direct`) or the
    /// declared spelling of a custom mode.
    pub mode: String,
    /// Index of `mode` in `modes`; published in `DATAPATH_FLAGS_MAP` and
    /// compared by `clash_mode(...)` in both routers.
    pub mode_id: u8,
    /// Effective mode list, fixed for the process (`mode_list` is restart-required).
    modes: Arc<[String]>,
    pub selection: Selection,
    pub source: ModeSource,
}

/// The GLOBAL selection: a persisted name for legacy Clash-only processes, a
/// transient identity when native is enabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Name(String),
    Target(Option<ModeTarget>),
}

/// Shared routing snapshot, published only through [`DatapathFlagsHandle`].
pub type SharedModeState = Arc<parking_lot::RwLock<ModeState>>;

/// The mode ID last written to `DATAPATH_FLAGS_MAP`. DNS request routing reads
/// it per query because its many entry points hold no `ModeState`; one process
/// has one flags writer and a restart-fixed mode list.
pub fn mode_provider() -> &'static dyn honk_adapter::ModeProvider {
    honk_adapter::global_mode_provider()
}

pub fn published_mode_id() -> u8 {
    honk_adapter::published_mode_id()
}

static MODE_STATE_EPOCH: AtomicU64 = AtomicU64::new(0);

pub(crate) fn mode_state_epoch() -> u64 {
    MODE_STATE_EPOCH.load(Ordering::Acquire)
}

pub(crate) fn bump_mode_state_epoch() {
    MODE_STATE_EPOCH.fetch_add(1, Ordering::AcqRel);
}

fn publish_mode(slot: &SharedModeState, mode: ModeState) {
    honk_adapter::publish_mode_id(mode.mode_id);
    *slot.write() = mode;
    bump_mode_state_epoch();
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeTarget {
    Node { id: uuid::Uuid, name: String },
    Group { id: String, name: String },
}

impl ModeTarget {
    pub fn from_name(
        name: &str,
        config: &honk_config::Config,
        groups: &std::collections::HashMap<String, String>,
    ) -> Option<Self> {
        let mut nodes = config.nodes().filter(|node| node.name == name);
        let node = nodes.next();
        let group = groups.get(name);
        if nodes.next().is_some() || (node.is_some() && group.is_some()) {
            return None;
        }
        match (node, group) {
            (Some(node), None) => Some(Self::Node {
                id: node.id,
                name: node.name.clone(),
            }),
            (None, Some(id)) => Some(Self::Group {
                id: id.clone(),
                name: name.to_owned(),
            }),
            _ => None,
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::Node { name, .. } | Self::Group { name, .. } => name,
        }
    }

    fn present(
        &self,
        config: &honk_config::Config,
        groups: &std::collections::HashMap<String, String>,
    ) -> bool {
        match self {
            Self::Node { id, .. } => config.nodes().any(|node| node.id == *id),
            Self::Group { id, name } => groups.get(name) == Some(id),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeSource {
    Config,
    Runtime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeOverride {
    Unchanged,
    Direct,
    Block,
    Node(uuid::Uuid),
    Group(String),
}

impl ModeState {
    /// Create a state over the built-in modes; an unrecognized `mode` falls back to `Rule`.
    pub fn new(mode: &str, global_selection: impl Into<String>) -> Self {
        Self::with_modes(
            honk_router::builtin_clash_modes().into(),
            mode,
            global_selection,
        )
    }

    /// Create a state over the effective mode list `modes`; an unrecognized
    /// `mode` falls back to `Rule`.
    pub fn with_modes(
        modes: Arc<[String]>,
        mode: &str,
        global_selection: impl Into<String>,
    ) -> Self {
        let mut state = Self {
            mode: "Rule".to_owned(),
            mode_id: 0,
            modes,
            selection: Selection::Name(global_selection.into()),
            source: ModeSource::Config,
        };
        if let Some((name, id)) = state.resolve(mode) {
            (state.mode, state.mode_id) = (name, id);
        }
        state
    }

    pub fn native(modes: Arc<[String]>) -> Self {
        Self {
            selection: Selection::Target(None),
            ..Self::with_modes(modes, "Rule", "")
        }
    }

    /// The effective mode list (`mode-list` in the Clash API).
    pub fn modes(&self) -> &[String] {
        &self.modes
    }

    /// Canonical spelling and id of `mode` in this state's mode list,
    /// ASCII case-insensitive (`"global"` → `"Global"`).
    pub fn resolve(&self, mode: &str) -> Option<(String, u8)> {
        let id = honk_config::experimental::clash_mode_id(&self.modes, mode)?;
        Some((self.modes[usize::from(id)].clone(), id))
    }

    fn set(&mut self, (mode, id): (String, u8)) {
        (self.mode, self.mode_id) = (mode, id);
    }

    pub fn set_mode_str(&mut self, mode: &str) -> bool {
        if let Some(resolved) = self.resolve(mode) {
            self.set(resolved);
            true
        } else {
            false
        }
    }

    pub fn set_global_name(&mut self, name: String) {
        self.selection = Selection::Name(name);
    }

    pub fn is_native(&self) -> bool {
        matches!(self.selection, Selection::Target(_))
    }

    /// Clash GLOBAL display name; native routing uses the target, never this name.
    pub fn global_selection(&self) -> &str {
        match &self.selection {
            Selection::Name(name) => name,
            Selection::Target(target) => target.as_ref().map_or("", ModeTarget::name),
        }
    }

    /// Call with the accepted config and catalog under the config read barrier.
    /// The returned node identity must remain typed through candidate selection.
    pub fn native_override(
        &self,
        outbound: &str,
        must: bool,
        config: &honk_config::Config,
        groups: &std::collections::HashMap<String, String>,
    ) -> ModeOverride {
        let Selection::Target(target) = &self.selection else {
            return ModeOverride::Unchanged;
        };
        if must || outbound == "block" || self.is_rule_like() {
            return ModeOverride::Unchanged;
        }
        if self.is_direct() {
            return ModeOverride::Direct;
        }
        match target
            .as_ref()
            .filter(|target| target.present(config, groups))
        {
            Some(ModeTarget::Node { id, .. }) => ModeOverride::Node(*id),
            Some(ModeTarget::Group { name, .. }) => ModeOverride::Group(name.clone()),
            None => ModeOverride::Block,
        }
    }

    /// Whether the current mode is `Direct`.
    pub fn is_direct(&self) -> bool {
        self.mode_id == 2
    }

    /// Whether the current mode is `Rule`.
    pub fn is_rule(&self) -> bool {
        self.mode_id == 0
    }

    /// Whether the current mode is `Global`.
    pub fn is_global(&self) -> bool {
        self.mode_id == 1
    }

    /// `Rule` or a custom mode: the mode override is the identity, so the
    /// eBPF datapath may offload non-`must` `direct` flows (subject to the
    /// domain-rule constraint).
    pub fn is_rule_like(&self) -> bool {
        !self.is_global() && !self.is_direct()
    }

    /// The mode-dependent part of the eBPF datapath policy.
    #[cfg(all(unix, feature = "ebpf"))]
    pub fn direct_offload_mode_bits(&self) -> u32 {
        if self.is_global() {
            let direct = match &self.selection {
                Selection::Name(name) => name == "direct",
                Selection::Target(target) => {
                    matches!(target, Some(ModeTarget::Node { id, .. }) if *id == honk_config::config::DIRECT_NODE_ID)
                }
            };
            return if direct {
                honk_ebpf_common::DATAPATH_FLAG_OFFLOAD_ALL
            } else {
                0
            };
        }
        if self.is_direct() {
            honk_ebpf_common::DATAPATH_FLAG_OFFLOAD_ALL
        } else if self.is_rule_like() {
            honk_ebpf_common::DATAPATH_FLAG_OFFLOAD_RULE_DIRECT
        } else {
            0
        }
    }

    /// Borrowed counterpart of [`Self::override_outbound`] avoiding per-flow
    /// `String` allocation on the routing hot path.
    pub fn override_outbound_borrowed<'a>(
        &'a self,
        outbound_name: &'a str,
        must: bool,
        selection_resolvable: bool,
    ) -> std::borrow::Cow<'a, str> {
        use std::borrow::Cow;
        if must || outbound_name == "block" {
            return Cow::Borrowed(outbound_name);
        }
        if self.is_direct() {
            return Cow::Borrowed("direct");
        }
        if self.is_global() {
            match &self.selection {
                Selection::Name(name) if !name.is_empty() && selection_resolvable => {
                    return Cow::Borrowed(name.as_str());
                }
                Selection::Name(_) => {}
                // Native callers must carry the identity, not downgrade to a display name.
                Selection::Target(_) => return Cow::Borrowed("block"),
            }
        }
        Cow::Borrowed(outbound_name)
    }

    /// Legacy name-based override, preserving final `must` and `block` decisions.
    /// An unresolved legacy Global selection retains the ordinary route.
    /// Native Global is deliberately blocked here: its caller must use the typed
    /// identity returned by `native_override`, not collapse it into a display name.
    pub fn override_outbound(
        &self,
        outbound_name: &str,
        must: bool,
        selection_resolvable: bool,
    ) -> String {
        self.override_outbound_borrowed(outbound_name, must, selection_resolvable)
            .into_owned()
    }
}

/// Typed error returned by [`ModeController`] mutations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModeMutationError {
    #[error("invalid clash mode '{0}'")]
    InvalidMode(String),
    #[error("selection '{0}' is not supported in this mode")]
    Unsupported(String),
    #[error("selection '{0}' was not found")]
    NotFound(String),
    #[error("{0}")]
    Unavailable(String),
}

enum Persistence {
    #[cfg(all(unix, feature = "ebpf"))]
    None,
    Mode,
    Global,
}

/// Staged mode reset prepared before Phase 3 commit for source-replacing reloads.
pub struct PreparedModePublication {
    state: SharedModeState,
    reset_native: bool,
    observation: Option<Arc<crate::observe::Observation>>,
    #[cfg(all(unix, feature = "ebpf"))]
    flags_inner: Option<tokio::sync::OwnedMutexGuard<DatapathFlagsInner>>,
    #[cfg(all(unix, feature = "ebpf"))]
    backend_guard:
        Option<tokio::sync::OwnedRwLockWriteGuard<Box<dyn honk_ebpf_runtime::ebpf::EbpfBackend>>>,
}

impl PreparedModePublication {
    /// Phase 3 synchronous commit (zero `.await`). Returns `Err` if resetting
    /// the kernel datapath flags fails so the caller can mark `CommittedDegraded`.
    pub fn commit(self) -> anyhow::Result<()> {
        if !self.reset_native {
            return Ok(());
        }
        {
            #[cfg(all(unix, feature = "ebpf"))]
            {
                let mut this = self;
                if let (Some(inner), Some(mut backend)) =
                    (this.flags_inner.take(), this.backend_guard.take())
                {
                    let modes = {
                        let current = inner.mode_state.read();
                        if !current.is_native() {
                            return Ok(());
                        }
                        Arc::clone(&current.modes)
                    };
                    anyhow::ensure!(
                        inner.state.initialized,
                        "datapath flags are not initialized"
                    );
                    let mode = ModeState::native(modes);
                    backend
                        .set_datapath_flags(inner.state.compose(&mode))
                        .context("failed to reset runtime mode")?;
                    publish_mode(&inner.mode_state, mode);
                    drop(backend);
                    drop(inner);
                } else {
                    let modes = Arc::clone(&this.state.read().modes);
                    publish_mode(&this.state, ModeState::native(modes));
                }
                if let Some(obs) = &this.observation {
                    obs.events
                        .publish("runtime.updated", serde_json::json!({}), None);
                }
            }
            #[cfg(not(all(unix, feature = "ebpf")))]
            {
                let modes = Arc::clone(&self.state.read().modes);
                publish_mode(&self.state, ModeState::native(modes));
                if let Some(obs) = &self.observation {
                    obs.events
                        .publish("runtime.updated", serde_json::json!({}), None);
                }
            }
        }
        Ok(())
    }
}

/// Cross-platform async owner of active Clash mode and GLOBAL selection.
pub struct ModeController {
    state: SharedModeState,
    mode_db: parking_lot::RwLock<Option<Arc<honk_provider::state::cache::CacheDb>>>,
    observation: parking_lot::RwLock<Option<Arc<crate::observe::Observation>>>,
    #[cfg(all(unix, feature = "ebpf"))]
    datapath_flags: parking_lot::RwLock<Option<DatapathFlagsHandle>>,
}

impl ModeController {
    /// Construct a [`ModeController`] from startup config and optional `CacheDb`.
    ///
    /// When `native_api.enabled` is true, starts
    /// in `ModeState::native` and ignores `clash_mode` / `clash_global` rows in
    /// `mode_db` without deleting or overwriting them.
    pub fn new(
        config: &honk_config::Config,
        mode_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    ) -> Self {
        let modes: Arc<[String]> = config.experimental.clash_api.effective_modes().into();
        let mode_value = if config.experimental.native_api.enabled {
            ModeState::native(modes)
        } else {
            Self::restore_legacy_state(config, modes, mode_db.as_deref())
        };
        honk_adapter::publish_mode_id(mode_value.mode_id);
        Self {
            state: Arc::new(parking_lot::RwLock::new(mode_value)),
            mode_db: parking_lot::RwLock::new(mode_db),
            observation: parking_lot::RwLock::new(None),
            #[cfg(all(unix, feature = "ebpf"))]
            datapath_flags: parking_lot::RwLock::new(None),
        }
    }

    /// Update `mode_db` and restore mode state in-place while preserving `shared_state()` identity.
    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn restore_from_cache(
        &self,
        config: &honk_config::Config,
        mode_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    ) {
        *self.mode_db.write() = mode_db.clone();
        let modes: Arc<[String]> = config.experimental.clash_api.effective_modes().into();
        let restored = if config.experimental.native_api.enabled {
            ModeState::native(modes)
        } else {
            Self::restore_legacy_state(config, modes, mode_db.as_deref())
        };
        publish_mode(&self.state, restored);
    }

    fn restore_legacy_state(
        config: &honk_config::Config,
        modes: Arc<[String]>,
        mode_db: Option<&honk_provider::state::cache::CacheDb>,
    ) -> ModeState {
        #[cfg(feature = "clash_api")]
        let default_mode = config.experimental.clash_api.default_mode.as_str();
        #[cfg(not(feature = "clash_api"))]
        let default_mode = "Rule";
        let mode = mode_db
            .and_then(|db| db.load_clash_mode())
            .filter(|saved| honk_config::experimental::clash_mode_id(&modes, saved).is_some())
            .unwrap_or_else(|| default_mode.to_owned());
        let valid_global: Vec<String> = config
            .groups()
            .map(|g| g.name.clone())
            .chain(config.nodes().map(|n| n.name.clone()))
            .chain(config.endpoints.iter().map(|e| e.tag().to_owned()))
            .chain(["direct".to_owned(), "block".to_owned()])
            .collect();
        let default_selection = config
            .groups()
            .map(|g| g.name.clone())
            .chain(config.nodes().map(|n| n.name.clone()))
            .next()
            .unwrap_or_default();
        let global_selection = mode_db
            .and_then(|db| db.load_clash_global())
            .filter(|saved| valid_global.iter().any(|valid| valid == saved))
            .unwrap_or(default_selection);
        ModeState::with_modes(modes, &mode, global_selection)
    }

    pub fn with_observation(self, observation: Arc<crate::observe::Observation>) -> Self {
        *self.observation.write() = Some(observation);
        self
    }

    #[cfg(all(unix, feature = "ebpf"))]
    pub(crate) fn set_observation(&self, observation: Arc<crate::observe::Observation>) {
        *self.observation.write() = Some(observation);
        bump_mode_state_epoch();
    }

    pub(crate) fn observation_catalog(
        &self,
    ) -> Option<Arc<crate::observe::catalog::CatalogIdentity>> {
        self.observation
            .read()
            .as_ref()
            .map(|obs| obs.catalog.snapshot())
    }

    #[cfg(all(unix, feature = "ebpf"))]
    pub fn with_datapath_flags(self, flags: DatapathFlagsHandle) -> Self {
        assert!(
            Arc::ptr_eq(&flags.mode_state, &self.state),
            "DatapathFlagsHandle must share ModeController::shared_state()"
        );
        *self.datapath_flags.write() = Some(flags);
        self
    }

    #[cfg(all(unix, feature = "ebpf"))]
    pub fn set_datapath_flags(&self, flags: DatapathFlagsHandle) {
        assert!(
            Arc::ptr_eq(&flags.mode_state, &self.state),
            "DatapathFlagsHandle must share ModeController::shared_state()"
        );
        *self.datapath_flags.write() = Some(flags);
    }

    pub fn shared_state(&self) -> &SharedModeState {
        &self.state
    }

    pub fn snapshot(&self) -> ModeState {
        self.state.read().clone()
    }

    pub fn is_native(&self) -> bool {
        self.state.read().is_native()
    }

    fn normalize_global_selection(
        raw: String,
        cfg: &honk_config::Config,
        endpoints: &honk_endpoint::EndpointManager,
    ) -> String {
        let shadowed = cfg.groups().any(|g| g.name == raw)
            || cfg.nodes().any(|n| n.name == raw)
            || endpoints.get(&raw).is_some()
            || cfg.endpoints.iter().any(|e| e.tag() == raw);
        if !shadowed {
            if raw == "DIRECT" {
                return "direct".to_owned();
            }
            if raw == "REJECT" {
                return "block".to_owned();
            }
        }
        raw
    }

    fn after_commit(&self, mode: &ModeState, persistence: Persistence) {
        let persist = !mode.is_native();
        if persist && let Some(db) = self.mode_db.read().as_ref() {
            match persistence {
                #[cfg(all(unix, feature = "ebpf"))]
                Persistence::None => {}
                Persistence::Mode => db.save_clash_mode(&mode.mode),
                Persistence::Global => db.save_clash_global(mode.global_selection()),
            }
        }
        if let Some(obs) = self.observation.read().as_ref() {
            obs.events
                .publish("runtime.updated", serde_json::json!({}), None);
        }
    }

    async fn apply_change(
        &self,
        change: impl FnOnce(&mut ModeState) -> Result<Persistence, ModeMutationError>,
    ) -> Result<ModeState, ModeMutationError> {
        #[cfg(all(unix, feature = "ebpf"))]
        {
            let flags = self.datapath_flags.read().clone();
            if let Some(flags) = flags {
                let mut inner = flags.inner.lock().await;
                let state = inner.state.clone();
                let mut mode = inner.mode_state.read().clone();
                let persistence = change(&mut mode)?;
                if !state.initialized {
                    return Err(ModeMutationError::Unavailable(
                        "datapath flags are not initialized".to_owned(),
                    ));
                }
                let flags_bits = state.compose(&mode);
                {
                    let mut backend = inner.backend.write().await;
                    backend.set_datapath_flags(flags_bits).map_err(|err| {
                        ModeMutationError::Unavailable(format!(
                            "failed to publish datapath flags {flags_bits:#010x}: {err}"
                        ))
                    })?;
                }
                inner.state = state;
                publish_mode(&inner.mode_state, mode.clone());
                drop(inner);
                self.after_commit(&mode, persistence);
                return Ok(mode);
            }
        }
        let mut mode = self.state.read().clone();
        let persistence = change(&mut mode)?;
        publish_mode(&self.state, mode.clone());
        self.after_commit(&mode, persistence);
        Ok(mode)
    }

    pub async fn apply_clash_mode(
        &self,
        mode: &str,
        cfg: &honk_config::Config,
        _endpoints: &honk_endpoint::EndpointManager,
    ) -> Result<ModeState, ModeMutationError> {
        let groups = self
            .observation
            .read()
            .as_ref()
            .map(|obs| obs.catalog.snapshot().groups.clone())
            .unwrap_or_default();
        self.apply_change(move |current| {
            apply_native_clash_mode(current, mode, cfg, &groups)?;
            Ok(Persistence::Mode)
        })
        .await
    }

    pub async fn apply_global_selection(
        &self,
        selection: String,
        cfg: &honk_config::Config,
        endpoints: &honk_endpoint::EndpointManager,
    ) -> Result<ModeState, ModeMutationError> {
        let selection = Self::normalize_global_selection(selection, cfg, endpoints);
        let is_endpoint = endpoints.get(&selection).is_some()
            || cfg.endpoints.iter().any(|e| e.tag() == selection);
        let groups = self
            .observation
            .read()
            .as_ref()
            .map(|obs| obs.catalog.snapshot().groups.clone())
            .unwrap_or_default();
        self.apply_change(move |current| {
            if current.is_native() {
                if is_endpoint {
                    return Err(ModeMutationError::Unsupported(format!(
                        "endpoint '{selection}' cannot be selected as GLOBAL in native mode"
                    )));
                }
                let target = ModeTarget::from_name(&selection, cfg, &groups)
                    .ok_or(ModeMutationError::NotFound(selection))?;
                current.source = ModeSource::Runtime;
                current.selection = Selection::Target(Some(target));
                return Ok(Persistence::Global);
            }
            let valid = is_endpoint
                || matches!(selection.as_str(), "direct" | "block")
                || cfg.groups().any(|g| g.name == selection)
                || cfg.nodes().any(|n| n.name == selection);
            if !valid {
                return Err(ModeMutationError::NotFound(selection));
            }
            current.selection = Selection::Name(selection);
            Ok(Persistence::Global)
        })
        .await
    }

    /// Prepare a transactional mode publication for reload.
    ///
    /// Source-replacing reloads in Native mode reset back to `ModeState::native(modes)`
    /// synchronously in [`PreparedModePublication::commit`]; subscription merges
    /// (`replaces_sources == false`) and legacy Clash mode preserve the current mode.
    pub async fn prepare_publication(&self, replaces_sources: bool) -> PreparedModePublication {
        let reset_native = replaces_sources && self.is_native();
        #[cfg(all(unix, feature = "ebpf"))]
        let (flags_inner, backend_guard) = if reset_native {
            let flags = self.datapath_flags.read().clone();
            if let Some(flags) = flags {
                let inner = flags.inner.clone().lock_owned().await;
                let backend = Arc::clone(&inner.backend).write_owned().await;
                (Some(inner), Some(backend))
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };
        PreparedModePublication {
            state: Arc::clone(&self.state),
            reset_native,
            observation: self.observation.read().clone(),
            #[cfg(all(unix, feature = "ebpf"))]
            flags_inner,
            #[cfg(all(unix, feature = "ebpf"))]
            backend_guard,
        }
    }
}

#[cfg(all(unix, feature = "ebpf"))]
#[derive(Clone)]
pub struct DatapathFlagsHandle {
    inner: Arc<tokio::sync::Mutex<DatapathFlagsInner>>,
    mode_state: SharedModeState,
}

#[cfg(all(unix, feature = "ebpf"))]
#[derive(Clone)]
struct DatapathFlagsState {
    nfqueue_enabled: bool,
    nfqueue_ready: bool,
    trace_enabled: bool,
    vpn_gate: bool,
    vpn_ready: bool,
    initialized: bool,
    quiescence_failed: bool,
}

#[cfg(all(unix, feature = "ebpf"))]
impl DatapathFlagsState {
    fn compose(&self, mode: &ModeState) -> u32 {
        let mut flags = mode.direct_offload_mode_bits()
            | u32::from(mode.mode_id) << honk_ebpf_common::DATAPATH_FLAG_MODE_SHIFT;
        if self.nfqueue_enabled {
            flags |= honk_ebpf_common::DATAPATH_FLAG_NFQ_ENABLED;
            if self.nfqueue_ready {
                flags |= honk_ebpf_common::DATAPATH_FLAG_NFQ_READY;
            }
        }
        if self.trace_enabled {
            flags |= honk_ebpf_common::DATAPATH_FLAG_TRACE_ENABLED;
        }
        if self.vpn_gate {
            flags |= honk_ebpf_common::DATAPATH_FLAG_VPN_GATE;
            if self.vpn_ready {
                flags |= honk_ebpf_common::DATAPATH_FLAG_VPN_READY;
            }
        }
        flags
    }
}

#[cfg(all(unix, feature = "ebpf"))]
struct DatapathFlagsInner {
    backend: SharedEbpfBackend,
    mode_state: SharedModeState,
    cache_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    state: DatapathFlagsState,
}

fn apply_native_clash_mode(
    current: &mut ModeState,
    mode: &str,
    config: &honk_config::Config,
    groups: &std::collections::HashMap<String, String>,
) -> Result<(), ModeMutationError> {
    let resolved = current
        .resolve(mode)
        .ok_or_else(|| ModeMutationError::InvalidMode(mode.to_owned()))?;
    if let Selection::Target(target) = &mut current.selection {
        if resolved.1 == 1 {
            // Never replace a stale pinned identity by today's same-name object.
            if target.is_none() {
                *target = config
                    .groups()
                    .find_map(|g| {
                        groups.get(&g.name).map(|id| ModeTarget::Group {
                            id: id.clone(),
                            name: g.name.clone(),
                        })
                    })
                    .or_else(|| {
                        config.nodes().next().map(|n| ModeTarget::Node {
                            id: n.id,
                            name: n.name.clone(),
                        })
                    });
            }
            if !target.as_ref().is_some_and(|t| t.present(config, groups)) {
                return Err(ModeMutationError::Unavailable(
                    "mode target is unavailable".to_owned(),
                ));
            }
        }
        current.source = ModeSource::Runtime;
    }
    current.set(resolved);
    Ok(())
}

#[cfg(all(unix, feature = "ebpf"))]
impl DatapathFlagsHandle {
    pub fn new(
        backend: SharedEbpfBackend,
        mode_state: SharedModeState,
        cache_db: Option<Arc<honk_provider::state::cache::CacheDb>>,
    ) -> Self {
        Self {
            mode_state: Arc::clone(&mode_state),
            inner: Arc::new(tokio::sync::Mutex::new(DatapathFlagsInner {
                backend,
                mode_state,
                cache_db,
                state: DatapathFlagsState {
                    nfqueue_enabled: false,
                    nfqueue_ready: false,
                    trace_enabled: false,
                    vpn_gate: false,
                    vpn_ready: false,
                    initialized: false,
                    quiescence_failed: false,
                },
            })),
        }
    }

    pub fn snapshot(&self) -> ModeState {
        self.mode_state.read().clone()
    }

    /// Clash participates in the same transient identity owner when native is enabled.
    pub async fn set_clash_mode(
        &self,
        mode: &str,
        config: &honk_config::Config,
        groups: &std::collections::HashMap<String, String>,
    ) -> anyhow::Result<ModeState> {
        self.update(false, move |state, current| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            apply_native_clash_mode(current, mode, config, groups).map_err(anyhow::Error::from)?;
            Ok(Persistence::Mode)
        })
        .await
    }

    #[cfg(any(feature = "clash_api", test))]
    pub async fn set_clash_global_selection(
        &self,
        selection: String,
        config: &honk_config::Config,
        groups: &std::collections::HashMap<String, String>,
    ) -> anyhow::Result<ModeState> {
        self.update(false, move |state, current| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            current.selection = if current.is_native() {
                current.source = ModeSource::Runtime;
                Selection::Target(Some(
                    ModeTarget::from_name(&selection, config, groups)
                        .context("unknown or ambiguous GLOBAL selection")?,
                ))
            } else {
                Selection::Name(selection)
            };
            Ok(Persistence::Global)
        })
        .await
    }

    /// Lock after config, before backend. Drop before calling any other flags method.
    pub async fn publication(&self) -> DatapathFlagsPublication<'_> {
        DatapathFlagsPublication {
            inner: self.inner.lock().await,
        }
    }

    async fn update(
        &self,
        quiesce: bool,
        change: impl FnOnce(&mut DatapathFlagsState, &mut ModeState) -> anyhow::Result<Persistence>,
    ) -> anyhow::Result<ModeState> {
        let mut inner = self.inner.lock().await;
        let mut state = inner.state.clone();
        let mut mode = inner.mode_state.read().clone();
        let persistence = change(&mut state, &mut mode)?;
        let flags = state.compose(&mode);
        let quiescence = {
            let mut backend = inner.backend.write().await;
            backend
                .set_datapath_flags(flags)
                .with_context(|| format!("failed to publish datapath flags {flags:#010x}"))?;
            if quiesce {
                backend
                    .quiesce_udp_staging()
                    .context("failed to quiesce staged UDP decisions")
            } else {
                Ok(())
            }
        };
        if quiesce {
            state.quiescence_failed = quiescence.is_err();
        }
        inner.state = state;
        publish_mode(&inner.mode_state, mode.clone());
        // The flags write already fenced READY even if staged-state cleanup failed.
        quiescence?;
        let persist = !mode.is_native();
        if let Some(db) = &inner.cache_db
            && persist
        {
            match persistence {
                Persistence::None => {}
                Persistence::Mode => db.save_clash_mode(&mode.mode),
                Persistence::Global => db.save_clash_global(mode.global_selection()),
            }
        }
        Ok(mode)
    }

    pub async fn initialize(
        &self,
        nfqueue_enabled: bool,
        nfqueue_ready: bool,
        vpn_gate: bool,
    ) -> anyhow::Result<()> {
        self.update(false, |state, _| {
            anyhow::ensure!(!state.initialized, "datapath flags are already initialized");
            state.nfqueue_enabled = nfqueue_enabled;
            state.nfqueue_ready = nfqueue_enabled && nfqueue_ready;
            state.vpn_gate = vpn_gate;
            state.vpn_ready = false;
            state.initialized = true;
            state.quiescence_failed = false;
            Ok(Persistence::None)
        })
        .await
        .map(|_| ())
    }

    pub async fn set_vpn_ready(&self, ready: bool) -> anyhow::Result<()> {
        self.update(false, |state, _| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            state.vpn_ready = ready;
            Ok(Persistence::None)
        })
        .await
        .map(|_| ())
    }

    /// Optional observation only: retain the applied state on write failure and
    /// retry on the next maintenance pass without fencing business traffic.
    /// `recording` must be a side-effect-free effective Settings snapshot.
    pub async fn reconcile_kernel_trace(&self, recording: impl Fn() -> bool) -> anyhow::Result<()> {
        let mut inner = self.inner.lock().await;
        if !inner.state.initialized || inner.state.trace_enabled == recording() {
            return Ok(());
        }
        let backend = Arc::clone(&inner.backend);
        let mut backend = backend.write().await;
        // Demand may have changed while waiting for either publication lock.
        // The callback takes only a synchronous Settings snapshot, never a guard
        // across await; terminal disable cannot be undone by this publisher.
        let enabled = recording();
        if inner.state.trace_enabled == enabled {
            return Ok(());
        }
        let mut next = inner.state.clone();
        next.trace_enabled = enabled;
        let flags = next.compose(&inner.mode_state.read());
        backend
            .set_datapath_flags(flags)
            .context("failed to publish kernel trace admission")?;
        inner.state = next;
        Ok(())
    }

    pub async fn set_mode(&self, mode: &str) -> anyhow::Result<()> {
        self.update(false, move |state, current| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            anyhow::ensure!(
                !current.is_native(),
                "native mode requires identity-aware control"
            );
            let mode = current.resolve(mode).context("invalid clash mode")?;
            current.set(mode);
            Ok(Persistence::Mode)
        })
        .await
        .map(|_| ())
    }

    pub async fn set_global_selection(&self, selection: String) -> anyhow::Result<()> {
        self.update(false, move |state, mode| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            anyhow::ensure!(
                !mode.is_native(),
                "native selection requires identity-aware control"
            );
            mode.selection = Selection::Name(selection);
            Ok(Persistence::Global)
        })
        .await
        .map(|_| ())
    }

    pub async fn fence_nfqueue(&self) -> anyhow::Result<()> {
        self.update(true, |state, _| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            state.nfqueue_ready = false;
            Ok(Persistence::None)
        })
        .await
        .map(|_| ())
    }

    pub async fn reopen_nfqueue(&self) -> anyhow::Result<()> {
        self.update(false, |state, _| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            anyhow::ensure!(
                !state.quiescence_failed,
                "NFQUEUE requires a complete fence before reopening"
            );
            state.nfqueue_ready = state.nfqueue_enabled;
            Ok(Persistence::None)
        })
        .await
        .map(|_| ())
    }

    pub async fn disable(&self) -> anyhow::Result<()> {
        self.update(false, |state, _| {
            anyhow::ensure!(state.initialized, "datapath flags are not initialized");
            state.nfqueue_enabled = false;
            state.nfqueue_ready = false;
            state.trace_enabled = false;
            state.vpn_gate = false;
            state.vpn_ready = false;
            state.initialized = false;
            Ok(Persistence::None)
        })
        .await
        .map(|_| ())
    }
}

#[cfg(all(unix, feature = "ebpf"))]
pub struct DatapathFlagsPublication<'a> {
    inner: tokio::sync::MutexGuard<'a, DatapathFlagsInner>,
}

#[cfg(all(unix, feature = "ebpf"))]
impl DatapathFlagsPublication<'_> {
    /// No await or flags/backend acquisition; uses the already-owned publication backend.
    /// Failure leaves the previous mode/source intact. After routing-root commit the
    /// caller must commit degraded and keep admission closed, not report rejection.
    pub fn reset_for_activation(
        &mut self,
        backend: &mut dyn honk_ebpf_runtime::ebpf::EbpfBackend,
    ) -> anyhow::Result<()> {
        let modes = {
            let current = self.inner.mode_state.read();
            if !current.is_native() {
                return Ok(());
            }
            Arc::clone(&current.modes)
        };
        anyhow::ensure!(
            self.inner.state.initialized,
            "datapath flags are not initialized"
        );
        let mode = ModeState::native(modes);
        backend
            .set_datapath_flags(self.inner.state.compose(&mode))
            .context("failed to reset runtime mode")?;
        publish_mode(&self.inner.mode_state, mode);
        Ok(())
    }
}

#[cfg(test)]
#[cfg(all(unix, feature = "ebpf"))]
mod request_tests;

#[cfg(test)]
mod controller_tests {
    use super::*;

    #[tokio::test]
    async fn mode_controller_native_rejects_endpoint_global_and_preserves_cached_clash_rows() {
        let dir = tempfile::tempdir().unwrap();
        let db = Arc::new(honk_provider::state::cache::CacheDb::in_dir(dir.path()));
        db.save_clash_mode("Direct");
        db.save_clash_global("legacy-node");

        let mut cfg = honk_config::Config::default();
        cfg.experimental.native_api.enabled = true;
        let obs = crate::observe::Observation::for_test(&cfg);
        let empty_endpoints = honk_endpoint::EndpointManager::new();

        let native =
            ModeController::new(&cfg, Some(Arc::clone(&db))).with_observation(Arc::clone(&obs));
        assert!(native.is_native());
        assert_eq!(native.snapshot().mode, "Rule");
        assert_eq!(native.snapshot().mode_id, 0);
        assert_eq!(honk_adapter::published_mode_id(), 0);
        assert!(matches!(
            native
                .apply_clash_mode("Global", &cfg, &empty_endpoints)
                .await,
            Err(ModeMutationError::Unavailable(_))
        ));

        let mut with_endpoint = cfg.clone();
        with_endpoint
            .endpoints
            .push(honk_config::endpoint::EndpointConfig::WireGuard(
                honk_config::endpoint::WireGuardEndpointConfig {
                    tag: "wg-ep".into(),
                    listen: Some("127.0.0.1:0".into()),
                    ..Default::default()
                },
            ));
        let node_id = uuid::Uuid::from_u128(42);
        with_endpoint.push_node(honk_config::node::Node {
            id: node_id,
            name: "n1".into(),
            ..Default::default()
        });
        with_endpoint.ensure_builtin_nodes();
        obs.catalog.install(&with_endpoint);

        assert!(matches!(
            native
                .apply_global_selection("wg-ep".into(), &with_endpoint, &empty_endpoints)
                .await,
            Err(ModeMutationError::Unsupported(_))
        ));
        native
            .apply_global_selection("n1".into(), &with_endpoint, &empty_endpoints)
            .await
            .unwrap();
        let switched = native
            .apply_clash_mode("Global", &with_endpoint, &empty_endpoints)
            .await
            .unwrap();
        assert_eq!(switched.mode, "Global");
        assert_eq!(honk_adapter::published_mode_id(), 1);
        assert_eq!(db.load_clash_mode().as_deref(), Some("Direct"));
        assert_eq!(db.load_clash_global().as_deref(), Some("legacy-node"));

        // Non-native mode controller allows selecting Endpoint tags.
        let mut legacy_cfg = with_endpoint.clone();
        legacy_cfg.experimental.native_api.enabled = false;
        let legacy = ModeController::new(&legacy_cfg, None);
        assert!(!legacy.is_native());
        let selected = legacy
            .apply_global_selection("wg-ep".into(), &legacy_cfg, &empty_endpoints)
            .await
            .unwrap();
        assert_eq!(selected.global_selection(), "wg-ep");

        // Native source-replacing publication resets mode back to Rule and target None.
        let merge_pub = native.prepare_publication(false).await;
        merge_pub.commit().unwrap();
        assert_eq!(native.snapshot().mode, "Global");

        let replace_pub = native.prepare_publication(true).await;
        replace_pub.commit().unwrap();
        assert_eq!(native.snapshot().mode, "Rule");
        assert_eq!(honk_adapter::published_mode_id(), 0);
        assert_eq!(native.snapshot().selection, Selection::Target(None));

        // Verify persisted legacy rows survived intact on disk across reopen.
        drop(native);
        drop(db);
        let reopened = honk_provider::state::cache::CacheDb::in_dir(dir.path());
        assert_eq!(reopened.load_clash_mode().as_deref(), Some("Direct"));
        assert_eq!(reopened.load_clash_global().as_deref(), Some("legacy-node"));
    }

    #[cfg(feature = "clash_api")]
    #[tokio::test]
    async fn clash_mode_and_endpoint_survive_native_api_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut base = honk_config::Config::default();
        base.experimental.cache_file.enabled = Some(true);
        base.experimental.clash_api.external_controller = "127.0.0.1:9090".into();
        base.experimental.clash_api.mode_list = vec!["MyMode".into()];
        base.endpoints
            .push(honk_config::endpoint::EndpointConfig::WireGuard(
                honk_config::endpoint::WireGuardEndpointConfig {
                    tag: "wg-ep".into(),
                    listen: Some("127.0.0.1:0".into()),
                    ..Default::default()
                },
            ));
        base.push_node(honk_config::node::Node {
            id: uuid::Uuid::from_u128(42),
            name: "n1".into(),
            ..Default::default()
        });
        base.ensure_builtin_nodes();
        let endpoints = honk_endpoint::EndpointManager::new();

        // 1. Legacy run: save custom mode and valid Endpoint tag.
        let mut legacy_cfg = base.clone();
        legacy_cfg.experimental.native_api.enabled = false;
        assert!(honk_provider::state::startup::clash_owner_active(
            &legacy_cfg
        ));
        {
            let state = Arc::new(honk_provider::state::StateDb::open(dir.path()).unwrap());
            let claimed = honk_provider::state::startup::claim_state_with_reporter(
                Some(state),
                false,
                &legacy_cfg,
                dir.path(),
                std::iter::empty(),
                None,
            );
            let db = Arc::new(
                honk_provider::state::cache::CacheDb::open(claimed.state_db.unwrap()).unwrap(),
            );
            let controller = ModeController::new(&legacy_cfg, Some(Arc::clone(&db)));
            controller
                .apply_clash_mode("MyMode", &legacy_cfg, &endpoints)
                .await
                .unwrap();
            controller
                .apply_global_selection("wg-ep".into(), &legacy_cfg, &endpoints)
                .await
                .unwrap();
            db.flush_pending().unwrap();
        }

        // 2. Native API enabled: claim_state preserves clash_state, controller ignores it,
        //    and writes never alter the persisted rows.
        let mut native_cfg = base;
        native_cfg.experimental.native_api.enabled = true;
        assert!(!honk_provider::state::startup::clash_owner_active(
            &native_cfg
        ));
        {
            let state = Arc::new(honk_provider::state::StateDb::open(dir.path()).unwrap());
            let claimed = honk_provider::state::startup::claim_state_with_reporter(
                Some(state),
                false,
                &native_cfg,
                dir.path(),
                std::iter::empty(),
                None,
            );
            let db = Arc::new(
                honk_provider::state::cache::CacheDb::open(claimed.state_db.unwrap()).unwrap(),
            );
            assert_eq!(db.load_clash_mode().as_deref(), Some("MyMode"));
            assert_eq!(db.load_clash_global().as_deref(), Some("wg-ep"));

            let obs = crate::observe::Observation::for_test(&native_cfg);
            let controller = ModeController::new(&native_cfg, None).with_observation(obs);
            assert!(controller.is_native());
            assert_eq!(controller.snapshot().mode, "Rule");
            assert_eq!(controller.snapshot().selection, Selection::Target(None));
            controller
                .apply_global_selection("n1".into(), &native_cfg, &endpoints)
                .await
                .unwrap();
            controller
                .apply_clash_mode("Global", &native_cfg, &endpoints)
                .await
                .unwrap();
            db.flush_pending().unwrap();
            assert_eq!(db.load_clash_mode().as_deref(), Some("MyMode"));
            assert_eq!(db.load_clash_global().as_deref(), Some("wg-ep"));
        }

        // 3. Native API disabled again: custom mode and Endpoint tag are restored.
        {
            let state = Arc::new(honk_provider::state::StateDb::open(dir.path()).unwrap());
            let claimed = honk_provider::state::startup::claim_state_with_reporter(
                Some(state),
                false,
                &legacy_cfg,
                dir.path(),
                std::iter::empty(),
                None,
            );
            let db = Arc::new(
                honk_provider::state::cache::CacheDb::open(claimed.state_db.unwrap()).unwrap(),
            );
            let controller = ModeController::new(&legacy_cfg, Some(Arc::clone(&db)));
            assert!(!controller.is_native());
            assert_eq!(controller.snapshot().mode, "MyMode");
            assert_eq!(controller.snapshot().global_selection(), "wg-ep");
        }
    }
}

#[cfg(test)]
#[cfg(all(unix, feature = "ebpf"))]
mod tests {
    use super::*;

    #[test]
    fn test_vpn_bypass_datapath_flags_composition() {
        use honk_ebpf_common::{
            DATAPATH_FLAG_NFQ_ENABLED, DATAPATH_FLAG_NFQ_READY, DATAPATH_FLAG_OFFLOAD_RULE_DIRECT,
            DATAPATH_FLAG_TRACE_ENABLED, DATAPATH_FLAG_VPN_GATE, DATAPATH_FLAG_VPN_READY,
        };

        let mode = ModeState::new("rule", "proxy");

        // Gate off, ready off
        let mut state = DatapathFlagsState {
            nfqueue_enabled: true,
            nfqueue_ready: true,
            trace_enabled: true,
            vpn_gate: false,
            vpn_ready: false,
            initialized: true,
            quiescence_failed: false,
        };
        let flags = state.compose(&mode);
        assert_eq!(
            flags,
            DATAPATH_FLAG_OFFLOAD_RULE_DIRECT
                | DATAPATH_FLAG_NFQ_ENABLED
                | DATAPATH_FLAG_NFQ_READY
                | DATAPATH_FLAG_TRACE_ENABLED
        );

        // Gate on, ready off
        state.vpn_gate = true;
        state.vpn_ready = false;
        let flags = state.compose(&mode);
        assert_eq!(
            flags,
            DATAPATH_FLAG_OFFLOAD_RULE_DIRECT
                | DATAPATH_FLAG_NFQ_ENABLED
                | DATAPATH_FLAG_NFQ_READY
                | DATAPATH_FLAG_TRACE_ENABLED
                | DATAPATH_FLAG_VPN_GATE
        );

        // Gate on, ready on
        state.vpn_ready = true;
        let flags = state.compose(&mode);
        assert_eq!(
            flags,
            DATAPATH_FLAG_OFFLOAD_RULE_DIRECT
                | DATAPATH_FLAG_NFQ_ENABLED
                | DATAPATH_FLAG_NFQ_READY
                | DATAPATH_FLAG_TRACE_ENABLED
                | DATAPATH_FLAG_VPN_GATE
                | DATAPATH_FLAG_VPN_READY
        );

        // Clearing ready preserves gate and all other bits
        state.vpn_ready = false;
        let flags = state.compose(&mode);
        assert_eq!(
            flags,
            DATAPATH_FLAG_OFFLOAD_RULE_DIRECT
                | DATAPATH_FLAG_NFQ_ENABLED
                | DATAPATH_FLAG_NFQ_READY
                | DATAPATH_FLAG_TRACE_ENABLED
                | DATAPATH_FLAG_VPN_GATE
        );
    }

    #[test]
    fn test_direct_offload_mode_bits() {
        use honk_ebpf_common::{
            DATAPATH_FLAG_OFFLOAD_ALL as ALL, DATAPATH_FLAG_OFFLOAD_RULE_DIRECT as RULE,
        };
        assert_eq!(
            ModeState::new("rule", "proxy").direct_offload_mode_bits(),
            RULE
        );
        assert_eq!(
            ModeState::new("direct", "proxy").direct_offload_mode_bits(),
            ALL
        );
        assert_eq!(
            ModeState::new("global", "direct").direct_offload_mode_bits(),
            ALL
        );
        assert_eq!(
            ModeState::new("global", "Direct").direct_offload_mode_bits(),
            0
        );
        assert_eq!(
            ModeState::new("global", "proxy").direct_offload_mode_bits(),
            0
        );
    }

    #[test]
    fn test_normalize() {
        let state = ModeState::new("rule", "proxy");
        assert_eq!(state.resolve("rule"), Some(("Rule".into(), 0)));
        assert_eq!(state.resolve("GLOBAL"), Some(("Global".into(), 1)));
        assert_eq!(state.resolve("Direct"), Some(("Direct".into(), 2)));
        assert_eq!(state.resolve("bogus"), None);
    }

    fn custom(mode: &str) -> ModeState {
        let modes = ["Rule", "Global", "Direct", "Google VPN", "AllowAds"].map(str::to_owned);
        ModeState::with_modes(modes.into(), mode, "proxy")
    }

    #[test]
    fn custom_modes_resolve_to_declared_spelling_and_id() {
        let state = custom("google vpn");
        assert_eq!((state.mode.as_str(), state.mode_id), ("Google VPN", 3));
        assert!(state.is_rule_like() && !state.is_rule());
        assert_eq!(state.resolve("ALLOWADS"), Some(("AllowAds".into(), 4)));
        // An unknown startup mode falls back to Rule.
        assert_eq!(
            (custom("Work").mode.as_str(), custom("Work").mode_id),
            ("Rule", 0)
        );
    }

    #[test]
    fn custom_modes_offload_like_rule_and_never_override() {
        use honk_ebpf_common::{
            DATAPATH_FLAG_MODE_SHIFT, DATAPATH_FLAG_OFFLOAD_RULE_DIRECT as RULE,
        };
        let state = custom("AllowAds");
        assert_eq!(state.direct_offload_mode_bits(), RULE);
        assert_eq!(state.override_outbound("proxy", false, true), "proxy");
        let flags = DatapathFlagsState {
            nfqueue_enabled: false,
            nfqueue_ready: false,
            trace_enabled: false,
            vpn_gate: false,
            vpn_ready: false,
            initialized: true,
            quiescence_failed: false,
        };
        assert_eq!(flags.compose(&state), RULE | 4 << DATAPATH_FLAG_MODE_SHIFT);
        assert_eq!(
            flags.compose(&custom("Direct")),
            honk_ebpf_common::DATAPATH_FLAG_OFFLOAD_ALL | 2 << DATAPATH_FLAG_MODE_SHIFT
        );
    }

    #[test]
    fn test_new_fallback() {
        let s = ModeState::new("bogus", "proxy");
        assert_eq!(s.mode, "Rule");
        assert_eq!(s.global_selection(), "proxy");
        assert!(!s.is_direct());
        assert!(!s.is_global());
    }

    #[test]
    fn test_override_outbound_rule_mode_keeps_routing() {
        let s = ModeState::new("rule", "proxy");
        assert_eq!(s.override_outbound("proxy", false, true), "proxy");
        assert_eq!(s.override_outbound("direct", false, true), "direct");
    }

    #[test]
    fn test_override_outbound_direct_and_global() {
        let direct = ModeState::new("direct", "proxy");
        assert_eq!(direct.override_outbound("proxy", false, true), "direct");

        let global = ModeState::new("global", "proxy");
        assert_eq!(global.override_outbound("other", false, true), "proxy");
        // Unresolvable GLOBAL selection keeps the routed outbound.
        assert_eq!(global.override_outbound("other", false, false), "other");
        // Empty selection behaves the same way.
        let empty = ModeState::new("global", "");
        assert_eq!(empty.override_outbound("other", false, true), "other");
    }

    #[test]
    fn test_override_outbound_block_never_overridden() {
        let direct = ModeState::new("direct", "proxy");
        let global = ModeState::new("global", "proxy");
        assert_eq!(direct.override_outbound("block", false, true), "block");
        assert_eq!(global.override_outbound("block", false, true), "block");
    }

    /// dae must-rule semantics: a `(must)` routing result is final and
    /// must survive Direct/Global mode switches, exactly like `block`.
    #[test]
    fn test_override_outbound_must_never_overridden() {
        let rule = ModeState::new("rule", "proxy");
        let direct = ModeState::new("direct", "proxy");
        let global = ModeState::new("global", "proxy");
        for state in [&rule, &direct, &global] {
            assert_eq!(state.override_outbound("proxy", true, true), "proxy");
            assert_eq!(state.override_outbound("direct", true, true), "direct");
            assert_eq!(state.override_outbound("block", true, true), "block");
        }
    }

    type FlagsFixture = (
        DatapathFlagsHandle,
        SharedModeState,
        Arc<parking_lot::Mutex<Vec<u32>>>,
        SharedEbpfBackend,
    );

    fn flags_fixture() -> FlagsFixture {
        let backend = honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new();
        let writes = backend.datapath_flags_writes.clone();
        let backend: SharedEbpfBackend = Arc::new(tokio::sync::RwLock::new(Box::new(backend)));
        let state = Arc::new(parking_lot::RwLock::new(ModeState::new("Rule", "Proxy")));
        let handle = DatapathFlagsHandle::new(Arc::clone(&backend), Arc::clone(&state), None);
        (handle, state, writes, backend)
    }

    #[tokio::test]
    async fn flags_fence_wins_racing_mode_and_global_updates() {
        use honk_ebpf_common::{
            DATAPATH_FLAG_NFQ_ENABLED as ENABLED, DATAPATH_FLAG_NFQ_READY as READY,
            DATAPATH_FLAG_OFFLOAD_ALL as ALL,
        };

        let (handle, state, writes, _) = flags_fixture();
        handle.initialize(true, true, false).await.unwrap();
        handle.fence_nfqueue().await.unwrap();
        let fenced_at = writes.lock().len();
        let (mode_result, selection_result) = tokio::join!(
            handle.set_mode("Global"),
            handle.set_global_selection("direct".to_string()),
        );
        mode_result.unwrap();
        selection_result.unwrap();
        assert_eq!(state.read().mode, "Global");
        assert_eq!(state.read().global_selection(), "direct");
        assert!(
            writes.lock()[fenced_at..]
                .iter()
                .all(|flags| flags & READY == 0)
        );
        handle.reopen_nfqueue().await.unwrap();
        assert_eq!(
            writes.lock().last().copied(),
            Some(ALL | 1 << honk_ebpf_common::DATAPATH_FLAG_MODE_SHIFT | ENABLED | READY)
        );
    }

    #[tokio::test]
    async fn flags_fence_quiesces_undelivered_staged_state() {
        use honk_ebpf_common::conn::{ConnState, UdpDecisionState};

        let key = honk_ebpf_common::redirect_need::TuplesKey::default();
        let mut mock = honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new();
        mock.seed_staged_udp_flow(
            &key,
            ConnState {
                state: UdpDecisionState::Pending as u8,
                decision_token: 41,
                ..ConnState::default()
            },
        );
        let backend: SharedEbpfBackend = Arc::new(tokio::sync::RwLock::new(Box::new(mock)));
        let state = Arc::new(parking_lot::RwLock::new(ModeState::new("Rule", "Proxy")));
        let handle = DatapathFlagsHandle::new(Arc::clone(&backend), state, None);

        handle.initialize(true, true, false).await.unwrap();
        handle.fence_nfqueue().await.unwrap();
        assert!(
            backend
                .read()
                .await
                .conn_state_lookup(&key)
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn cancelled_update_leaves_public_and_kernel_state_unchanged() {
        use honk_ebpf_common::{
            DATAPATH_FLAG_NFQ_ENABLED as ENABLED, DATAPATH_FLAG_NFQ_READY as READY,
            DATAPATH_FLAG_OFFLOAD_ALL as ALL, DATAPATH_FLAG_OFFLOAD_RULE_DIRECT as RULE,
        };

        let (handle, state, writes, backend) = flags_fixture();
        handle.initialize(true, true, false).await.unwrap();
        let backend_guard = backend.write().await;
        let pending = {
            let handle = handle.clone();
            tokio::spawn(async move { handle.set_mode("Direct").await })
        };
        tokio::task::yield_now().await;
        pending.abort();
        assert!(pending.await.unwrap_err().is_cancelled());
        drop(backend_guard);

        assert_eq!(state.read().mode, "Rule");
        assert_eq!(writes.lock().as_slice(), [RULE | ENABLED | READY]);
        handle.set_mode("Direct").await.unwrap();
        assert_eq!(state.read().mode, "Direct");
        assert_eq!(
            writes.lock().as_slice(),
            [
                RULE | ENABLED | READY,
                ALL | 2 << honk_ebpf_common::DATAPATH_FLAG_MODE_SHIFT | ENABLED | READY
            ]
        );
    }

    #[tokio::test]
    async fn trace_publication_retries_failure_without_changing_mode_or_nfqueue() {
        use honk_ebpf_common::{
            DATAPATH_FLAG_MODE_SHIFT, DATAPATH_FLAG_NFQ_ENABLED as ENABLED,
            DATAPATH_FLAG_NFQ_READY as READY, DATAPATH_FLAG_OFFLOAD_ALL as ALL,
            DATAPATH_FLAG_TRACE_ENABLED as TRACE,
        };
        const DIRECT: u32 = ALL | 2 << DATAPATH_FLAG_MODE_SHIFT;
        const GLOBAL: u32 = ALL | 1 << DATAPATH_FLAG_MODE_SHIFT;
        let (handle, _, writes, backend) = flags_fixture();
        handle.initialize(true, true, false).await.unwrap();
        for (previous, desired) in [(false, true), (true, false)] {
            backend
                .write()
                .await
                .arm_datapath_flags_write_fault(1)
                .unwrap();
            assert!(handle.reconcile_kernel_trace(|| desired).await.is_err());
            assert_eq!(handle.inner.lock().await.state.trace_enabled, previous);
            handle.set_mode("Direct").await.unwrap();
            assert_eq!(
                writes.lock().last().copied(),
                Some(DIRECT | ENABLED | READY | if previous { TRACE } else { 0 })
            );
            handle.reconcile_kernel_trace(|| desired).await.unwrap();
            assert_eq!(
                writes.lock().last().copied(),
                Some(DIRECT | ENABLED | READY | if desired { TRACE } else { 0 })
            );
            let count = writes.lock().len();
            handle.reconcile_kernel_trace(|| desired).await.unwrap();
            assert_eq!(
                writes.lock().len(),
                count,
                "unchanged demand must not write"
            );
        }
        handle.reconcile_kernel_trace(|| true).await.unwrap();
        let (fenced, mode) = tokio::join!(handle.fence_nfqueue(), handle.set_mode("Global"));
        fenced.unwrap();
        mode.unwrap();
        handle.set_global_selection("direct".into()).await.unwrap();
        assert_eq!(
            writes.lock().last().copied(),
            Some(GLOBAL | ENABLED | TRACE)
        );
        handle.reopen_nfqueue().await.unwrap();
        assert_eq!(
            writes.lock().last().copied(),
            Some(GLOBAL | ENABLED | READY | TRACE)
        );
        handle.disable().await.unwrap();
        assert_eq!(writes.lock().last().copied(), Some(GLOBAL));
        let count = writes.lock().len();
        handle.reconcile_kernel_trace(|| true).await.unwrap();
        assert_eq!(
            writes.lock().len(),
            count,
            "terminal disable cannot be reopened"
        );
    }

    #[tokio::test]
    async fn trace_publication_rechecks_demand_after_backend_wait() {
        use honk_ebpf_common::DATAPATH_FLAG_TRACE_ENABLED as TRACE;
        use std::sync::atomic::{AtomicBool, Ordering};
        let (handle, _, writes, backend) = flags_fixture();
        handle.initialize(true, true, false).await.unwrap();
        let recording = AtomicBool::new(true);
        let held = backend.write().await;
        let pending = handle.reconcile_kernel_trace(|| recording.load(Ordering::Acquire));
        tokio::pin!(pending);
        assert!(futures::poll!(pending.as_mut()).is_pending());
        recording.store(false, Ordering::Release);
        drop(held);
        pending.await.unwrap();
        assert_eq!(
            writes.lock().len(),
            1,
            "a withdrawn enable must not publish"
        );
        handle.reconcile_kernel_trace(|| true).await.unwrap();
        assert_ne!(writes.lock().last().unwrap() & TRACE, 0);
        let held = backend.write().await;
        let pending = handle.reconcile_kernel_trace(|| recording.load(Ordering::Acquire));
        tokio::pin!(pending);
        assert!(futures::poll!(pending.as_mut()).is_pending());
        recording.store(true, Ordering::Release);
        drop(held);
        pending.await.unwrap();
        assert_eq!(
            writes.lock().len(),
            2,
            "a withdrawn disable must not publish"
        );
        recording.store(false, Ordering::Release);
        let held = backend.write().await;
        let pending = handle.reconcile_kernel_trace(|| recording.load(Ordering::Acquire));
        tokio::pin!(pending);
        assert!(futures::poll!(pending.as_mut()).is_pending());
        let disabled = handle.disable();
        tokio::pin!(disabled);
        assert!(futures::poll!(disabled.as_mut()).is_pending());
        drop(held);
        pending.await.unwrap();
        disabled.await.unwrap();
        assert_eq!(writes.lock().last().unwrap() & TRACE, 0);
        let count = writes.lock().len();
        handle.reconcile_kernel_trace(|| true).await.unwrap();
        assert_eq!(writes.lock().len(), count);
    }
}
