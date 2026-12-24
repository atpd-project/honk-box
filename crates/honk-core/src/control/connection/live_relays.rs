//! Relayed TCP flows that a committed reload may have to end.
//!
//! The connection tracker lists flows only while an API or an interrupting
//! group needs them, so reload cannot rely on it to reach every relay.

use crate::connection_tracker::CloseSignal;
use dashmap::DashMap;
use honk_group::group::DialKey;
use honk_outbound::runtime::OutboundRuntimeRegistry;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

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

struct LiveRelay {
    key: DialKey,
    generation: u64,
    signal: Arc<CloseSignal>,
}

#[derive(Default)]
pub(in crate::control) struct LiveRelays {
    routing_epoch: AtomicU64,
    next_id: AtomicU64,
    flows: DashMap<u64, LiveRelay>,
}

pub(in crate::control) struct LiveRelayGuard {
    relays: Arc<LiveRelays>,
    id: u64,
}

impl Drop for LiveRelayGuard {
    fn drop(&mut self) {
        self.relays.flows.remove(&self.id);
    }
}

impl LiveRelays {
    /// Read before a flow is routed, and passed back to [`Self::register`].
    pub(in crate::control) fn routing_epoch(&self) -> u64 {
        self.routing_epoch.load(Ordering::SeqCst)
    }

    /// Registers a dialed flow. A reload that committed while it was still
    /// being routed or dialed closes it here, because its scan has passed.
    pub(in crate::control) fn register(
        self: &Arc<Self>,
        routing_epoch: u64,
        key: DialKey,
        dialed: &OutboundRuntimeRegistry,
        active: &honk_outbound::runtime::SharedRuntimeRegistry,
        signal: &Arc<CloseSignal>,
    ) -> LiveRelayGuard {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.flows.insert(
            id,
            LiveRelay {
                key,
                generation: dialed.generation(),
                signal: Arc::clone(signal),
            },
        );
        let current = active.read().clone();
        if self.routing_epoch() != routing_epoch
            || (current.generation() != dialed.generation()
                && !dial_survives(&key, &current, dialed))
        {
            signal.claim();
        }
        LiveRelayGuard {
            relays: Arc::clone(self),
            id,
        }
    }

    /// Call once `current` is published. Signals the flows and does not wait
    /// for them to end.
    pub(in crate::control) fn close_after_reload(
        &self,
        policy_changed: bool,
        current: &OutboundRuntimeRegistry,
        previous: &OutboundRuntimeRegistry,
    ) -> usize {
        if policy_changed {
            self.routing_epoch.fetch_add(1, Ordering::SeqCst);
        }
        self.flows
            .iter()
            .filter(|flow| {
                (policy_changed
                    || (flow.generation != current.generation()
                        && !dial_survives(&flow.key, current, previous)))
                    && flow.signal.claim()
            })
            .count()
    }
}
