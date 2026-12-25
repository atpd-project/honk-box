use std::io::{self, IoSlice};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::buffer::ChunkSlice;
use crate::seq::Seq;
use crate::stream::Shared;
use crate::wire::{
    FLAG_ACK, FLAG_PSH, IPV6_HEADER, L4Checksum, TCP_HEADER, TcpHeader, TcpOptions,
    copy_and_sum_slices, emit_tcp_head_with_checksum, finish, sum_bytes,
};

const MAX_HEAD: usize = IPV6_HEADER + TCP_HEADER + 40;
const DIRECT_BURST_MAX: usize = 48;
const DIRECT_SNAPSHOT_BATCH: usize = 8;
const DIRECT_PAYLOAD_SLICES: usize = 8;
const DIRECT_WOULDBLOCK_SPINS: usize = 3;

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
    /// `rcv_nxt` above `rcv_wnd`: read apart, a new `rcv_nxt` with an old window would
    /// offer the peer more than the receive buffer holds.
    rcv: AtomicU64,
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
            rcv: AtomicU64::new(0),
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
        self.rcv.store(
            (u64::from(params.rcv_nxt) << 32) | u64::from(params.rcv_wnd),
            Ordering::Relaxed,
        );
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

struct SnapshotSeg {
    seq: Seq,
    flags: u8,
    len: usize,
    slice_count: usize,
    slices: [ChunkSlice; DIRECT_PAYLOAD_SLICES],
}

impl Default for SnapshotSeg {
    fn default() -> Self {
        Self {
            seq: Seq(0),
            flags: 0,
            len: 0,
            slice_count: 0,
            slices: std::array::from_fn(|_| ChunkSlice::default()),
        }
    }
}

