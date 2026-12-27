//! A TUN descriptor on a poller of its own, which the sockets of its flows join: the driver
//! hears all of them in one wait, as a sing-tun engine waits on one epoll for its TUN and its
//! flows' sockets (`stack_go_io_linux.go:177-192`, `:227-229`).

use std::sync::Arc;

use super::*;

/// The `Device` methods a device on its own poller takes from it, on Linux and Android alike.
macro_rules! queued_device {
    () => {
        fn prepare(self) -> io::Result<Self> {
            self.queued()
        }

        const TCP_WRITE_RETRY: bool = true;

        fn poll_try_send_tcp(
            &self,
            cx: &mut Context<'_>,
            packet: &[u8],
        ) -> Poll<io::Result<usize>> {
            let DeviceIo::Queued { device, ready, .. } = &self.inner else {
                return self.poll_send(cx, packet);
            };
            let budget = ready!(tokio::task::coop::poll_proceed(cx));
            let result = ready.write_now(|| {
                #[cfg(target_os = "linux")]
                if self.offload.vnet {
                    let header = crate::vnet::header_for(packet, 0);
                    let parts = [IoSlice::new(&header), IoSlice::new(packet)];
                    return device
                        .send_vectored(&parts)
                        .map(|sent| sent.saturating_sub(crate::vnet::HEADER_LEN));
                }
                device.send(packet)
            });
            budget.made_progress();
            Poll::Ready(result)
        }

        fn socket_owner(&self) -> Option<std::sync::Arc<dyn honk_netstack::SocketOwner>> {
            self.queue_owner()
        }

        fn socket_watcher(
            &self,
        ) -> Option<std::sync::Arc<dyn crate::compat::SocketWatcher + Send + Sync>> {
            self.queue_watcher()
        }

        fn poll_io(&self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            self.poll_queue(cx, false)
        }

        fn poll_park(&self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            self.poll_queue(cx, true)
        }

        fn set_busy(&self, busy: bool) -> io::Result<bool> {
            self.set_queue_busy(busy)
        }
    };
}
pub(super) use queued_device;

/// Turns off the UDP segmentation tun-rs enables where it can: the stack takes a TCP
/// aggregate as one segment, but a UDP one would have to be split into datagrams first.
pub(crate) fn restrict_to_tcp(fd: std::os::fd::RawFd) -> io::Result<()> {
    let flags = libc::TUN_F_CSUM | libc::TUN_F_TSO4 | libc::TUN_F_TSO6;
    #[allow(unsafe_code, reason = "TUNSETOFFLOAD has no safe wrapper")]
    // SAFETY: `fd` is an open TUN descriptor and the argument is a plain flag word.
    let result = unsafe { libc::ioctl(fd, libc::TUNSETOFFLOAD, libc::c_ulong::from(flags)) };
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// A queue of the device, whose flows' packets the kernel then keeps on it.
struct QueueClient {
    queue: std::fs::File,
    vnet: bool,
}

impl crate::bridge::Client for QueueClient {
    fn offloads(&self) -> bool {
        self.vnet
    }

    fn send(&self, offload: crate::bridge::Offload, packet: &[u8]) {
        use std::io::Write;

        let mut queue = &self.queue;
        let _ = if self.vnet {
            queue.write_vectored(&[IoSlice::new(&offload.0), IoSlice::new(packet)])
        } else {
            queue.write(packet)
        };
    }
}

impl DeviceIo {
    fn queued(self) -> io::Result<Self> {
        let Self::Tokio(device) = self else {
            return Ok(self);
        };
        let device = Arc::new(device.into_sync()?);
        let reactor = Arc::new(crate::reactor::Reactor::new()?);
        let ready = Arc::new(honk_netstack::SocketReady::default());
        let registration = reactor.register(Arc::clone(&device), Arc::clone(&ready))?;
        Ok(Self::Queued {
            device,
            reactor,
            ready,
            _registration: registration,
        })
    }

    fn reactor(&self) -> Option<&Arc<crate::reactor::Reactor>> {
        match self {
            Self::Queued { reactor, .. } => Some(reactor),
            Self::Tokio(_) => None,
        }
    }
}

impl TunDevice {
    pub(super) fn queue_client(&self, vnet: bool) -> Option<Arc<dyn crate::bridge::Client>> {
        let queue = self.duplicate().ok()?.into();
        Some(Arc::new(QueueClient { queue, vnet }))
    }

    pub(super) fn queued(self) -> io::Result<Self> {
        Ok(Self {
            inner: self.inner.queued()?,
            ..self
        })
    }

    pub(super) fn queue_owner(&self) -> Option<Arc<dyn honk_netstack::SocketOwner>> {
        let reactor = self.inner.reactor()?;
        Some(Arc::clone(reactor) as _)
    }

    pub(super) fn queue_watcher(
        &self,
    ) -> Option<Arc<dyn crate::compat::SocketWatcher + Send + Sync>> {
        let reactor = self.inner.reactor()?;
        Some(Arc::clone(reactor) as _)
    }

    pub(super) fn poll_queue(&self, cx: &mut Context<'_>, parking: bool) -> Poll<io::Result<()>> {
        match self.inner.reactor() {
            Some(reactor) => reactor.poll(cx, parking),
            None => Poll::Pending,
        }
    }

    pub(super) fn set_queue_busy(&self, busy: bool) -> io::Result<bool> {
        match self.inner.reactor() {
            Some(reactor) => reactor.set_busy(busy),
            None => Ok(false),
        }
    }
}
