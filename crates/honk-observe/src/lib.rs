//! Standalone observation vocabulary, rule-evaluation formatting, group
//! catalog identities, and bounded userspace flow store shared across
//! `honk-dns`, `honk-core`, `honk-ebpf-runtime`, and `honk-native-api`.

pub mod vocab;

#[cfg(feature = "inspect")]
pub mod rules;

#[cfg(feature = "native_api")]
pub mod catalog;
#[cfg(feature = "native_api")]
pub mod flows;
#[cfg(feature = "native_api")]
pub mod janitor;

#[cfg(feature = "native_api")]
use std::time::SystemTime;

#[cfg(feature = "native_api")]
use serde_json::Value;

/// Largest integer a JSON reader can hold exactly (2^53 - 1).
#[cfg(feature = "native_api")]
pub const MAX_SAFE_UINT: u64 = 9_007_199_254_740_991;

/// Where recorded evidence announces itself to readers.
#[cfg(feature = "native_api")]
pub trait Events: Send + Sync {
    fn publish(&self, kind: &'static str, data: Value, flow_id: Option<&str>);
    fn flow_updated(&self, flow_id: &str, revision: u64);
}

#[cfg(feature = "native_api")]
pub fn timestamp(time: SystemTime) -> String {
    jiff::Timestamp::try_from(time)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

#[cfg(feature = "native_api")]
pub(crate) fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let hash = Sha256::digest(bytes);
    let mut hex = String::with_capacity(hash.len() * 2);
    for byte in hash {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

#[cfg(all(feature = "native_api", any(test, feature = "test_support")))]
pub struct TestEvents {
    published: parking_lot::Mutex<Vec<&'static str>>,
}

#[cfg(all(feature = "native_api", any(test, feature = "test_support")))]
impl TestEvents {
    pub fn new(_instance_id: String) -> Self {
        Self {
            published: parking_lot::Mutex::new(Vec::new()),
        }
    }

    pub fn buffered_kinds(&self) -> Vec<&'static str> {
        self.published.lock().clone()
    }
}

#[cfg(all(feature = "native_api", any(test, feature = "test_support")))]
impl Events for TestEvents {
    fn publish(&self, kind: &'static str, _data: Value, _flow_id: Option<&str>) {
        self.published.lock().push(kind);
    }

    fn flow_updated(&self, _flow_id: &str, _revision: u64) {
        self.published.lock().push("flow.updated");
    }
}
