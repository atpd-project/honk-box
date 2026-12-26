//! Per-connection state tracker for HTTP APIs and interrupting groups.
//!
//! Uses [`DashMap`] for concurrent-safe access from multiple tokio tasks
//! (accept loop, relay workers, and HTTP API handlers).

use dashmap::DashMap;
use futures::task::AtomicWaker;
use honk_adapter::{PacketTransport, QuicSendToken, StreamClose, normalize_ip};
use honk_group::group::DialKey;
use std::sync::Arc;
#[cfg(test)]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
#[cfg(test)]
use std::task::{Context, Wake};
use std::task::{Poll, Waker};
use std::time::{Duration, Instant};

use std::net::{IpAddr, SocketAddr};
use std::sync::OnceLock;
use tokio::sync::Notify;

#[cfg(test)]
use tokio::sync::watch;

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Generates a unique RFC 4122 UUID v4 string seeded once from OS CSPRNG,
/// avoiding per-connection `getrandom` overhead under 30k+ CPS.
pub(crate) fn fast_uuid_v4_string() -> String {
    static STATE: OnceLock<(u64, u64, AtomicU64)> = OnceLock::new();
    let (hi_seed, lo_key, seq) = STATE.get_or_init(|| {
        let (a, b) = uuid::Uuid::new_v4().as_u64_pair();
        let (c, _) = uuid::Uuid::new_v4().as_u64_pair();
        (a, b, AtomicU64::new(c))
    });
    let n = seq.fetch_add(1, Ordering::Relaxed);
    let lo = splitmix64(n) ^ *lo_key;
    let hi = *hi_seed ^ splitmix64(n.rotate_left(32));
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&hi.to_le_bytes());
    bytes[8..].copy_from_slice(&lo.to_le_bytes());
    let id = uuid::Builder::from_random_bytes(bytes).into_uuid();
    let mut buf = [0u8; uuid::fmt::Hyphenated::LENGTH];
    id.hyphenated().encode_lower(&mut buf).to_owned()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseOutcome {
    Closed,
    Gone,
    NotClosable,
    Failed,
}

/// Tally of one bulk close; `failed` means some retirement could not be confirmed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CloseSummary {
    pub closed: usize,
    pub skipped: usize,
    pub failed: bool,
}

const CLOSE_ACTIVE: u8 = 0;
const CLOSE_CLOSING: u8 = 1;
const CLOSE_CLOSED: u8 = 2;
const CLOSE_FAILED: u8 = 3;

/// Passes a wake-up on to the task and remembers it.
#[cfg(test)]
struct WakeFlag {
    woken: AtomicBool,
    task: AtomicWaker,
}

#[cfg(test)]
impl Wake for WakeFlag {
    fn wake(self: Arc<Self>) {
        self.woken.store(true, Ordering::Release);
        self.task.wake();
    }
}

/// [`watch::Receiver::changed`] for a wait that is polled along with a busy relay: tokio locks
/// the channel's waiter list on every poll, this only after a wake-up from the channel.
#[cfg(test)]
pub(crate) async fn changed<T>(
    receiver: &mut watch::Receiver<T>,
) -> Result<(), watch::error::RecvError> {
    let mut changed = std::pin::pin!(receiver.changed());
    let flag = Arc::new(WakeFlag {
        woken: AtomicBool::new(true),
        task: AtomicWaker::new(),
    });
    let waker = Waker::from(Arc::clone(&flag));
    let mut registered: Option<Waker> = None;
    std::future::poll_fn(|cx| {
        let is_registered = registered
            .as_ref()
            .is_some_and(|task| task.will_wake(cx.waker()));
        if is_registered && !flag.woken.load(Ordering::Acquire) {
            return Poll::Pending;
        }
        // Cleared first: a wake-up from here on finds the flag clear and the task registered.
        flag.woken.swap(false, Ordering::AcqRel);
        flag.task.register(cx.waker());
        registered = Some(cx.waker().clone());
        changed.as_mut().poll(&mut Context::from_waker(&waker))
    })
    .await
}

pub(crate) struct CloseSignal {
    phase: AtomicU8,
    cancelled_waker: AtomicWaker,
    completed_notify: Notify,
}

impl CloseSignal {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            phase: AtomicU8::new(CLOSE_ACTIVE),
            cancelled_waker: AtomicWaker::new(),
            completed_notify: Notify::new(),
        })
    }

    pub(crate) fn is_closing(&self) -> bool {
        self.phase.load(Ordering::Acquire) != CLOSE_ACTIVE
    }

    pub(crate) fn claim(&self) -> bool {
        if self
            .phase
            .compare_exchange(
                CLOSE_ACTIVE,
                CLOSE_CLOSING,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
        {
            self.cancelled_waker.wake();
            true
        } else {
            false
        }
    }

    pub(crate) async fn cancelled(&self) {
        let mut registered: Option<Waker> = None;
        std::future::poll_fn(|cx| {
            if self.is_closing() {
                return Poll::Ready(());
            }
            if registered
                .as_ref()
                .is_some_and(|waker| waker.will_wake(cx.waker()))
            {
                return Poll::Pending;
            }
            self.cancelled_waker.register(cx.waker());
            if self.is_closing() {
                return Poll::Ready(());
            }
            registered = Some(cx.waker().clone());
            Poll::Pending
        })
        .await;
    }

    pub(crate) fn finish(&self, success: bool) {
        let next = if success { CLOSE_CLOSED } else { CLOSE_FAILED };
        let mut cur = self.phase.load(Ordering::Acquire);
        while cur == CLOSE_ACTIVE || cur == CLOSE_CLOSING {
            match self
                .phase
                .compare_exchange_weak(cur, next, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => {
                    self.cancelled_waker.wake();
                    self.completed_notify.notify_waiters();
                    return;
                }
                Err(actual) => cur = actual,
            }
        }
    }

    async fn completed(&self) -> CloseOutcome {
        loop {
            let notified = self.completed_notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            match self.phase.load(Ordering::Acquire) {
                CLOSE_CLOSED => return CloseOutcome::Closed,
                CLOSE_FAILED => return CloseOutcome::Failed,
                _ => notified.await,
            }
        }
    }
}

