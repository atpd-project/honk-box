use std::io::{self, IoSlice};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::seq::Seq;
use crate::stream::SharedState;
use crate::wire::{
    FLAG_ACK, FLAG_PSH, IPV6_HEADER, L4Checksum, TCP_HEADER, TcpHeader, TcpOptions,
    copy_and_sum_slices, emit_tcp_head_with_checksum, finish, sum_bytes,
};

const MAX_HEAD: usize = IPV6_HEADER + TCP_HEADER + 40;
const DIRECT_BURST_MAX: usize = 48;
const DIRECT_BURST_BYTES: usize = 128 * 1024;
const DIRECT_PAYLOAD_SLICES: usize = 8;

/// Cache-line-isolated transmit lock to prevent cross-CCX false sharing between
/// caller `tx_active` CAS and driver `publish()` stores.
#[repr(align(64))]
struct CachePaddedBool(AtomicBool);

/// Single-burst direct TCP sender yielded by [`DirectTxSink::try_send_tcp_batch`].
pub trait DirectTxBatch {
    fn try_send_tcp_with(
        &mut self,
        total: usize,
        fill: &mut dyn FnMut(&mut [u8]),
    ) -> io::Result<usize>;
}

/// Non-blocking platform sink used by callers to transmit steady-state TCP data
/// segments directly to the device ring without taking any `Tcb` lock.
///
/// Implementations must never block the calling thread (`WouldBlock` must return
/// immediately so the async driver takes over backpressure).
pub trait DirectTxSink: Send + Sync + 'static {
    fn try_send_tcp_with(&self, total: usize, fill: &mut dyn FnMut(&mut [u8]))
    -> io::Result<usize>;

    /// Executes a burst of direct TCP writes under a single platform session borrow
    /// when supported (e.g. acquiring Wintun's session guard once per burst instead of
    /// once per packet).
    fn try_send_tcp_batch(&self, f: &mut dyn FnMut(&mut dyn DirectTxBatch)) {
        struct Single<'a, S: ?Sized>(&'a S);
        impl<S: DirectTxSink + ?Sized> DirectTxBatch for Single<'_, S> {
            fn try_send_tcp_with(
                &mut self,
                total: usize,
                fill: &mut dyn FnMut(&mut [u8]),
            ) -> io::Result<usize> {
                self.0.try_send_tcp_with(total, fill)
            }
        }
        let mut batch = Single(self);
        f(&mut batch);
    }
}

/// Atomic snapshot of steady-state TCP TX parameters published by the driver.
///
/// Lock-freedom invariant: the driver owns `Tcb` exclusively and never blocks on
/// `tx_active`. Both caller and driver acquire `tx_active` only with `try_acquire`.
pub(crate) struct DirectTx {
    sink: Arc<dyn DirectTxSink>,
    local: SocketAddr,
    remote: SocketAddr,
    tx_active: CachePaddedBool,
    ready: AtomicBool,
    blocked: AtomicBool,
    snd_wnd_end: AtomicU32,
    rcv_nxt: AtomicU32,
    rcv_wnd: AtomicU32,
    mss: AtomicU32,
    ts_ok: AtomicBool,
    ts_recent: AtomicU32,
    ts_val: AtomicU32,
}

pub(crate) struct DirectTxGuard<'a> {
    direct: &'a DirectTx,
}

impl Drop for DirectTxGuard<'_> {
    fn drop(&mut self) {
        self.direct.tx_active.0.store(false, Ordering::Release);
    }
}

#[derive(Clone, Copy)]
pub(crate) struct DirectTxParams {
    pub ready: bool,
    pub snd_wnd_end: u32,
    pub rcv_nxt: u32,
    pub rcv_wnd: u16,
    pub mss: u32,
    pub ts_ok: bool,
    pub ts_recent: u32,
    pub ts_val: u32,
}

impl DirectTx {
    pub(crate) fn new(sink: Arc<dyn DirectTxSink>, local: SocketAddr, remote: SocketAddr) -> Self {
        DirectTx {
            sink,
            local,
            remote,
            tx_active: CachePaddedBool(AtomicBool::new(false)),
            ready: AtomicBool::new(false),
            blocked: AtomicBool::new(false),
            snd_wnd_end: AtomicU32::new(0),
            rcv_nxt: AtomicU32::new(0),
            rcv_wnd: AtomicU32::new(0),
            mss: AtomicU32::new(0),
            ts_ok: AtomicBool::new(false),
            ts_recent: AtomicU32::new(0),
            ts_val: AtomicU32::new(0),
        }
    }

    #[inline]
    pub(crate) fn can_direct_send(&self) -> bool {
        self.ready.load(Ordering::Acquire) && !self.blocked.load(Ordering::Acquire)
    }

