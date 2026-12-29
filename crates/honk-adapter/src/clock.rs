//! The time that peers and certificates are checked against: the system clock,
//! corrected by what the `ntp` section measured.

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What to add to [`uptime_ms`] for the Unix time; zero while nothing was measured.
static EPOCH_MS: AtomicI64 = AtomicI64::new(0);

/// How far the system clock is behind; zero goes back to the system clock. Counted from the
/// uptime, so that somebody else setting the system clock later does not correct it twice.
pub fn set_offset_ms(offset: i64) {
    let epoch = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(now) if offset != 0 => now.as_millis() as i64 + offset - uptime_ms(),
        _ => 0,
    };
    EPOCH_MS.store(epoch, Ordering::Relaxed);
}

fn measured() -> Option<Duration> {
    let epoch = EPOCH_MS.load(Ordering::Relaxed);
    if epoch == 0 {
        return None;
    }
    u64::try_from(epoch + uptime_ms())
        .ok()
        .map(Duration::from_millis)
}

/// Goes on while the device sleeps.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn uptime_ms() -> i64 {
    nix::time::clock_gettime(nix::time::ClockId::CLOCK_BOOTTIME)
        .map_or(0, |time| Duration::from(time).as_millis() as i64)
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn uptime_ms() -> i64 {
    static START: std::sync::LazyLock<std::time::Instant> =
        std::sync::LazyLock::new(std::time::Instant::now);
    START.elapsed().as_millis() as i64
}

pub fn now() -> SystemTime {
    measured().map_or_else(SystemTime::now, |now| UNIX_EPOCH + now)
}

/// The time to verify certificates at, in Unix seconds; `None` is the system's.
pub fn verify_time() -> Option<i64> {
    i64::try_from(measured()?.as_secs()).ok()
}

pub fn shifted(time: SystemTime, offset_ms: i64) -> SystemTime {
    let by = Duration::from_millis(offset_ms.unsigned_abs());
    let shifted = if offset_ms < 0 {
        time.checked_sub(by)
    } else {
        time.checked_add(by)
    };
    shifted.unwrap_or(time)
}
