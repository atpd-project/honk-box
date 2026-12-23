use std::cell::RefCell;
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
const DIRECT_BURST_MAX: usize = 16;

thread_local! {
    static SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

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
    tx_active: AtomicBool,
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
        self.direct.tx_active.store(false, Ordering::Release);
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
            tx_active: AtomicBool::new(false),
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
/// and copies `payload` into `dst` while computing the full TCP checksum in one pass.
fn write_tcp_with_checksum(dst: &mut [u8], head: &[u8], payload: &[u8]) {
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
    let slice = [IoSlice::new(payload)];
    let sum = finish(copy_and_sum_slices(with_head, dst_body, &slice));
    if let Some(csum_slot) = tcp_head.get_mut(16..18) {
        csum_slot.copy_from_slice(&sum.to_be_bytes());
    }
}

/// Outcome of a caller-side direct transmit burst.
#[derive(Clone, Copy, Default)]
pub(crate) struct DirectTxResult {
    /// True when no unsent bytes remain in `state.send` after the burst.
    pub drained: bool,
    /// True when `state.direct_pending` transitioned from `false` to `true`,
    /// signalling the driver must wake once to record `Sent` entries and arm RTO.
    pub needs_sync_notify: bool,
}

/// Attempts a bounded, strictly non-blocking burst of TCP data segments directly on
/// the caller's thread. Snapshots up to `DIRECT_BURST_MAX` segments under a single
/// `shared.lock()`, transmits without holding any lock, and commits the advanced
/// `transmitted` offset in one final lock acquisition.
pub(crate) fn try_direct_send(shared: &Shared, direct: &DirectTx) -> DirectTxResult {
    if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
        return DirectTxResult::default();
    }
    let Some(_guard) = direct.try_acquire() else {
        return DirectTxResult::default();
    };
    if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
        return DirectTxResult::default();
    }

    let mss = direct.mss.load(Ordering::Relaxed) as usize;
    if mss == 0 {
        return DirectTxResult::default();
    }
    let snd_wnd_end = Seq(direct.snd_wnd_end.load(Ordering::Relaxed));
    let rcv_nxt = direct.rcv_nxt.load(Ordering::Relaxed);
    let rcv_wnd = direct.rcv_wnd.load(Ordering::Relaxed).min(u16::MAX as u32) as u16;
    let ts_ok = direct.ts_ok.load(Ordering::Relaxed);
    let ts_recent = direct.ts_recent.load(Ordering::Relaxed);
    let ts_val = direct.ts_val.load(Ordering::Relaxed);

    let burst = SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        let (seq, avail, copy_len) = {
            let state = shared.lock();
            if state.error.is_some() || !state.established || state.write_closed {
                return Err(DirectTxResult::default());
            }
            let base = Seq(state.send_base);
            let offset = state.transmitted;
            let avail = state.send.len().saturating_sub(offset);
            if avail == 0 {
                return Err(DirectTxResult {
                    drained: true,
                    needs_sync_notify: false,
                });
            }
            let seq = base + offset as u32;
            if !snd_wnd_end.gt(seq) {
                return Err(DirectTxResult::default());
            }
            let wnd_room = snd_wnd_end.since(seq) as usize;
            let copy_len = avail
                .min(wnd_room)
                .min(mss.saturating_mul(DIRECT_BURST_MAX));
            if copy_len == 0 {
                return Err(DirectTxResult::default());
            }
            if scratch.len() < copy_len {
                scratch.resize(copy_len, 0);
            }
            let Some(buf) = scratch.get_mut(..copy_len) else {
                return Err(DirectTxResult::default());
            };
            if !state.send.copy_at(offset, buf) {
                return Err(DirectTxResult::default());
            }
            (seq, avail, copy_len)
        };

        let mut options = TcpOptions::default();
        if ts_ok {
            options.timestamp = Some((ts_val, ts_recent));
        }
        let mut sent_bytes = 0usize;
        let mut head = [0u8; MAX_HEAD];
        while sent_bytes < copy_len {
            if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
                break;
            }
            let chunk_len = (copy_len - sent_bytes).min(mss);
            let Some(payload) = scratch.get(sent_bytes..sent_bytes + chunk_len) else {
                break;
            };
            let is_last = sent_bytes + chunk_len == avail;
            let mut flags = FLAG_ACK;
            if is_last {
                flags |= FLAG_PSH;
            }
            let header = TcpHeader {
                src: direct.local,
                dst: direct.remote,
                seq: (seq + sent_bytes as u32).0,
                ack: rcv_nxt,
                flags,
                window: rcv_wnd,
            };
            let payload_slices = [IoSlice::new(payload)];
            let Some(head_len) = emit_tcp_head_with_checksum(
                &mut head,
                &header,
                &options,
                L4Checksum::Pseudo,
                chunk_len,
                &payload_slices,
            ) else {
                break;
            };
            let Some(head_bytes) = head.get(..head_len) else {
                break;
            };
            let total = head_len + chunk_len;
            match direct.sink.try_send_tcp_with(total, &mut |dst| {
                write_tcp_with_checksum(dst, head_bytes, payload);
            }) {
                Ok(_) => {
                    sent_bytes += chunk_len;
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    direct.blocked.store(true, Ordering::Release);
                    break;
                }
                Err(_) => break,
            }
        }
        Ok((seq, sent_bytes))
    });

    let (seq, sent_bytes) = match burst {
        Ok(pair) => pair,
        Err(res) => return res,
    };
    if sent_bytes == 0 {
        return DirectTxResult::default();
    }

    let mut state = shared.lock();
    let base = Seq(state.send_base);
    let sent_end = seq + sent_bytes as u32;
    let mut needs_sync_notify = false;
    if sent_end.gt(base) {
        let new_off = (sent_end.since(base) as usize).min(state.send.len());
        if new_off > state.transmitted {
            state.transmitted = new_off;
            if !state.direct_pending {
                state.direct_pending = true;
                needs_sync_notify = true;
            }
        }
    }
    let drained = state.send.len() <= state.transmitted;
    DirectTxResult {
        drained,
        needs_sync_notify,
    }
}