/// A close that has not finished by then is reported as unconfirmed. Teardown
/// aborts the tasks that own such connections right after this wait.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// A dropped owner is not an acknowledgement of transport/backend cleanup.
pub(crate) struct CloseCompletion(pub(crate) Arc<CloseSignal>);

impl Drop for CloseCompletion {
    fn drop(&mut self) {
        self.0.finish(false);
    }
}

pub(crate) enum CloseAction {
    /// The relay task watches [`ConnectionOwner::signal`] itself.
    Tcp,
    /// A flow from [`ConnectionTracker::track_stream`] or `track_packets`.
    Stream {
        close: Arc<StreamClose>,
        dial: Option<DialKey>,
    },
    #[cfg(unix)]
    Udp {
        pool: std::sync::Weak<crate::control::udp_endpoint::UdpEndpointPool>,
        client: SocketAddr,
        destination: SocketAddr,
        token: u32,
        generation: u64,
    },
}

/// What a reload checks a flow against.
#[derive(Default)]
pub struct FlowPath {
    /// The proxy dial; `None` for direct traffic and endpoints.
    pub dial: Option<DialKey>,
    /// [`ConnectionTracker::reloads`] from before the flow was routed.
    pub reloads: u64,
}

pub(crate) struct ConnectionOwner {
    pub(crate) signal: Arc<CloseSignal>,
    pub(crate) action: CloseAction,
    pub(crate) groups: Vec<String>,
}

struct TrackedConnection {
    entry: ConnectionEntry,
    owner: Option<Arc<ConnectionOwner>>,
    uid: Option<u32>,
}

pub(crate) struct SelectedConnection {
    id: String,
    owner: Option<Arc<ConnectionOwner>>,
}

pub(crate) enum CloseRequest {
    Immediate(CloseOutcome),
    Pending(Arc<CloseSignal>),
}

impl CloseRequest {
    pub(crate) async fn wait(self) -> CloseOutcome {
        match self {
            Self::Immediate(outcome) => outcome,
            Self::Pending(signal) => tokio::time::timeout(CLOSE_TIMEOUT, signal.completed())
                .await
                .unwrap_or(CloseOutcome::Failed),
        }
    }
}

pub(crate) fn captured_groups(
    chain: &[String],
    leaf: &str,
    config: &honk_config::Config,
    native_ids: Option<&std::collections::HashMap<String, String>>,
) -> Vec<String> {
    chain
        .iter()
        .take(
            chain
                .len()
                .saturating_sub(usize::from(chain.last().is_some_and(|name| name == leaf))),
        )
        .filter_map(|name| {
            if let Some(ids) = native_ids {
                ids.get(name).cloned()
            } else {
                config
                    .groups()
                    .filter(|group| group.name == *name)
                    .last()
                    .map(|group| group.id.to_string())
            }
        })
        .collect()
}

/// Snapshot of a connection's state, safe to serialize and expose via API.
#[derive(Debug, Clone)]
pub struct ConnectionSnapshot {
    pub id: String,
    pub source: String,
    pub destination: String,
    pub proxy: String,
    /// Matched routing rule (dae expression; "Fallback" = fallback).
    pub rule: String,
    /// Value that drove the match (sniffed domain or destination IP).
    pub rule_payload: String,
    /// Selection path, leaf-first ([leaf, ..sub-groups.., topGroup]).
    pub chains: Vec<String>,
    pub upload: u64,
    pub download: u64,
    pub start_time: Instant,
    pub domain: Option<String>,
    pub network: String,
    /// Originating process name for locally-generated flows (cgroup cookie
    /// attribution); None for LAN-forwarded traffic.
    pub process: Option<String>,
    /// /proc/<pid>/exe at registration time; None when the pid is unknown
    /// or the process already exited.
    pub process_path: Option<String>,
}

/// Live per-connection entry, updated concurrently from the relay task.
pub struct ConnectionEntry {
    pub id: String,
    pub source: String,
    pub destination: String,
    pub proxy: String,
    #[cfg(feature = "native_api")]
    pub routed_outbound: Option<String>,
    #[cfg(feature = "native_api")]
    pub native_flow_id: Option<String>,
    pub rule: String,
    pub rule_payload: String,
    pub chains: Vec<String>,
    /// Byte counters are shared with the relay task, which increments them
    /// as data flows so `/connections` shows live (not close-time) totals.
    pub upload: Arc<AtomicU64>,
    pub download: Arc<AtomicU64>,
    pub start_time: Instant,
    pub domain: Option<String>,
    pub network: String,
    /// Originating process name for locally-generated flows (cgroup cookie
    /// attribution); None for LAN-forwarded traffic.
    pub process: Option<String>,
    /// /proc/<pid>/exe resolved at registration; None when the pid is
    /// unknown or the process already exited.
    pub process_path: Option<String>,
}

impl Default for ConnectionEntry {
    fn default() -> Self {
        Self {
            id: String::new(),
            source: String::new(),
            destination: String::new(),
            proxy: String::new(),
            #[cfg(feature = "native_api")]
            routed_outbound: None,
            #[cfg(feature = "native_api")]
            native_flow_id: None,
            rule: String::new(),
            rule_payload: String::new(),
            chains: Vec::new(),
            upload: Arc::new(AtomicU64::new(0)),
            download: Arc::new(AtomicU64::new(0)),
            start_time: Instant::now(),
            domain: None,
            network: String::new(),
            process: None,
            process_path: None,
        }
    }
}

impl ConnectionEntry {
    /// Create a read-only snapshot of the current entry state.
    pub fn snapshot(&self) -> ConnectionSnapshot {
        ConnectionSnapshot {
            id: self.id.clone(),
            source: self.source.clone(),
            destination: self.destination.clone(),
            proxy: self.proxy.clone(),
            rule: self.rule.clone(),
            rule_payload: self.rule_payload.clone(),
            chains: self.chains.clone(),
            upload: self.upload.load(Ordering::Relaxed),
            download: self.download.load(Ordering::Relaxed),
            start_time: self.start_time,
            domain: self.domain.clone(),
            network: self.network.clone(),
            process: self.process.clone(),
            process_path: self.process_path.clone(),
        }
    }
}

