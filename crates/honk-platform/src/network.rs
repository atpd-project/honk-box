//! What `wifi_ssid` and `default_interface_address` route conditions compare with.
//!
//! Read on demand and kept for [`FRESH`], so a host without such a rule pays nothing.

#[cfg(any(target_os = "linux", target_os = "android"))]
mod nl80211;
#[cfg(windows)]
mod wlan;

#[cfg(any(target_os = "linux", target_os = "android"))]
use nl80211::ssid as read_ssid;
#[cfg(windows)]
use wlan::ssid as read_ssid;
#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
fn read_ssid() -> Option<String> {
    None
}

use std::sync::Arc;
use std::time::{Duration, Instant};

use ipnet::IpNet;
use parking_lot::{Mutex, RwLock};

use crate::DefaultInterface;

const FRESH: Duration = Duration::from_secs(2);

/// A value and when to read it again.
struct Cached<T>(Mutex<Option<(Instant, T)>>);

impl<T: Clone> Cached<T> {
    /// Callers wait for a running read: after a network change, an old answer would misroute them.
    ///
    /// shortcut: the read blocks a runtime worker, normally for under a millisecond; move it to
    /// a blocking thread if a stalled WLAN service ever holds up traffic.
    fn get(&self, read: impl FnOnce() -> T) -> T {
        let mut cached = self.0.lock();
        match &*cached {
            Some((until, value)) if Instant::now() < *until => value.clone(),
            _ => {
                let value = read();
                *cached = Some((Instant::now() + FRESH, value.clone()));
                value
            }
        }
    }
}

static SSID: Cached<Option<Arc<str>>> = Cached(Mutex::new(None));
static ADDRESSES: Cached<Arc<[IpNet]>> = Cached(Mutex::new(None));

type InterfaceProbe = Box<dyn Fn() -> Option<DefaultInterface> + Send + Sync>;
static DEFAULT_INTERFACE: RwLock<Option<InterfaceProbe>> = RwLock::new(None);

/// Replaces [`crate::detect_default_interface`], for a host that knows its own TUN names or
/// has to follow policy rules.
pub fn set_default_interface_probe(
    probe: impl Fn() -> Option<DefaultInterface> + Send + Sync + 'static,
) {
    *DEFAULT_INTERFACE.write() = Some(Box::new(probe));
}

/// The name of the connected Wi-Fi network; `None` without one, or where it cannot be read.
pub fn wifi_ssid() -> Option<Arc<str>> {
    SSID.get(|| read_ssid().map(Arc::from))
}

/// The addresses of the default interface with their prefix lengths; empty without one.
pub fn default_interface_addresses() -> Arc<[IpNet]> {
    ADDRESSES.get(|| {
        let interface = match &*DEFAULT_INTERFACE.read() {
            Some(probe) => probe(),
            None => crate::detect_default_interface(&[]),
        };
        interface
            .map(|interface| crate::interface::addresses(&interface))
            .unwrap_or_default()
            .into()
    })
}

/// Pins both values for an hour.
#[cfg(feature = "test_support")]
pub fn pin(ssid: Option<&str>, addresses: &[IpNet]) {
    let until = Instant::now() + Duration::from_secs(3600);
    *SSID.0.lock() = Some((until, ssid.map(Arc::from)));
    *ADDRESSES.0.lock() = Some((until, addresses.into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_read_again_once_it_is_old() {
        let cached = Cached(Mutex::new(None));
        assert_eq!(cached.get(|| 1), 1);
        assert_eq!(cached.get(|| 2), 1);
        cached.0.lock().as_mut().unwrap().0 = Instant::now();
        assert_eq!(cached.get(|| 3), 3);
    }

    #[test]
    fn the_host_answers_without_a_wifi_interface() {
        // Which value it is depends on the host; this proves that both reads end.
        wifi_ssid();
        default_interface_addresses();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn addresses_carry_their_prefix_length() {
        let loopback = DefaultInterface {
            name: "lo".to_owned(),
            index: 1,
        };
        assert!(crate::interface::addresses(&loopback).contains(&"127.0.0.1/8".parse().unwrap()));
    }
}
