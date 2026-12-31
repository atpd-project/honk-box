use std::io::IoSlice;

use crate::buffer::CHUNK;
use crate::seq::Seq;
use crate::stream::SharedState;
use crate::wire::{
    FLAG_ACK, FLAG_FIN, FLAG_PSH, FLAG_SYN, IPV4_HEADER, IPV6_HEADER, L4Checksum, TCP_HEADER,
    TcpHeader, TcpOptions, emit_tcp, emit_tcp_head_with_checksum, options_len,
};

use super::{Egress, Phase, Sent, State, Tcb, mss_for};

/// The most payload slices one [`Egress::send_in_place`] is handed.
pub const PAYLOAD_SLICES: usize = (u16::MAX as usize).div_ceil(CHUNK) + 1;
const MAX_HEAD: usize = IPV6_HEADER + TCP_HEADER + 40;

/// Whether a turn ran out of egress room, and whether it used any before then.
pub(crate) enum Output {
    Done,
    Blocked,
    Spent,
}

pub(super) enum Resent {
    Window,
    Full,
    Sent(Seq),
}

impl Tcb {
    fn segment_options(&mut self, now: u64, syn: bool, payload: usize) -> TcpOptions {
        let mut options = TcpOptions::default();
        if syn {
            options.mss = Some(mss_for(self.config.mtu, self.remote).min(65_535) as u16);
            let active = self.state == State::SynSent;
            if active || self.ws_ok {
                options.window_scale = Some(self.rcv_shift);
            }
            if active || self.sack_ok {
                options.sack_permitted = true;
            }
            if active || self.ts_ok {
                options.timestamp =
                    Some((self.ts_value(now), if active { 0 } else { self.ts_recent }));
            }
            return options;
        }
        if self.ts_ok {
            options.timestamp = Some((self.ts_value(now), self.ts_recent));
        }
        if self.sack_ok {
            let limit = if self.ts_ok { 3 } else { 4 };
            let mut blocks = std::mem::take(&mut self.sack_scratch);
            self.ooo.sack_blocks(&mut blocks, limit);
            if let Some(dsack) = self.dsack {
                blocks.insert(0, dsack);
                blocks.truncate(limit);
            }
            for (slot, (l, r)) in options.sack.iter_mut().zip(blocks.iter()) {
                *slot = (l.0, r.0);
            }
            options.sack_len = blocks.len().min(limit) as u8;
            self.sack_scratch = blocks;
            let fixed = self.ip_header() + TCP_HEADER + payload;
            while options.sack_len > 0 && fixed + options_len(&options) > self.config.mtu {
                options.sack_len -= 1;
            }
        }
        options
    }

    pub(super) fn emit(
        &mut self,
        egress: &mut dyn Egress,
        state: &mut SharedState,
        seq: Seq,
        payload: usize,
        flags: u8,
        now: u64,
    ) -> bool {
        self.emit_frame(egress, state, seq, payload, flags, now, 0)
    }

