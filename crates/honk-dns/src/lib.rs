#![recursion_limit = "256"]
#![cfg_attr(not(unix), allow(dead_code))]

//! Generation-pinned DNS forwarding, caching, routing, transports,
//! DNS syslog auditing, and DNS/flow observation.

pub mod digest {
    use sha2::{Digest, Sha256};

    pub fn digest(bytes: &[u8]) -> String {
        encode_digest(&Sha256::digest(bytes))
    }

    pub fn encode_digest(bytes: &[u8]) -> String {
        use std::fmt::Write;
        let mut hex = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            let _ = write!(&mut hex, "{byte:02x}");
        }
        hex
    }
}

#[allow(unused_macros, unused_imports)]
pub(crate) mod logging {
    macro_rules! warn_on_entry {
        ($enter:expr, $($arg:tt)+) => {
            if $enter {
                tracing::warn!($($arg)+);
            } else {
                tracing::debug!($($arg)+);
            }
        };
    }
    macro_rules! warn_throttled {
        ($($arg:tt)*) => {
            tracing::warn!($($arg)*);
        };
    }
    pub(crate) use warn_on_entry;
    pub(crate) use warn_throttled;
}

pub mod audit;

#[cfg_attr(not(feature = "native_api"), path = "observe/inert.rs")]
pub mod observe;

pub use honk_adapter::dns_stats as stats;

pub mod cache;
pub mod ecs;
pub mod endpoint;
pub mod engine;
pub mod forwarder;
pub mod hosts;
pub mod node_host;
pub mod outcome;
pub mod persist;
pub mod planner;
pub mod policy;
pub mod query;
mod resolver;
pub mod response;
mod reverse;
pub mod routing;
pub mod runtime;
mod service;
pub mod singleflight;
pub mod transport;
pub mod upstream_pool;
pub mod wire;

pub use resolver::{DnsResolver, ResolvedAddr};
pub use reverse::ReverseMapping;
pub use service::DnsService;
#[cfg(feature = "native_api")]
pub use service::PinnedNameResolver;
#[cfg(feature = "inspect")]
pub use service::{DiagnosticError, DiagnosticFailure};

#[cfg(test)]
pub(crate) mod test_support {
    use parking_lot::Mutex;
    use std::collections::HashMap;
    use std::sync::Arc;

    #[global_allocator]
    pub(crate) static GLOBAL: &stats_alloc::StatsAlloc<std::alloc::System> =
        &stats_alloc::INSTRUMENTED_SYSTEM;

    pub(crate) mod routed_udp;

    /// The production dialer on the default protocol handlers.
    pub(crate) fn dialer(
        traffic: &honk_outbound::runtime::OutboundRuntimeRegistry,
    ) -> Arc<dyn honk_adapter::DnsDialer> {
        dialer_with(
            honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap(),
            traffic,
        )
    }

    pub(crate) fn dialer_with(
        registry: honk_outbound::proxy::ProxyRegistry,
        traffic: &honk_outbound::runtime::OutboundRuntimeRegistry,
    ) -> Arc<dyn honk_adapter::DnsDialer> {
        Arc::new(honk_outbound::DnsOutbound::new(Arc::new(registry), traffic).unwrap())
    }

    pub(crate) fn run_exact_in_child(env: &str, name: &str) -> bool {
        let name = name.strip_prefix("dns::").unwrap_or(name);
        if std::env::var(env).as_deref() == Ok(name) {
            return false;
        }
        let executable = std::env::current_exe().unwrap();
        let listed = std::process::Command::new(&executable)
            .args(["--exact", name, "--list", "--format", "terse"])
            .output()
            .unwrap();
        assert!(listed.status.success());
        assert_eq!(
            String::from_utf8(listed.stdout).unwrap().trim(),
            format!("{name}: test")
        );
        assert!(
            std::process::Command::new(executable)
                .args(["--exact", name, "--test-threads=1", "--nocapture"])
                .env(env, name)
                .status()
                .unwrap()
                .success()
        );
        true
    }

    pub(crate) struct Socks5Relay {
        pub(crate) addr: std::net::SocketAddr,
        pub(crate) requests: Arc<Mutex<Vec<std::net::SocketAddr>>>,
    }