/// Concurrent-safe tracking of all active connections.
///
/// Thread-safe by construction via [`DashMap`] — no external locks needed.
pub struct ConnectionTracker {
    entries: DashMap<String, TrackedConnection>,
    consumers: AtomicU8,
    consumer_transition: parking_lot::Mutex<()>,
    closed_upload: AtomicU64,
    closed_download: AtomicU64,
    reloads: AtomicU64,
}

const API_CONSUMER: u8 = 1;
const INTERRUPT_CONSUMER: u8 = 2;
#[cfg(feature = "native_api")]
const NATIVE_CONSUMER: u8 = 4;

impl ConnectionTracker {
    /// Create an empty tracker.
    pub fn new() -> Self {
        Self {
            entries: DashMap::new(),
            consumers: AtomicU8::new(0),
            consumer_transition: parking_lot::Mutex::new(()),
            closed_upload: AtomicU64::new(0),
            closed_download: AtomicU64::new(0),
            reloads: AtomicU64::new(0),
        }
    }

    /// Enable tracking for the Clash/Native API.
    #[cfg(any(feature = "clash_api", feature = "userspace", test))]
    pub fn enable(&self) {
        let _transition = self.consumer_transition.lock();
        self.consumers.fetch_or(API_CONSUMER, Ordering::AcqRel);
    }

    /// Enable tracking for interrupting group selections.
    pub(crate) fn enable_for_interrupts(&self) {
        let _transition = self.consumer_transition.lock();
        self.consumers
            .fetch_or(INTERRUPT_CONSUMER, Ordering::AcqRel);
    }

    fn fold_and_clear_entries(&self) {
        let mut up = 0u64;
        let mut down = 0u64;
        // Counted while its shard is locked, so a concurrent insert or remove is counted once.
        self.entries.retain(|_, tracked| {
            up = up.saturating_add(tracked.entry.upload.load(Ordering::Relaxed));
            down = down.saturating_add(tracked.entry.download.load(Ordering::Relaxed));
            false
        });
        if up > 0 {
            self.closed_upload.fetch_add(up, Ordering::Relaxed);
        }
        if down > 0 {
            self.closed_download.fetch_add(down, Ordering::Relaxed);
        }
    }

