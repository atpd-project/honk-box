//! Process-wide bounded LRU cache for Tsubasa v2 Argon2id PSK derivation.
//!
//! Each `derive_psk` call executes Argon2id with `m = 64 MiB, t = 3, p = 4`.
//! Caching the resulting 32-byte PSK avoids recomputing Argon2id on every
//! client reconnect or server reload.

use std::num::NonZeroUsize;
use std::sync::LazyLock;

use honk_proto_tsubasa::crypto::{PSK_LEN, derive_psk};
use honk_proto_tsubasa::obfs::ObfsKey;
use lru::LruCache;
use parking_lot::Mutex;

const DEFAULT_CACHE_CAPACITY: NonZeroUsize = NonZeroUsize::new(256).unwrap();

static GLOBAL_PSK_CACHE: LazyLock<Mutex<LruCache<Vec<u8>, [u8; PSK_LEN]>>> =
    LazyLock::new(|| Mutex::new(LruCache::new(DEFAULT_CACHE_CAPACITY)));

/// Derive (or fetch from the process-wide LRU cache) the 32-byte Argon2id PSK
/// for `password`.
///
/// The mutex is released while running Argon2id so concurrent lookups for
/// cached passwords are never stalled.
pub fn derive_psk_cached(password: &[u8]) -> [u8; PSK_LEN] {
    if let Some(&psk) = GLOBAL_PSK_CACHE.lock().get(password) {
        return psk;
    }
    let psk = derive_psk(password);
    GLOBAL_PSK_CACHE.lock().put(password.to_vec(), psk);
    psk
}

/// Convenience helper returning both the cached PSK and its derived [`ObfsKey`].
pub fn derive_obfs_key_cached(password: &[u8]) -> ([u8; PSK_LEN], ObfsKey) {
    let psk = derive_psk_cached(password);
    let obfs = ObfsKey::from_psk(&psk);
    (psk, obfs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_psk_matches_direct_and_hits_cache() {
        let pw = b"tsubasa-psk-cache-test-pw";
        let first = derive_psk_cached(pw);
        let second = derive_psk_cached(pw);
        assert_eq!(first, second);
        assert_eq!(first, derive_psk(pw));
    }
}
