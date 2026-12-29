use honk_netstack::PAYLOAD_SLICES;

use super::*;

impl DeviceIo {
    fn try_clone(&self) -> io::Result<Self> {
        match self {
            Self::Tokio(device) => device.try_clone().map(Self::Tokio),
            Self::Queued { .. } => {
                Err(io::Error::other("TUN queues are cloned before preparation"))
            }
        }
    }

    pub(super) fn tcp_gso(&self) -> bool {
        match self {
            Self::Tokio(device) => device.tcp_gso(),
            Self::Queued { device, .. } => device.tcp_gso(),
        }
    }

    fn poll_writable(&self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self {
            Self::Tokio(device) => device.poll_writable(cx),
            Self::Queued { ready, .. } => ready.poll_write_ready(cx),
        }
    }

    fn try_send_vectored(&self, parts: &[IoSlice<'_>]) -> io::Result<usize> {
        match self {
            Self::Tokio(device) => device.try_send_vectored(parts),
            Self::Queued { device, ready, .. } => ready.try_write(|| device.send_vectored(parts)),
        }
    }
}

pub(super) struct Offload {
    pub(super) vnet: bool,
    pub(super) segment_limit: usize,
    pub(super) queues: usize,
    udp_merge: std::sync::atomic::AtomicBool,
}

impl Default for Offload {
    fn default() -> Self {
        Offload {
            vnet: false,
            segment_limit: 0,
            queues: 1,
            udp_merge: std::sync::atomic::AtomicBool::new(true),
        }
    }
}

impl TunDevice {
    fn open_queue(&self) -> io::Result<Self> {
        let inner = self.inner.try_clone()?;
        if self.offload.vnet {
            use std::os::fd::AsRawFd;

            // Opening a queue re-applies tun-rs's offload set, UDP segmentation included.
            restrict_to_tcp(inner.as_raw_fd())?;
        }
        Ok(TunDevice {
            inner,
            name: self.name.clone(),
            index: self.index,
            offload: Offload {
                vnet: self.offload.vnet,
                segment_limit: self.offload.segment_limit,
                ..Offload::default()
            },
        })
    }

    fn poll_send_vnet(
        &self,
        cx: &mut Context<'_>,
        packet: &[u8],
        segment: u16,
    ) -> Poll<io::Result<usize>> {
        let header = crate::vnet::header_for(packet, segment);
        let parts = [
            std::io::IoSlice::new(&header),
            std::io::IoSlice::new(packet),
        ];
        loop {
            ready!(self.inner.poll_writable(cx))?;
            match self.inner.try_send_vectored(&parts) {
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => continue,
                result => {
                    return Poll::Ready(
                        result.map(|sent| sent.saturating_sub(crate::vnet::HEADER_LEN)),
                    );
                }
            }
        }
    }
}

impl Device for TunDevice {
    const BATCH: usize = MAX_BATCH;
    const RX_FULL_FRAME: bool = true;

    queued_device!();