    #[allow(clippy::too_many_arguments, reason = "emit plus the segment size")]
    fn emit_frame(
        &mut self,
        egress: &mut dyn Egress,
        state: &mut SharedState,
        seq: Seq,
        payload: usize,
        flags: u8,
        now: u64,
        segment: u32,
    ) -> bool {
        let syn = flags & FLAG_SYN != 0;
        let per_packet = match segment as usize {
            0 => payload,
            segment => payload.min(segment),
        };
        let options = self.segment_options(now, syn, per_packet);
        let window = if syn {
            self.rcv_cap
        } else {
            self.rcv_published.since(self.rcv_nxt) >> self.rcv_shift
        };
        let header = TcpHeader {
            src: self.local,
            dst: self.remote,
            seq: seq.0,
            ack: if flags & FLAG_ACK != 0 {
                self.rcv_nxt.0
            } else {
                0
            },
            flags,
            window: window.min(65_535) as u16,
        };
        let offset = seq.since(self.send_base) as usize;
        let checksum = egress.checksum();
        let segment = u16::try_from(segment)
            .ok()
            .filter(|&segment| segment > 0 && payload > usize::from(segment));
        let mut head = [0u8; MAX_HEAD];
        let mut slices = [IoSlice::new(&[]); PAYLOAD_SLICES];
        let mut encoded = false;
        let direct_checksum = if egress.fuses_checksum() {
            L4Checksum::Pseudo
        } else {
            checksum
        };
        let direct = if payload > 0
            && egress.can_send_in_place()
            && (checksum == L4Checksum::Pseudo || segment.is_none())
            && let Some(count) = state.send.slices_at(offset, payload, &mut slices)
            && let Some(payload_slices) = slices.get(..count)
            && let Some(head_len) = emit_tcp_head_with_checksum(
                &mut head,
                &header,
                &options,
                direct_checksum,
                payload,
                payload_slices,
            ) {
            encoded = true;
            egress.send_in_place(
                segment.unwrap_or(0),
                head.get(..head_len).unwrap_or_default(),
                payload_slices,
            )
        } else {
            false
        };
        let sent = direct || {
            let emit_checksum = if segment.is_some() {
                egress.gso_checksum()
            } else {
                checksum
            };
            let mut build = |buf: &mut [u8]| {
                let result = emit_tcp(buf, &header, &options, payload, emit_checksum, |body| {
                    if payload == 0 {
                        return Some(());
                    }
                    state
                        .send
                        .copy_at(offset, body.get_mut(..payload)?)
                        .then_some(())
                });
                encoded |= result.is_some();
                result
            };
            match segment {
                Some(segment) => egress.send_segmented(segment, &mut build),
                None => egress.send(&mut build),
            }
        };
        if encoded && !syn && self.rcv_published.gt(self.rcv_adv) {
            self.rcv_adv = self.rcv_published;
            self.refresh_window_update_at(state);
        }
        if sent {
            self.after_send(flags, now);
        }
        sent
    }

    fn after_send(&mut self, flags: u8, now: u64) {
        if flags & FLAG_ACK != 0 {
            self.ack_sent = self.rcv_nxt;
        }
        self.ack_pending = false;
        self.ack_now = false;
        self.ack_at = None;
        self.dsack = None;
        self.last_send = now;
    }

    fn ip_header(&self) -> usize {
        if self.remote.is_ipv4() {
            IPV4_HEADER
        } else {
            IPV6_HEADER
        }
    }

    pub(super) fn payload_room(&self, sack_blocks: usize) -> u32 {
        let ip = self.ip_header();
        let mut options = TcpOptions::default();
        if self.ts_ok {
            options.timestamp = Some((0, 0));
        }
        options.sack_len = sack_blocks as u8;
        let room = self
            .config
            .mtu
            .saturating_sub(ip + TCP_HEADER + options_len(&options)) as u32;
        room.min(self.mss).max(1)
    }

    /// Sends what the windows allow: SYN or SYN-ACK, lost segments, new data, FIN, and an ACK
    /// if one is owed. A turn that used the last slot goes behind other blocked connections.
    pub fn output(&mut self, now: u64, state: &mut SharedState, egress: &mut dyn Egress) -> Output {
        self.sync_direct_tx(state, now);
        if self.cc.judges_losses() {
            self.restart_cwnd_limited();
        }
        let mut on_full = Output::Blocked;
        let done = self.output_inner(now, state, egress, &mut on_full);
        self.sync_sent(state);
        self.update_persist(now, state);
        if done { Output::Done } else { on_full }
    }

    /// Reconciles segments transmitted directly on the caller's thread with `Tcb`'s
    /// sequence counter, `Sent` retransmit queue, and RTO deadline.
    pub(crate) fn sync_direct_tx(&mut self, state: &mut SharedState, now: u64) {
        if let Some(refused) = state.direct_refused.take() {
            self.unsend(refused);
            if !state.direct_pending {
                self.sync_sent(state);
            }
            self.record_direct_tx(state, now);
            // A refused segment may be the one that was to carry this acknowledgement.
            self.ack_now = true;
        } else {
            self.record_direct_tx(state, now);
        }
    }

    /// Takes back what was counted as sent from `from` on, but never reached the device.
    fn unsend(&mut self, from: Seq) {
        // A loss probe may have sent some of it since, and the peer may have confirmed that.
        let mut from = from.max(self.snd_una);
        if self.sacked_bytes > 0 {
            from = from.max(self.high_sacked);
        }
        if !self.snd_nxt.gt(from) {
            return;
        }
        while let Some(last) = self.sent.back_mut()
            && last.end.gt(from)
        {
            let cut = last.end.since(from.max(last.start));
            if last.lost {
                self.lost_bytes -= cut;
            }
            if last.retrans {
                self.retrans_bytes -= cut;
            }
            if last.start.lt(from) {
                last.end = from;
                break;
            }
            self.sent.pop_back();
        }
        self.snd_nxt = from;
        if self.snd_una == self.snd_nxt {
            self.rto_at = None;
            self.probe_at = None;
            self.reorder_at = None;
        }
    }

