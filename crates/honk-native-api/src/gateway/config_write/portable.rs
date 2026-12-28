//! Cross-platform non-Unix configuration file writer backed by `honk_platform::secure_fs`.

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use honk_platform::secure_fs::{self, FileIdentity, SecureFsError};

use super::WriteError;

fn map_secure_err(err: SecureFsError) -> WriteError {
    match err {
        SecureFsError::Unsafe(_) => WriteError::UnsafePath,
        SecureFsError::AlreadyExists => WriteError::Exists,
        SecureFsError::NotFound | SecureFsError::WouldBlock | SecureFsError::Io(_) => {
            WriteError::Unavailable
        }
    }
}

pub(crate) struct SourceFile {
    path: PathBuf,
    identity: FileIdentity,
    hash: String,
    max_bytes: usize,
}

impl SourceFile {
    pub(crate) fn open(path: &Path, max_bytes: usize) -> Result<Self, WriteError> {
        let abs = std::path::absolute(path).map_err(|_| WriteError::Unavailable)?;
        let parent = abs.parent().ok_or(WriteError::UnsafePath)?;
        let name = abs
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(WriteError::UnsafePath)?;
        let dir = secure_fs::open_existing_dir(parent).map_err(map_secure_err)?;
        let identity = dir.inspect_file(name, false).map_err(map_secure_err)?;
        let mut bytes = Vec::new();
        File::open(&abs)
            .map_err(|_| WriteError::Unavailable)?
            .take(max_bytes as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| WriteError::Unavailable)?;
        if bytes.len() > max_bytes {
            return Err(WriteError::TooLarge);
        }
        if std::str::from_utf8(&bytes).is_err() {
            return Err(WriteError::InvalidUtf8);
        }
        let hash = honk_core::configuration::digest(&bytes);
        secure_fs::verify_path_identity(&abs, identity).map_err(|_| WriteError::Conflict)?;
        Ok(Self {
            path: abs,
            identity,
            hash,
            max_bytes,
        })
    }

    pub(crate) fn sha256(&self) -> String {
        self.hash.clone()
    }

    pub(crate) fn recheck(&self) -> Result<(), WriteError> {
        secure_fs::verify_path_identity(&self.path, self.identity)
            .map_err(|_| WriteError::Conflict)?;
        let mut bytes = Vec::new();
        File::open(&self.path)
            .map_err(|_| WriteError::Conflict)?
            .take(self.max_bytes as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| WriteError::Unavailable)?;
        if bytes.len() > self.max_bytes {
            return Err(WriteError::TooLarge);
        }
        if honk_core::configuration::digest(&bytes) != self.hash {
            return Err(WriteError::Conflict);
        }
        Ok(())
    }

    pub(crate) fn replace(
        self,
        content: &str,
        before_rename: impl FnOnce() -> Result<(), WriteError>,
    ) -> Result<(), WriteError> {
        if content.len() > self.max_bytes {
            return Err(WriteError::TooLarge);
        }
        self.recheck()?;
        before_rename()?;
        self.recheck()?;
        secure_fs::write_atomic(&self.path, content.as_bytes(), true).map_err(map_secure_err)
    }
}

pub(crate) fn create_new(
    path: &Path,
    content: &[u8],
    _mode: u32,
    before_rename: impl FnOnce() -> Result<(), WriteError>,
) -> Result<(), WriteError> {
    let abs = std::path::absolute(path).map_err(|_| WriteError::Unavailable)?;
    let parent = abs.parent().ok_or(WriteError::UnsafePath)?;
    let _dir = secure_fs::open_existing_dir(parent).map_err(map_secure_err)?;
    before_rename()?;
    secure_fs::write_atomic(&abs, content, false).map_err(map_secure_err)
}

#[cfg(test)]
pub(crate) fn remove_stale_temporaries(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut removed = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        if text.starts_with(".honk-config-") && text.ends_with(".tmp") {
            let path = entry.path();
            if std::fs::remove_file(&path).is_ok() {
                removed.push(path);
            }
        }
    }
    removed
}
