use std::io::{self, IoSlice};
use std::sync::atomic::Ordering;
use std::task::{Context, Poll, Waker};

use honk_netstack::Egress;
use honk_netstack::wire::{
    L4Checksum, L4Kind, Parsed, copy_and_sum_slices, finish, parse_packet, parse_tcp, sum_bytes,
};

use super::{Driver, MAX_FRAME};
use crate::device::{Device, MAX_BATCH};
use crate::stack::pool::{Slot, TxPool};

/// Builds the stack's packets in place in the device's transmit pool, or hands a payload
/// straight to the device while nothing waits ahead of it.
pub(super) struct PoolEgress<'a, D> {
    pool: &'a TxPool,
    dev: &'a D,
    direct: bool,
}

impl<'a, D: Device> PoolEgress<'a, D> {
    pub(super) fn new(pool: &'a TxPool, dev: &'a D, queue_empty: bool) -> Self {
        let direct = queue_empty && !pool.has_filled();
        PoolEgress { pool, dev, direct }
    }
}

impl<D: Device> Egress for PoolEgress<'_, D> {
    fn checksum(&self) -> L4Checksum {
        self.pool.checksum
    }

    fn segment_limit(&self) -> usize {
        self.pool.segment_limit.load(Ordering::Relaxed)
    }

    fn send(&mut self, build: &mut dyn FnMut(&mut [u8]) -> Option<usize>) -> bool {
        self.send_segmented(0, build)
    }

    fn send_segmented(
        &mut self,
        segment: u16,
        build: &mut dyn FnMut(&mut [u8]) -> Option<usize>,
    ) -> bool {
        let Some(mut slot) = self.pool.take_free() else {
            return false;
        };
        if segment > 0 {
            slot.grow(MAX_FRAME);
        }
        match build(&mut slot.buf) {
            Some(len) => {
                if self.direct
                    && let Some(pkt) = slot.buf.get(..len)
                    && self
                        .dev
                        .try_send_parts(&[IoSlice::new(pkt)], segment)
                        .is_ok()
                {
                    self.pool.release(slot);
                    return true;
                }
                slot.len = len;
                slot.segment = segment;
                self.pool.push_filled_quiet(slot);
                self.direct = false;
            }
            None => self.pool.release(slot),
        }
        true
    }

    fn can_send_in_place(&self) -> bool {
        self.direct
    }

    fn fuses_checksum(&self) -> bool {
        self.pool.checksum == L4Checksum::Full && self.dev.supports_send_with()
    }

    fn send_in_place(&mut self, segment: u16, head: &[u8], payload: &[IoSlice<'_>]) -> bool {
        if !self.direct {
            return false;
        }
        if self.fuses_checksum() && segment == 0 {
            let total = head.len() + payload.iter().map(|s| s.len()).sum::<usize>();
            let mut fill = |dst: &mut [u8]| {
                write_tcp_with_checksum(dst, head, payload);
            };
            if self.dev.try_send_with(total, 0, &mut fill).is_ok() {
                return true;
            }
            let Some(mut slot) = self.pool.take_free() else {
                self.direct = false;
                return false;
            };
            if total > slot.buf.len() {
                slot.grow(total.max(MAX_FRAME));
            }
            if let Some(dst) = slot.buf.get_mut(..total) {
                write_tcp_with_checksum(dst, head, payload);
                slot.len = total;
                slot.segment = 0;
                self.pool.push_filled_quiet(slot);
                self.direct = false;
                return true;
            }
            self.pool.release(slot);
            self.direct = false;
            return false;
        }
        let mut parts = [IoSlice::new(&[]); 1 + honk_netstack::PAYLOAD_SLICES];
        let Some((first, rest)) = parts.split_first_mut() else {
            return false;
        };
        let Some(tail) = rest.get_mut(..payload.len()) else {
            return false;
        };
        *first = IoSlice::new(head);
        tail.copy_from_slice(payload);
        let count = payload.len() + 1;
        let slices = parts.get(..count).unwrap_or_default();
        if self.dev.try_send_parts(slices, segment).is_ok() {
            return true;
        }
        // Queue the already-checksummed frame directly in `TxPool` so the stack
        // does not rebuild the header and recompute the full TCP checksum.
        let total: usize = slices.iter().map(|s| s.len()).sum();
        let Some(mut slot) = self.pool.take_free() else {
            self.direct = false;
            return false;
        };
        if segment > 0 || total > slot.buf.len() {
            slot.grow(total.max(MAX_FRAME));
        }
        let mut off = 0usize;
        for slice in slices {
            let end = off.saturating_add(slice.len());
            let Some(dst) = slot.buf.get_mut(off..end) else {
                self.pool.release(slot);
                self.direct = false;
                return false;
            };
            dst.copy_from_slice(slice);
            off = end;
        }
        slot.len = off;
        slot.segment = segment;
        self.pool.push_filled_quiet(slot);
        self.direct = false;
        true
    }
}

/// Writes `head` (containing the pseudo-header checksum at TCP offset 16..18)
/// and copies `payload` into `dst` while computing the full TCP checksum in one pass.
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