    /// Stop API-only tracking after its server terminates.
    #[cfg(any(feature = "clash_api", feature = "userspace", test))]
    pub fn disable_api(&self) {
        let _transition = self.consumer_transition.lock();
        let previous = self.consumers.fetch_and(!API_CONSUMER, Ordering::AcqRel);
        if previous & !API_CONSUMER == 0 {
            self.fold_and_clear_entries();
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.consumers.load(Ordering::Acquire) != 0
    }

    pub(crate) fn needs_rule_details(&self) -> bool {
        self.consumers.load(Ordering::Acquire) & (API_CONSUMER | INTERRUPT_CONSUMER) != 0
    }

    #[cfg(feature = "native_api")]
    pub fn enable_native(&self) {
        let _transition = self.consumer_transition.lock();
        self.consumers.fetch_or(NATIVE_CONSUMER, Ordering::AcqRel);
    }

    #[cfg(feature = "native_api")]
    pub fn disable_native(&self) {
        let _transition = self.consumer_transition.lock();
        let previous = self.consumers.fetch_and(!NATIVE_CONSUMER, Ordering::AcqRel);
        if previous & !NATIVE_CONSUMER == 0 {
            self.fold_and_clear_entries();
        }
    }

    #[cfg(feature = "native_api")]
    pub(crate) fn native_enabled(&self) -> bool {
        self.consumers.load(Ordering::Acquire) & NATIVE_CONSUMER != 0
    }

    /// The visitor must not re-enter the tracker or acquire control-plane locks.
    #[cfg(feature = "native_api")]
    pub fn visit(&self, mut visitor: impl FnMut(&ConnectionEntry, Option<u32>)) {
        for entry in &self.entries {
            let tracked = entry.value();
            visitor(&tracked.entry, tracked.uid);
        }
    }

    /// Register a new connection and return its unique ID (UUID v4).
    pub fn register(&self, entry: ConnectionEntry) -> String {
        self.insert(entry, None)
    }

    /// Keeps an entry already using this id by giving the new one another.
    fn insert(&self, mut entry: ConnectionEntry, owner: Option<Arc<ConnectionOwner>>) -> String {
        if entry.id.is_empty() {
            entry.id = fast_uuid_v4_string();
        }
        loop {
            let key = entry.id.clone();
            match self.entries.entry(key) {
                dashmap::mapref::entry::Entry::Occupied(_) => {
                    entry.id = fast_uuid_v4_string();
                }
                dashmap::mapref::entry::Entry::Vacant(slot) => {
                    let id = slot.key().clone();
                    slot.insert(TrackedConnection {
                        entry,
                        owner,
                        uid: None,
                    });
                    return id;
                }
            }
        }
    }

    pub(crate) fn register_owned(&self, entry: ConnectionEntry, owner: ConnectionOwner) -> String {
        self.insert(entry, Some(Arc::new(owner)))
    }

    pub(crate) fn snapshot_close(
        &self,
        network: Option<&str>,
        source: Option<IpAddr>,
        maximum: usize,
    ) -> Result<Vec<SelectedConnection>, ()> {
        let source = source.map(normalize_ip);
        let mut selected = Vec::new();
        for tracked in &self.entries {
            let entry = &tracked.entry;
            if network.is_some_and(|network| entry.network != network)
                || source.is_some_and(|source| {
                    entry
                        .source
                        .parse::<SocketAddr>()
                        .ok()
                        .is_none_or(|addr| normalize_ip(addr.ip()) != source)
                })
            {
                continue;
            }
            if selected.len() == maximum {
                return Err(());
            }
            selected.push(SelectedConnection {
                id: entry.id.clone(),
                owner: tracked.owner.clone(),
            });
        }
        Ok(selected)
    }

    /// Closes every connection `snapshot_close` selects and tallies the outcomes.
    #[allow(clippy::result_unit_err)]
    pub async fn close_matching(
        &self,
        network: Option<&str>,
        source: Option<IpAddr>,
        maximum: usize,
    ) -> Result<CloseSummary, ()> {
        use futures::StreamExt;
        // All claims precede the first wait; caller cancellation cannot abandon a suffix.
        let mut pending: futures::stream::FuturesUnordered<_> = self
            .snapshot_close(network, source, maximum)?
            .into_iter()
            .map(|selected| self.start_close(selected).wait())
            .collect();
        let mut summary = CloseSummary::default();
        while let Some(outcome) = pending.next().await {
            match outcome {
                CloseOutcome::Closed => summary.closed += 1,
                CloseOutcome::NotClosable => summary.skipped += 1,
                CloseOutcome::Gone => {}
                CloseOutcome::Failed => summary.failed = true,
            }
        }
        Ok(summary)
    }

    pub(crate) fn snapshot_group(
        &self,
        group: &str,
        network: Option<&str>,
    ) -> Vec<SelectedConnection> {
        self.entries
            .iter()
            .filter_map(|tracked| {
                let owner = tracked.owner.as_ref()?;
                (network.is_none_or(|network| tracked.entry.network == network)
                    && owner.groups.iter().any(|id| id == group))
                .then(|| SelectedConnection {
                    id: tracked.entry.id.clone(),
                    owner: Some(Arc::clone(owner)),
                })
            })
            .collect()
    }

    #[cfg(any(
        test,
        feature = "native_api",
        feature = "clash_api",
        feature = "userspace"
    ))]
    pub async fn close_id(&self, id: &str) -> CloseOutcome {
        let selected = self.entries.get(id).map(|tracked| SelectedConnection {
            id: id.to_owned(),
            owner: tracked.owner.clone(),
        });
        match selected {
            Some(selected) => self.close_selected(selected).await,
            None => CloseOutcome::Gone,
        }
    }

    #[cfg(any(
        test,
        feature = "native_api",
        feature = "clash_api",
        feature = "userspace"
    ))]
    pub(crate) async fn close_selected(&self, selected: SelectedConnection) -> CloseOutcome {
        self.start_close(selected).wait().await
    }

    /// Counts the committed reloads.
    pub fn reloads(&self) -> u64 {
        self.reloads.load(Ordering::Acquire)
    }

    /// Ends the tracked flows the configuration published before this call no longer covers:
    /// all of them if `policy_changed`, else those dialed over a path that is gone. Returns
    /// how many. Does not wait for them.
    // shortcut: flows are listed only while an API or an interrupting group needs them, so
    // others outlast a reload; close them here too once relays can be tracked for free.
    pub fn close_after_reload(
        &self,
        policy_changed: bool,
        survives: impl Fn(&DialKey) -> bool,
    ) -> usize {
        self.reloads.fetch_add(1, Ordering::AcqRel);
        let outdated: Vec<_> = self
            .entries
            .iter()
            .filter_map(|tracked| {
                let owner = tracked.owner.as_ref()?;
                let CloseAction::Stream { dial, .. } = &owner.action else {
                    return None;
                };
                (policy_changed || dial.as_ref().is_some_and(|dial| !survives(dial))).then(|| {
                    SelectedConnection {
                        id: tracked.entry.id.clone(),
                        owner: Some(Arc::clone(owner)),
                    }
                })
            })
            .collect();
        let count = outdated.len();
        for selected in outdated {
            // Each stream's relay finishes its own close.
            drop(self.start_close(selected));
        }
        count
    }

    pub(crate) fn start_close(&self, selected: SelectedConnection) -> CloseRequest {
        let claimed = {
            let Some(tracked) = self.entries.get(&selected.id) else {
                return CloseRequest::Immediate(CloseOutcome::Gone);
            };
            match (&tracked.owner, &selected.owner) {
                (None, None) => return CloseRequest::Immediate(CloseOutcome::NotClosable),
                (Some(current), Some(selected)) if Arc::ptr_eq(current, selected) => {
                    if !current.signal.claim() {
                        return CloseRequest::Pending(Arc::clone(&current.signal));
                    }
                    true
                }
                _ => false,
            }
        };
        if !claimed {
            return CloseRequest::Immediate(CloseOutcome::Gone);
        }
        let owner = selected.owner.expect("claimed transport owner");
        if let CloseAction::Stream { close, .. } = &owner.action {
            close.close();
        }
        #[cfg(unix)]
        if let CloseAction::Udp {
            pool,
            client,
            destination,
            token,
            generation,
        } = &owner.action
        {
            let Some(pool) = pool.upgrade() else {
                owner.signal.finish(false);
                return CloseRequest::Pending(Arc::clone(&owner.signal));
            };
            if !pool.close_exact(*client, *destination, *token, *generation) {
                owner.signal.finish(false);
            }
        }
        CloseRequest::Pending(Arc::clone(&owner.signal))
    }

    /// Add upload/download bytes to an existing connection.
    ///
    /// If the connection is no longer in the map, the update is silently
    /// dropped (the relay task may have raced with a close).
    pub fn update_bytes(&self, id: &str, upload_delta: u64, download_delta: u64) {
        if let Some(entry) = self.entries.get(id) {
            entry
                .entry
                .upload
                .fetch_add(upload_delta, Ordering::Relaxed);
            entry
                .entry
                .download
                .fetch_add(download_delta, Ordering::Relaxed);
        }
    }

    /// Attach process metadata after registration. A missing entry means the
    /// flow closed before the blocking `/proc` lookup completed.
    pub fn update_process_path(&self, id: &str, process_path: String) {
        if let Some(mut entry) = self.entries.get_mut(id) {
            entry.entry.process_path = Some(process_path);
        }
    }

    /// Attach originating socket UID after registration.
    pub fn update_uid(&self, id: &str, uid: u32) {
        if let Some(mut entry) = self.entries.get_mut(id) {
            entry.uid = Some(uid);
        }
    }

    /// Return the `(source, network)` pair of an active tracked connection.
    pub fn source_and_network(&self, id: &str) -> Option<(String, String)> {
        self.entries
            .get(id)
            .map(|entry| (entry.entry.source.clone(), entry.entry.network.clone()))
    }

    /// Remove a connection from the tracker, folding its final byte counts
    /// into cumulative closed totals.
    pub fn remove(&self, id: &str) {
        if let Some((_, tracked)) = self.entries.remove(id) {
            self.closed_upload.fetch_add(
                tracked.entry.upload.load(Ordering::Relaxed),
                Ordering::Relaxed,
            );
            self.closed_download.fetch_add(
                tracked.entry.download.load(Ordering::Relaxed),
                Ordering::Relaxed,
            );
        }
    }

    /// Return cumulative upload/download bytes of connections removed so far.
    #[cfg(any(feature = "clash_api", feature = "userspace", test))]
    pub fn closed_totals(&self) -> (u64, u64) {
        (
            self.closed_upload.load(Ordering::Relaxed),
            self.closed_download.load(Ordering::Relaxed),
        )
    }

    /// Return a point-in-time snapshot of all active connections.
    pub fn snapshot(&self) -> Vec<ConnectionSnapshot> {
        self.entries
            .iter()
            .map(|ref_multi| ref_multi.value().entry.snapshot())
            .collect()
    }

    /// Wrap an opened TCP stream so its lifetime and live upload/download byte
    /// counters are automatically tracked in this [`ConnectionTracker`].
    /// `groups` are the ids [`snapshot_group`](Self::snapshot_group) finds it by.
    #[allow(clippy::too_many_arguments)]
    pub fn track_stream(
        self: &Arc<Self>,
        inner: Box<dyn honk_outbound::proxy::AsyncReadWrite>,
        src: std::net::SocketAddr,
        destination: String,
        domain: Option<String>,
        proxy: String,
        rule: String,
        process: Option<String>,
        groups: Vec<String>,
        path: FlowPath,
    ) -> Box<dyn honk_outbound::proxy::AsyncReadWrite> {
        if !self.is_enabled() {
            return inner;
        }
        let TrackedFlow {
            upload,
            download,
            close,
            guard,
        } = self.track_flow(
            "tcp",
            src,
            destination,
            domain,
            proxy,
            rule,
            process,
            groups,
            path,
        );
        if (*inner).as_any().is::<tokio::net::TcpStream>() {
            let tcp = *inner
                .into_any()
                .downcast::<tokio::net::TcpStream>()
                .expect("checked TcpStream");
            return Box::new(honk_adapter::GuardedPlainTcp {
                stream: tcp,
                guard: Box::new(guard),
                upload,
                download,
                close,
            });
        }
        Box::new(TrackedStream {
            inner,
            upload,
            download,
            close,
            guard,
        })
    }

    /// [`track_stream`](Self::track_stream) for an opened UDP session. A close
    /// ends the session's pending receive, so its owner must open a new one.
    #[allow(clippy::too_many_arguments)]
    pub fn track_packets(
        self: &Arc<Self>,
        inner: Arc<dyn PacketTransport>,
        src: std::net::SocketAddr,
        target: &honk_adapter::TargetAddr,
        proxy: String,
        rule: String,
        process: Option<String>,
        groups: Vec<String>,
        path: FlowPath,
    ) -> Arc<dyn PacketTransport> {
        if !self.is_enabled() {
            return inner;
        }
        let (destination, domain) = match target {
            honk_adapter::TargetAddr::Ip(addr) => (addr.to_string(), None),
            honk_adapter::TargetAddr::Domain(host, port) => {
                (format!("{host}:{port}"), Some(host.clone()))
            }
        };
        let flow = self.track_flow(
            "udp",
            src,
            destination,
            domain,
            proxy,
            rule,
            process,
            groups,
            path,
        );
        Arc::new(TrackedPackets { inner, flow })
    }

    #[allow(clippy::too_many_arguments)]
    fn track_flow(
        self: &Arc<Self>,
        network: &str,
        src: std::net::SocketAddr,
        destination: String,
        domain: Option<String>,
        proxy: String,
        rule: String,
        process: Option<String>,
        groups: Vec<String>,
        path: FlowPath,
    ) -> TrackedFlow {
        let upload = Arc::new(AtomicU64::new(0));
        let download = Arc::new(AtomicU64::new(0));
        let entry = ConnectionEntry {
            id: String::new(),
            source: src.to_string(),
            destination: destination.clone(),
            proxy: proxy.clone(),
            #[cfg(feature = "native_api")]
            routed_outbound: self.native_enabled().then(|| proxy.clone()),
            #[cfg(feature = "native_api")]
            native_flow_id: None,
            rule,
            rule_payload: domain.clone().unwrap_or(destination),
            chains: vec![proxy],
            upload: Arc::clone(&upload),
            download: Arc::clone(&download),
            start_time: Instant::now(),
            domain,
            network: network.to_owned(),
            process,
            process_path: None,
        };
        let signal = CloseSignal::new();
        let close = Arc::new(StreamClose::default());
        let conn_id = self.register_owned(
            entry,
            ConnectionOwner {
                signal: Arc::clone(&signal),
                action: CloseAction::Stream {
                    close: Arc::clone(&close),
                    dial: path.dial,
                },
                groups,
            },
        );
        // Routed by a configuration that was replaced before the flow was listed here.
        if self.reloads() != path.reloads {
            close.close();
        }
        TrackedFlow {
            upload,
            download,
            close,
            guard: TrackDropGuard {
                tracker: Arc::clone(self),
                conn_id,
                signal,
            },
        }
    }
}