    pub(crate) async fn socks5_relay() -> Socks5Relay {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let requests: Arc<Mutex<Vec<_>>> = Arc::default();
        let log = Arc::clone(&requests);
        tokio::spawn(async move {
            loop {
                let (mut client, _) = listener.accept().await.unwrap();
                let log = Arc::clone(&log);
                tokio::spawn(async move {
                    let mut greeting = [0u8; 2];
                    client.read_exact(&mut greeting).await.unwrap();
                    let mut methods = vec![0u8; greeting[1] as usize];
                    client.read_exact(&mut methods).await.unwrap();
                    client.write_all(&[5, 0]).await.unwrap();
                    let mut request = [0u8; 4];
                    client.read_exact(&mut request).await.unwrap();
                    assert_eq!(request[..3], [5, 1, 0], "CONNECT");
                    let ip = match request[3] {
                        1 => std::net::IpAddr::from(client.read_u32().await.unwrap().to_be_bytes()),
                        4 => {
                            std::net::IpAddr::from(client.read_u128().await.unwrap().to_be_bytes())
                        }
                        kind => panic!("address type {kind}"),
                    };
                    let port = client.read_u16().await.unwrap();
                    let target = std::net::SocketAddr::new(ip, port);
                    log.lock().push(target);
                    let mut upstream = tokio::net::TcpStream::connect(target).await.unwrap();
                    client
                        .write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0])
                        .await
                        .unwrap();
                    let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
                });
            }
        });
        Socks5Relay { addr, requests }
    }

    pub(crate) fn socks5_chain(
        front: &Socks5Relay,
        land: &Socks5Relay,
    ) -> [honk_config::node::Node; 3] {
        use honk_config::node::{Node, OutboundConfig};

        let socks5 = |name: &str, relay: &Socks5Relay| {
            let mut node = Node {
                name: name.into(),
                address: relay.addr.to_string(),
                port: relay.addr.port(),
                outbound: OutboundConfig::Socks5(Default::default()),
                ..Default::default()
            };
            node.id = node.derive_id();
            node
        };
        let front = socks5("front", front);
        let land = socks5("land", land);
        let via = Node::chain_from_nodes("via", &[&front, &land]).unwrap();
        [via, front, land]
    }

    /// In-memory `DnsCacheStore` for `honk-dns` unit tests without SQLite.
    #[derive(Default)]
    pub(crate) struct MemoryDnsCacheStore {
        write_gate: Mutex<()>,
        write_attempted: std::sync::atomic::AtomicBool,
        query_only: std::sync::atomic::AtomicBool,
        max_dns_rows: Mutex<Option<usize>>,
        dns: Mutex<HashMap<String, (u64, Vec<u8>)>>,
        clash_global: Mutex<Option<String>>,
    }

    impl MemoryDnsCacheStore {
        pub(crate) fn new() -> Arc<Self> {
            Arc::new(Self::default())
        }

        pub(crate) fn with_max_dns_rows(max: usize) -> Arc<Self> {
            let store = Self::default();
            *store.max_dns_rows.lock() = Some(max);
            Arc::new(store)
        }

        pub(crate) fn lock_for_test(&self) -> parking_lot::MutexGuard<'_, ()> {
            self.write_gate.lock()
        }

        pub(crate) fn write_attempted_for_test(&self) -> bool {
            self.write_attempted
                .load(std::sync::atomic::Ordering::Acquire)
        }

        pub(crate) fn set_query_only_for_test(&self, read_only: bool) {
            self.query_only
                .store(read_only, std::sync::atomic::Ordering::Release);
        }

        pub(crate) fn load_dns(
            &self,
        ) -> Result<Vec<(String, Vec<u8>)>, honk_adapter::CacheStoreError> {
            Ok(self
                .dns
                .lock()
                .iter()
                .map(|(k, (_, v))| (k.clone(), v.clone()))
                .collect())
        }

        pub(crate) fn write_dns(
            &self,
            entries: Vec<honk_adapter::DnsCacheRow>,
        ) -> Result<
            honk_adapter::DnsWriteOutcome,
            (
                honk_adapter::CacheStoreError,
                Vec<honk_adapter::DnsCacheRow>,
            ),
        > {
            <Self as honk_adapter::DnsCacheStore>::write_dns(self, entries)
        }

        pub(crate) fn save_clash_global(&self, value: &str) {
            *self.clash_global.lock() = Some(value.to_owned());
        }

        pub(crate) fn load_clash_global(&self) -> Option<String> {
            self.clash_global.lock().clone()
        }
    }

    impl honk_adapter::DnsCacheStore for MemoryDnsCacheStore {
        fn for_each_dns(
            &self,
            visitor: &mut dyn FnMut(&str, &[u8]),
        ) -> Result<(), honk_adapter::CacheStoreError> {
            let snapshot: Vec<(String, Vec<u8>)> = self
                .dns
                .lock()
                .iter()
                .map(|(k, (_, v))| (k.clone(), v.clone()))
                .collect();
            for (k, v) in snapshot {
                visitor(&k, &v);
            }
            Ok(())
        }

        fn write_dns(
            &self,
            entries: Vec<honk_adapter::DnsCacheRow>,
        ) -> Result<
            honk_adapter::DnsWriteOutcome,
            (
                honk_adapter::CacheStoreError,
                Vec<honk_adapter::DnsCacheRow>,
            ),
        > {
            self.write_attempted
                .store(true, std::sync::atomic::Ordering::Release);
            let _gate = self.write_gate.lock();
            if self.query_only.load(std::sync::atomic::Ordering::Acquire) {
                return Err((honk_adapter::CacheStoreError("query_only".into()), entries));
            }
            let mut map = self.dns.lock();
            if let Some(max) = *self.max_dns_rows.lock()
                && map.len() + entries.len() > max
            {
                return Ok(honk_adapter::DnsWriteOutcome::Skipped);
            }
            for (k, exp, bytes) in entries {
                map.insert(k, (exp, bytes));
            }
            Ok(honk_adapter::DnsWriteOutcome::Written)
        }

        fn flush_dns(&self) -> Result<(), honk_adapter::CacheStoreError> {
            let _gate = self.write_gate.lock();
            if self.query_only.load(std::sync::atomic::Ordering::Acquire) {
                return Err(honk_adapter::CacheStoreError("query_only".into()));
            }
            self.dns.lock().clear();
            Ok(())
        }

        fn delete_dns_entries(
            &self,
            suffixes: &[String],
        ) -> Result<(), honk_adapter::CacheStoreError> {
            let _gate = self.write_gate.lock();
            if self.query_only.load(std::sync::atomic::Ordering::Acquire) {
                return Err(honk_adapter::CacheStoreError("query_only".into()));
            }
            let mut map = self.dns.lock();
            for suffix in suffixes {
                map.remove(suffix);
            }
            Ok(())
        }
    }
}
