//! Sockets in another network namespace. A socket stays in the one it was made in, so only its
//! creation has to happen there.

use std::collections::BTreeMap;
use std::fs::File;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};

use honk_config::netns::NetworkNamespaceConfig;
use parking_lot::RwLock;
use tokio::net::{TcpListener, TcpSocket, TcpStream, UdpSocket};
use tokio::task::futures::TaskLocalFuture;

/// The namespaces of the `network_namespaces` section by tag. They are kept open, because the
/// gateway may mount its own `/run/netns` over their paths.
static OPENED: RwLock<BTreeMap<String, Arc<File>>> = RwLock::new(BTreeMap::new());

tokio::task_local! {
    static LISTEN: Option<Arc<str>>;
}

/// Runs `future`, whose [`bind_tcp`], [`bind_udp`], [`connect`] and [`listening`] use `netns`. Tasks it
/// spawns do not.
pub fn scope<F: Future>(
    netns: Option<Arc<str>>,
    future: F,
) -> TaskLocalFuture<Option<Arc<str>>, F> {
    LISTEN.scope(netns, future)
}

/// The namespace of the [`scope`] this runs in.
pub fn current() -> Option<Arc<str>> {
    LISTEN.try_with(Clone::clone).ok().flatten()
}

/// Runs `create`, which must make sockets only, in the namespace of the [`scope`].
pub fn listening<T>(create: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    within(current().as_deref(), create)
}

pub async fn bind_tcp(listen: SocketAddr) -> io::Result<TcpListener> {
    if current().is_none() {
        return TcpListener::bind(listen).await;
    }
    let socket = tcp_socket(listen)?;
    #[cfg(not(windows))]
    socket.set_reuseaddr(true)?;
    socket.bind(listen)?;
    socket.listen(1024)
}