struct TrackedFlow {
    upload: Arc<AtomicU64>,
    download: Arc<AtomicU64>,
    close: Arc<StreamClose>,
    guard: TrackDropGuard,
}

struct TrackedPackets {
    inner: Arc<dyn PacketTransport>,
    flow: TrackedFlow,
}

impl std::fmt::Debug for TrackedPackets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedPackets")
            .field("conn_id", &self.flow.guard.conn_id)
            .finish_non_exhaustive()
    }
}

impl TrackedPackets {
    fn sent(&self, data: &[u8]) {
        self.flow
            .upload
            .fetch_add(data.len() as u64, Ordering::Relaxed);
    }
}

#[async_trait::async_trait]
impl PacketTransport for TrackedPackets {
    fn relay_addr(&self) -> SocketAddr {
        self.inner.relay_addr()
    }
    fn allows_full_cone_replies(&self) -> bool {
        self.inner.allows_full_cone_replies()
    }
    fn send_timeout(&self) -> Duration {
        self.inner.send_timeout()
    }
    fn record_quic_send_started(&self) -> QuicSendToken {
        self.inner.record_quic_send_started()
    }
    fn record_quic_send_success(&self, token: QuicSendToken) {
        self.inner.record_quic_send_success(token);
    }
    fn record_quic_send_timeout(&self, token: QuicSendToken) {
        self.inner.record_quic_send_timeout(token);
    }
    fn record_quic_send_failure(&self, token: QuicSendToken) {
        self.inner.record_quic_send_failure(token);
    }
    fn quic_path_stalled(&self) -> bool {
        self.inner.quic_path_stalled()
    }
    fn send_timeout_is_congestion(&self) -> bool {
        self.inner.send_timeout_is_congestion()
    }
    fn try_send_packet(&self, data: &[u8]) -> std::io::Result<Option<()>> {
        self.flow.close.check()?;
        let sent = self.inner.try_send_packet(data)?;
        if sent.is_some() {
            self.sent(data);
        }
        Ok(sent)
    }
    async fn send_packet(&self, data: &[u8]) -> std::io::Result<()> {
        self.flow.close.check()?;
        self.inner.send_packet(data).await?;
        self.sent(data);
        Ok(())
    }
    async fn send_packet_confirmed(&self, data: &[u8]) -> std::io::Result<()> {
        self.flow.close.check()?;
        self.inner.send_packet_confirmed(data).await?;
        self.sent(data);
        Ok(())
    }
    async fn send_packet_checked(
        &self,
        data: &[u8],
        current: &(dyn Fn() -> bool + Send + Sync),
    ) -> std::io::Result<()> {
        self.flow.close.check()?;
        self.inner.send_packet_checked(data, current).await?;
        self.sent(data);
        Ok(())
    }
    async fn recv_packet(&self, buf: &mut [u8]) -> std::io::Result<(usize, SocketAddr)> {
        let mut closed = std::pin::pin!(self.flow.close.closed());
        let mut recv = self.inner.recv_packet(buf);
        match std::future::poll_fn(|cx| {
            if let Err(err) = self.flow.close.check() {
                return Poll::Ready(Err(err));
            }
            if let Poll::Ready(res) = recv.as_mut().poll(cx) {
                return Poll::Ready(Ok(res));
            }
            if let Poll::Ready(err) = closed.as_mut().poll(cx) {
                return Poll::Ready(Err(err));
            }
            Poll::Pending
        })
        .await
        {
            Ok(received) => {
                let (len, from) = received?;
                self.flow.download.fetch_add(len as u64, Ordering::Relaxed);
                Ok((len, from))
            }
            Err(error) => {
                // Session tables may hold this transport for longer; no packet passes any more.
                self.flow.guard.finish();
                Err(error)
            }
        }
    }
}

