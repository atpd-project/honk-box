//! Cross-platform private filesystem primitives: symlink/reparse-point rejection,
//! owner/ACL enforcement, post-open file identity checks, non-blocking sentinel
//! file locks, and atomic file replacement.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use unix as sys;
#[cfg(windows)]
use windows as sys;

/// Which security check rejected a path or handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalRule {
    NotOwner,
    WeakPermissions,
    NotDirectory,
    NotFile,
    Symlink,
    IdentityChanged,
}

/// Lock acquisition mode for [`FileLock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockMode {
    Shared,
    Exclusive,
}

/// Stable OS-level file identity captured from an opened handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume: u64,
    pub index: u64,
}

/// Error returned by [`secure_fs`](self) operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecureFsError {
    Unsafe(RefusalRule),
    NotFound,
    AlreadyExists,
    WouldBlock,
    Io(io::ErrorKind),
}

impl std::fmt::Display for SecureFsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsafe(rule) => write!(f, "path refused by security check: {rule:?}"),
            Self::NotFound => f.write_str("path does not exist"),
            Self::AlreadyExists => f.write_str("path already exists"),
            Self::WouldBlock => f.write_str("file lock is held by another handle"),
            Self::Io(kind) => write!(f, "filesystem operation failed: {kind:?}"),
        }
    }
}

impl std::error::Error for SecureFsError {}

impl From<io::Error> for SecureFsError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::AlreadyExists => Self::AlreadyExists,
            io::ErrorKind::WouldBlock => Self::WouldBlock,
            kind => Self::Io(kind),
        }
    }
}

/// Private directory handle verified without following symlinks or reparse points.
#[derive(Debug)]
pub struct SecureDir(sys::SecureDir);

impl SecureDir {
    /// Opens `parent/name` as a private directory, optionally creating it and
    /// tightening non-writable weak permissions (Unix group/other read/exec bits
    /// or unprotected Windows DACLs).
    pub fn open_child(
        parent: &Path,
        name: &str,
        create: bool,
        tighten: bool,
    ) -> Result<Self, SecureFsError> {
        sys::SecureDir::open_child(parent, name, create, tighten).map(Self)
    }

    /// Resolves the opened directory's filesystem path.
    pub fn resolved_path(&self) -> Result<PathBuf, SecureFsError> {
        self.0.resolved_path()
    }

    /// Syncs the directory's metadata to stable storage.
    pub fn sync(&self) -> Result<(), SecureFsError> {
        self.0.sync()
    }

    /// Returns whether `name` exists directly inside this directory without
    /// following a trailing symlink or reparse point.
    pub fn entry_exists(&self, name: &str) -> Result<bool, SecureFsError> {
        self.0.entry_exists(name)
    }

    /// Opens an existing regular file strictly for identity and permission checks
    /// (`O_PATH` on Unix so POSIX fcntl locks on the file are never dropped).
    pub fn inspect_file(&self, name: &str, tighten: bool) -> Result<FileIdentity, SecureFsError> {
        self.0.inspect_file(name, tighten)
    }

    /// Creates `name` exclusively with private permissions, or inspects the
    /// existing entry if it already exists. Returns `(identity, created)`.
    pub fn create_or_inspect_file(
        &self,
        name: &str,
        tighten: bool,
    ) -> Result<(FileIdentity, bool), SecureFsError> {
        self.0.create_or_inspect_file(name, tighten)
    }

    /// Acquires a non-blocking lock on this directory (`.honk.lock` sentinel lock
    /// on Windows, directory `flock` on Unix).
    pub fn try_lock(&self, mode: LockMode) -> Result<FileLock, SecureFsError> {
        self.0.try_lock(mode).map(FileLock)
    }

    /// Renames `from` to `to` within this directory without replacing `to`.
    pub fn rename_noreplace(&self, from: &str, to: &str) -> Result<(), SecureFsError> {
        self.0.rename_noreplace(from, to)
    }

    /// Removes `name` directly inside this directory, ignoring absence.
    pub fn remove_file(&self, name: &str) -> Result<(), SecureFsError> {
        self.0.remove_file(name)
    }
}

/// Held shared or exclusive OS file lock.
#[derive(Debug)]
pub struct FileLock(sys::FileLock);

impl FileLock {
    /// Overwrites offset 0 with the holder PID (outside the Windows sentinel lock range).
    pub fn write_pid(&mut self, pid: u32) -> io::Result<()> {
        self.0.write_pid(pid)
    }
}

/// Re-verifies that `path` is not a symlink/reparse point and still refers to `expected`.
pub fn verify_path_identity(path: &Path, expected: FileIdentity) -> Result<(), SecureFsError> {
    sys::verify_path_identity(path, expected)
}

/// Atomically writes `data` to `target` via a private temporary file in the same
/// directory. When `replace` is `false`, fails if `target` already exists.
pub fn write_atomic(target: &Path, data: &[u8], replace: bool) -> Result<(), SecureFsError> {
    sys::write_atomic(target, data, replace)
}