/// Connects to `host:port`. The name is looked up in honk's own namespace.
pub async fn connect(target: &str) -> io::Result<TcpStream> {
    if current().is_none() {
        return TcpStream::connect(target).await;
    }
    let mut last = io::ErrorKind::NotFound.into();
    for address in tokio::net::lookup_host(target).await? {
        match tcp_socket(address)?.connect(address).await {
            Ok(stream) => return Ok(stream),
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn tcp_socket(address: SocketAddr) -> io::Result<TcpSocket> {
    listening(|| {
        if address.is_ipv4() {
            TcpSocket::new_v4()
        } else {
            TcpSocket::new_v6()
        }
    })
}

pub async fn bind_udp(listen: SocketAddr) -> io::Result<UdpSocket> {
    if current().is_none() {
        return UdpSocket::bind(listen).await;
    }
    let socket = listening(|| std::net::UdpSocket::bind(listen))?;
    socket.set_nonblocking(true)?;
    UdpSocket::from_std(socket)
}

/// Runs `create`, which must make sockets only, in `netns`: a tag, a path or a name below
/// `/run/netns`. Without one it runs where the thread is.
pub fn within<T>(netns: Option<&str>, create: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    match netns {
        None => create(),
        Some(netns) => platform::within(netns, create),
    }
}

/// Keeps the namespaces of the `network_namespaces` section.
#[must_use]
#[derive(Default)]
pub struct Namespaces {
    /// Each holder's thread, and with it the namespace, ends when its sender is dropped.
    #[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
    holders: Vec<mpsc::Sender<()>>,
    pid_files: Vec<PathBuf>,
}

impl Drop for Namespaces {
    fn drop(&mut self) {
        OPENED.write().clear();
        for file in &self.pid_files {
            let _ = std::fs::remove_file(file);
        }
    }
}

/// Finds or makes the configured namespaces. Call it before the first socket.
pub fn install(namespaces: &[NetworkNamespaceConfig]) -> anyhow::Result<Namespaces> {
    let mut made = Namespaces::default();
    for namespace in namespaces {
        let opened = platform::prepare(namespace, &mut made)
            .map_err(|error| error.context(format!("network namespace '{}'", namespace.tag)))?;
        OPENED
            .write()
            .insert(namespace.tag.clone(), Arc::new(opened));
    }
    Ok(made)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
mod platform {
    use std::fs::File;
    use std::io;
    use std::os::fd::AsRawFd as _;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, mpsc};

    use anyhow::Context as _;
    use honk_config::netns::{NetworkNamespaceConfig, NetworkNamespaceType};
    use nix::sched::{CloneFlags, setns, unshare};
    use nix::sys::socket::{
        AddressFamily, MsgFlags, NetlinkAddr, SockFlag, SockProtocol, SockType, recv, sendto,
        socket,
    };

    use super::{Namespaces, OPENED};

    /// Takes the thread back when dropped, also after a panic. A thread left in the wrong
    /// namespace would make every later socket there, so failing to return ends the process.
    struct Back(File);

    impl Drop for Back {
        fn drop(&mut self) {
            if let Err(error) = setns(&self.0, CloneFlags::CLONE_NEWNET) {
                tracing::error!(%error, "cannot leave a network namespace; aborting");
                std::process::abort();
            }
        }
    }

    pub(super) fn within<T>(netns: &str, create: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let failed = |error: io::Error| {
            io::Error::new(
                error.kind(),
                format!("network namespace '{netns}': {error}"),
            )
        };
        let known = OPENED.read().get(netns).cloned();
        let target = match known {
            Some(opened) => opened,
            None => Arc::new(File::open(absolute(netns)).map_err(failed)?),
        };
        // `/proc/self` would be the main thread's.
        let back = Back(File::open("/proc/thread-self/ns/net")?);
        if let Err(error) = setns(&target, CloneFlags::CLONE_NEWNET) {
            return Err(failed(error.into()));
        }
        let created = create();
        drop(back);
        created
    }

    fn absolute(path: &str) -> PathBuf {
        // Joining an absolute path keeps only that.
        Path::new("/run/netns").join(path.trim())
    }

    pub(super) fn prepare(
        namespace: &NetworkNamespaceConfig,
        made: &mut Namespaces,
    ) -> anyhow::Result<File> {
        if namespace.kind == NetworkNamespaceType::Default {
            let path = absolute(&namespace.path);
            return File::open(&path).with_context(|| path.display().to_string());
        }
        let (ready, started) = mpsc::channel();
        let (holder, held) = mpsc::channel::<()>();
        std::thread::Builder::new()
            .name("honk-netns".to_owned())
            .spawn(move || {
                let created = create();
                let keep = created.is_ok();
                let _ = ready.send(created);
                if keep {
                    let _ = held.recv();
                }
            })?;
        let thread = started
            .recv()
            .context("its thread ended")?
            .context("cannot create it")?;
        made.holders.push(holder);
        let pid_file = namespace.pid_file.trim();
        if !pid_file.is_empty() {
            let pid_file = honk_config::paths::resolve_artifact_path(pid_file);
            std::fs::write(&pid_file, format!("{thread}\n"))
                .with_context(|| format!("write {}", pid_file.display()))?;
            made.pid_files.push(pid_file);
        }
        tracing::info!(
            tag = %namespace.tag,
            "created a network namespace; enter it with: nsenter -n -t {thread}"
        );
        Ok(File::open(
            Path::new("/proc/self/task").join(thread).join("ns/net"),
        )?)
    }

    /// Moves the thread into a new namespace. Returns the id of the thread.
    fn create() -> io::Result<String> {
        unshare(CloneFlags::CLONE_NEWNET)?;
        set_loopback_up()?;
        let thread = std::fs::read_link("/proc/thread-self")?;
        thread
            .file_name()
            .and_then(|id| id.to_str())
            .map(str::to_owned)
            .ok_or_else(|| io::ErrorKind::InvalidData.into())
    }

    fn set_loopback_up() -> io::Result<()> {
        const RTM_NEWLINK: u16 = 16;
        const REQUEST_AND_ACK: u16 = 1 | 4;
        const IFF_UP: u32 = 1;
        let netlink = socket(
            AddressFamily::Netlink,
            SockType::Raw,
            SockFlag::SOCK_CLOEXEC,
            SockProtocol::NetlinkRoute,
        )?;
        // An nlmsghdr and an ifinfomsg.
        let mut request = [0u8; 32];
        request[..4].copy_from_slice(&32u32.to_ne_bytes());
        request[4..6].copy_from_slice(&RTM_NEWLINK.to_ne_bytes());
        request[6..8].copy_from_slice(&REQUEST_AND_ACK.to_ne_bytes());
        // The loopback interface is always the first.
        request[20..24].copy_from_slice(&1i32.to_ne_bytes());
        request[24..28].copy_from_slice(&IFF_UP.to_ne_bytes());
        request[28..32].copy_from_slice(&IFF_UP.to_ne_bytes());
        let kernel = NetlinkAddr::new(0, 0);
        sendto(netlink.as_raw_fd(), &request, &kernel, MsgFlags::empty())?;
        let mut reply = [0u8; 256];
        let len = recv(netlink.as_raw_fd(), &mut reply, MsgFlags::empty())?;
        if len < 20 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // The nlmsgerr after the header: zero, or a negative errno.
        match i32::from_ne_bytes([reply[16], reply[17], reply[18], reply[19]]) {
            0 => Ok(()),
            error => Err(io::Error::from_raw_os_error(-error)),
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
mod platform {
    use std::fs::File;
    use std::io;

    pub(super) fn within<T>(_: &str, _: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "netns is only supported on Linux",
        ))
    }

    pub(super) fn prepare(
        _: &honk_config::netns::NetworkNamespaceConfig,
        _: &mut super::Namespaces,
    ) -> anyhow::Result<File> {
        anyhow::bail!("only supported on Linux")
    }
}