struct TrackDropGuard {
    tracker: Arc<ConnectionTracker>,
    conn_id: String,
    signal: Arc<CloseSignal>,
}

impl TrackDropGuard {
    fn finish(&self) {
        self.tracker.remove(&self.conn_id);
        self.signal.finish(true);
    }
}

impl Drop for TrackDropGuard {
    fn drop(&mut self) {
        self.finish();
    }
}

struct TrackedStream {
    inner: Box<dyn honk_outbound::proxy::AsyncReadWrite>,
    upload: Arc<AtomicU64>,
    download: Arc<AtomicU64>,
    close: Arc<StreamClose>,
    /// Declared last: it reports the close once `inner` is gone.
    guard: TrackDropGuard,
}

impl std::fmt::Debug for TrackedStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedStream")
            .field("conn_id", &self.guard.conn_id)
            .finish_non_exhaustive()
    }
}

impl tokio::io::AsyncRead for TrackedStream {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let this = self.get_mut();
        let before = buf.filled().len();
        let poll = this.close.poll_read(cx, |cx| {
            std::pin::Pin::new(this.inner.as_mut()).poll_read(cx, buf)
        });
        if matches!(poll, std::task::Poll::Ready(Ok(()))) {
            let delta = buf.filled().len().saturating_sub(before);
            if delta > 0 {
                this.download.fetch_add(delta as u64, Ordering::Relaxed);
            }
        }
        poll
    }
}

impl tokio::io::AsyncWrite for TrackedStream {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        self.close.check()?;
        let poll = std::pin::Pin::new(self.inner.as_mut()).poll_write(cx, buf);
        if let std::task::Poll::Ready(Ok(n)) = poll
            && n > 0
        {
            self.upload.fetch_add(n as u64, Ordering::Relaxed);
        }
        poll
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(self.inner.as_mut()).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(self.inner.as_mut()).poll_shutdown(cx)
    }
}