    fn poll_recv(&self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<usize>> {
        if self.offload.vnet {
            let read = ready!(self.inner.poll_recv(cx, buf))?;
            return Poll::Ready(Ok(crate::vnet::packet_len(buf, read)));
        }
        self.inner.poll_recv(cx, buf)
    }

    fn poll_recv_batch(
        &self,
        cx: &mut Context<'_>,
        buf: &mut [u8],
        stride: usize,
        lens: &mut [usize],
    ) -> Poll<io::Result<usize>> {
        let DeviceIo::Queued { device, ready, .. } = &self.inner else {
            return recv_one(self, cx, buf, stride, lens);
        };
        recv_batch(ready, cx, buf, stride, lens, self.offload.vnet, |slot| {
            device.recv(slot)
        })
    }

    fn poll_send(&self, cx: &mut Context<'_>, packet: &[u8]) -> Poll<io::Result<usize>> {
        if self.offload.vnet {
            return self.poll_send_vnet(cx, packet, 0);
        }
        self.inner.poll_send(cx, packet)
    }

    fn segment_limit(&self) -> usize {
        self.offload.segment_limit
    }

    fn send_batch(&self) -> usize {
        if self.offload.vnet {
            crate::vnet::UDP_RUN_LIMIT
        } else {
            Self::BATCH
        }
    }

    fn poll_send_batch(
        &self,
        cx: &mut Context<'_>,
        packets: &[&[u8]],
        failed: &mut usize,
    ) -> Poll<usize> {
        if !self.offload.vnet || packets.is_empty() {
            return send_one(self, cx, packets, failed);
        }
        loop {
            if ready!(self.inner.poll_writable(cx)).is_err() {
                *failed += 1;
                return Poll::Ready(1);
            }
            let sent =
                crate::vnet::send_packets(packets, &self.offload.udp_merge, failed, |parts| {
                    self.inner.try_send_vectored(parts)
                });
            if sent > 0 {
                return Poll::Ready(sent);
            }
        }
    }

    fn into_queues(self) -> Vec<Self> {
        let mut extra = Vec::with_capacity(self.offload.queues.saturating_sub(1));
        for _ in 1..self.offload.queues {
            match self.open_queue() {
                Ok(queue) => extra.push(queue),
                Err(err) => {
                    tracing::warn!("tun runs on {} queues: {err}", extra.len() + 1);
                    break;
                }
            }
        }
        let mut all = vec![self];
        all.append(&mut extra);
        all
    }

    fn poll_send_segmented(
        &self,
        cx: &mut Context<'_>,
        packet: &[u8],
        segment: u16,
    ) -> Poll<io::Result<usize>> {
        self.poll_send_vnet(cx, packet, segment)
    }

    fn try_send_parts(&self, parts: &[IoSlice<'_>], segment: u16) -> io::Result<usize> {
        const MAX_PARTS: usize = PAYLOAD_SLICES + 2;
        let Some(head) = parts
            .first()
            .filter(|_| self.offload.vnet && parts.len() < MAX_PARTS)
        else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        let header = crate::vnet::header_for(head, segment);
        let mut all = [IoSlice::new(&header); MAX_PARTS];
        for (slot, part) in all.iter_mut().skip(1).zip(parts) {
            *slot = *part;
        }
        let all = all.get(..=parts.len()).unwrap_or_default();
        let sent = self.inner.try_send_vectored(all)?;
        Ok(sent.saturating_sub(crate::vnet::HEADER_LEN))
    }

    fn rx_offset(&self) -> usize {
        if self.offload.vnet {
            crate::vnet::HEADER_LEN
        } else {
            0
        }
    }

    fn checksum_offload(&self) -> bool {
        self.offload.vnet
    }

    fn bridge_client(&self) -> Option<std::sync::Arc<dyn crate::bridge::Client>> {
        self.queue_client(self.offload.vnet)
    }
}

/// One readiness check, then `recv` until the batch fills, the round's byte budget runs
/// out, or the device would block. An error after some packets returns those packets; the
/// error resurfaces on the next call because readiness is cleared only on `WouldBlock`.
fn recv_batch(
    ready: &honk_netstack::SocketReady,
    cx: &mut Context<'_>,
    buf: &mut [u8],
    stride: usize,
    lens: &mut [usize],
    vnet: bool,
    mut recv: impl FnMut(&mut [u8]) -> io::Result<usize>,
) -> Poll<io::Result<usize>> {
    if lens.is_empty() || stride == 0 || buf.len() < stride {
        return Poll::Ready(Ok(0));
    }
    loop {
        ready!(ready.poll_read_ready(cx))?;
        let mut received = 0usize;
        let mut total_bytes = 0usize;
        while received < lens.len() && total_bytes < ROUND_READ_BYTES {
            let start = received * stride;
            let Some(slot) = buf.get_mut(start..start + stride) else {
                break;
            };
            match ready.try_read(|| recv(slot)) {
                Ok(read) => {
                    let len = if vnet {
                        crate::vnet::packet_len(slot, read)
                    } else {
                        read
                    };
                    if let Some(out) = lens.get_mut(received) {
                        *out = len;
                    }
                    received += 1;
                    total_bytes += len;
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => {
                    if received > 0 {
                        return Poll::Ready(Ok(received));
                    }
                    return Poll::Ready(Err(err));
                }
            }
        }
        if received > 0 {
            return Poll::Ready(Ok(received));
        }
    }
}

/// Adds the IPv4 prefixes after the first to interface `index`: tun-rs sets further ones on
/// Linux only through its `address-management` feature. An address already there is skipped, as
/// sing-tun does (`tun_linux.go:185`). Any other failure leaves the caller to drop the device,
/// and the interface goes with the addresses already added.
pub(crate) async fn add_ipv4_addresses(
    index: u32,
    prefixes: &[crate::options::Prefix],
) -> io::Result<()> {
    let (connection, handle, _) = rtnetlink::new_connection()?;
    let add = async {
        for prefix in prefixes.iter().skip(1) {
            if prefix.addr().is_ipv4() {
                let added = handle
                    .address()
                    .add(index, prefix.addr(), prefix.len())
                    .execute()
                    .await;
                match added {
                    Err(rtnetlink::Error::NetlinkError(message))
                        if message.raw_code().abs() == libc::EEXIST => {}
                    other => other.map_err(io::Error::other)?,
                }
            }
        }
        Ok(())
    };
    tokio::select! {
        added = add => added,
        () = connection => Err(io::Error::other("the netlink connection ended")),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    /// A scripted device: each `recv` pops the next outcome, a packet or an error kind.
    struct Fake {
        ready: honk_netstack::SocketReady,
        outcomes: VecDeque<Result<&'static [u8], io::ErrorKind>>,
    }

    impl Fake {
        fn new(outcomes: Vec<Result<&'static [u8], io::ErrorKind>>) -> Self {
            let ready = honk_netstack::SocketReady::default();
            ready.set(true, false);
            Fake {
                ready,
                outcomes: outcomes.into(),
            }
        }

        fn poll_batch(
            &mut self,
            cx: &mut Context<'_>,
            buf: &mut [u8],
            stride: usize,
            lens: &mut [usize],
        ) -> Poll<io::Result<usize>> {
            let outcomes = &mut self.outcomes;
            recv_batch(
                &self.ready,
                cx,
                buf,
                stride,
                lens,
                false,
                |slot| match outcomes.pop_front() {
                    Some(Ok(packet)) => {
                        slot.get_mut(..packet.len())
                            .ok_or(io::ErrorKind::InvalidInput)?
                            .copy_from_slice(packet);
                        Ok(packet.len())
                    }
                    Some(Err(kind)) => Err(kind.into()),
                    None => Err(io::ErrorKind::WouldBlock.into()),
                },
            )
        }
    }

    fn cx() -> Context<'static> {
        Context::from_waker(std::task::Waker::noop())
    }

    #[tokio::test]
    async fn a_partial_batch_returns_what_arrived() {
        let mut fake = Fake::new(vec![Ok(b"one"), Ok(b"two!")]);
        let mut buf = [0u8; 64];
        let mut lens = [0usize; 4];
        let received = fake
            .poll_batch(&mut cx(), &mut buf, 16, &mut lens)
            .map(|result| result.unwrap());
        assert_eq!(received, Poll::Ready(2));
        assert_eq!(lens, [3, 4, 0, 0]);
        assert_eq!(&buf[..3], b"one");
        assert_eq!(&buf[16..20], b"two!");
    }

    #[tokio::test]
    async fn would_block_mid_batch_ends_it_and_clears_readiness() {
        let mut fake = Fake::new(vec![Ok(b"one")]);
        let mut buf = [0u8; 64];
        let mut lens = [0usize; 4];
        let received = fake
            .poll_batch(&mut cx(), &mut buf, 16, &mut lens)
            .map(|result| result.unwrap());
        assert_eq!(received, Poll::Ready(1));
        assert_eq!(lens, [3, 0, 0, 0]);
        // The WouldBlock cleared readiness, so the next call parks instead of spinning.
        assert!(
            fake.poll_batch(&mut cx(), &mut buf, 16, &mut lens)
                .is_pending()
        );
    }

    #[tokio::test]
    async fn an_error_after_a_partial_batch_returns_packets_then_resurfaces() {
        let mut fake = Fake::new(vec![
            Ok(b"one"),
            Err(io::ErrorKind::ConnectionReset),
            Err(io::ErrorKind::ConnectionReset),
        ]);
        let mut buf = [0u8; 64];
        let mut lens = [0usize; 4];
        let received = fake
            .poll_batch(&mut cx(), &mut buf, 16, &mut lens)
            .map(|result| result.unwrap());
        assert_eq!(received, Poll::Ready(1));
        assert_eq!(lens, [3, 0, 0, 0]);
        assert_eq!(&buf[..3], b"one");
        // Readiness was not cleared by the error, so the next call retries and reports it.
        let failed = fake.poll_batch(&mut cx(), &mut buf, 16, &mut lens);
        assert_eq!(
            failed.map(|result| result.unwrap_err().kind()),
            Poll::Ready(io::ErrorKind::ConnectionReset)
        );
    }

    #[tokio::test]
    async fn a_buffer_shorter_than_one_slot_reads_nothing_instead_of_spinning() {
        let mut fake = Fake::new(vec![Ok(b"one")]);
        let mut buf = [0u8; 8];
        let mut lens = [0usize; 4];
        let received = fake
            .poll_batch(&mut cx(), &mut buf, 16, &mut lens)
            .map(|result| result.unwrap());
        assert_eq!(received, Poll::Ready(0));
        assert_eq!(fake.outcomes.len(), 1, "no read was attempted");
    }

    #[tokio::test]
    async fn an_error_with_no_packets_and_interrupted_retries() {
        let mut fake = Fake::new(vec![Err(io::ErrorKind::Interrupted), Ok(b"one")]);
        let mut buf = [0u8; 64];
        let mut lens = [0usize; 4];
        let received = fake
            .poll_batch(&mut cx(), &mut buf, 16, &mut lens)
            .map(|result| result.unwrap());
        assert_eq!(received, Poll::Ready(1));

        let mut fake = Fake::new(vec![Err(io::ErrorKind::ConnectionReset)]);
        let failed = fake.poll_batch(&mut cx(), &mut buf, 16, &mut lens);
        assert_eq!(
            failed.map(|result| result.unwrap_err().kind()),
            Poll::Ready(io::ErrorKind::ConnectionReset)
        );
    }
}