    fn record_direct_tx(&mut self, state: &mut SharedState, now: u64) {
        if !state.direct_pending {
            return;
        }
        state.direct_pending = false;
        if state.send_base != self.send_base.0 {
            return;
        }
        let direct_end = self.send_base + state.transmitted as u32;
        if !direct_end.gt(self.snd_nxt) {
            return;
        }
        let room = self.payload_room(0);
        if self.snd_una == self.snd_nxt {
            self.tx_start(now);
        }
        let mut stamp = self.stamp(now);
        let mut from = self.snd_nxt;
        let mut direct_segs = 0u64;
        while direct_end.gt(from) {
            let chunk = direct_end.since(from).min(room);
            let to = from + chunk;
            stamp = stamp.with(chunk);
            self.sent.push_back(Sent {
                start: from,
                end: to,
                fin: false,
                sent_at: now,
                sacked: false,
                lost: false,
                retrans: false,
                stamp,
            });
            from = to;
            direct_segs += 1;
        }
        let direct_bytes = direct_end.since(self.snd_nxt);
        self.advance_pacing(now, direct_bytes, direct_segs);
        self.snd_nxt = direct_end;
        let inflight = self.inflight();
        self.max_inflight = self.max_inflight.max(inflight);
        if inflight > 0 && self.cc.cwnd.saturating_sub(inflight) < room {
            self.cwnd_blocked = true;
        }
        self.rto_at.get_or_insert(now + self.rto());
        self.last_send = now;
        // Such a segment carries no SACK blocks and maybe an older acknowledgement or window, so
        // it stands in for a delayed ACK only, never for one that must go out now.
        if state.direct_ack == self.rcv_nxt {
            self.ack_sent = self.rcv_nxt;
            self.ack_pending = false;
            self.ack_at = None;
        }
    }

    /// Builds the lock-free snapshot used by caller-side direct TCP transmission.
    pub(crate) fn direct_tx_params(&mut self, now: u64) -> crate::direct_tx::DirectTxParams {
        let room = self.payload_room(0);
        let pace_budget = self.pacing_budget(now, room);
        let pacing_ok = pace_budget.is_none_or(|budget| budget > 0);
        let ready = matches!(self.state, State::Established)
            && self.lost_bytes == 0
            && pacing_ok
            && self.snd_wnd > 0
            && self.fin_seq.is_none();
        let cwnd_end = self.snd_una + self.snd_wnd.min(self.cc.cwnd);
        let snd_wnd_end = match pace_budget {
            Some(budget) => {
                let pace_end = self.snd_nxt + budget;
                if pace_end.lt(cwnd_end) {
                    pace_end
                } else {
                    cwnd_end
                }
            }
            None => cwnd_end,
        };
        let window = (self.rcv_published.since(self.rcv_nxt) >> self.rcv_shift).min(65_535) as u16;
        let ts_val = if self.ts_ok { self.ts_value(now) } else { 0 };
        crate::direct_tx::DirectTxParams {
            ready,
            snd_wnd_end: snd_wnd_end.0,
            rcv_nxt: self.rcv_nxt.0,
            rcv_wnd: window,
            mss: room,
            ts_ok: self.ts_ok,
            ts_recent: self.ts_recent,
            ts_val,
        }
    }

    pub(super) fn sync_sent(&self, state: &mut SharedState) {
        state.transmitted = if self.snd_nxt.gt(self.send_base) {
            (self.snd_nxt.since(self.send_base) as usize).min(state.send.len())
        } else {
            0
        };
    }