impl Default for ConnectionTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectionTracker;

    #[test]
    fn fast_uuid_v4_produces_unique_rfc4122_v4_ids() {
        let a = super::fast_uuid_v4_string();
        let b = super::fast_uuid_v4_string();
        assert_ne!(a, b);
        for raw in [&a, &b] {
            let parsed = uuid::Uuid::parse_str(raw).expect("valid UUID string");
            assert_eq!(parsed.get_version(), Some(uuid::Version::Random));
            assert_eq!(parsed.get_variant(), uuid::Variant::RFC4122);
        }
    }

    #[test]
    fn a_reused_id_does_not_replace_the_other_connection() {
        use super::ConnectionEntry;
        let tracker = ConnectionTracker::new();
        tracker.enable();
        let entry = || ConnectionEntry {
            id: "same".into(),
            ..Default::default()
        };
        let first = tracker.register(entry());
        let second = tracker.register(entry());
        assert_eq!(first, "same");
        assert_ne!(first, second);
        tracker.update_bytes(&first, 3, 0);
        tracker.update_bytes(&second, 4, 0);
        tracker.disable_api();
        assert_eq!(tracker.closed_totals(), (7, 0));
        assert!(tracker.snapshot().is_empty());
    }

    #[test]
    fn interrupt_consumer_survives_api_shutdown() {
        let tracker = ConnectionTracker::new();
        tracker.enable();
        tracker.enable_for_interrupts();
        tracker.disable_api();
        assert!(tracker.is_enabled());
    }

    #[cfg(feature = "native_api")]
    #[test]
    fn native_consumer_preserves_other_observers() {
        let tracker = ConnectionTracker::new();
        tracker.enable_native();
        assert!(!tracker.needs_rule_details());
        tracker.enable();
        tracker.disable_native();
        assert!(tracker.is_enabled());
        assert!(tracker.needs_rule_details());
        tracker.enable_native();
        tracker.disable_api();
        assert!(tracker.native_enabled());
        assert!(!tracker.needs_rule_details());
        tracker.enable_for_interrupts();
        tracker.disable_native();
        assert!(tracker.needs_rule_details());
    }

    #[cfg(feature = "native_api")]
    #[test]
    fn native_enable_cannot_overtake_last_consumer_clear() {
        use super::*;
        fn entry(id: &str) -> ConnectionEntry {
            ConnectionEntry {
                id: id.into(),
                source: "127.0.0.1:1".into(),
                destination: "127.0.0.1:2".into(),
                proxy: "direct".into(),
                routed_outbound: Some("direct".into()),
                native_flow_id: None,
                rule: String::new(),
                rule_payload: String::new(),
                chains: Vec::new(),
                upload: Arc::new(AtomicU64::new(0)),
                download: Arc::new(AtomicU64::new(0)),
                start_time: Instant::now(),
                domain: None,
                network: "tcp".into(),
                process: None,
                process_path: None,
            }
        }
        let tracker = Arc::new(ConnectionTracker::new());
        tracker.enable();
        tracker.register(entry("old"));
        let old = tracker.entries.get("old").unwrap();
        let disabling = Arc::clone(&tracker);
        let disabled = std::thread::spawn(move || disabling.disable_api());
        let deadline = Instant::now() + std::time::Duration::from_secs(2);
        while tracker.is_enabled() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert!(tracker.consumer_transition.try_lock().is_none());
        let enabling = Arc::clone(&tracker);
        let enabled = std::thread::spawn(move || {
            enabling.enable_native();
            enabling.register(entry("new"));
        });
        drop(old);
        disabled.join().unwrap();
        enabled.join().unwrap();
        assert!(tracker.native_enabled());
        assert_eq!(
            tracker
                .snapshot()
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>(),
            ["new"]
        );
    }

    #[tokio::test]
    async fn track_stream_assigns_unique_uuids_and_preserves_concurrent_entries() {
        let tracker = std::sync::Arc::new(ConnectionTracker::new());
        tracker.enable();
        let (a_client, _a_peer) = tokio::io::duplex(64);
        let (b_client, _b_peer) = tokio::io::duplex(64);
        let src: std::net::SocketAddr = "127.0.0.1:40001".parse().unwrap();

        let stream_a = tracker.track_stream(
            Box::new(a_client),
            src,
            "1.1.1.1:443".into(),
            Some("a.example".into()),
            "direct".into(),
            "MATCH".into(),
            None,
            Vec::new(),
            Default::default(),
        );
        let stream_b = tracker.track_stream(
            Box::new(b_client),
            src,
            "8.8.8.8:443".into(),
            Some("b.example".into()),
            "direct".into(),
            "MATCH".into(),
            None,
            Vec::new(),
            Default::default(),
        );

        let snap = tracker.snapshot();
        assert_eq!(snap.len(), 2, "concurrent userspace streams must coexist");
        assert!(!snap[0].id.is_empty());
        assert!(!snap[1].id.is_empty());
        assert_ne!(snap[0].id, snap[1].id);

        drop(stream_a);
        let remaining = tracker.snapshot();
        assert_eq!(
            remaining.len(),
            1,
            "dropping one stream must not clobber the other"
        );
        drop(stream_b);
        assert!(tracker.snapshot().is_empty());
    }

    /// The first poll has no budget left, then the value changes while the task is idle.
    #[tokio::test(start_paused = true)]
    async fn a_change_wakes_a_waiter_first_polled_without_budget() {
        let (sender, mut receiver) = tokio::sync::watch::channel(0);
        let mut changed = std::pin::pin!(super::changed(&mut receiver));
        std::future::poll_fn(|cx| {
            while let std::task::Poll::Ready(budget) = tokio::task::coop::poll_proceed(cx) {
                budget.made_progress();
            }
            assert!(changed.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;

        let started = tokio::time::Instant::now();
        let second = std::time::Duration::from_secs(1);
        let (changed, ()) = tokio::join!(tokio::time::timeout(second * 60, changed), async {
            tokio::time::sleep(second).await;
            sender.send(1).unwrap();
        });
        changed.unwrap().unwrap();
        assert_eq!(started.elapsed(), second);
    }

    /// tokio wakes a channel's waiters list by list, so one that starts to wait in between is
    /// woken for a value it has seen. The list is picked at random, hence the rounds.
    #[test]
    fn a_waiter_woken_for_a_seen_value_still_notices_the_next() {
        use futures::future::BoxFuture;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};
        use std::task::{Context, Wake, Waker};

        #[derive(Default)]
        struct Count(AtomicUsize);
        impl Wake for Count {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        /// Starts the late waiter while the channel is still waking the others.
        struct StartLate {
            sender: tokio::sync::watch::Sender<u32>,
            late: Mutex<Option<BoxFuture<'static, ()>>>,
            wakes: Arc<Count>,
        }
        impl Wake for StartLate {
            fn wake(self: Arc<Self>) {
                let mut receiver = self.sender.subscribe();
                let mut late: BoxFuture<'static, ()> = Box::pin(async move {
                    super::changed(&mut receiver).await.unwrap();
                });
                let waker = Waker::from(Arc::clone(&self.wakes));
                assert!(
                    late.as_mut()
                        .poll(&mut Context::from_waker(&waker))
                        .is_pending()
                );
                *self.late.lock().unwrap() = Some(late);
            }
        }

        let mut woken_for_seen_value = 0;
        for _ in 0..200 {
            let start = Arc::new(StartLate {
                sender: tokio::sync::watch::channel(0).0,
                late: Mutex::default(),
                wakes: Arc::default(),
            });
            let mut receiver = start.sender.subscribe();
            let mut early = std::pin::pin!(super::changed(&mut receiver));
            let waker = Waker::from(Arc::clone(&start));
            assert!(
                early
                    .as_mut()
                    .poll(&mut Context::from_waker(&waker))
                    .is_pending()
            );
            start.sender.send_replace(1);

            let mut late = start.late.lock().unwrap().take().expect("early was woken");
            let waker = Waker::from(Arc::clone(&start.wakes));
            let mut cx = Context::from_waker(&waker);
            let before = start.wakes.0.load(Ordering::SeqCst);
            woken_for_seen_value += before;
            assert!(late.as_mut().poll(&mut cx).is_pending());
            start.sender.send_replace(2);
            assert!(start.wakes.0.load(Ordering::SeqCst) > before);
            assert!(late.as_mut().poll(&mut cx).is_ready());
        }
        assert!(woken_for_seen_value > 0, "the race never happened");
    }

    /// Track `stream` as one connection of group `picked`.
    fn track(
        tracker: &std::sync::Arc<ConnectionTracker>,
        stream: Box<dyn honk_outbound::proxy::AsyncReadWrite>,
    ) -> Box<dyn honk_outbound::proxy::AsyncReadWrite> {
        tracker.track_stream(
            stream,
            "127.0.0.1:40001".parse().unwrap(),
            "192.0.2.1:443".into(),
            None,
            "node".into(),
            "MATCH".into(),
            None,
            vec!["picked".into()],
            Default::default(),
        )
    }

    #[tokio::test]
    async fn closing_a_tracked_stream_ends_its_relay() {
        use super::CloseOutcome;
        use tokio::io::AsyncReadExt;

        let tracker = std::sync::Arc::new(ConnectionTracker::new());
        tracker.enable();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tcp = tokio::net::TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        let (mut tcp_peer, _) = listener.accept().await.unwrap();
        let (duplex, mut duplex_peer) = tokio::io::duplex(64);

        let mut relays = Vec::new();
        for mut stream in [
            track(&tracker, Box::new(tcp)),
            track(&tracker, Box::new(duplex)),
        ] {
            relays.push(tokio::spawn(async move { stream.read_u8().await }));
        }
        tokio::task::yield_now().await;

        assert!(tracker.snapshot_group("other", Some("tcp")).is_empty());
        for selected in tracker.snapshot_group("picked", Some("tcp")) {
            assert_eq!(
                tracker.start_close(selected).wait().await,
                CloseOutcome::Closed
            );
        }
        assert!(tracker.snapshot().is_empty());
        for relay in relays {
            let error = relay.await.unwrap().unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::ConnectionAborted);
        }
        assert_eq!(tcp_peer.read(&mut [0]).await.unwrap(), 0);
        assert_eq!(duplex_peer.read(&mut [0]).await.unwrap(), 0);
    }

    /// The reader is busy with a packet when the close arrives.
    #[tokio::test]
    async fn a_udp_session_closed_between_two_receives_reports_the_close() {
        use super::CloseOutcome;
        use honk_adapter::{TargetAddr, UdpSocketTransport};

        let tracker = std::sync::Arc::new(ConnectionTracker::new());
        tracker.enable();
        let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let remote = "127.0.0.1:9".parse().unwrap();
        // Held to the end, as a session table would.
        let session = tracker.track_packets(
            std::sync::Arc::new(UdpSocketTransport::new(std::sync::Arc::new(socket), remote)),
            "127.0.0.1:40001".parse().unwrap(),
            &TargetAddr::Ip(remote),
            "node".into(),
            "MATCH".into(),
            None,
            vec!["picked".into()],
            Default::default(),
        );
        let selected = tracker.snapshot_group("picked", None).remove(0);
        let close = tracker.start_close(selected);
        session.recv_packet(&mut [0; 16]).await.unwrap_err();
        assert!(tracker.snapshot().is_empty());
        assert_eq!(close.wait().await, CloseOutcome::Closed);
    }

    #[tokio::test]
    async fn closing_a_tracked_udp_session_ends_its_receive_and_refuses_sends() {
        use super::CloseOutcome;
        use honk_adapter::{TargetAddr, UdpSocketTransport};

        let tracker = std::sync::Arc::new(ConnectionTracker::new());
        tracker.enable();
        let peer = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let remote = peer.local_addr().unwrap();
        let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let session = tracker.track_packets(
            std::sync::Arc::new(UdpSocketTransport::new(std::sync::Arc::new(socket), remote)),
            "127.0.0.1:40001".parse().unwrap(),
            &TargetAddr::Ip(remote),
            "node".into(),
            "MATCH".into(),
            None,
            vec!["picked".into()],
            Default::default(),
        );
        session.send_packet(b"ping").await.unwrap();
        let mut buf = [0; 16];
        let (_, from) = peer.recv_from(&mut buf).await.unwrap();
        peer.send_to(b"answer", from).await.unwrap();
        assert_eq!(session.recv_packet(&mut buf).await.unwrap().0, 6);
        let listed = tracker.snapshot();
        assert_eq!(listed.len(), 1);
        assert_eq!(
            (
                listed[0].network.as_str(),
                listed[0].upload,
                listed[0].download
            ),
            ("udp", 4, 6)
        );

        let receiving = std::sync::Arc::clone(&session);
        let receive = tokio::spawn(async move { receiving.recv_packet(&mut [0; 16]).await });
        tokio::task::yield_now().await;
        assert!(tracker.snapshot_group("picked", Some("tcp")).is_empty());
        for selected in tracker.snapshot_group("picked", Some("udp")) {
            // The session table still holds `session`, which must not delay the close.
            assert_eq!(
                tracker.start_close(selected).wait().await,
                CloseOutcome::Closed
            );
        }
        let aborted = std::io::ErrorKind::ConnectionAborted;
        assert_eq!(receive.await.unwrap().unwrap_err().kind(), aborted);
        assert_eq!(
            session.send_packet(b"late").await.unwrap_err().kind(),
            aborted
        );
        assert_eq!(
            session.try_send_packet(b"late").unwrap_err().kind(),
            aborted
        );
        assert!(tracker.snapshot().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_close_nobody_finishes_is_reported_failed() {
        use super::{CloseAction, CloseOutcome, CloseSignal, ConnectionEntry, ConnectionOwner};

        let tracker = ConnectionTracker::new();
        let id = tracker.register_owned(
            ConnectionEntry::default(),
            ConnectionOwner {
                signal: CloseSignal::new(),
                action: CloseAction::Tcp,
                groups: Vec::new(),
            },
        );
        let bounded = tokio::time::timeout(std::time::Duration::from_secs(60), async {
            assert_eq!(tracker.close_id(&id).await, CloseOutcome::Failed);
            let summary = tracker.close_matching(None, None, 1).await.unwrap();
            assert!(summary.failed);
        });
        bounded.await.expect("the wait has a limit");
    }
}
