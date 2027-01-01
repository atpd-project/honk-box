//! Pure stream-mux wire encoding and length-estimation helpers.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::{Duration, Instant};

use honk_proto_tsubasa::fec::{CoeffMode, encode_repair, repair_seed};
use honk_proto_tsubasa::stream_wire::{
    StreamFrame, StreamPacket, StreamParity, StreamReportHeader, StripeStatus,
};
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};
use rand::RngExt as _;

use crate::Error;
use crate::datagram::TsubasaDatagram;
use crate::stream::TsubasaStream;

/// Reset code: remote dial failed (§10).
pub const RESET_DIAL_FAILED: u8 = 1;
/// Reset code: not given / policy refusal (§10).
pub const RESET_NOT_GIVEN: u8 = 5;
/// Reset code: no address / invalid target (§10).
pub const RESET_NO_ADDRESS: u8 = 6;

/// Reset code: still sending to a stream nobody reads any more, as mihomo has it.
pub(crate) const RESET_STOPPED: u8 = 4;

/// Accepted incoming stream or datagram flow produced by [`crate::mux::MuxDriver`].
pub enum AcceptedFlow {
    Tcp {
        target: String,
        stream: TsubasaStream,
    },
    Udp {
        target: String,
        datagram: TsubasaDatagram,
    },
}

/// Generate a random non-zero 32-bit mux token.
pub fn random_token() -> u32 {
    loop {
        let t: u32 = rand::rng().random();
        if t != 0 {
            return t;
        }
    }
}

pub(crate) struct UnackedPacket {
    pub(crate) frames: Vec<StreamFrame>,
    pub(crate) sent_at: Instant,
    pub(crate) stripe_first: Option<u64>,
}

pub(crate) struct TxStripe {
    pub(crate) first_pn: u64,
    pub(crate) last_pn: u64,
    pub(crate) sources: Vec<Vec<u8>>,
    pub(crate) next_repair_idx: u16,
    pub(crate) created: Instant,
    /// Repairs in line to be sent, and when the last one was.
    pub(crate) repairs_waiting: usize,
    pub(crate) last_extra_repair: Option<Instant>,
}

impl TxStripe {
    /// The peer no longer waits for anything sent with this stripe, so what it lacks is lost.
    /// Nothing may follow a stripe at the end of the data; `report_time` decides then.
    fn has_settled(&self, settled: u64, report_time: Duration) -> bool {
        settled > self.last_pn + u64::from(self.next_repair_idx)
            || self.created.elapsed() >= report_time
    }

    /// Put repairs in line if the peer's `status` of this stripe calls for more.
    /// Returns `true` if the stripe had none waiting before.
    pub(crate) fn ask_repairs(
        &mut self,
        status: &StripeStatus,
        settled: u64,
        report_time: Duration,
        loss_rate: Option<f64>,
    ) -> bool {
        let missing = (self.sources.len()).saturating_sub(status.packets + status.repairs);
        let needed = stripe_reactive_repairs(loss_rate, missing);
        self.repairs_waiting = self.repairs_waiting.min(needed); // Some may have arrived late.
        let asked = self.repairs_waiting > 0
            || self
                .last_extra_repair
                .is_some_and(|t| t.elapsed() < report_time);
        if missing == 0 || asked || !self.has_settled(settled, report_time) {
            return false;
        }
        self.repairs_waiting = needed;
        true
    }
}

pub(crate) fn build_repair_packet(
    token: u32,
    pn: u64,
    base: u64,
    stripe: &TxStripe,
    idx: u16,
    refs: &[&[u8]],
) -> Result<OuterPacket, Error> {
    let seed = repair_seed(0, u32::from(idx));
    let pkt = StreamPacket {
        report: None,
        number: Some(pn),
        base,
        frames: Vec::new(),
        membership: None,
        parity: Some(StreamParity {
            first: stripe.first_pn,
            span: stripe.last_pn.saturating_sub(stripe.first_pn),
            count: stripe.sources.len(),
            seed,
            coded: encode_repair(refs, seed, CoeffMode::Splitmix),
            whole: true,
            brief: false,
            compact_index: Some(idx),
        }),
    };
    Ok(OuterPacket::new(OuterFrame::Stream {
        token,
        packet: pkt.encode(false)?,
    }))
}

pub(crate) fn encode_report_only(
    token: u32,
    report: StreamReportHeader,
) -> Result<OuterPacket, Error> {
    let pkt = StreamPacket {
        report: Some(report),
        number: None,
        base: 0,
        frames: Vec::new(),
        membership: None,
        parity: None,
    };
    Ok(OuterPacket::new(OuterFrame::Stream {
        token,
        packet: pkt.encode(false)?,
    }))
}

