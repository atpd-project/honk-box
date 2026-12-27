//! Kernel settings that several bridges may need and the last one puts back.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::compat::sync::lock;

/// How many hold a setting, and what it was before the first.
static HELD: Mutex<Option<HashMap<PathBuf, (usize, String)>>> = Mutex::new(None);

/// One changed setting, put back on drop.
struct Setting(PathBuf);

impl Setting {
    fn is_held(path: &Path) -> bool {
        lock(&HELD)
            .as_ref()
            .is_some_and(|held| held.contains_key(path))
    }

    /// `None` when it has the value already without any bridge.
    fn set(path: PathBuf, value: &str) -> io::Result<Option<Self>> {
        let mut held = lock(&HELD);
        let held = held.get_or_insert_default();
        if let Some((users, _)) = held.get_mut(&path) {
            *users += 1;
            return Ok(Some(Setting(path)));
        }
        let old = fs::read_to_string(&path)?.trim().to_owned();
        if old == value {
            return Ok(None);
        }
        fs::write(&path, value)?;
        held.insert(path.clone(), (1, old));
        Ok(Some(Setting(path)))
    }
}

impl Drop for Setting {
    fn drop(&mut self) {
        let mut held = lock(&HELD);
        let Some(settings) = held.as_mut() else {
            return;
        };
        let Some((users, _)) = settings.get_mut(&self.0) else {
            return;
        };
        *users -= 1;
        if *users == 0
            && let Some((_, old)) = settings.remove(&self.0)
        {
            // An interface that has gone took its settings along.
            let _ = fs::write(&self.0, old);
        }
    }
}

/// Lets the kernel forward packets while it lives.
pub struct Forwarding(Vec<Setting>);

impl Forwarding {
    pub fn v4() -> io::Result<Self> {
        Self::v4_under(Path::new("/proc/sys/net"))
    }

    fn v4_under(net: &Path) -> io::Result<Self> {
        let set = Setting::set(net.join("ipv4/ip_forward"), "1")?;
        Ok(Forwarding(set.into_iter().collect()))
    }

    pub fn v6() -> io::Result<Self> {
        Self::v6_under(Path::new("/proc/sys/net"))
    }

    /// A host that forwards stops taking its own addresses and routes from router advertisements
    /// unless `accept_ra` is 2.
    fn v6_under(net: &Path) -> io::Result<Self> {
        let conf = net.join("ipv6/conf");
        let mut forwarding = Forwarding(Vec::new());
        let reads = |path: &Path, value: &str| {
            fs::read_to_string(path).is_ok_and(|found| found.trim() == value)
        };
        for entry in fs::read_dir(&conf)?.flatten() {
            let interface = entry.path();
            let accept = interface.join("accept_ra");
            let stops = || reads(&interface.join("forwarding"), "0") && reads(&accept, "1");
            if entry.file_name() != "all" && (Setting::is_held(&accept) || stops()) {
                forwarding.0.extend(Setting::set(accept, "2")?);
            }
        }
        forwarding
            .0
            .extend(Setting::set(conf.join("all/forwarding"), "1")?);
        Ok(forwarding)
    }
}

impl Drop for Forwarding {
    fn drop(&mut self) {
        // Forwarding goes off before advertisements count as before.
        while self.0.pop().is_some() {}
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use super::*;

    #[test]
    fn the_last_bridge_puts_the_settings_back() {
        let net = std::env::temp_dir().join(format!("honk-sysctl-{}", std::process::id()));
        let read = |path: &str| fs::read_to_string(net.join(path)).unwrap();
        for (path, value) in [
            ("ipv4/ip_forward", "0\n"),
            ("ipv6/conf/all/forwarding", "0\n"),
            ("ipv6/conf/all/accept_ra", "1\n"),
            ("ipv6/conf/eth0/forwarding", "0\n"),
            ("ipv6/conf/eth0/accept_ra", "1\n"),
            ("ipv6/conf/eth1/forwarding", "0\n"),
            ("ipv6/conf/eth1/accept_ra", "0\n"),
        ] {
            let path = net.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, value).unwrap();
        }
        let hold = || {
            (
                Forwarding::v4_under(&net).unwrap(),
                Forwarding::v6_under(&net).unwrap(),
            )
        };
        let values = || {
            [
                read("ipv4/ip_forward"),
                read("ipv6/conf/all/forwarding"),
                read("ipv6/conf/all/accept_ra"),
                read("ipv6/conf/eth0/accept_ra"),
                read("ipv6/conf/eth1/accept_ra"),
            ]
            .map(|value| value.trim().to_owned())
        };
        let first = hold();
        let second = hold();
        assert_eq!(values(), ["1", "1", "1", "2", "0"]);
        drop(first);
        assert_eq!(values(), ["1", "1", "1", "2", "0"]);
        drop(second);
        assert_eq!(values(), ["0", "0", "1", "1", "0"]);
        fs::remove_dir_all(&net).unwrap();
    }
}