/// Writes each packet to the device at once and drops it when the device does not take it
/// then: for the resets a stopping stack sends, which no later pass would flush.
pub(super) struct DeviceEgress<'a, D> {
    dev: &'a D,
    checksum: L4Checksum,
    buf: Vec<u8>,
}

impl<'a, D: Device> DeviceEgress<'a, D> {
    pub(super) fn new(dev: &'a D, checksum: L4Checksum, mtu: usize) -> Self {
        DeviceEgress {
            dev,
            checksum,
            buf: vec![0; mtu],
        }
    }
}

impl<D: Device> Egress for DeviceEgress<'_, D> {
    fn checksum(&self) -> L4Checksum {
        self.checksum
    }

    fn send(&mut self, build: &mut dyn FnMut(&mut [u8]) -> Option<usize>) -> bool {
        if let Some(packet) = build(&mut self.buf).and_then(|len| self.buf.get(..len)) {
            let _ = self
                .dev
                .poll_send(&mut Context::from_waker(Waker::noop()), packet);
        }
        true
    }
}

const RETRY_BUDGET: u64 = 3750;

pub(super) struct BlockedFrame {
    packet: Vec<u8>,
    pub(super) deadline: u64,
}

fn plain_tcp_data<D: Device>(slot: &Slot) -> bool {
    D::TCP_WRITE_RETRY
        && matches!(parse_packet(slot.packet()), Ok(Parsed::Packet(view))
        if view.kind == L4Kind::Tcp && parse_tcp(view.l4).is_ok_and(|seg| !seg.payload.is_empty()))
}

impl<D: Device> Driver<D> {
    pub(super) fn tx_empty(&self) -> bool {
        self.inflight.is_empty() && self.blocked_frame.is_none()
    }

    pub(super) fn flush(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.retry_blocked_frame(cx) {
            return false;
        }
        let batch = self.dev.send_batch().clamp(1, MAX_BATCH);
        let mut released = false;
        loop {
            if self.inflight.len() < batch {
                let need = batch - self.inflight.len();
                self.pool.pop_filled_up_to(&mut self.inflight, need);
            }
            if self.inflight.is_empty() {
                return released;
            }
            if let Some(front) = self.inflight.front()
                && front.segment > 0
            {
                let Poll::Ready(result) =
                    self.dev
                        .poll_send_segmented(cx, front.packet(), front.segment)
                else {
                    return released;
                };
                if let Err(err) = result {
                    self.pool.stats.tx_errors.fetch_add(1, Ordering::Relaxed);
                    if err.kind() == io::ErrorKind::InvalidInput {
                        tracing::warn!("tun refused a segmented frame, sending segments: {err}");
                        self.pool.segment_limit.store(0, Ordering::Relaxed);
                    }
                }
                if let Some(slot) = self.inflight.pop_front() {
                    self.pool.release(slot);
                }
                released = true;
                continue;
            }
            let plain = self
                .inflight
                .iter()
                .take_while(|slot| slot.segment == 0 && !plain_tcp_data::<D>(slot))
                .count();
            if plain == 0
                && let Some(slot) = self.inflight.front()
            {
                let Poll::Ready(result) = self.dev.poll_try_send_tcp(cx, slot.packet()) else {
                    return released;
                };
                if let Err(err) = result {
                    if err.kind() == io::ErrorKind::WouldBlock {
                        self.blocked_frame = Some(BlockedFrame {
                            packet: slot.packet().to_vec(),
                            deadline: self.tcp.now() + RETRY_BUDGET,
                        });
                    } else {
                        self.pool.stats.tx_errors.fetch_add(1, Ordering::Relaxed);
                    }
                }
                if let Some(slot) = self.inflight.pop_front() {
                    self.pool.release(slot);
                }
                if self.blocked_frame.is_some() {
                    return true;
                }
                released = true;
                continue;
            }
            let mut packets: [&[u8]; MAX_BATCH] = [&[]; MAX_BATCH];
            for (packet, slot) in packets.iter_mut().zip(&self.inflight) {
                *packet = slot.packet();
            }
            let mut failed = 0;
            let ready = packets.get(..plain).unwrap_or_default();
            let Poll::Ready(sent) = self.dev.poll_send_batch(cx, ready, &mut failed) else {
                return released;
            };
            if sent == 0 {
                return released;
            }
            self.pool
                .stats
                .tx_errors
                .fetch_add(failed as u64, Ordering::Relaxed);
            self.pool
                .release_batch(self.inflight.drain(..sent.min(self.inflight.len())));
            released = true;
        }
    }

    fn retry_blocked_frame(&mut self, cx: &mut Context<'_>) -> bool {
        let Some(frame) = &self.blocked_frame else {
            return true;
        };
        let sent = if self.tcp.now() >= frame.deadline {
            false
        } else {
            let Poll::Ready(result) = self.dev.poll_send(cx, &frame.packet) else {
                return false;
            };
            result.is_ok()
        };
        if !sent {
            self.pool.stats.tx_errors.fetch_add(1, Ordering::Relaxed);
        }
        self.blocked_frame = None;
        true
    }
}