/// Confirms `dir` is writable by creating and deleting an exclusive probe file.
pub fn probe_writable_dir(dir: &Path) -> io::Result<()> {
    sys::probe_writable_dir(dir)
}

/// Acquires the exclusive userspace instance lock under `<data_dir>/run/honk-userspace.lock`,
/// waiting up to `wait` for an exiting holder, and writes the current PID at offset 0.
pub fn acquire_data_dir_instance_lock(data_dir: &Path, wait: Duration) -> anyhow::Result<FileLock> {
    sys::acquire_data_dir_instance_lock(data_dir, wait).map(FileLock)
}

/// Reads the PID written at offset 0 of a lock file while its holder keeps the lock.
pub fn read_lock_pid(path: &Path) -> io::Result<u32> {
    sys::read_lock_pid(path)
}

/// Returns the effective UID on Unix, or `None` on non-Unix platforms.
#[cfg(unix)]
pub fn effective_uid() -> u32 {
    unix::effective_uid()
}

/// Opens a verified existing directory handle without creating it.
pub fn open_existing_dir(path: &Path) -> Result<SecureDir, SecureFsError> {
    sys::SecureDir::open_existing(path).map(SecureDir)
}

/// Returns whether a private file check on `path` fails due to permissions or symlink/reparse point.
pub fn validate_private_file(path: &Path) -> Result<FileIdentity, SecureFsError> {
    let parent = path.parent().ok_or(SecureFsError::NotFound)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(SecureFsError::NotFound)?;
    let dir = open_existing_dir(parent)?;
    dir.inspect_file(name, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_blocks_second_exclusive_holder_while_allowing_pid_read() {
        let root = tempfile::tempdir().unwrap();
        let lock = acquire_data_dir_instance_lock(root.path(), Duration::ZERO).unwrap();
        let lock_path = root.path().join("run").join("honk-userspace.lock");

        let pid = read_lock_pid(&lock_path).unwrap();
        assert_eq!(pid, std::process::id());

        let second = acquire_data_dir_instance_lock(root.path(), Duration::ZERO);
        assert!(second.is_err(), "second exclusive lock must fail");

        drop(lock);
        let reacquired = acquire_data_dir_instance_lock(root.path(), Duration::ZERO);
        assert!(reacquired.is_ok(), "lock must be acquirable after drop");
    }

    #[test]
    fn directory_shared_and_exclusive_lock_semantics() {
        let root = tempfile::tempdir().unwrap();
        let dir = SecureDir::open_child(root.path(), "state", true, true).unwrap();

        let shared1 = dir.try_lock(LockMode::Shared).unwrap();
        let shared2 = dir.try_lock(LockMode::Shared).unwrap();
        assert_eq!(
            dir.try_lock(LockMode::Exclusive).unwrap_err(),
            SecureFsError::WouldBlock
        );
        drop(shared1);
        assert_eq!(
            dir.try_lock(LockMode::Exclusive).unwrap_err(),
            SecureFsError::WouldBlock
        );
        drop(shared2);

        let exclusive = dir.try_lock(LockMode::Exclusive).unwrap();
        assert_eq!(
            dir.try_lock(LockMode::Shared).unwrap_err(),
            SecureFsError::WouldBlock
        );
        assert_eq!(
            dir.try_lock(LockMode::Exclusive).unwrap_err(),
            SecureFsError::WouldBlock
        );
        drop(exclusive);
        assert!(dir.try_lock(LockMode::Shared).is_ok());
    }

    #[test]
    fn atomic_replace_and_no_overwrite_creation() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("item.bin");

        write_atomic(&target, b"first", false).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"first");

        assert_eq!(
            write_atomic(&target, b"nope", false).unwrap_err(),
            SecureFsError::AlreadyExists
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"first");

        write_atomic(&target, b"second", true).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"second");

        let created = root.path().join("fresh.bin");
        write_atomic(&created, b"created", true).unwrap();
        assert_eq!(std::fs::read(&created).unwrap(), b"created");
    }

    #[test]
    fn file_identity_matches_and_detects_replacement() {
        let root = tempfile::tempdir().unwrap();
        let dir = SecureDir::open_child(root.path(), "state", true, true).unwrap();
        let (id1, created) = dir.create_or_inspect_file("honk.db", true).unwrap();
        assert!(created);
        let db_path = dir.resolved_path().unwrap().join("honk.db");
        verify_path_identity(&db_path, id1).unwrap();

        let (id2, created_again) = dir.create_or_inspect_file("honk.db", false).unwrap();
        assert!(!created_again);
        assert_eq!(id1, id2);

        let replacement = dir.resolved_path().unwrap().join("honk.db.replacement");
        std::fs::write(&replacement, b"replaced").unwrap();
        std::fs::rename(&replacement, &db_path).unwrap();
        assert_eq!(
            verify_path_identity(&db_path, id1).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::IdentityChanged)
        );
    }

    #[test]
    fn probe_writable_dir_succeeds_and_cleans_up() {
        let root = tempfile::tempdir().unwrap();
        probe_writable_dir(root.path()).unwrap();
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn unix_rejects_symlinks_and_tightens_group_read_bits() {
        use std::os::unix::fs::{PermissionsExt as _, symlink};

        let root = tempfile::tempdir().unwrap();
        let real = root.path().join("real");
        std::fs::create_dir(&real).unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o750)).unwrap();

        let link = root.path().join("link");
        symlink(&real, &link).unwrap();
        assert_eq!(
            SecureDir::open_child(root.path(), "link", false, true).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::Symlink)
        );

        let dir = SecureDir::open_child(root.path(), "real", false, true).unwrap();
        assert_eq!(
            std::fs::metadata(&real).unwrap().permissions().mode() & 0o777,
            0o700
        );

        let target = real.join("target");
        std::fs::write(&target, b"secret").unwrap();
        let file_link = real.join("db-link");
        symlink(&target, &file_link).unwrap();
        assert_eq!(
            dir.inspect_file("db-link", true).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::Symlink)
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_rejects_directory_junction_and_enforces_private_dacl() {
        let root = tempfile::tempdir().unwrap();
        let real = root.path().join("real");
        std::fs::create_dir(&real).unwrap();
        let junction = root.path().join("junction");
        let status = std::process::Command::new("cmd")
            .args([
                "/c",
                "mklink",
                "/J",
                &junction.to_string_lossy(),
                &real.to_string_lossy(),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J failed");

        assert_eq!(
            SecureDir::open_child(root.path(), "junction", false, false).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::Symlink)
        );

        let state = SecureDir::open_child(root.path(), "private", true, true).unwrap();
        let (id, created) = state.create_or_inspect_file("test.db", true).unwrap();
        assert!(created);
        assert_eq!(state.inspect_file("test.db", false).unwrap(), id);

        // `write_atomic` and `probe_writable_dir` must reject a junction parent directory.
        assert_eq!(
            write_atomic(&junction.join("item.bin"), b"nope", true).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::Symlink)
        );
        assert!(probe_writable_dir(&junction).is_err());
        assert!(std::fs::read_dir(&real).unwrap().next().is_none());

        // Read-only `LockMode::Shared` without `create`/`tighten` must not create `.honk.lock`.
        let ro_empty = root.path().join("ro_empty");
        std::fs::create_dir(&ro_empty).unwrap();
        let ro_dir = open_existing_dir(&ro_empty).unwrap();
        let ro_lock = ro_dir.try_lock(LockMode::Shared).unwrap();
        assert!(!ro_empty.join(".honk.lock").exists());
        drop(ro_lock);

        // Read-only `LockMode::Shared` still contends against an existing exclusive `.honk.lock`.
        let excl = state.try_lock(LockMode::Exclusive).unwrap();
        let state_ro = SecureDir::open_child(root.path(), "private", false, false).unwrap();
        assert_eq!(
            state_ro.try_lock(LockMode::Shared).unwrap_err(),
            SecureFsError::WouldBlock
        );
        drop(excl);
        let shared = state_ro.try_lock(LockMode::Shared).unwrap();
        assert_eq!(
            state.try_lock(LockMode::Exclusive).unwrap_err(),
            SecureFsError::WouldBlock
        );
        drop(shared);

        // A junction placed at `.honk.lock` must report `Symlink` before any `WRITE_DAC` open.
        let lock_junction_dir = root.path().join("lock_junction");
        std::fs::create_dir(&lock_junction_dir).unwrap();
        let lock_junction = lock_junction_dir.join(".honk.lock");
        let status = std::process::Command::new("cmd")
            .args([
                "/c",
                "mklink",
                "/J",
                &lock_junction.to_string_lossy(),
                &real.to_string_lossy(),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J for .honk.lock failed");
        let lj_dir = open_existing_dir(&lock_junction_dir).unwrap();
        assert_eq!(
            lj_dir.try_lock(LockMode::Shared).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::Symlink)
        );
        assert_eq!(
            lj_dir.try_lock(LockMode::Exclusive).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::Symlink)
        );

        // Replacing an existing file with an inherited/weak DACL must not preserve the weak DACL.
        let weak_dir = root.path().join("weak_replace");
        std::fs::create_dir(&weak_dir).unwrap();
        let weak_target = weak_dir.join("target.bin");
        std::fs::write(&weak_target, b"old").unwrap();
        let weak_parent = open_existing_dir(&weak_dir).unwrap();
        assert_eq!(
            weak_parent.inspect_file("target.bin", false).unwrap_err(),
            SecureFsError::Unsafe(RefusalRule::WeakPermissions),
            "precondition: existing target must carry a weak/inherited DACL before write_atomic"
        );
        write_atomic(&weak_target, b"new", true).unwrap();
        assert_eq!(std::fs::read(&weak_target).unwrap(), b"new");
        weak_parent
            .inspect_file("target.bin", false)
            .expect("replaced file must have a strict protected 3-SID DACL");
    }
}
