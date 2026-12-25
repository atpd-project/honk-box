//! Where Windows TUN devices load `wintun.dll` from.
//!
//! A host that embeds the DLL extracts it and names it once with [`set_path`], for every
//! device; otherwise it is looked for beside the running executable.

use std::io;
use std::path::PathBuf;
use std::sync::OnceLock;

static PATH: OnceLock<PathBuf> = OnceLock::new();

/// Names the `wintun.dll` every later device loads. The first call wins.
pub fn set_path(path: PathBuf) {
    let _ = PATH.set(path);
}

pub(crate) fn path() -> io::Result<String> {
    let path = match PATH.get() {
        Some(path) => path.clone(),
        None => beside_executable()?,
    };
    Ok(path.to_string_lossy().into_owned())
}

fn beside_executable() -> io::Result<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let side_by_side = dir.join("wintun.dll");
        if side_by_side.is_file() {
            return Ok(side_by_side);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "wintun.dll not found beside executable; place signed wintun.dll next to the binary",
    ))
}
