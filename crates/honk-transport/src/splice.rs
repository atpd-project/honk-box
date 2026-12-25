//! Shared Linux `splice(2)` kernel-pipe primitives for `honk-core` and `honk-inbound`.
//!
//! Uses safe `nix` wrappers throughout (zero `unsafe`) so raw syscall error
//! handling, half-close shutdown, and bounded pipe pooling live in one place.

use std::io;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};

use nix::errno::Errno;
pub use nix::fcntl::SpliceFFlags;
use nix::fcntl::{FcntlArg, OFlag};
use nix::sys::socket::Shutdown;
use parking_lot::Mutex;
use tokio::net::TcpStream;

/// Conservative pipe capacity used only when `F_GETPIPE_SZ` fails.
pub const DEFAULT_PIPE_SIZE: usize = 64 * 1024;
const PIPE_POOL_MAX: usize = 16;

static PIPE_POOL: Mutex<Vec<SplicePipe>> = Mutex::new(Vec::new());

/// Whether an errno from the very first `splice(2)` probe indicates that
/// `splice(2)` is unsupported or denied by policy for these file descriptors.
pub fn is_unsupported_errno(err: &io::Error) -> bool {
    matches!(
        err.raw_os_error(),
        Some(libc::EINVAL) | Some(libc::ENOSYS) | Some(libc::EXDEV) | Some(libc::EPERM)
    )
}

/// Safe wrapper over Linux `splice(2)` that retries on `EINTR`.
pub fn raw_splice(
    fd_in: &impl AsFd,
    fd_out: &impl AsFd,
    len: usize,
    flags: SpliceFFlags,
) -> io::Result<usize> {
    loop {
        match nix::fcntl::splice(fd_in, None, fd_out, None, len, flags) {
            Ok(moved) => return Ok(moved),
            Err(Errno::EINTR) => continue,
            Err(err) => return Err(io::Error::from(err)),
        }
    }
}

/// Half-close the write side of a TCP socket (best-effort).
pub fn shutdown_write(stream: &TcpStream) {
    let _ = nix::sys::socket::shutdown(stream.as_raw_fd(), Shutdown::Write);
}

/// Kernel pipe used as the zero-copy intermediate buffer for one splice direction.
pub struct SplicePipe {
    pub read: OwnedFd,
    pub write: OwnedFd,
    pub capacity: usize,
}

impl SplicePipe {
    /// Allocate a fresh non-blocking, close-on-exec pipe sized up to `requested_size`.
    pub fn new(requested_size: usize) -> io::Result<Self> {
        let (read, write) =
            nix::unistd::pipe2(OFlag::O_NONBLOCK | OFlag::O_CLOEXEC).map_err(io::Error::from)?;
        // Best-effort: grow the pipe to reduce syscall frequency.
        let _ = nix::fcntl::fcntl(
            &write,
            FcntlArg::F_SETPIPE_SZ(requested_size as libc::c_int),
        );
        let capacity = nix::fcntl::fcntl(&write, FcntlArg::F_GETPIPE_SZ)
            .ok()
            .and_then(|c| usize::try_from(c).ok())
            .filter(|c| *c > 0)
            .unwrap_or(DEFAULT_PIPE_SIZE);
        Ok(Self {
            read,
            write,
            capacity,
        })
    }

    /// Reuse an empty pipe from the bounded global pool, or allocate one.
    pub fn acquire_pooled(requested_size: usize) -> io::Result<Self> {
        if let Some(pipe) = PIPE_POOL.lock().pop() {
            return Ok(pipe);
        }
        Self::new(requested_size)
    }

    /// Return a guaranteed-empty pipe to the bounded global pool.
    pub fn release_pooled(self) {
        let mut pool = PIPE_POOL.lock();
        if pool.len() < PIPE_POOL_MAX {
            pool.push(self);
        }
    }
}
