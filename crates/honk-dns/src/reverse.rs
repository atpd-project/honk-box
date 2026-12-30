//! `dns.reverse_mapping`: the names behind the addresses in DNS answers, so
//! that a connection to such an address can match domain rules.

use std::net::IpAddr;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use lru::LruCache;
use parking_lot::Mutex;

/// The size of sing-box's table.
const MAX_ADDRESSES: NonZeroUsize = NonZeroUsize::new(1024).unwrap();

struct Name {
    domain: Arc<str>,
    expires: Instant,
}

struct Table {
    enabled: AtomicBool,
    has_entries: AtomicBool,
    names: Mutex<LruCache<IpAddr, Name>>,
}

#[derive(Clone)]
pub struct ReverseMapping(Arc<Table>);

impl ReverseMapping {
    pub fn new(enabled: bool) -> Self {
        Self(Arc::new(Table {
            enabled: AtomicBool::new(enabled),
            has_entries: AtomicBool::new(false),
            names: Mutex::new(LruCache::new(MAX_ADDRESSES)),
        }))
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.0.enabled.store(enabled, Ordering::Relaxed);
        if !enabled {
            self.clear();
        }
    }

    pub fn clear(&self) {
        let mut names = self.0.names.lock();
        names.clear();
        self.0.has_entries.store(false, Ordering::Release);
    }

    /// Remember the addresses of an answer that a client gets.
    pub fn record(&self, response: &[u8]) {
        self.record_at(response, Instant::now());
    }

    fn record_at(&self, response: &[u8], now: Instant) {
        if !self.0.enabled.load(Ordering::Relaxed)
            || response.get(3).is_none_or(|flags| flags & 0x0f != 0)
        {
            return;
        }
        let Some((domain, _)) = crate::forwarder::parse_dns_question(response) else {
            return;
        };
        let domain: Arc<str> = domain.into();
        let mut names = self.0.names.lock();
        for (address, ttl) in crate::wire::extract_ips_with_ttl(response) {
            let expires = now + Duration::from_secs(ttl.max(1).into());
            if names
                .peek(&address)
                .is_some_and(|known| known.domain == domain && known.expires >= expires)
            {
                continue;
            }
            let domain = Arc::clone(&domain);
            names.put(address, Name { domain, expires });
        }
        if !names.is_empty() {
            self.0.has_entries.store(true, Ordering::Release);
        }
    }

    /// The name last asked for that `address` answered, while its TTL lasts.
    pub fn domain(&self, address: IpAddr) -> Option<String> {
        if !self.0.enabled.load(Ordering::Relaxed) || !self.0.has_entries.load(Ordering::Acquire) {
            return None;
        }
        self.domain_at(address, Instant::now())
    }

    fn domain_at(&self, address: IpAddr, now: Instant) -> Option<String> {
        if !self.0.enabled.load(Ordering::Relaxed) || !self.0.has_entries.load(Ordering::Acquire) {
            return None;
        }
        let mut names = self.0.names.lock();
        let name = names.get(&address.to_canonical())?;
        (name.expires > now).then(|| name.domain.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(name: &str, ttl: u32, last: u8) -> Vec<u8> {
        let mut response = crate::forwarder::build_dns_query(name, 1);
        response[2..4].copy_from_slice(&[0x81, 0x80]);
        response[7] = 1;
        response.extend([0xc0, 12, 0, 1, 0, 1]);
        response.extend(ttl.to_be_bytes());
        response.extend([0, 4, 192, 0, 2, last]);
        response
    }

    #[test]
    fn an_address_has_the_name_last_asked_for_until_its_ttl_ends() {
        let names = ReverseMapping::new(true);
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let address: IpAddr = "192.0.2.7".parse().unwrap();
        let mapped: IpAddr = "::ffff:192.0.2.7".parse().unwrap();

        names.record_at(&answer("a.example", 60, 7), at(0));
        assert_eq!(names.domain_at(address, at(59)).unwrap(), "a.example");
        assert_eq!(names.domain_at(mapped, at(59)).unwrap(), "a.example");
        assert_eq!(names.domain_at(address, at(60)), None);
        assert_eq!(names.domain_at("192.0.2.8".parse().unwrap(), at(0)), None);

        // The rest of a shorter answer does not shorten it; another name replaces it.
        names.record_at(&answer("a.example", 5, 7), at(1));
        assert_eq!(names.domain_at(address, at(30)).unwrap(), "a.example");
        names.record_at(&answer("b.example", 0, 7), at(30));
        assert_eq!(names.domain_at(address, at(30)).unwrap(), "b.example");
        assert_eq!(names.domain_at(address, at(31)), None);

        let mut failed = answer("c.example", 60, 7);
        failed[3] |= 3;
        names.record_at(&failed, at(40));
        names.record_at(b"junk", at(40));
        assert_eq!(names.domain_at(address, at(40)), None);

        names.record_at(&answer("a.example", 60, 7), at(40));
        names.set_enabled(false);
        assert_eq!(names.domain_at(address, at(41)), None);
        names.record_at(&answer("a.example", 60, 7), at(41));
        names.set_enabled(true);
        assert_eq!(names.domain_at(address, at(42)), None);
    }
}
