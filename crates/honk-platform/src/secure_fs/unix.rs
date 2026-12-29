use std::fs::{self, File};
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::fcntl::{AtFlags, Flock, FlockArg, OFlag, open, openat};
use nix::sys::stat::{Mode, fstatat, mkdirat};
use nix::unistd::{UnlinkatFlags, fsync, unlinkat};

use super::{FileIdentity, LockMode, RefusalRule, SecureFsError};

const DIR_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_DIRECTORY)
    .union(OFlag::O_NOFOLLOW)
    .union(OFlag::O_CLOEXEC);

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub(super) struct SecureDir {
    file: File,
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    fallback_path: PathBuf,
}

impl SecureDir {
    pub(super) fn open_child(
        parent_path: &Path,
        name: &str,
        create: bool,
        tighten: bool,
    ) -> Result<Self, SecureFsError> {
        let parent = File::from(open(parent_path, DIR_FLAGS, Mode::empty()).map_err(map_io_err)?);
        if create {
            match mkdirat(&parent, name, Mode::S_IRWXU) {
                Ok(()) | Err(Errno::EEXIST) => {}
                Err(error) => return Err(map_path_err(error, true)),
            }
        }
        let dir = match openat(&parent, name, DIR_FLAGS, Mode::empty()) {
            Ok(fd) => File::from(fd),
            // `O_DIRECTORY | O_NOFOLLOW` also reports a symlink as `ENOTDIR`.
            Err(Errno::ENOTDIR)
                if fstatat(&parent, name, AtFlags::AT_SYMLINK_NOFOLLOW)
                    .is_ok_and(|stat| stat.st_mode & libc::S_IFMT == libc::S_IFLNK) =>
            {
                return Err(SecureFsError::Unsafe(RefusalRule::Symlink));
            }
            Err(error) => return Err(map_path_err(error, true)),
        };
        check_or_tighten(&dir, true, tighten)?;
        if create {
            parent.sync_all()?;
        }
        Ok(Self {
            file: dir,
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            fallback_path: parent_path.join(name),
        })
    }

    pub(super) fn open_existing(path: &Path) -> Result<Self, SecureFsError> {
        let file = File::from(open(path, DIR_FLAGS, Mode::empty()).map_err(|error| {
            if error == Errno::ENOENT {
                SecureFsError::NotFound
            } else {
                map_path_err(error, true)
            }
        })?);
        Ok(Self {
            file,
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            fallback_path: path.to_path_buf(),
        })
    }

    pub(super) fn resolved_path(&self) -> Result<PathBuf, SecureFsError> {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            fs::read_link(format!("/proc/self/fd/{}", self.file.as_raw_fd()))
                .map_err(SecureFsError::from)
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        {
            Ok(self.fallback_path.clone())
        }
    }

    pub(super) fn sync(&self) -> Result<(), SecureFsError> {
        fsync(&self.file).map_err(map_io_err)
    }

    pub(super) fn entry_exists(&self, name: &str) -> Result<bool, SecureFsError> {
        match fstatat(&self.file, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
            Ok(_) => Ok(true),
            Err(Errno::ENOENT) => Ok(false),
            Err(error) => Err(map_path_err(error, false)),
        }
    }

    /// Uses `O_PATH` so closing this descriptor never releases POSIX locks held
    /// by SQLite connections on the same file in this process.
    pub(super) fn inspect_file(
        &self,
        name: &str,
        tighten: bool,
    ) -> Result<FileIdentity, SecureFsError> {
        let file = open_path_nofollow(&self.file, name)?;
        check_or_tighten(&file, false, tighten)?;
        let metadata = file.metadata()?;
        Ok(FileIdentity {
            volume: metadata.dev(),
            index: metadata.ino(),
        })
    }

    pub(super) fn create_or_inspect_file(
        &self,
        name: &str,
        tighten: bool,
    ) -> Result<(FileIdentity, bool), SecureFsError> {
        match openat(
            &self.file,
            name,
            OFlag::O_RDWR | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
            Mode::S_IRUSR | Mode::S_IWUSR,
        ) {
            Ok(fd) => {
                let file = File::from(fd);
                check_or_tighten(&file, false, tighten)?;
                let metadata = file.metadata()?;
                Ok((
                    FileIdentity {
                        volume: metadata.dev(),
                        index: metadata.ino(),
                    },
                    true,
                ))
            }
            Err(Errno::EEXIST) => self.inspect_file(name, tighten).map(|id| (id, false)),
            Err(error) => Err(map_path_err(error, false)),
        }
    }