    fn output_inner(
        &mut self,
        now: u64,
        state: &mut SharedState,
        egress: &mut dyn Egress,
        on_full: &mut Output,
    ) -> bool {
        match self.state {
            State::Closed => return true,
            State::SynSent | State::SynReceived => {
                if self.state == State::SynReceived && !self.syn_pending && self.ack_now {
                    return self.emit(egress, state, self.snd_nxt, 0, FLAG_ACK, now);
                }
                if self.syn_pending || self.ack_now {
                    let flags = if self.state == State::SynSent {
                        FLAG_SYN
                    } else {
                        FLAG_SYN | FLAG_ACK
                    };
                    if !self.emit(egress, state, self.iss, 0, flags, now) {
                        return false;
                    }
                    self.syn_pending = false;
                    self.snd_nxt = self.iss + 1;
                    self.rto_at.get_or_insert(now + self.rto());
                }
                return true;
            }
            _ => {}
        }
        let sack_room = if self.sack_ok && !self.ooo.is_empty() {
            if self.ts_ok { 3 } else { 4 }
        } else {
            0
        };
        let room = self.payload_room(sack_room);
        if !self.retransmit_lost(now, state, egress, on_full) {
            return false;
        }
        if !self.send_new(now, state, egress, room, on_full) {
            return false;
        }
        // A closed peer window accepts only SND.UNA; SND.NXT may still include in-flight data.
        let ack_seq = if self.snd_wnd == 0 {
            self.snd_una
        } else {
            self.snd_nxt
        };
        if !self.ack_now {
            return true;
        }
        self.update_receive_window(state);
        self.emit(egress, state, ack_seq, 0, FLAG_ACK, now)
    }

    fn retransmit_lost(
        &mut self,
        now: u64,
        state: &mut SharedState,
        egress: &mut dyn Egress,
        on_full: &mut Output,
    ) -> bool {
        if self.lost_bytes == 0 {
            return true;
        }
        let mut index = 0;
        while let Some(seg) = self.sent.get(index).copied() {
            index += 1;
            if !seg.lost || seg.retrans || seg.sacked {
                continue;
            }
            let len = seg.len();
            if self.inflight() + len > self.cc.cwnd && self.inflight() > 0 {
                self.cwnd_blocked = true;
                break;
            }
            if self.pace_blocked(now) {
                break;
            }
            match self.resend(index - 1, false, now, state, egress) {
                Resent::Window => break,
                Resent::Full => return false,
                Resent::Sent(_) => *on_full = Output::Spent,
            }
        }
        true
    }

    /// Resends what of the record at `index` fits the path and the peer's window. Unless
    /// `probe`, the record is split there and only the part sent counts as retransmitted.
    pub(super) fn resend(
        &mut self,
        index: usize,
        probe: bool,
        now: u64,
        state: &mut SharedState,
        egress: &mut dyn Egress,
    ) -> Resent {
        let Some(seg) = self.sent.get(index).copied() else {
            return Resent::Window;
        };
        let (payload, fin) = self.sendable(seg.start, seg.end, seg.fin, self.payload_room(0));
        if payload == 0 && !fin {
            return Resent::Window;
        }
        let end = seg.start + payload + u32::from(fin);
        let flags = if fin { FLAG_ACK | FLAG_FIN } else { FLAG_ACK };
        if !self.emit(egress, state, seg.start, payload as usize, flags, now) {
            return Resent::Full;
        }
        self.rto_at = Some(now + self.rto());
        if probe {
            return Resent::Sent(end);
        }
        if end != seg.end {
            self.sent.insert(index + 1, Sent { start: end, ..seg });
        }
        let len = end.since(seg.start);
        self.advance_pacing(now, len, 1);
        let stamp = self.stamp(now).with(len);
        if let Some(stored) = self.sent.get_mut(index) {
            stored.end = end;
            stored.fin = fin;
            stored.retrans = true;
            stored.sent_at = now;
            stored.stamp = stamp;
        }
        self.retrans_bytes += len;
        if self.phase == Phase::Recovery {
            self.prr_out += len;
        }
        Resent::Sent(end)
    }

    /// How much of `[start, end)` the peer's window and `room` payload bytes let go, and
    /// whether the FIN at its end, if `fin`, goes with it.
    pub(super) fn sendable(&self, start: Seq, end: Seq, fin: bool, room: u32) -> (u32, bool) {
        let window_end = self.snd_una + self.snd_wnd;
        let span = if start.lt(window_end) {
            window_end.since(start)
        } else {
            0
        };
        let data = end.since(start) - u32::from(fin);
        let payload = data.min(span).min(room);
        (payload, fin && payload == data && payload < span)
    }

