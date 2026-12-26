//! Single-binary `wintun.dll` and `WinDivert64.sys` resolution & SHA-256 verified extraction.
//!
//! Resolution order on Windows:
//! 1. Side-by-side `<exe_dir>/wintun.dll` (allows explicit user override).
//! 2. Embedded official WHQL-signed `wintun.dll` (`HONK_WINTUN_DLL` at build time),
//!    extracted once into `%LOCALAPPDATA%\honk\wintun.dll` with SHA-256 verification.

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

#[cfg(honk_embedded_wintun)]
const EMBEDDED_WINTUN_DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wintun.dll"));

/// Resolve the path to `wintun.dll` (side-by-side override or extracted embedded copy).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn resolve_wintun_dll_path() -> anyhow::Result<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let side_by_side = dir.join("wintun.dll");
        if side_by_side.is_file() {
            return Ok(side_by_side);
        }
    }

    #[cfg(honk_embedded_wintun)]
    {
        let cache_dir = honk_config::paths::default_data_dir();
        let target = cache_dir.join("wintun.dll");
        ensure_extracted_bytes(&target, EMBEDDED_WINTUN_DLL)?;
        Ok(target)
    }

    #[cfg(not(honk_embedded_wintun))]
    {
        anyhow::bail!(
            "wintun.dll not found next to executable and binary was built without HONK_WINTUN_DLL; \
             place official signed wintun.dll beside honk.exe"
        )
    }
}

/// The signed `WinDivert64.sys` of WinDivert 2.2.2, the only one honk ever loads.
#[cfg(all(windows, target_arch = "x86_64"))]
const WINDIVERT_SHA256: [u8; 32] = [
    0x8d, 0xa0, 0x85, 0x33, 0x27, 0x82, 0x70, 0x8d, 0x87, 0x67, 0xbc, 0xac, 0xe5, 0x32, 0x7a, 0x6e,
    0xc7, 0x28, 0x3c, 0x17, 0xcf, 0xb8, 0x5e, 0x40, 0xb0, 0x3c, 0xd2, 0x32, 0x3a, 0x90, 0xdd, 0xc2,
];

/// Opens the WinDivert driver beside the executable, or the embedded one after extracting it.
/// While the file is open nothing can write to it or replace it.
#[cfg(all(windows, target_arch = "x86_64"))]
pub fn open_windivert() -> std::io::Result<(PathBuf, fs::File)> {
    use std::io::{Error, ErrorKind, Read as _};
    use std::os::windows::fs::OpenOptionsExt as _;

    const FILE_SHARE_READ: u32 = 1;
    let beside = std::env::current_exe()?.with_file_name("WinDivert64.sys");
    let path = if beside.is_file() {
        beside
    } else {
        extracted_windivert()?
    };
    let mut file = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if Sha256::digest(&bytes)[..] != WINDIVERT_SHA256 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("'{}' is not the driver of WinDivert 2.2.2", path.display()),
        ));
    }
    Ok((path, file))
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn extracted_windivert() -> std::io::Result<PathBuf> {
    #[cfg(honk_embedded_windivert)]
    {
        let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/WinDivert64.sys"));
        let target = honk_config::paths::default_data_dir().join("WinDivert64.sys");
        ensure_extracted_bytes(&target, bytes).map_err(std::io::Error::other)?;
        Ok(target)
    }
    #[cfg(not(honk_embedded_windivert))]
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "this build has no WinDivert64.sys; place the one of WinDivert 2.2.2 beside honk-box.exe",
    ))
}

/// Write `bytes` to `target` atomically only when `target` is absent or its
/// SHA-256 digest differs from `bytes`.
#[cfg_attr(
    not(any(honk_embedded_wintun, honk_embedded_windivert, test)),
    allow(dead_code)
)]
pub fn ensure_extracted_bytes(target: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let expected = Sha256::digest(bytes);
    if let Ok(existing) = fs::read(target)
        && Sha256::digest(&existing) == expected
    {
        return Ok(());
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = target.with_extension("dll.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(windows, target_arch = "x86_64", honk_embedded_windivert))]
    #[test]
    fn the_embedded_driver_is_the_expected_one_and_stays_locked() {
        let (path, file) = open_windivert().unwrap();
        assert!(fs::write(&path, b"other").is_err());
        drop(file);
    }

    #[test]
    fn extracts_and_verifies_sha256_idempotently() {
        let dir = std::env::temp_dir().join(format!("honk-wintun-test-{}", std::process::id()));
        let target = dir.join("wintun.dll");
        let payload = b"mock-signed-wintun-dll-payload";
        ensure_extracted_bytes(&target, payload).unwrap();
        assert_eq!(fs::read(&target).unwrap(), payload);
        // Second call is a verified no-op.
        ensure_extracted_bytes(&target, payload).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }
}
