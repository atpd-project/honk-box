//! What one peer may take from a listener: connections and guesses at its secret.

use std::collections::HashMap;
use std::collections::hash_map::{Entry, RandomState};
use std::hash::BuildHasher as _;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

pub(crate) const CONNECTIONS: usize = 64;
pub(crate) const PEER_CONNECTIONS: usize = 16;

#[derive(Clone, Default)]
pub(crate) struct PeerSlots(Arc<Mutex<HashMap<IpAddr, usize>>>);

pub(crate) struct PeerSlot {
    slots: PeerSlots,
    peer: IpAddr,
}

impl PeerSlots {
    pub(crate) fn acquire(&self, peer: IpAddr) -> Option<PeerSlot> {
        let mut counts = self.0.lock();
        let count = counts.entry(peer).or_default();
        if *count >= PEER_CONNECTIONS {
            return None;
        }
        *count += 1;
        Some(PeerSlot {
            slots: self.clone(),
            peer,
        })
    }
}

impl Drop for PeerSlot {
    fn drop(&mut self) {
        if let Entry::Occupied(mut entry) = self.slots.0.lock().entry(self.peer) {
            if *entry.get() <= 1 {
                entry.remove();
            } else {
                *entry.get_mut() -= 1;
            }
        }
    }
}

const GUESSES: u32 = 20;
const GUESS_WINDOW: Duration = Duration::from_secs(60);
const GUESSING_PEERS: usize = 1024;

/// Slows a peer that tries one secret after another. A client that keeps sending the same outdated
/// secret counts once.
#[derive(Default)]
pub(crate) struct SecretGuesses {
    peers: Mutex<HashMap<IpAddr, Guesses>>,
    hasher: RandomState,
}

struct Guesses {
    since: Instant,
    count: u32,
    last: u64,
}

/// One IPv6 host owns its whole /64.
fn network(peer: IpAddr) -> IpAddr {
    match peer.to_canonical() {
        IpAddr::V6(ip) => IpAddr::V6(Ipv6Addr::from_bits(ip.to_bits() >> 64 << 64)),
        ip => ip,
    }
}

impl SecretGuesses {
    /// Seconds until `peer` may present a secret again.
    pub(crate) fn blocked(&self, peer: IpAddr) -> Option<u32> {
        let peers = self.peers.lock();
        let guesses = peers.get(&network(peer))?;
        let left = GUESS_WINDOW.checked_sub(guesses.since.elapsed())?;
        (guesses.count >= GUESSES).then(|| (left.as_secs() as u32).max(1))
    }

    pub(crate) fn failed(&self, peer: IpAddr, secret: &str) {
        let peer = network(peer);
        let last = self.hasher.hash_one(secret);
        let mut peers = self.peers.lock();
        peers.retain(|_, guesses| guesses.since.elapsed() < GUESS_WINDOW);
        if peers.len() >= GUESSING_PEERS
            && !peers.contains_key(&peer)
            && let Some(oldest) = peers
                .iter()
                .min_by_key(|(_, guesses)| guesses.since)
                .map(|(peer, _)| *peer)
        {
            peers.remove(&oldest);
        }
        let guesses = peers.entry(peer).or_insert(Guesses {
            since: Instant::now(),
            count: 0,
            last: !last,
        });
        if guesses.last != last {
            guesses.last = last;
            guesses.count += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn peer_connection_slots_are_isolated_and_released_on_drop_or_abort() {
        let slots = PeerSlots::default();
        let a = "192.168.1.5".parse().unwrap();
        let b = "192.168.1.6".parse().unwrap();
        let mut held: Vec<_> = (0..PEER_CONNECTIONS)
            .map(|_| slots.acquire(a).unwrap())
            .collect();
        assert!(
            slots.acquire(a).is_none(),
            "the seventeenth connection is refused"
        );
        let other = slots.acquire(b).expect("another peer retains its slots");
        drop(held.pop());
        let slot = slots.acquire(a).expect("normal close releases a slot");
        let task = tokio::spawn(async move {
            let _slot = slot;
            std::future::pending::<()>().await;
        });
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert!(
            slots.acquire(a).is_some(),
            "abort releases the captured slot"
        );
        drop(held);
        drop(other);
        assert!(
            slots.0.lock().is_empty(),
            "idle peers are no longer tracked"
        );
    }

    #[test]
    fn only_a_peer_that_varies_its_secret_is_blocked() {
        let guesses = SecretGuesses::default();
        let [stale, guessing, neighbour, other]: [IpAddr; 4] = [
            "192.0.2.1".parse().unwrap(),
            "2001:db8::1".parse().unwrap(),
            "2001:db8::2".parse().unwrap(),
            "2001:db8:0:1::1".parse().unwrap(),
        ];
        for attempt in 0..GUESSES {
            assert_eq!(guesses.blocked(guessing), None);
            guesses.failed(stale, "outdated");
            guesses.failed(guessing, &format!("guess-{attempt}"));
        }
        assert_eq!(guesses.blocked(stale), None);
        assert!(guesses.blocked(guessing).is_some());
        assert!(guesses.blocked(neighbour).is_some());
        assert_eq!(guesses.blocked(other), None);
    }
}
