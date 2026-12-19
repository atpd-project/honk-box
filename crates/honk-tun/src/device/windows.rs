use super::*;

/// tun-rs answers from wintun's rings without drawing on Tokio's cooperative budget, which only
/// its wait on an empty read ring does (`vendor/tun-rs/src/async_device/windows/mod.rs`,
/// `poll_recv`, `poll_send`). The driver ends a busy pass on that budget, so each call draws one
/// unit, as Tokio's own I/O does.
impl Device for TunDevice {
    const BATCH: usize = 64;

    fn poll_recv(&self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<usize>> {
        let budget = ready!(tokio::task::coop::poll_proceed(cx));
        let read = ready!(self.inner.poll_recv(cx, buf));
        budget.made_progress();
        Poll::Ready(read)
    }

    fn poll_send(&self, cx: &mut Context<'_>, packet: &[u8]) -> Poll<io::Result<usize>> {
        let budget = ready!(tokio::task::coop::poll_proceed(cx));
        let sent = ready!(self.inner.poll_send(cx, packet));
        budget.made_progress();
        Poll::Ready(sent)
    }

    fn try_send_parts(&self, parts: &[IoSlice<'_>], segment: u16) -> io::Result<usize> {
        if segment != 0 {
            return Err(io::ErrorKind::Unsupported.into());
        }
        // Absorb transient ring-full bursts inline before flipping `PoolEgress::direct`
        // to `false` (which triggers a second full TCP checksum + extra copy on Windows).
        for attempt in 0..16 {
            match self.inner.try_send_vectored(parts) {
                Err(err) if err.kind() == io::ErrorKind::WouldBlock && attempt < 15 => {
                    std::hint::spin_loop();
                }
                res => return res,
            }
        }
        unreachable!("loop returns on final attempt")
    }

    fn poll_recv_batch(
        &self,
        cx: &mut Context<'_>,
        buf: &mut [u8],
        stride: usize,
        lens: &mut [usize],
    ) -> Poll<io::Result<usize>> {
        if lens.is_empty() || stride == 0 {
            return Poll::Ready(Ok(0));
        }
        let mut slots = buf.chunks_exact_mut(stride);
        let Some(first_slot) = slots.next() else {
            return Poll::Ready(Ok(0));
        };
        let Some((first_len, rest_lens)) = lens.split_first_mut() else {
            return Poll::Ready(Ok(0));
        };
        let budget = ready!(tokio::task::coop::poll_proceed(cx));
        let first = match ready!(self.inner.poll_recv(cx, first_slot)) {
            Ok(n) => n,
            Err(err) => return Poll::Ready(Err(err)),
        };
        *first_len = first;
        let mut count = 1usize;
        for (slot, out_len) in slots.zip(rest_lens.iter_mut()) {
            match self.inner.try_recv(slot) {
                Ok(n) => {
                    *out_len = n;
                    count += 1;
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        budget.made_progress();
        Poll::Ready(Ok(count))
    }

    fn poll_send_batch(
        &self,
        cx: &mut Context<'_>,
        packets: &[&[u8]],
        failed: &mut usize,
    ) -> Poll<usize> {
        if packets.is_empty() {
            return Poll::Ready(0);
        }
        // Bypass tun-rs `poll_send` (which allocates `to_vec()` and hops to
        // `blocking::unblock` on the first `WouldBlock` without a drop budget).
        // Match sing-tun `stack_go_io_windows.go:348-367`: retry inline with a
        // bounded 3ms budget, then drop so TCP congestion control recovers cleanly.
        const BACKOFF_MIN: std::time::Duration = std::time::Duration::from_micros(250);
        const BACKOFF_MAX: std::time::Duration = std::time::Duration::from_millis(1);
        const BACKOFF_BUDGET: std::time::Duration = std::time::Duration::from_millis(3);

        let budget = ready!(tokio::task::coop::poll_proceed(cx));
        let mut consumed = 0usize;
        for &packet in packets {
            match self.inner.try_send(packet) {
                Ok(_) => consumed += 1,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    let mut waited = std::time::Duration::ZERO;
                    let mut backoff = BACKOFF_MIN;
                    let mut sent = false;
                    for _ in 0..8 {
                        std::hint::spin_loop();
                        match self.inner.try_send(packet) {
                            Ok(_) => {
                                sent = true;
                                break;
                            }
                            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                            Err(_) => {
                                *failed += 1;
                                sent = true;
                                break;
                            }
                        }
                    }
                    while !sent && waited < BACKOFF_BUDGET {
                        std::thread::sleep(backoff);
                        waited += backoff;
                        backoff = (backoff * 2).min(BACKOFF_MAX);
                        match self.inner.try_send(packet) {
                            Ok(_) => {
                                sent = true;
                                break;
                            }
                            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                            Err(_) => {
                                *failed += 1;
                                sent = true;
                                break;
                            }
                        }
                    }
                    if !sent {
                        // Drop the rest of this stalled batch immediately so `Driver::poll_run`
                        // returns to draining RX ACKs instead of sleeping 3ms per remaining packet.
                        *failed += packets.len() - consumed;
                        consumed = packets.len();
                        break;
                    }
                    consumed += 1;
                }
                Err(_) => {
                    *failed += 1;
                    consumed += 1;
                }
            }
        }
        budget.made_progress();
        Poll::Ready(consumed)
    }
}

/// The interface resolves through the DNS hijack address only with `auto-route`, as in sing-tun.
pub(super) fn set_windows_dns(
    device: &tun_rs::AsyncDevice,
    options: &TunOptions,
) -> io::Result<()> {
    for (addresses, is_v4) in [
        (&options.inet4_address, true),
        (&options.inet6_address, false),
    ] {
        let Some(first) = addresses.first() else {
            continue;
        };
        match first.next_host().filter(|_| options.auto_route) {
            Some(server) => device.set_dns_servers(&[server])?,
            None => device.clear_dns_servers(is_v4)?,
        }
    }
    Ok(())
}

pub(super) fn wintun_path(options: &TunOptions) -> io::Result<String> {
    let path = match &options.wintun_path {
        Some(path) => path.clone(),
        None => crate::wintun::install()?,
    };
    Ok(path.to_string_lossy().into_owned())
}

/// Adds the IPv4 prefixes after the first through IP Helper, as tun-rs does for IPv6
/// (`vendor/tun-rs/src/platform/windows/ffi.rs`, `add_address`); tun-rs reaches it for IPv4
/// only through its `address-management` feature.
pub(super) fn add_ipv4_addresses(
    index: u32,
    prefixes: &[crate::options::Prefix],
) -> io::Result<()> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        CreateUnicastIpAddressEntry, InitializeUnicastIpAddressEntry, MIB_UNICASTIPADDRESS_ROW,
    };
    use windows_sys::Win32::Networking::WinSock::{
        AF_INET, IN_ADDR, IN_ADDR_0, IpDadStatePreferred, SOCKADDR_IN,
    };

    for prefix in prefixes.iter().skip(1) {
        let std::net::IpAddr::V4(addr) = prefix.addr() else {
            continue;
        };
        let mut row = MIB_UNICASTIPADDRESS_ROW::default();
        #[allow(unsafe_code, reason = "IP Helper fills the row's defaults")]
        // SAFETY: `row` is a valid, writable MIB_UNICASTIPADDRESS_ROW.
        unsafe {
            InitializeUnicastIpAddressEntry(&mut row);
        }
        row.InterfaceIndex = index;
        row.Address.Ipv4 = SOCKADDR_IN {
            sin_family: AF_INET,
            sin_port: 0,
            sin_addr: IN_ADDR {
                S_un: IN_ADDR_0 {
                    S_addr: u32::from_ne_bytes(addr.octets()),
                },
            },
            sin_zero: [0; 8],
        };
        row.OnLinkPrefixLength = prefix.len();
        row.DadState = IpDadStatePreferred;
        #[allow(unsafe_code, reason = "IP Helper adds the address")]
        // SAFETY: `row` was initialized above and outlives the call, which only reads it.
        let status = unsafe { CreateUnicastIpAddressEntry(&row) };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
    }
    Ok(())
}