    pub(super) fn try_lock(&self, mode: LockMode) -> Result<FileLock, SecureFsError> {
        // Open a separate description so each `FileLock` owns an independent flock.
        let lock_fd =
            File::from(openat(&self.file, ".", DIR_FLAGS, Mode::empty()).map_err(map_io_err)?);
        let arg = match mode {
            LockMode::Shared => FlockArg::LockSharedNonblock,
            LockMode::Exclusive => FlockArg::LockExclusiveNonblock,
        };
        let flock = Flock::lock(lock_fd, arg).map_err(|(_, error)| match error {
            Errno::EWOULDBLOCK => SecureFsError::WouldBlock,
            other => map_io_err(other),
        })?;
        Ok(FileLock { flock })
    }

    pub(super) fn rename_noreplace(&self, from: &str, to: &str) -> Result<(), SecureFsError> {
        rename_noreplace_at(&self.file, from, to).map_err(|error| match error {
            Errno::ENOENT => SecureFsError::NotFound,
            Errno::EEXIST => SecureFsError::AlreadyExists,
            other => map_path_err(other, false),
        })
    }

    pub(super) fn remove_file(&self, name: &str) -> Result<(), SecureFsError> {
        match unlinkat(&self.file, name, UnlinkatFlags::NoRemoveDir) {
            Ok(()) | Err(Errno::ENOENT) => Ok(()),
            Err(error) => Err(map_path_err(error, false)),
        }
    }
}

#[derive(Debug)]
pub(super) struct FileLock {
    flock: Flock<File>,
}