/// Attempts a bounded, strictly non-blocking burst of TCP data segments directly on
/// the caller's thread. Snapshots `Arc<[u8]>` payload slices and advances `state.transmitted`
/// under a brief `shared.lock()`, then drops `shared.lock()` before running AVX2 checksum
/// and `WintunSendPacket` so the driver can process incoming ACKs and advance `snd_wnd_end`
/// concurrently on another core.
///
/// Returns `true` when the driver need not run: no unsent bytes remain in `state.send`, and every
/// batch joined sent bytes that still wait for an ACK, so a retransmission timer covers it.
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
    let ts_ok = direct.ts_ok.load(Ordering::Relaxed);

    let mut total_sent = 0usize;
    let mut covered = true;
    let mut segs: [SnapshotSeg; DIRECT_SNAPSHOT_BATCH] =
        std::array::from_fn(|_| SnapshotSeg::default());

    while total_sent < DIRECT_BURST_MAX {
        if !direct.ready.load(Ordering::Acquire) || direct.blocked.load(Ordering::Acquire) {
            return false;
        }
        // Re-read driver-published window/ACK snapshot each batch so ACKs processed
        // concurrently while the previous batch wrote to Wintun immediately open room.
        let snd_wnd_end = Seq(direct.snd_wnd_end.load(Ordering::Relaxed));
        let rcv = direct.rcv.load(Ordering::Relaxed);
        let (rcv_nxt, rcv_wnd) = ((rcv >> 32) as u32, rcv as u16);
        let ts_recent = direct.ts_recent.load(Ordering::Relaxed);
        let ts_val = direct.ts_val.load(Ordering::Relaxed);

        let batch_cap = (DIRECT_BURST_MAX - total_sent).min(DIRECT_SNAPSHOT_BATCH);
        let mut batch_count = 0usize;
        let mut drained_after_batch = false;

        {
            let mut state = shared.lock();
            if state.error.is_some() || !state.established || state.write_closed {
                return false;
            }
            covered &= state.transmitted > 0;
            for seg in segs.iter_mut().take(batch_cap) {
                let base = Seq(state.send_base);
                let offset = state.transmitted;
                let avail = state.send.len().saturating_sub(offset);
                if avail == 0 {
                    drained_after_batch = true;
                    break;
                }
                let seq = base + offset as u32;
                if !snd_wnd_end.gt(seq) {
                    break;
                }
                let wnd_room = snd_wnd_end.since(seq) as usize;
                let len = avail.min(mss).min(wnd_room);
                if len == 0 {
                    break;
                }
                let Some(slice_count) = state.send.snapshot_at(offset, len, &mut seg.slices) else {
                    break;
                };
                let mut flags = FLAG_ACK;
                if len == avail {
                    flags |= FLAG_PSH;
                }
                seg.seq = seq;
                seg.flags = flags;
                seg.len = len;
                seg.slice_count = slice_count;
                // Publish before dropping `shared.lock()` so any ACK arriving while we
                // transmit lock-free reconciles cleanly in `Tcb::input`.
                state.transmitted = offset + len;
                state.direct_pending = true;
                state.direct_ack = Seq(rcv_nxt);
                batch_count += 1;
            }
            if state.send.len() <= state.transmitted {
                drained_after_batch = true;
            }
        }

        if batch_count == 0 {
            return covered && total_sent > 0 && drained_after_batch;
        }

        let mut sent_in_batch = 0usize;
        let mut failed = false;
        let mut last_sent_end = Seq(0);

        for seg in segs.iter().take(batch_count) {
            let mut io_slices = [IoSlice::new(&[]); DIRECT_PAYLOAD_SLICES];
            let mut ok_slices = true;
            for (dst, slot) in io_slices
                .iter_mut()
                .zip(seg.slices.iter().take(seg.slice_count))
            {
                let Some(bytes) = slot
                    .chunk
                    .as_deref()
                    .and_then(|b| b.get(slot.start..slot.end))
                else {
                    ok_slices = false;
                    break;
                };
                *dst = IoSlice::new(bytes);
            }
            if !ok_slices {
                failed = true;
                break;
            }
            let Some(payload_slices) = io_slices.get(..seg.slice_count) else {
                failed = true;
                break;
            };

            let mut options = TcpOptions::default();
            if ts_ok {
                options.timestamp = Some((ts_val, ts_recent));
            }
            let header = TcpHeader {
                src: direct.local,
                dst: direct.remote,
                seq: seg.seq.0,
                ack: rcv_nxt,
                flags: seg.flags,
                window: rcv_wnd,
            };

            let mut head = [0u8; MAX_HEAD];
            let Some(head_len) = emit_tcp_head_with_checksum(
                &mut head,
                &header,
                &options,
                L4Checksum::Pseudo,
                seg.len,
                payload_slices,
            ) else {
                failed = true;
                break;
            };
            let Some(head_bytes) = head.get(..head_len) else {
                failed = true;
                break;
            };
            let total = head_len + seg.len;

            let mut sent_ok = false;
            for attempt in 0..=DIRECT_WOULDBLOCK_SPINS {
                match direct.sink.try_send_tcp_with(total, &mut |dst| {
                    write_tcp_with_checksum(dst, head_bytes, payload_slices);
                }) {
                    Ok(_) => {
                        sent_ok = true;
                        break;
                    }
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                        if attempt < DIRECT_WOULDBLOCK_SPINS {
                            std::thread::yield_now();
                            continue;
                        }
                        direct.blocked.store(true, Ordering::Release);
                        break;
                    }
                    Err(_) => break,
                }
            }

            if sent_ok {
                sent_in_batch += 1;
                last_sent_end = seg.seq + seg.len as u32;
            } else {
                failed = true;
                break;
            }
        }

        // Release Arc<[u8]> snapshots promptly before next batch or rollback.
        for seg in segs.iter_mut().take(batch_count) {
            for slot in seg.slices.iter_mut().take(seg.slice_count) {
                slot.chunk = None;
            }
            seg.slice_count = 0;
        }

        if failed {
            // Roll back unsent tail of the optimistically reserved batch.
            let rollback_seq = if sent_in_batch > 0 {
                last_sent_end
            } else if let Some(first) = segs.first() {
                first.seq
            } else {
                return false;
            };
            let mut state = shared.lock();
            // The driver may have counted these bytes as sent while the device refused them.
            state.direct_refused = Some(rollback_seq);
            let base = Seq(state.send_base);
            if rollback_seq.gt(base) {
                let kept = (rollback_seq.since(base) as usize).min(state.send.len());
                state.transmitted = state.transmitted.min(kept);
            } else {
                state.transmitted = 0;
            }
            return false;
        }

        total_sent += sent_in_batch;
        if drained_after_batch {
            return covered;
        }
    }

    let state = shared.lock();
    covered && total_sent > 0 && state.send.len() <= state.transmitted
}
