//! Tells relayed TCP flows that a reload was committed.
//!
//! The connection tracker lists flows only while an API or an interrupting
//! group needs them, so reload cannot rely on it to reach every relay.

use crate::connection_tracker::changed;
use honk_group::group::DialKey;
use honk_outbound::runtime::{OutboundRuntimeRegistry, SharedRuntimeRegistry};
use tokio::sync::watch;

/// Whether `current` still dials every hop of `key` over the runtimes `previous` used.
pub(in crate::control) fn dial_survives(
    key: &DialKey,
    current: &OutboundRuntimeRegistry,
    previous: &OutboundRuntimeRegistry,
) -> bool {
    let hops = match key {
        DialKey::Node(id) => std::slice::from_ref(id),
        DialKey::Route(route) => route.hops(),
    };
    hops.iter().all(|id| {
        *id == honk_config::config::DIRECT_NODE_ID || current.retains_dial_path(previous, id)
    })
}

/// Counts policy changes. Every committed reload is announced, also one that changes no policy.
#[derive(Default)]
pub(in crate::control) struct ReloadSignal(watch::Sender<u64>);

impl ReloadSignal {
    /// Call before a flow is routed: a reload committed while it is still being
    /// routed or dialed then ends it as soon as it relays.
    pub(in crate::control) fn subscribe(&self) -> ReloadWatch {
        let mut commits = self.0.subscribe();
        let policy = *commits.borrow_and_update();
        ReloadWatch { commits, policy }
    }

    /// Call once the new runtime registry is published. Does not wait for the flows to end.
    pub(in crate::control) fn committed(&self, policy_changed: bool) {
        self.0
            .send_modify(|policy| *policy += u64::from(policy_changed));
    }
}

pub(in crate::control) struct ReloadWatch {
    commits: watch::Receiver<u64>,
    policy: u64,
}

impl ReloadWatch {
    /// Completes once a reload no longer covers a flow that `dialed` connected over `key`.
    pub(in crate::control) async fn outdated(
        &mut self,
        key: &DialKey,
        dialed: &OutboundRuntimeRegistry,
        active: &SharedRuntimeRegistry,
    ) {
        while changed(&mut self.commits).await.is_ok() {
            // Compared with the flow's own start, as reloads in quick succession arrive as one.
            let policy = *self.commits.borrow_and_update();
            let current = active.read().clone();
            if policy != self.policy
                || (current.generation() != dialed.generation()
                    && !dial_survives(key, &current, dialed))
            {
                tracing::debug!("Closing a TCP connection the new configuration no longer covers");
                return;
            }
        }
        std::future::pending().await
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
}