impl FileLock {
    pub(super) fn write_pid(&mut self, pid: u32) -> io::Result<()> {
        self.flock.set_len(0)?;
        self.flock.rewind()?;
        writeln!(self.flock, "{pid}")
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn open_path_nofollow(directory: &File, name: &str) -> Result<File, SecureFsError> {
    openat(
        directory,
        name,
        OFlag::O_PATH | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(|error| map_path_err(error, false))
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn open_path_nofollow(directory: &File, name: &str) -> Result<File, SecureFsError> {
    let stat = fstatat(directory, name, AtFlags::AT_SYMLINK_NOFOLLOW)
        .map_err(|error| map_path_err(error, false))?;
    if stat.st_mode & libc::S_IFMT == libc::S_IFLNK {
        return Err(SecureFsError::Unsafe(RefusalRule::Symlink));
    }
    openat(
        directory,
        name,
        OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(|error| map_path_err(error, false))
}

pub(super) fn verify_path_identity(
    path: &Path,
    expected: FileIdentity,
) -> Result<(), SecureFsError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(SecureFsError::Unsafe(RefusalRule::Symlink));
    }
    let actual = FileIdentity {
        volume: metadata.dev(),
        index: metadata.ino(),
    };
    if actual != expected {
        return Err(SecureFsError::Unsafe(RefusalRule::IdentityChanged));
    }
    Ok(())
}

pub(super) fn write_atomic(target: &Path, data: &[u8], replace: bool) -> Result<(), SecureFsError> {
    let parent_path = target.parent().ok_or(SecureFsError::NotFound)?;
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(SecureFsError::NotFound)?;
    let parent = File::from(open(parent_path, DIR_FLAGS, Mode::empty()).map_err(map_io_err)?);
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_name = format!(".{name}.{}.{seq}.tmp", std::process::id());
    let mut temp = File::from(
        openat(
            &parent,
            temp_name.as_str(),
            OFlag::O_RDWR | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
            Mode::S_IRUSR | Mode::S_IWUSR,
        )
        .map_err(map_io_err)?,
    );
    let result = (|| -> Result<(), SecureFsError> {
        temp.write_all(data)?;
        temp.sync_all()?;
        drop(temp);
        if replace {
            nix::fcntl::renameat(&parent, temp_name.as_str(), &parent, name).map_err(map_io_err)?;
        } else {
            rename_noreplace_at(&parent, temp_name.as_str(), name).map_err(
                |error| match error {
                    Errno::EEXIST => SecureFsError::AlreadyExists,
                    other => map_io_err(other),
                },
            )?;
        }
        parent.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = unlinkat(&parent, temp_name.as_str(), UnlinkatFlags::NoRemoveDir);
    }
    result
}

pub(super) fn probe_writable_dir(dir: &Path) -> io::Result<()> {
    // Allow user-configured symlinked data directories while still rejecting
    // symlinks when creating the probe file inside the directory.
    let parent = open(
        dir,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)?;
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = format!(".honk-probe-{}-{seq}", std::process::id());
    let mut file = File::from(openat(
        &parent,
        name.as_str(),
        OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::S_IRUSR | Mode::S_IWUSR,
    )?);
    let write_res = file.write_all(b"1");
    drop(file);
    let _ = unlinkat(&parent, name.as_str(), UnlinkatFlags::NoRemoveDir);
    write_res
}

pub(super) fn acquire_data_dir_instance_lock(
    data_dir: &Path,
    wait: Duration,
) -> anyhow::Result<FileLock> {
    fs::create_dir_all(data_dir)?;
    let opened = crate::open_data_dir_lock(data_dir, true)?;
    let deadline = Instant::now() + wait;
    let mut file = opened.file;
    loop {
        match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
            Ok(flock) => {
                crate::verify_instance_lock(&opened.directory, &flock, &opened.path)?;
                let mut lock = FileLock { flock };
                lock.write_pid(std::process::id())?;
                return Ok(lock);
            }
            Err((returned, _)) if Instant::now() < deadline => {
                file = returned;
                std::thread::sleep(Duration::from_millis(200));
            }
            Err((_, error)) => {
                let msg = format!("another instance holds {} ({error})", opened.path.display());
                if error == nix::errno::Errno::EAGAIN || error == nix::errno::Errno::EWOULDBLOCK {
                    return Err(anyhow::Error::new(SecureFsError::WouldBlock).context(msg));
                }
                anyhow::bail!("{msg}");
            }
        }
    }
}

pub(super) fn read_lock_pid(path: &Path) -> io::Result<u32> {
    let mut file = File::open(path)?;
    file.rewind()?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)?;
    let value = buf.trim();
    value
        .parse::<u32>()
        .ok()
        .filter(|&pid| pid > 0)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid PID in lock file"))
}

pub(super) fn effective_uid() -> u32 {
    // SAFETY: geteuid has no preconditions and cannot fail.
    unsafe { libc::geteuid() }
}

fn check_or_tighten(file: &File, is_dir: bool, tighten: bool) -> Result<(), SecureFsError> {
    let Some((rule, mode)) = check_private(file, is_dir)? else {
        return Ok(());
    };
    if tighten && rule == RefusalRule::WeakPermissions && mode & 0o022 == 0 {
        let target_mode = fs::Permissions::from_mode(mode & 0o700);
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let chmod_res =
            fs::set_permissions(format!("/proc/self/fd/{}", file.as_raw_fd()), target_mode);
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let chmod_res = file.set_permissions(target_mode);
        if chmod_res.is_ok() && check_private(file, is_dir)?.is_none() {
            return Ok(());
        }
    }
    Err(SecureFsError::Unsafe(rule))
}

fn check_private(file: &File, is_dir: bool) -> Result<Option<(RefusalRule, u32)>, SecureFsError> {
    let metadata = file.metadata()?;
    let mode = metadata.permissions().mode() & 0o7777;
    let rule = if metadata.file_type().is_symlink() {
        RefusalRule::Symlink
    } else if is_dir && !metadata.is_dir() {
        RefusalRule::NotDirectory
    } else if !is_dir && !metadata.is_file() {
        RefusalRule::NotFile
    } else if metadata.uid() != effective_uid() {
        RefusalRule::NotOwner
    } else if mode & 0o077 != 0 {
        RefusalRule::WeakPermissions
    } else {
        return Ok(None);
    };
    Ok(Some((rule, mode)))
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn rename_noreplace_at(directory: &File, from: &str, to: &str) -> nix::Result<()> {
    use nix::NixPath as _;

    let fd = directory.as_raw_fd();
    let result = from.with_nix_path(|from| {
        to.with_nix_path(|to| {
            // SAFETY: both paths are NUL-terminated and outlive the syscall.
            unsafe {
                libc::syscall(
                    libc::SYS_renameat2,
                    fd,
                    from.as_ptr(),
                    fd,
                    to.as_ptr(),
                    libc::RENAME_NOREPLACE,
                )
            }
        })
    })??;
    Errno::result(result).map(drop)
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn rename_noreplace_at(directory: &File, from: &str, to: &str) -> nix::Result<()> {
    nix::unistd::linkat(
        Some(directory),
        from,
        Some(directory),
        to,
        nix::unistd::LinkatFlags::NoSymlinkFollow,
    )?;
    unlinkat(directory, from, UnlinkatFlags::NoRemoveDir)
}

fn map_io_err(error: Errno) -> SecureFsError {
    match error {
        Errno::ENOENT => SecureFsError::NotFound,
        Errno::EEXIST => SecureFsError::AlreadyExists,
        Errno::EWOULDBLOCK => SecureFsError::WouldBlock,
        other => SecureFsError::from(io::Error::from(other)),
    }
}

fn map_path_err(error: Errno, is_dir: bool) -> SecureFsError {
    match error {
        Errno::ENOENT => SecureFsError::NotFound,
        Errno::ELOOP => SecureFsError::Unsafe(RefusalRule::Symlink),
        Errno::ENOTDIR if is_dir => SecureFsError::Unsafe(RefusalRule::NotDirectory),
        other => map_io_err(other),
    }
}
