//! Tells relayed TCP flows that a reload was committed.
//!
//! The connection tracker lists flows only while an API or an interrupting
//! group needs them, so reload cannot rely on it to reach every relay.

use std::future::poll_fn;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::task::{Poll, Waker};

use honk_group::group::DialKey;
use honk_outbound::runtime::{OutboundRuntimeRegistry, SharedRuntimeRegistry};
use tokio::sync::Notify;

const SHARDS: usize = 64;

#[derive(Default)]
#[repr(align(64))]
struct Shard(Notify);

/// Whether `current` still dials every hop of `key` over the runtimes `previous` used.
pub(in crate::control) fn dial_survives(
    key: &DialKey,
    current: &OutboundRuntimeRegistry,
    previous: &OutboundRuntimeRegistry,
) -> bool {
    key.hops().iter().all(|id| {
        *id == honk_config::config::DIRECT_NODE_ID || current.retains_dial_path(previous, id)
    })
}

/// Counts policy changes. Every committed reload is announced, also one that changes no policy.
pub(in crate::control) struct ReloadSignal {
    shards: Box<[Shard]>,
    next: AtomicUsize,
    commits: AtomicU64,
    policies: AtomicU64,
}

impl Default for ReloadSignal {
    fn default() -> Self {
        Self {
            shards: (0..SHARDS).map(|_| Shard::default()).collect(),
            next: AtomicUsize::new(0),
            commits: AtomicU64::new(0),
            policies: AtomicU64::new(0),
        }
    }
}

impl ReloadSignal {
    /// Call before a flow is routed: a reload committed while it is still being
    /// routed or dialed then ends it as soon as it relays.
    pub(in crate::control) fn subscribe(&self) -> ReloadWatch<'_> {
        let idx = self.next.fetch_add(1, Ordering::Relaxed) & (SHARDS - 1);
        let commits = self.commits.load(Ordering::Acquire);
        let policy = self.policies.load(Ordering::Acquire);
        ReloadWatch {
            signal: self,
            idx,
            commits,
            policy,
        }
    }

    /// Call once the new runtime registry is published. Does not wait for the flows to end.
    pub(in crate::control) fn committed(&self, policy_changed: bool) {
        if policy_changed {
            self.policies.fetch_add(1, Ordering::AcqRel);
        }
        self.commits.fetch_add(1, Ordering::AcqRel);
        for shard in &self.shards {
            shard.0.notify_waiters();
        }
    }
}

pub(in crate::control) struct ReloadWatch<'a> {
    signal: &'a ReloadSignal,
    idx: usize,
    commits: u64,
    policy: u64,
}

impl ReloadWatch<'_> {
    pub(in crate::control) fn is_outdated(
        &mut self,
        key: &DialKey,
        dialed: &OutboundRuntimeRegistry,
        active: &SharedRuntimeRegistry,
    ) -> bool {
        let commits = self.signal.commits.load(Ordering::Acquire);
        if commits == self.commits {
            return false;
        }
        self.commits = commits;
        let policy = self.signal.policies.load(Ordering::Acquire);
        let current = active.read().clone();
        policy != self.policy
            || (current.generation() != dialed.generation()
                && !dial_survives(key, &current, dialed))
    }

    /// Completes once a reload no longer covers a flow that `dialed` connected over `key`.
    pub(in crate::control) async fn outdated(
        &mut self,
        key: &DialKey,
        dialed: &OutboundRuntimeRegistry,
        active: &SharedRuntimeRegistry,
    ) {
        loop {
            let mut notified = pin!(self.signal.shards[self.idx].0.notified());
            if self.is_outdated(key, dialed, active) {
                tracing::debug!("Closing a TCP connection the new configuration no longer covers");
                return;
            }
            let mut registered: Option<Waker> = None;
            poll_fn(|cx| {
                if self.signal.commits.load(Ordering::Acquire) != self.commits {
                    return Poll::Ready(());
                }
                // This is polled along with a busy relay, and `notified` takes a lock shared
                // by many flows on every poll.
                if registered
                    .as_ref()
                    .is_some_and(|waker| waker.will_wake(cx.waker()))
                {
                    return Poll::Pending;
                }
                registered = Some(cx.waker().clone());
                notified.as_mut().poll(cx)
            })
            .await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::FutureExt;
    use std::sync::Arc;

    #[tokio::test]
    async fn a_policy_change_counts_even_when_a_later_reload_changes_none() {
        let registry = Arc::new(OutboundRuntimeRegistry::build(&[]).unwrap());
        let active = SharedRuntimeRegistry::new(parking_lot::RwLock::new(Arc::clone(&registry)));
        let key = DialKey::Node(honk_config::config::DIRECT_NODE_ID);
        let signal = ReloadSignal::default();

        let mut flow = signal.subscribe();
        signal.committed(false);
        let outdated = flow.outdated(&key, &registry, &active).now_or_never();
        assert!(outdated.is_none());
        signal.committed(true);
        signal.committed(false);
        let outdated = flow.outdated(&key, &registry, &active).now_or_never();
        assert!(outdated.is_some());

        let outdated = signal
            .subscribe()
            .outdated(&key, &registry, &active)
            .now_or_never();
        assert!(outdated.is_none(), "a flow started after the change");
    }

    /// Polls that did not come from the signal, as from a busy relay, must not lose its wake-up.
    #[tokio::test]
    async fn a_waiting_flow_wakes_up_for_a_reload() {
        let registry = Arc::new(OutboundRuntimeRegistry::build(&[]).unwrap());
        let active = SharedRuntimeRegistry::new(parking_lot::RwLock::new(Arc::clone(&registry)));
        let signal = Arc::new(ReloadSignal::default());
        let relay = Arc::new(Notify::new());
        let (watched, busy) = (Arc::clone(&signal), Arc::clone(&relay));
        let flow = tokio::spawn(async move {
            let key = DialKey::Node(honk_config::config::DIRECT_NODE_ID);
            let mut watch = watched.subscribe();
            let mut outdated = pin!(watch.outdated(&key, &registry, &active));
            let mut polls = 0;
            loop {
                tokio::select! {
                    biased;
                    () = &mut outdated => return polls,
                    () = busy.notified() => polls += 1,
                }
            }
        });
        for _ in 0..3 {
            tokio::task::yield_now().await;
            relay.notify_one();
        }
        tokio::task::yield_now().await;
        signal.committed(false);
        for _ in 0..3 {
            tokio::task::yield_now().await;
        }
        assert!(!flow.is_finished());
        signal.committed(true);
        let polls = tokio::time::timeout(std::time::Duration::from_secs(5), flow).await;
        assert!(polls.expect("the reload wakes the flow").unwrap() > 0);
    }
}