    fn send_new(
        &mut self,
        now: u64,
        state: &mut SharedState,
        egress: &mut dyn Egress,
        room: u32,
        on_full: &mut Output,
    ) -> bool {
        let by_bytes = (egress.segment_limit() as u32 / room).max(1);
        let by_segments = u32::try_from(egress.max_segments())
            .unwrap_or(u32::MAX)
            .max(1);
        let frame = by_bytes.min(by_segments) * room;
        let frame = self.frame_cap(frame, room);
        loop {
            let queued_end = self.send_base + state.send.len() as u32;
            let unsent = queued_end.since(self.snd_nxt);
            let can_fin = matches!(self.state, State::Established | State::CloseWait);
            let fin_ready = state.write_closed && self.fin_seq.is_none() && can_fin;
            if unsent == 0 && !fin_ready {
                if self.cc.paced() {
                    self.check_app_limited();
                }
                break;
            }
            let (mut len, fin_fits) = self.sendable(
                self.snd_nxt,
                queued_end + u32::from(fin_ready),
                fin_ready,
                frame,
            );
            if len == 0 && !fin_fits {
                break;
            }
            let inflight = self.inflight();
            let open = self.cc.cwnd.saturating_sub(inflight);
            if open < len.max(1) {
                if inflight > 0 && (open < room || len <= room) {
                    self.cwnd_blocked = true;
                    break;
                }
                if len > room {
                    len = (open / room * room).max(room);
                }
            }
            let fin = fin_fits && len == unsent;
            let mut flags = FLAG_ACK;
            if len > 0 && len == unsent {
                flags |= FLAG_PSH;
            }
            if fin {
                flags |= FLAG_FIN;
            }
            if len > 0 && self.pace_blocked(now) {
                break;
            }
            if self.snd_una == self.snd_nxt {
                self.tx_start(now);
            }
            if !self.emit_frame(egress, state, self.snd_nxt, len as usize, flags, now, room) {
                return false;
            }
            *on_full = Output::Spent;
            self.advance_pacing(now, len, u64::from(len.div_ceil(room).max(1)));
            let mut stamp = self.stamp(now);
            let start = self.snd_nxt;
            let end = start + len + u32::from(fin);
            let mut from = start;
            loop {
                let to = from + room.min(len - from.since(start));
                let last = to == start + len;
                stamp = stamp.with(to.since(from));
                self.sent.push_back(Sent {
                    start: from,
                    end: if last { end } else { to },
                    fin: fin && last,
                    sent_at: now,
                    sacked: false,
                    lost: false,
                    retrans: false,
                    stamp,
                });
                if last {
                    break;
                }
                from = to;
            }
            self.snd_nxt = end;
            if self.phase == Phase::Recovery {
                self.prr_out += len + u32::from(fin);
            }
            self.max_inflight = self.max_inflight.max(self.inflight());
            if self.rto_at.is_none() {
                self.rto_at = Some(now + self.rto());
            }
            if fin {
                self.fin_seq = Some(start + len);
                self.state = match self.state {
                    State::CloseWait => State::LastAck,
                    _ => State::FinWait1,
                };
                break;
            }
        }
        if self.probe_at.is_none() {
            self.arm_probe(now);
        }
        true
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use super::*;
    use crate::buffer::ChunkPool;
    use crate::tcp::TcpConfig;
    use crate::wire::TcpSegment;

    #[test]
    fn the_window_is_recorded_when_encoded_even_if_egress_rejects_it() {
        #[derive(Default)]
        struct ClosedEgress {
            window: Option<u16>,
        }

        impl Egress for ClosedEgress {
            fn send(&mut self, _: &mut dyn FnMut(&mut [u8]) -> Option<usize>) -> bool {
                false
            }

            fn checksum(&self) -> L4Checksum {
                L4Checksum::Pseudo
            }

            fn send_in_place(&mut self, _: u16, head: &[u8], _: &[IoSlice<'_>]) -> bool {
                self.window = crate::wire::be16(head, IPV4_HEADER + 14);
                false
            }
        }

        let config = TcpConfig {
            recv_buffer: 4096,
            ..TcpConfig::default()
        };
        let syn = TcpSegment {
            src_port: 5000,
            dst_port: 80,
            seq: u32::MAX - 1000,
            ack: 0,
            flags: FLAG_SYN,
            window: 65_535,
            options: TcpOptions {
                mss: Some(1460),
                ..TcpOptions::default()
            },
            payload: &[],
        };
        let mut tcb = Tcb::passive(
            "10.0.0.1:80".parse().unwrap(),
            "10.0.0.2:5000".parse().unwrap(),
            &syn,
            config,
            Seq(500),
            0,
        );
        let mut state = SharedState::default();
        let mut wire = crate::tests::Wire::default();
        tcb.output(0, &mut state, &mut wire);
        tcb.state = State::Established;
        state.established = true;
        let old_edge = tcb.rcv_adv;
        tcb.rcv_nxt = old_edge;
        tcb.delivered_total = 4096;
        state.recv_consumed = 1460;
        tcb.update_receive_window(&mut state);

        let seq = tcb.send_base;
        let mut blocked = ClosedEgress::default();
        assert!(!tcb.emit(&mut blocked, &mut state, seq, 0, FLAG_ACK, 0));
        assert_eq!(tcb.rcv_adv, old_edge);
        assert_eq!(blocked.window, None);

        state.send.push(&ChunkPool::default(), &[1]);
        assert!(!tcb.emit(&mut blocked, &mut state, seq, 1, FLAG_ACK, 0));
        assert_eq!(blocked.window, Some(1460));
        assert_eq!(tcb.rcv_adv, old_edge + 1460);

        state.recv_consumed = 2 * 1460;
        tcb.update_receive_window(&mut state);
        assert!(tcb.emit(&mut wire, &mut state, seq, 0, FLAG_ACK, 0));
        assert_eq!(tcb.rcv_adv, old_edge + 2 * 1460);
    }

    /// An established connection from sequence 501 on, with nothing sent.
    fn established() -> (Tcb, SharedState) {
        let syn = TcpSegment {
            src_port: 5000,
            dst_port: 80,
            seq: 1000,
            ack: 0,
            flags: FLAG_SYN,
            window: 65_535,
            options: TcpOptions {
                mss: Some(1460),
                ..TcpOptions::default()
            },
            payload: &[],
        };
        let mut tcb = Tcb::passive(
            "10.0.0.1:80".parse().unwrap(),
            "10.0.0.2:5000".parse().unwrap(),
            &syn,
            TcpConfig::default(),
            Seq(500),
            0,
        );
        let mut state = SharedState::default();
        state.send_base = tcb.send_base.0;
        let mut wire = crate::tests::Wire::default();
        tcb.output(0, &mut state, &mut wire);
        tcb.state = State::Established;
        tcb.snd_una = tcb.send_base;
        tcb.snd_nxt = tcb.send_base;
        state.established = true;
        (tcb, state)
    }

    fn direct_send(tcb: &Tcb, state: &mut SharedState, pool: &ChunkPool, len: usize) {
        state.send.push(pool, &vec![0xAB; len]);
        state.transmitted += len;
        state.direct_pending = true;
        state.direct_ack = tcb.rcv_nxt;
    }

    #[test]
    fn a_direct_send_with_an_older_acknowledgement_leaves_the_new_one_owed() {
        let (mut tcb, mut state) = established();
        let pool = ChunkPool::default();
        direct_send(&tcb, &mut state, &pool, 100);
        tcb.rcv_nxt = tcb.rcv_nxt + 1;
        tcb.ack_pending = true;
        tcb.ack_at = Some(1000);
        tcb.sync_direct_tx(&mut state, 10);
        assert!(tcb.ack_pending && tcb.ack_at.is_some());

        direct_send(&tcb, &mut state, &pool, 100);
        tcb.sync_direct_tx(&mut state, 20);
        assert!(!tcb.ack_pending && tcb.ack_at.is_none());
        assert_eq!(tcb.ack_sent, tcb.rcv_nxt);
    }

    #[test]
    fn a_direct_send_does_not_replace_a_duplicate_ack_or_a_window_update() {
        // Both are owed at an unchanged acknowledgement number.
        let (mut tcb, mut state) = established();
        let pool = ChunkPool::default();
        let mut wire = crate::tests::Wire::default();
        direct_send(&tcb, &mut state, &pool, 100);
        tcb.ack_now = true;
        tcb.dsack = Some((Seq(1), Seq(2)));
        tcb.sync_direct_tx(&mut state, 10);
        assert!(tcb.ack_now && tcb.dsack.is_some());

        tcb.output(20, &mut state, &mut wire);
        assert!(!tcb.ack_now && tcb.dsack.is_none());
    }

    #[test]
    fn refused_direct_bytes_leave_no_trace_in_the_loss_accounting() {
        let (mut tcb, mut state) = established();
        let pool = ChunkPool::default();
        direct_send(&tcb, &mut state, &pool, 2920);
        tcb.sync_direct_tx(&mut state, 10);
        assert_eq!(tcb.inflight(), 2920);
        // A timeout in between marks everything outstanding as lost.
        for sent in &mut tcb.sent {
            sent.lost = true;
            tcb.lost_bytes += sent.len();
        }

        state.transmitted = 1000;
        state.direct_refused = Some(tcb.send_base + 1000);
        tcb.sync_direct_tx(&mut state, 20);
        assert_eq!(tcb.snd_nxt, tcb.send_base + 1000);
        assert!(tcb.ack_now, "a refused segment may have carried it");
        assert_eq!((tcb.sent.len(), tcb.lost_bytes), (1, 1000));
        assert!(tcb.rto_at.is_some());

        state.transmitted = 0;
        state.direct_refused = Some(tcb.send_base);
        tcb.sync_direct_tx(&mut state, 30);
        assert_eq!((tcb.sent.len(), tcb.lost_bytes), (0, 0));
        assert_eq!(tcb.rto_at, None);
    }

    #[test]
    fn direct_tx_ack_before_output_reconciles_and_tracks_inflight() {
        let (mut tcb, mut state) = established();
        let pool = ChunkPool::default();

        // Simulate caller-side DirectTx sending 2920 bytes before Tcb::output runs.
        direct_send(&tcb, &mut state, &pool, 2920);

        // Peer ACKs the first 1460 bytes before the driver invokes Tcb::output.
        let ack_seg = TcpSegment {
            src_port: 5000,
            dst_port: 80,
            seq: tcb.rcv_nxt.0,
            ack: (tcb.send_base + 1460).0,
            flags: FLAG_ACK,
            window: 65_535,
            options: TcpOptions::default(),
            payload: &[],
        };
        let mut wakes = crate::tcp::Wakes::default();
        let mut gather = crate::attach::Gather::default();
        tcb.input(
            &ack_seg,
            crate::tcp::RecvPayload::raw(&[]),
            10_000,
            &mut state,
            &pool,
            &mut wakes,
            &mut gather,
        );

        assert!(!state.direct_pending);
        assert_eq!(tcb.snd_nxt, Seq(501) + 2920);
        assert_eq!(tcb.snd_una, Seq(501) + 1460);
        assert_eq!(tcb.send_base, Seq(501) + 1460);
        assert_eq!(tcb.max_inflight, 1460);
        assert_eq!(state.send.len(), 1460);
    }

    #[test]
    fn bbr_direct_tx_respects_pacing_budget_and_advances_clock() {
        let syn = TcpSegment {
            src_port: 5000,
            dst_port: 80,
            seq: 1000,
            ack: 0,
            flags: FLAG_SYN,
            window: 65_535,
            options: TcpOptions {
                mss: Some(1460),
                ..TcpOptions::default()
            },
            payload: &[],
        };
        let mut tcb = Tcb::passive(
            "10.0.0.1:80".parse().unwrap(),
            "10.0.0.2:5000".parse().unwrap(),
            &syn,
            TcpConfig {
                congestion: crate::cc::Congestion::Bbr,
                ..TcpConfig::default()
            },
            Seq(500),
            0,
        );
        let mut state = SharedState::default();
        state.send_base = tcb.send_base.0;
        let mut wire = crate::tests::Wire::default();
        tcb.output(0, &mut state, &mut wire);
        tcb.state = State::Established;
        tcb.snd_una = tcb.send_base;
        tcb.snd_nxt = tcb.send_base;
        tcb.snd_wnd = 65_535;
        state.established = true;

        // Initial unpaced burst (segs_out < PACING_UNPACED_SEGMENTS) is ready.
        let params = tcb.direct_tx_params(1_000);
        assert!(params.ready);
        assert_eq!(params.snd_wnd_end, (tcb.snd_una + tcb.cc.cwnd).0);

        // Once paced, high-rate BBR stays ready within PACING_TICK and advances pace_next.
        tcb.segs_out = 20;
        tcb.pace_next = 1_000 * 1000;
        let params = tcb.direct_tx_params(1_000);
        assert!(params.ready);
        let pool = ChunkPool::default();
        direct_send(&tcb, &mut state, &pool, 2920);
        tcb.sync_direct_tx(&mut state, 1_000);
        assert_eq!(tcb.segs_out, 22);
        assert!(tcb.pace_next > 1_000 * 1000);

        // When pacing clock is past now + PACING_TICK, DirectTx disables cleanly.
        tcb.pace_next = (1_000 + 2_000) * 1000;
        let blocked = tcb.direct_tx_params(1_000);
        assert!(!blocked.ready);
    }
}
