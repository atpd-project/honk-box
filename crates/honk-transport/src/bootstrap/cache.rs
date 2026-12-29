//! Answers of [`super::resolve`] and [`super::resolve_with`], kept for their TTL.

use std::io;
use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::sync::LazyLock;
use std::time::Duration;

use lru::LruCache;
use parking_lot::Mutex;
use tokio::time::Instant;

use super::{LookupObservation, LookupOrigin, QueryFamilies, ResolvedRecords};

const CAPACITY: NonZeroUsize = NonZeroUsize::new(256).unwrap();
const MIN_TTL: Duration = Duration::from_secs(5);
const MAX_TTL: Duration = Duration::from_secs(300);
/// For answers of the operating system's resolver, which tells no TTL.
const UNKNOWN_TTL: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Key {
    /// Part of the key, so that a network with other DNS servers starts afresh. Empty for the
    /// operating system's resolver.
    servers: Vec<SocketAddr>,
    use_tcp: bool,
    host: String,
    families: QueryFamilies,
}

impl Key {
    pub(super) fn new(
        servers: Vec<SocketAddr>,
        use_tcp: bool,
        host: &str,
        families: QueryFamilies,
    ) -> Self {
        Self {
            servers,
            use_tcp,
            host: host.trim_end_matches('.').to_ascii_lowercase(),
            families,
        }
    }
}

struct Cache {
    entries: LruCache<Key, (ResolvedRecords, Instant)>,
    /// Counts the clears, so that a lookup started before one does not store its answer.
    generation: u64,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| {
    Mutex::new(Cache {
        entries: LruCache::new(CAPACITY),
        generation: 0,
    })
});

/// Forgets every answer. Call it when the configuration or the network changes.
pub fn clear() {
    let mut cache = CACHE.lock();
    cache.entries.clear();
    cache.generation += 1;
}

/// The kept answer for `key`, else that of `query`. Failures, empty answers and answers that lack
/// a family because its query failed are not kept.
pub(super) async fn lookup(
    key: Key,
    query: impl Future<Output = io::Result<ResolvedRecords>>,
) -> io::Result<ResolvedRecords> {
    let (kept, generation) = {
        let mut cache = CACHE.lock();
        let kept = match cache.entries.get(&key) {
            Some((records, expires)) if Instant::now() < *expires => Some(records.clone()),
            _ => None,
        };
        (kept, cache.generation)
    };
    if let Some(records) = kept {
        if let Some(mut observation) =
            LookupObservation::start(&key.host, "UNKNOWN", LookupOrigin::Cache)
        {
            observation.finish(Ok::<_, &io::Error>(records.ips.iter().copied()));
        }
        return Ok(records);
    }
    let records = query.await?;
    if !records.ips.is_empty() && !records.partial {
        let ttl = records.min_ttl.map_or(UNKNOWN_TTL, |ttl| {
            Duration::from_secs(ttl.into()).clamp(MIN_TTL, MAX_TTL)
        });
        let mut cache = CACHE.lock();
        if cache.generation == generation {
            cache
                .entries
                .put(key, (records.clone(), Instant::now() + ttl));
        }
    }
    Ok(records)
}
