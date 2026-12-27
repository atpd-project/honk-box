//! UDP sessions of one listener or carrier stream, keyed by the flow they serve.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;
use std::time::{Duration, Instant};

use honk_adapter::PacketTransport;
use parking_lot::Mutex;
use tokio::task::JoinHandle;

pub(crate) struct UdpSession {
    pub(crate) transport: Arc<dyn PacketTransport>,
    pub(crate) last_active: Arc<Mutex<Instant>>,
    pub(crate) reply_task: JoinHandle<()>,
}

impl Drop for UdpSession {
    fn drop(&mut self) {
        // Callers spawn `reply_task` on the owning `InboundEntry`'s `TaskTracker`,
        // so `InboundEntry::close()` awaits exit after aborting to guarantee any
        // cloned listener `Arc<UdpSocket>` is dropped before overlapping rebind.
        self.reply_task.abort();
    }
}

pub(crate) struct UdpSessions<K> {
    entries: HashMap<K, UdpSession>,
    max: usize,
    idle_timeout: Duration,
}

impl<K: Eq + Hash + Clone> UdpSessions<K> {
    pub(crate) fn new(max: usize, idle_timeout: Duration) -> Self {
        Self {
            entries: HashMap::new(),
            max,
            idle_timeout,
        }
    }

    /// The flow's transport. A session whose reply task ended was closed or
    /// lost its transport, so the caller opens a new one.
    pub(crate) fn live(&self, key: &K) -> Option<Arc<dyn PacketTransport>> {
        let session = self.entries.get(key)?;
        if session.reply_task.is_finished() {
            return None;
        }
        *session.last_active.lock() = Instant::now();
        Some(Arc::clone(&session.transport))
    }

    /// Drops idle and ended sessions, then the least recently used ones while full.
    pub(crate) fn insert(&mut self, key: K, session: UdpSession) {
        self.entries.remove(&key);
        self.entries.retain(|_, session| {
            !session.reply_task.is_finished()
                && session.last_active.lock().elapsed() < self.idle_timeout
        });
        while self.entries.len() >= self.max {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, session)| *session.last_active.lock())
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            self.entries.remove(&oldest);
        }
        self.entries.insert(key, session);
    }

    #[allow(dead_code)] // only the multiplexed inbounds learn of a failed send
    pub(crate) fn remove(&mut self, key: &K) {
        self.entries.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Silent;

    #[async_trait::async_trait]
    impl PacketTransport for Silent {
        fn relay_addr(&self) -> std::net::SocketAddr {
            "192.0.2.1:53".parse().unwrap()
        }
        async fn send_packet(&self, _data: &[u8]) -> std::io::Result<()> {
            Ok(())
        }
        async fn recv_packet(
            &self,
            _buf: &mut [u8],
        ) -> std::io::Result<(usize, std::net::SocketAddr)> {
            std::future::pending().await
        }
    }

    fn session(age: Duration) -> UdpSession {
        UdpSession {
            transport: Arc::new(Silent),
            last_active: Arc::new(Mutex::new(Instant::now() - age)),
            reply_task: tokio::spawn(std::future::pending()),
        }
    }

    #[tokio::test]
    async fn a_full_table_of_busy_sessions_evicts_the_least_recent_one() {
        let mut sessions = UdpSessions::new(2, Duration::from_secs(60));
        sessions.insert(1, session(Duration::from_secs(9)));
        sessions.insert(2, session(Duration::from_secs(5)));
        let evicted = sessions.entries[&1].reply_task.abort_handle();
        sessions.insert(3, session(Duration::ZERO));
        assert_eq!(sessions.entries.len(), 2);
        assert!(sessions.live(&1).is_none());
        assert!(sessions.live(&2).is_some() && sessions.live(&3).is_some());
        tokio::task::yield_now().await;
        assert!(evicted.is_finished());
    }

    #[tokio::test]
    async fn an_ended_session_is_not_reused() {
        let mut sessions = UdpSessions::new(4, Duration::from_secs(60));
        let mut ended = session(Duration::ZERO);
        ended.reply_task.abort();
        ended.reply_task = tokio::spawn(async {});
        sessions.insert(1, ended);
        tokio::task::yield_now().await;
        assert!(sessions.live(&1).is_none());
        sessions.insert(1, session(Duration::ZERO));
        assert!(sessions.live(&1).is_some());
    }
}