/// Room for all headers in front of the data of a packet, or of parity over it.
pub(crate) const DATA_HEADERS: usize = 50;

/// How much data fits into a packet with `room` bytes of plaintext.
pub(crate) fn chunk_for(room: usize) -> usize {
    room.saturating_sub(DATA_HEADERS).clamp(256, 1360)
}

/// Shorten stream data to `chunk` bytes; returns the rest.
pub(crate) fn cut_frame(frame: &mut StreamFrame, chunk: usize) -> Option<StreamFrame> {
    let StreamFrame::Stream {
        id,
        offset,
        fin,
        data,
    } = frame
    else {
        return None;
    };
    (data.len() > chunk).then(|| StreamFrame::Stream {
        id: *id,
        offset: *offset + chunk as u64,
        fin: std::mem::take(fin),
        data: data.split_off(chunk),
    })
}

pub(crate) fn frame_approx_len(frame: &StreamFrame) -> usize {
    match frame {
        StreamFrame::Stream { data, .. } => 16 + data.len(),
        StreamFrame::Datagram { data, .. } => 12 + data.len(),
        StreamFrame::Open { target, .. } => 8 + target.len(),
        _ => 16,
    }
}

/// Remove the streams that `frames` carry data or a FIN of.
pub(crate) fn remove_sending<'a, T>(
    streams: &mut BTreeMap<u64, T>,
    frames: impl Iterator<Item = &'a StreamFrame>,
) {
    for frame in frames {
        if streams.is_empty() {
            return;
        }
        if let StreamFrame::Stream { id, .. } = frame {
            streams.remove(id);
        }
    }
}

/// Queue the RESET of UDP flow `id` right behind its datagrams: the peer drops what comes later.
pub(crate) fn queue_udp_reset(queue: &mut VecDeque<StreamFrame>, id: u64, reset: StreamFrame) {
    let last = queue
        .iter()
        .rposition(|f| matches!(f, StreamFrame::Datagram { id: sent, .. } if *sent == id));
    queue.insert(last.map_or(0, |at| at + 1), reset);
}

/// Numerically stable `P(X >= need)` for `X ~ Binomial(n, p_deliver)`.
pub(crate) fn binomial_at_least(n: usize, need: usize, p_deliver: f64) -> f64 {
    if need == 0 {
        return 1.0;
    }
    if need > n || p_deliver <= 0.0 {
        return 0.0;
    }
    if p_deliver >= 1.0 {
        return 1.0;
    }
    let mode = ((((n + 1) as f64) * p_deliver).floor() as usize).min(n);
    let mut row = vec![0.0f64; n + 1];
    row[mode] = 1.0;
    let odds = p_deliver / (1.0 - p_deliver);
    for k in (mode + 1)..=n {
        row[k] = row[k - 1] * ((n - k + 1) as f64 / k as f64) * odds;
    }
    for k in (0..mode).rev() {
        row[k] = row[k + 1] * ((k + 1) as f64 / (n - k) as f64) / odds;
    }
    let total: f64 = row.iter().sum();
    if total <= 0.0 {
        return 0.0;
    }
    let good: f64 = row[need..=n].iter().sum();
    (good / total).clamp(0.0, 1.0)
}

pub(crate) fn stripe_proactive_repairs(
    tx_loss_rate: Option<f64>,
    count: usize,
    is_tail: bool,
) -> usize {
    if count == 0 {
        return 0;
    }
    if let Some(loss) = tx_loss_rate
        && loss < 0.005
    {
        return 1;
    }
    let p = tx_loss_rate.unwrap_or(0.05).clamp(0.005, 0.35);
    let target = if is_tail { 0.995 } else { 0.85 };
    let cap = if is_tail { count.max(8) } else { count.max(4) };
    let max_r = (count.max(4) * 2).min(64).min(cap);
    let min_r = if tx_loss_rate.is_none() && count >= 4 {
        2
    } else {
        1
    };
    for r in min_r..=max_r {
        if binomial_at_least(count + r, count, 1.0 - p) >= target {
            return r;
        }
    }
    max_r
}

fn stripe_reactive_repairs(tx_loss_rate: Option<f64>, missing: usize) -> usize {
    if missing == 0 {
        return 0;
    }
    let p = tx_loss_rate.unwrap_or(0.05).clamp(0.005, 0.35);
    let max_r = missing * 2 + 2;
    for r in missing..=max_r {
        if binomial_at_least(r, missing, 1.0 - p) >= 0.97 {
            return r;
        }
    }
    max_r
}

