use std::io::{self, IoSlice};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::seq::Seq;
use crate::stream::Shared;
use crate::wire::{
    FLAG_ACK, FLAG_PSH, IPV6_HEADER, L4Checksum, TCP_HEADER, TcpHeader, TcpOptions,
    copy_and_sum_slices, emit_tcp_head_with_checksum, finish, sum_bytes,
};

const MAX_HEAD: usize = IPV6_HEADER + TCP_HEADER + 40;
const DIRECT_BURST_MAX: usize = 48;
const DIRECT_PAYLOAD_SLICES: usize = 8;

/// Cache-line-isolated transmit lock to prevent cross-CCX false sharing between
/// caller `tx_active` CAS and driver `publish()` stores.
#[repr(align(64))]
struct CachePaddedBool(AtomicBool);

/// Non-blocking platform sink used by callers to transmit steady-state TCP data
/// segments directly to the device ring without taking any `Tcb` lock.
///
/// Implementations must never block the calling thread (`WouldBlock` must return
/// immediately so the async driver takes over backpressure).
pub trait DirectTxSink: Send + Sync + 'static {
    fn try_send_tcp_with(&self, total: usize, fill: &mut dyn FnMut(&mut [u8]))
    -> io::Result<usize>;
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
/// the caller's thread. Holds `shared.lock()` across the zero-copy burst so `state.transmitted`
/// and `state.direct_pending` are always published before any incoming ACK can reach `Tcb::input`.
///
/// Returns `true` when at least one segment was sent and no unsent bytes remain in `state.send`.
pub(crate) fn try_direct_send(shared: &Shared, direct: &DirectTx) -> bool {
    if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
        return false;
    }
    let Some(_guard) = direct.try_acquire() else {
        return false;
    };
    if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
        return false;
    }

    let mss = direct.mss.load(Ordering::Relaxed) as usize;
    if mss == 0 {
        return false;
    }
    let snd_wnd_end = Seq(direct.snd_wnd_end.load(Ordering::Relaxed));
    let rcv_nxt = direct.rcv_nxt.load(Ordering::Relaxed);
    let rcv_wnd = direct.rcv_wnd.load(Ordering::Relaxed).min(u16::MAX as u32) as u16;
    let ts_ok = direct.ts_ok.load(Ordering::Relaxed);
    let ts_recent = direct.ts_recent.load(Ordering::Relaxed);
    let ts_val = direct.ts_val.load(Ordering::Relaxed);

    let mut state = shared.lock();
    if state.error.is_some() || !state.established || state.write_closed {
        return false;
    }

    let mut sent_any = false;
    for _ in 0..DIRECT_BURST_MAX {
        if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
            return false;
        }
        let base = Seq(state.send_base);
        let offset = state.transmitted;
        let avail = state.send.len().saturating_sub(offset);
        if avail == 0 {
            return sent_any;
        }
        let seq = base + offset as u32;
        if !snd_wnd_end.gt(seq) {
            return false;
        }
        let wnd_room = snd_wnd_end.since(seq) as usize;
        let len = avail.min(mss).min(wnd_room);
        if len == 0 {
            return false;
        }

        let mut slices = [IoSlice::new(&[]); DIRECT_PAYLOAD_SLICES];
        let Some(count) = state.send.slices_at(offset, len, &mut slices) else {
            return false;
        };
        let Some(payload_slices) = slices.get(..count) else {
            return false;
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
            return false;
        };
        let Some(head_bytes) = head.get(..head_len) else {
            return false;
        };
        let total = head_len + len;
        match direct.sink.try_send_tcp_with(total, &mut |dst| {
            write_tcp_with_checksum(dst, head_bytes, payload_slices);
        }) {
            Ok(_) => {
                state.transmitted = offset + len;
                state.direct_pending = true;
                sent_any = true;
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                direct.blocked.store(true, Ordering::Release);
                return false;
            }
            Err(_) => return false,
        }
    }

    sent_any && state.send.len() <= state.transmitted
}
