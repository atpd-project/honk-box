//! Pure stream-mux wire encoding and length-estimation helpers.

use std::collections::{BTreeMap, VecDeque};

use honk_proto_tsubasa::stream_wire::{StreamFrame, StreamPacket, StreamReportHeader};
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