    /// Attempts to gain exclusive transmit rights for this connection without blocking.
    pub(crate) fn try_acquire(&self) -> Option<DirectTxGuard<'_>> {
        self.tx_active
            .0
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| DirectTxGuard { direct: self })
    }

    /// Publishes fresh steady-state TX parameters from the driver thread.
    pub(crate) fn publish(&self, params: DirectTxParams) {
        self.snd_wnd_end
            .store(params.snd_wnd_end, Ordering::Relaxed);
        self.rcv_nxt.store(params.rcv_nxt, Ordering::Relaxed);
        self.rcv_wnd
            .store(u32::from(params.rcv_wnd), Ordering::Relaxed);
        self.mss.store(params.mss, Ordering::Relaxed);
        self.ts_ok.store(params.ts_ok, Ordering::Relaxed);
        self.ts_recent.store(params.ts_recent, Ordering::Relaxed);
        self.ts_val.store(params.ts_val, Ordering::Relaxed);
        self.ready.store(params.ready, Ordering::Release);
    }

    /// Clears the ring-backpressure latch when the driver finishes draining.
    pub(crate) fn clear_blocked(&self) {
        self.blocked.store(false, Ordering::Release);
    }

    /// Prevents any future caller-side direct transmits (called when removing a connection).
    pub(crate) fn disable(&self) {
        self.ready.store(false, Ordering::Release);
    }
}