pub(crate) struct RxStripe {
    pub(crate) sources: HashMap<usize, Vec<u8>>,
    pub(crate) repairs: Vec<(u32, Vec<u8>)>,
    pub(crate) count: Option<usize>,
    pub(crate) span: u64,
    pub(crate) whole_coding: bool,
    pub(crate) complete: bool,
    pub(crate) reported_complete: u8,
    pub(crate) created: Instant,
}

impl RxStripe {
    pub(crate) fn new(count: Option<usize>, span: u64, whole_coding: bool) -> Self {
        Self {
            sources: HashMap::new(),
            repairs: Vec::new(),
            count,
            span,
            whole_coding,
            complete: false,
            reported_complete: 0,
            created: Instant::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stripe_still_on_its_way_is_not_repaired() {
        let report_time = Duration::from_millis(150);
        let mut stripe = TxStripe {
            first_pn: 10,
            last_pn: 19,
            sources: Vec::new(),
            next_repair_idx: 2,
            created: Instant::now(),
            repairs_waiting: 0,
            last_extra_repair: None,
        };
        // Packets 10 to 19 and the repairs 20 and 21.
        assert!(!stripe.has_settled(21, report_time));
        assert!(stripe.has_settled(22, report_time));
        stripe.created -= report_time;
        assert!(stripe.has_settled(12, report_time), "nothing may follow it");
    }

    #[test]
    fn repairs_are_asked_for_once_per_report_time() {
        let report_time = Duration::from_millis(150);
        let mut stripe = TxStripe {
            first_pn: 10,
            last_pn: 17,
            sources: vec![Vec::new(); 8],
            next_repair_idx: 2,
            created: Instant::now(),
            repairs_waiting: 0,
            last_extra_repair: None,
        };
        let status = |packets| StripeStatus {
            first: 10,
            packets,
            repairs: 1,
            whole: false,
        };
        assert!(
            !stripe.ask_repairs(&status(5), 19, report_time, None),
            "on its way"
        );
        assert!(
            !stripe.ask_repairs(&status(7), 20, report_time, None),
            "enough"
        );
        assert!(stripe.ask_repairs(&status(5), 20, report_time, None));
        assert!(stripe.repairs_waiting >= 2);
        assert!(
            !stripe.ask_repairs(&status(5), 20, report_time, None),
            "in line"
        );
        assert!(stripe.repairs_waiting >= 2);
        assert!(
            !stripe.ask_repairs(&status(7), 20, report_time, None),
            "came late"
        );
        assert_eq!(stripe.repairs_waiting, 0);
        stripe.last_extra_repair = Some(Instant::now());
        assert!(
            !stripe.ask_repairs(&status(5), 20, report_time, None),
            "just sent"
        );
        stripe.last_extra_repair = Some(Instant::now() - report_time);
        assert!(stripe.ask_repairs(&status(5), 20, report_time, None));
    }

    #[test]
    fn binomial_proactive_and_tail_repair_counts() {
        // Bulk 24-packet stripes targeting bulkChance = 0.85.
        assert_eq!(stripe_proactive_repairs(Some(0.05), 24, false), 2);
        assert_eq!(stripe_proactive_repairs(Some(0.10), 24, false), 4);
        assert_eq!(stripe_proactive_repairs(Some(0.20), 24, false), 9);
        assert_eq!(stripe_proactive_repairs(Some(0.30), 24, false), 14);
        // Bulk 48-packet stripes targeting bulkChance = 0.85.
        assert_eq!(stripe_proactive_repairs(Some(0.05), 48, false), 4);
        assert_eq!(stripe_proactive_repairs(Some(0.10), 48, false), 8);
        assert_eq!(stripe_proactive_repairs(Some(0.20), 48, false), 16);
        assert_eq!(stripe_proactive_repairs(Some(0.30), 48, false), 26);
        assert!(stripe_proactive_repairs(None, 8, false) >= 2);

        // Tail stripes (count 1 or 2) at 30% loss target tailChance = 0.995 (>= 3 repairs).
        let r1 = stripe_proactive_repairs(Some(0.30), 1, true);
        let r2 = stripe_proactive_repairs(Some(0.30), 2, true);
        assert!(r1 >= 3 && binomial_at_least(1 + r1, 1, 0.70) >= 0.995);
        assert!(r2 >= 3 && binomial_at_least(2 + r2, 2, 0.70) >= 0.995);

        // Reactive top-up targets repairChance = 0.97.
        let rr = stripe_reactive_repairs(Some(0.30), 2);
        assert!((4..=8).contains(&rr));
        let rr = stripe_reactive_repairs(Some(0.20), 12);
        assert!(binomial_at_least(rr, 12, 0.80) >= 0.97, "{rr}");
        let full = stripe_proactive_repairs(Some(0.20), 48, true);
        assert!(binomial_at_least(48 + full, 48, 0.80) >= 0.995, "{full}");
    }
}