/// Writes `head` (containing the pseudo-header checksum at TCP offset 16..18)
/// and copies `payload` slices into `dst` while computing the full TCP checksum in one pass.
fn write_tcp_with_checksum(dst: &mut [u8], head: &[u8], payload: &[IoSlice<'_>]) {
    let head_len = head.len();
    let Some((dst_head, dst_body)) = dst.split_at_mut_checked(head_len) else {
        return;
    };
    dst_head.copy_from_slice(head);
    let ip_len = match dst_head.first().map(|b| b >> 4) {
        Some(6) => 40,
        Some(4) => usize::from(dst_head.first().copied().unwrap_or(0) & 0x0f) * 4,
        _ => return,
    };
    let Some(tcp_head) = dst_head.get_mut(ip_len..) else {
        return;
    };
    let Some(&[hi, lo]) = tcp_head.get(16..18) else {
        return;
    };
    let pseudo = u64::from(u16::from_be_bytes([hi, lo]));
    if let Some(csum_slot) = tcp_head.get_mut(16..18) {
        csum_slot.copy_from_slice(&[0, 0]);
    }
    let with_head = sum_bytes(pseudo, tcp_head);
    let sum = finish(copy_and_sum_slices(with_head, dst_body, payload));
    if let Some(csum_slot) = tcp_head.get_mut(16..18) {
        csum_slot.copy_from_slice(&sum.to_be_bytes());
    }
}

/// Attempts a bounded, strictly non-blocking burst of TCP data segments directly on
/// the caller's thread while the caller already holds `DirectTxGuard` and `shared.lock()`.
///
/// Returns `true` when at least one segment was sent and no unsent bytes remain in `state.send`.
pub(crate) fn try_direct_send_locked(state: &mut SharedState, direct: &DirectTx) -> bool {
    if !direct.can_direct_send() {
        return false;
    }

    let mss = direct.mss.load(Ordering::Relaxed) as usize;
    if mss == 0 {
        return false;
    }
    if state.error.is_some() || !state.established || state.write_closed {
        return false;
    }
    let snd_wnd_end = Seq(direct.snd_wnd_end.load(Ordering::Relaxed));
    let rcv_nxt = direct.rcv_nxt.load(Ordering::Relaxed);
    let rcv_wnd = direct.rcv_wnd.load(Ordering::Relaxed).min(u16::MAX as u32) as u16;
    let ts_ok = direct.ts_ok.load(Ordering::Relaxed);
    let ts_recent = direct.ts_recent.load(Ordering::Relaxed);
    let ts_val = direct.ts_val.load(Ordering::Relaxed);

    let mut sent_any = false;
    let mut sent_bytes = 0usize;
    let mut aborted = false;

    direct.sink.try_send_tcp_batch(&mut |batch| {
        for _ in 0..DIRECT_BURST_MAX {
            if sent_bytes >= DIRECT_BURST_BYTES || !direct.can_direct_send() {
                break;
            }
            let base = Seq(state.send_base);
            let offset = state.transmitted;
            let avail = state.send.len().saturating_sub(offset);
            if avail == 0 {
                break;
            }
            let seq = base + offset as u32;
            if !snd_wnd_end.gt(seq) {
                aborted = true;
                break;
            }
            let wnd_room = snd_wnd_end.since(seq) as usize;
            let len = avail.min(mss).min(wnd_room);
            if len == 0 {
                aborted = true;
                break;
            }

            let mut slices = [IoSlice::new(&[]); DIRECT_PAYLOAD_SLICES];
            let Some(count) = state.send.slices_at(offset, len, &mut slices) else {
                aborted = true;
                break;
            };
            let Some(payload_slices) = slices.get(..count) else {
                aborted = true;
                break;
            };

            let mut flags = FLAG_ACK;
            if len == avail {
                flags |= FLAG_PSH;
            }
            let mut options = TcpOptions::default();
            if ts_ok {
                options.timestamp = Some((ts_val, ts_recent));
            }
            let header = TcpHeader {
                src: direct.local,
                dst: direct.remote,
                seq: seq.0,
                ack: rcv_nxt,
                flags,
                window: rcv_wnd,
            };

            let mut head = [0u8; MAX_HEAD];
            let Some(head_len) = emit_tcp_head_with_checksum(
                &mut head,
                &header,
                &options,
                L4Checksum::Pseudo,
                len,
                payload_slices,
            ) else {
                aborted = true;
                break;
            };
            let Some(head_bytes) = head.get(..head_len) else {
                aborted = true;
                break;
            };
            let total = head_len + len;
            match batch.try_send_tcp_with(total, &mut |dst| {
                write_tcp_with_checksum(dst, head_bytes, payload_slices);
            }) {
                Ok(_) => {
                    state.transmitted = offset + len;
                    state.direct_pending = true;
                    sent_any = true;
                    sent_bytes += len;
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    direct.blocked.store(true, Ordering::Release);
                    aborted = true;
                    break;
                }
                Err(_) => {
                    aborted = true;
                    break;
                }
            }
        }
    });

    !aborted && sent_any && state.send.len() <= state.transmitted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::ChunkPool;
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::atomic::AtomicUsize;

    struct BatchCountingSink {
        batch_calls: AtomicUsize,
        packets: AtomicUsize,
    }

    impl BatchCountingSink {
        fn new() -> Self {
            Self {
                batch_calls: AtomicUsize::new(0),
                packets: AtomicUsize::new(0),
            }
        }
    }

    impl DirectTxSink for BatchCountingSink {
        fn try_send_tcp_with(
            &self,
            total: usize,
            fill: &mut dyn FnMut(&mut [u8]),
        ) -> io::Result<usize> {
            let mut buf = vec![0u8; total];
            fill(&mut buf);
            self.packets.fetch_add(1, Ordering::Relaxed);
            Ok(total)
        }

        fn try_send_tcp_batch(&self, f: &mut dyn FnMut(&mut dyn DirectTxBatch)) {
            struct TestBatch<'a>(&'a BatchCountingSink);
            impl DirectTxBatch for TestBatch<'_> {
                fn try_send_tcp_with(
                    &mut self,
                    total: usize,
                    fill: &mut dyn FnMut(&mut [u8]),
                ) -> io::Result<usize> {
                    self.0.try_send_tcp_with(total, fill)
                }
            }
            self.batch_calls.fetch_add(1, Ordering::Relaxed);
            let mut batch = TestBatch(self);
            f(&mut batch);
        }
    }

    fn make_direct(sink: Arc<dyn DirectTxSink>, mss: u32) -> DirectTx {
        let local = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 443);
        let remote = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 10001);
        let direct = DirectTx::new(sink, local, remote);
        direct.publish(DirectTxParams {
            ready: true,
            snd_wnd_end: 512 * 1024,
            rcv_nxt: 1,
            rcv_wnd: 65535,
            mss,
            ts_ok: false,
            ts_recent: 0,
            ts_val: 0,
        });
        direct
    }

    #[test]
    fn batch_session_sends_multiple_segments_in_one_batch_call() {
        let sink = Arc::new(BatchCountingSink::new());
        let direct = make_direct(Arc::clone(&sink) as Arc<dyn DirectTxSink>, 1460);
        let pool = ChunkPool::new_shared(64);
        let mut state = SharedState::default();
        state.established = true;
        state.send_base = 1000;
        state.send.push(&pool, &[0xAB; 3000]);

        let _guard = direct.try_acquire().expect("tx_active");
        assert!(try_direct_send_locked(&mut state, &direct));
        assert_eq!(sink.batch_calls.load(Ordering::Relaxed), 1);
        assert_eq!(sink.packets.load(Ordering::Relaxed), 3);
        assert_eq!(state.transmitted, 3000);
    }

    #[test]
    fn burst_bytes_cap_yields_to_driver_on_jumbo_mtu() {
        let sink = Arc::new(BatchCountingSink::new());
        let direct = make_direct(Arc::clone(&sink) as Arc<dyn DirectTxSink>, 8960);
        let pool = ChunkPool::new_shared(64);
        let mut state = SharedState::default();
        state.established = true;
        state.send_base = 1000;
        state.send.push(&pool, &[0xCD; 200 * 1024]);

        let _guard = direct.try_acquire().expect("tx_active");
        assert!(!try_direct_send_locked(&mut state, &direct));
        assert_eq!(sink.batch_calls.load(Ordering::Relaxed), 1);
        assert_eq!(sink.packets.load(Ordering::Relaxed), 15);
        assert_eq!(state.transmitted, 15 * 8960);
    }
}
