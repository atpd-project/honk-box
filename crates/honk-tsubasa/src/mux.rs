//! Shared `StreamMux` (Client & Server) for Tsubasa v2 `-streams` multiplexing,
//! `MAXDATA` flow control, stripe-level FEC (`MEMBER`/`LREPAIR`), `TALLY`/`SEEN`
//! loss reporting, reliable retransmission, and §5.13 / `0x0A` UDP datagrams.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use honk_proto_tsubasa::crypto::{PACKET_NUMBER_LIMIT, Role};
use honk_proto_tsubasa::fec::{CoeffMode, FecBlock, encode_repair, repair_seed};
use honk_proto_tsubasa::stream_wire::{
    MAX_STRIPE_SIZE, StreamFrame, StreamPacket, StreamParity, StreamReportHeader, StreamTally,
    StripeMembership, StripeStatus, prepend_report_header, strip_report_prefix,
};
use honk_proto_tsubasa::wire::{
    OuterFrame, OuterPacket, decode_stream_datagram_in_data, encode_stream_datagram_in_data,
};
use parking_lot::Mutex;
use tokio::sync::{Notify, mpsc};

use crate::Error;
use crate::conn_window::{ConnRecvWindow, ConnSendWindow};
use crate::datagram::{DatagramReassembler, TsubasaDatagram};
pub use crate::mux_wire::{
    AcceptedFlow, RESET_DIAL_FAILED, RESET_NO_ADDRESS, RESET_NOT_GIVEN, random_token,
};
use crate::mux_wire::{
    RESET_STOPPED, encode_report_only, frame_approx_len, queue_udp_reset, remove_sending,
};
use crate::resend::ResendTimer;
use crate::stream::{StreamState, TsubasaStream};

const STRIPE_MAX_PACKETS: usize = 8;
const STRIPE_FLUSH_DELAY: Duration = Duration::from_millis(8);
const TALLY_INTERVAL: Duration = Duration::from_millis(20);
const GAP_SETTLE_WAIT: Duration = Duration::from_millis(25);
const MAX_HIGH_MARKS: usize = 4096;
const MAX_IN_FLIGHT: usize = 64;
const MAX_TX_BURST: usize = 24;
const MAX_RECENT_TX_STRIPES: usize = 64;
const MAX_RX_STRIPES: usize = 128;
const MAX_EARLY_TCP_STREAMS: usize = 64;
const MAX_EARLY_DGRAM_STREAMS: usize = 16;
const MAX_EARLY_DGRAMS_PER_STREAM: usize = 8;

/// Internal commands sent from [`TsubasaStream`] / [`TsubasaDatagram`] / [`StreamMux`] handles
/// to the owning [`MuxDriver`].
pub(crate) enum MuxCommand {
    OpenTcp {
        id: u64,
        target: String,
        state: Arc<Mutex<StreamState>>,
    },
    OpenUdp {
        id: u64,
        target: String,
        rx_tx: mpsc::UnboundedSender<Result<Bytes, Error>>,
        closed: Arc<AtomicBool>,
    },
    StreamData {
        id: u64,
        offset: u64,
        data: Bytes,
        fin: bool,
    },
    SendDatagram {
        id: u64,
        payload: Bytes,
    },
    Consumed {
        id: u64,
        bytes: u64,
        stream_max: Option<u64>,
    },
    Reset {
        id: u64,
        code: u8,
    },
    Ping,
    Close,
}

/// Cloneable handle to a session's [`StreamMux`] for opening TCP streams and UDP flows.
#[derive(Clone)]
pub struct StreamMux {
    token: u32,
    next_stream_id: Arc<AtomicU64>,
    stream_window: u64,
    max_stream_chunk: usize,
    max_dgram_chunk: usize,
    conn_window: Arc<ConnSendWindow>,
    cmd_tx: mpsc::UnboundedSender<MuxCommand>,
    wake: Arc<Notify>,
    closed: Arc<AtomicBool>,
}

impl std::fmt::Debug for StreamMux {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StreamMux")
            .field("token", &self.token)
            .field("closed", &self.closed.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

impl StreamMux {
    /// Create a matched `(StreamMux, MuxDriver)` pair for a session.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        role: Role,
        token: u32,
        mtu: u16,
        fec: bool,
        use_datagram_packet: bool,
        stream_window: u64,
        conn_window_size: u64,
        accept_tx: Option<mpsc::UnboundedSender<AcceptedFlow>>,
    ) -> (Self, MuxDriver) {
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let wake = Arc::new(Notify::new());
        let closed = Arc::new(AtomicBool::new(false));
        let conn_window = Arc::new(ConnSendWindow::new(conn_window_size));

        let initial_id = match role {
            Role::Initiator => 1,
            Role::Responder => 2,
        };
        let max_stream_chunk = usize::from(mtu).saturating_sub(112).clamp(256, 1280);
        let max_dgram_chunk = usize::from(mtu).saturating_sub(104).clamp(256, 1280);

        let handle = Self {
            token,
            next_stream_id: Arc::new(AtomicU64::new(initial_id)),
            stream_window,
            max_stream_chunk,
            max_dgram_chunk,
            conn_window: Arc::clone(&conn_window),
            cmd_tx: cmd_tx.clone(),
            wake: Arc::clone(&wake),
            closed: Arc::clone(&closed),
        };

        let driver = MuxDriver {
            token,
            fec,
            use_datagram_packet,
            stream_window,
            max_stream_chunk,
            max_dgram_chunk,
            conn_window,
            conn_recv: ConnRecvWindow::new(conn_window_size),
            cmd_tx,
            cmd_rx,
            wake,
            closed,
            accept_tx,
            tcp_streams: HashMap::new(),
            early_tcp_streams: BTreeMap::new(),
            udp_streams: HashMap::new(),
            unwanted: BTreeSet::new(),
            ending: BTreeSet::new(),
            check_ending: false,
            pending_early_dgrams: HashMap::new(),
            tx_next_pn: 1,
            tx_dgram_seq: 0,
            unacked: BTreeMap::new(),
            resend: ResendTimer::default(),
            pending_control: VecDeque::from([StreamFrame::Windows {
                id: stream_window,
                window: conn_window_size,
            }]),
            pending_data: VecDeque::new(),
            pending_outer_dgrams: VecDeque::new(),
            current_stripe: None,
            recent_tx_stripes: BTreeMap::new(),
            rx_largest: 0,
            rx_next: 1,
            rx_settled: 1,
            rx_peer_base: 1,
            rx_high_marks: VecDeque::new(),
            rx_received: BTreeSet::new(),
            rx_stripes: BTreeMap::new(),
            rx_dirty_count: 0,
            last_tally_sent: Instant::now(),
            tally_sent: false,
            fec_recovered_packets: 0,
            gone_sent: false,
        };

        (handle, driver)
    }

    /// Multiplexer session token (`u32`).
    #[inline]
    pub fn token(&self) -> u32 {
        self.token
    }

    /// True if the multiplexer has been closed.
    #[inline]
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    /// Open a multiplexed reliable TCP stream to `target` (`"host:port"`).
    pub fn open_tcp(&self, target: &str) -> Result<TsubasaStream, Error> {
        if self.is_closed() {
            return Err(Error::Closed);
        }
        let id = self.next_stream_id.fetch_add(2, Ordering::Relaxed);
        let state = Arc::new(Mutex::new(StreamState::new(self.stream_window)));
        self.cmd_tx
            .send(MuxCommand::OpenTcp {
                id,
                target: target.to_string(),
                state: Arc::clone(&state),
            })
            .map_err(|_| Error::Closed)?;
        self.wake.notify_one();

        Ok(TsubasaStream {
            id,
            state,
            conn_window: Arc::clone(&self.conn_window),
            cmd_tx: self.cmd_tx.clone(),
            wake: Arc::clone(&self.wake),
            max_chunk: self.max_stream_chunk,
        })
    }

    /// Open a multiplexed UDP datagram flow to `target` (`"host:port"`).
    /// Wire `OPEN` target is formatted as `"udp:{target}"`.
    pub fn open_udp(&self, target: &str) -> Result<TsubasaDatagram, Error> {
        if self.is_closed() {
            return Err(Error::Closed);
        }
        let id = self.next_stream_id.fetch_add(2, Ordering::Relaxed);
        let (rx_tx, rx_rx) = mpsc::unbounded_channel();
        let closed = Arc::new(AtomicBool::new(false));
        let wire_target = if target.starts_with("udp:") {
            target.to_string()
        } else {
            format!("udp:{target}")
        };
        self.cmd_tx
            .send(MuxCommand::OpenUdp {
                id,
                target: wire_target,
                rx_tx,
                closed: Arc::clone(&closed),
            })
            .map_err(|_| Error::Closed)?;
        self.wake.notify_one();

        Ok(TsubasaDatagram {
            id,
            max_chunk: self.max_dgram_chunk,
            next_frag_id: AtomicU8::new(1),
            cmd_tx: self.cmd_tx.clone(),
            wake: Arc::clone(&self.wake),
            rx: tokio::sync::Mutex::new(rx_rx),
            closed,
        })
    }

    /// Queue a `PING` frame inside the mux.
    pub fn ping(&self) {
        let _ = self.cmd_tx.send(MuxCommand::Ping);
        self.wake.notify_one();
    }

    /// Close the multiplexer and all active streams.
    pub fn close(&self) {
        if !self.closed.swap(true, Ordering::AcqRel) {
            let _ = self.cmd_tx.send(MuxCommand::Close);
            self.wake.notify_one();
        }
    }
}

struct UdpStreamEntry {
    tx: mpsc::UnboundedSender<Result<Bytes, Error>>,
    closed: Arc<AtomicBool>,
    reassembler: DatagramReassembler,
}

struct UnackedPacket {
    frames: Vec<StreamFrame>,
    sent_at: Instant,
    stripe_first: Option<u64>,
}

struct TxStripe {
    first_pn: u64,
    last_pn: u64,
    sources: Vec<Vec<u8>>,
    next_repair_idx: u16,
    created: Instant,
    last_extra_repair: Instant,
}

struct RxStripe {
    sources: HashMap<usize, Vec<u8>>,
    repairs: Vec<(u32, Vec<u8>)>,
    count: Option<usize>,
    span: u64,
    whole_coding: bool,
    complete: bool,
    created: Instant,
}

/// State machine driving a [`StreamMux`] inside a client or server session loop.
pub struct MuxDriver {
    token: u32,
    fec: bool,
    use_datagram_packet: bool,
    stream_window: u64,
    max_stream_chunk: usize,
    max_dgram_chunk: usize,
    conn_window: Arc<ConnSendWindow>,
    conn_recv: ConnRecvWindow,
    cmd_tx: mpsc::UnboundedSender<MuxCommand>,
    cmd_rx: mpsc::UnboundedReceiver<MuxCommand>,
    wake: Arc<Notify>,
    closed: Arc<AtomicBool>,
    accept_tx: Option<mpsc::UnboundedSender<AcceptedFlow>>,
    tcp_streams: HashMap<u64, Arc<Mutex<StreamState>>>,
    udp_streams: HashMap<u64, UdpStreamEntry>,
    /// Dropped TCP streams the peer still sends to.
    unwanted: BTreeSet<u64>,
    /// Streams whose FIN is queued or sent.
    ending: BTreeSet<u64>,
    /// Something happened that can complete a stream in `ending`.
    check_ending: bool,
    /// TCP streams whose data overtook their `OPEN`. The data is already acknowledged, so the
    /// peer will not send it again.
    early_tcp_streams: BTreeMap<u64, StreamState>,
    /// Bounded buffer for §5.13 `OuterFrame::Data` datagrams arriving before their `OPEN` frame.
    pending_early_dgrams: HashMap<u64, Vec<Vec<u8>>>,
    tx_next_pn: u64,
    tx_dgram_seq: u32,
    unacked: BTreeMap<u64, UnackedPacket>,
    resend: ResendTimer,
    pending_control: VecDeque<StreamFrame>,
    pending_data: VecDeque<StreamFrame>,
    pending_outer_dgrams: VecDeque<OuterPacket>,
    current_stripe: Option<TxStripe>,
    recent_tx_stripes: BTreeMap<u64, TxStripe>,
    rx_largest: u64,
    rx_next: u64,
    rx_settled: u64,
    rx_peer_base: u64,
    rx_high_marks: VecDeque<(u64, Instant)>,
    rx_received: BTreeSet<u64>,
    rx_stripes: BTreeMap<u64, RxStripe>,
    rx_dirty_count: usize,
    last_tally_sent: Instant,
    tally_sent: bool,
    fec_recovered_packets: u64,
    gone_sent: bool,
}

impl MuxDriver {
    /// Wakeup notifier triggered whenever a stream/datagram queues a command.
    pub fn wake_notifier(&self) -> Arc<Notify> {
        Arc::clone(&self.wake)
    }

    /// True if the mux has been closed locally or by peer `GONE`.
    #[inline]
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    /// Number of stream packets recovered via stripe FEC (for diagnostics & tests).
    #[inline]
    pub fn fec_recovered_packets(&self) -> u64 {
        self.fec_recovered_packets
    }

    /// Current mux token (learned from peer on server if initialized to 0).
    #[inline]
    pub fn token(&self) -> u32 {
        self.token
    }

    /// TCP streams that have not ended in both directions yet.
    pub fn open_tcp_streams(&self) -> usize {
        self.tcp_streams.len()
    }

    /// Drain incoming commands from [`TsubasaStream`] / [`TsubasaDatagram`] handles.
    pub fn drain_commands(&mut self) {
        while let Ok(cmd) = self.cmd_rx.try_recv() {
            match cmd {
                MuxCommand::OpenTcp { id, target, state } => {
                    self.tcp_streams.insert(id, state);
                    self.pending_control.push_back(StreamFrame::Open {
                        id,
                        target: target.into_bytes(),
                    });
                    self.pending_control.push_back(StreamFrame::MaxData {
                        id: 0,
                        max: self.conn_recv.advertised(),
                    });
                    self.pending_control.push_back(StreamFrame::MaxData {
                        id,
                        max: self.stream_window,
                    });
                }
                MuxCommand::OpenUdp {
                    id,
                    target,
                    rx_tx,
                    closed,
                } => {
                    self.udp_streams.insert(
                        id,
                        UdpStreamEntry {
                            tx: rx_tx,
                            closed,
                            reassembler: DatagramReassembler::default(),
                        },
                    );
                    self.pending_control.push_back(StreamFrame::Open {
                        id,
                        target: target.into_bytes(),
                    });
                }
                MuxCommand::StreamData {
                    id,
                    offset,
                    data,
                    fin,
                } => {
                    if fin && self.tcp_streams.contains_key(&id) {
                        self.ending.insert(id);
                        self.check_ending = true;
                    }
                    self.pending_data.push_back(StreamFrame::Stream {
                        id,
                        offset,
                        fin,
                        data: data.to_vec(),
                    });
                }
                MuxCommand::SendDatagram { id, payload } => {
                    if self.use_datagram_packet && self.token != 0 {
                        let seq = self.tx_dgram_seq;
                        self.tx_dgram_seq = self.tx_dgram_seq.wrapping_add(1);
                        let body = encode_stream_datagram_in_data(self.token, id, &payload);
                        self.pending_outer_dgrams
                            .push_back(OuterPacket::new(OuterFrame::Data { seq, data: body }));
                    } else {
                        self.pending_data.push_back(StreamFrame::Datagram {
                            id,
                            data: payload.to_vec(),
                        });
                    }
                }
                MuxCommand::Consumed {
                    id,
                    bytes,
                    stream_max,
                } => {
                    if let Some(max) = stream_max {
                        self.pending_control
                            .push_back(StreamFrame::MaxData { id, max });
                    }
                    self.give_back(bytes);
                    self.check_ending |= self.ending.contains(&id);
                }
                MuxCommand::Reset { id, code } => {
                    let st = self.remove_tcp_stream(id);
                    self.conn_recv
                        .retire(id, st.map_or(0, |st| st.lock().recv_high));
                    let reset = StreamFrame::Reset { id, code };
                    if let Some(u) = self.udp_streams.remove(&id) {
                        u.closed.store(true, Ordering::Release);
                        queue_udp_reset(&mut self.pending_data, id, reset);
                    } else {
                        self.pending_control.push_back(reset);
                    }
                }
                MuxCommand::Ping => {
                    self.pending_control.push_back(StreamFrame::Ping);
                }
                MuxCommand::Close => {
                    self.shutdown_all();
                }
            }
        }
    }

    /// Return `bytes` nobody has to pay for any more to the connection window.
    fn give_back(&mut self, bytes: u64) {
        if let Some(max) = self.conn_recv.consume(bytes) {
            self.pending_control
                .push_back(StreamFrame::MaxData { id: 0, max });
        }
    }

    /// Process an incoming outer packet belonging to this mux.
    pub fn on_outer_packet(&mut self, pkt: OuterPacket) -> Result<(), Error> {
        match pkt.frame {
            OuterFrame::Stream { token, packet } => {
                if self.token == 0 {
                    self.token = token;
                } else if token != self.token {
                    return Ok(());
                }
                self.on_stream_packet(&packet)
            }
            OuterFrame::ShortStream { token_lo, packet } => {
                if self.token != 0 && (self.token as u8) != token_lo {
                    return Ok(());
                }
                self.on_stream_packet(&packet)
            }
            OuterFrame::Data { data, .. } | OuterFrame::ShortData { data, .. } => {
                if let Ok((token, stream_id, dgram_bytes)) = decode_stream_datagram_in_data(&data) {
                    if self.token == 0 {
                        self.token = token;
                    } else if token != self.token {
                        return Ok(());
                    }
                    self.deliver_datagram(stream_id, dgram_bytes);
                }
                Ok(())
            }
            // shortcut: FECREPAIR and FRAG are ignored, so a lost source stays lost; decode
            // them when outer datagram recovery is needed.
            OuterFrame::FecData { inner, .. } | OuterFrame::ShortFecData { inner, .. } => {
                match OuterPacket::decode(&inner) {
                    Ok(source)
                        if matches!(
                            source.frame,
                            OuterFrame::Data { .. } | OuterFrame::ShortData { .. }
                        ) =>
                    {
                        self.on_outer_packet(source)
                    }
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    }

    /// Produce all ready outgoing [`OuterPacket`]s (data, FEC repairs, retransmits,
    /// `TALLY` reports, and §5.13 UDP datagrams).
    pub fn poll_outbound(&mut self) -> Result<Vec<OuterPacket>, Error> {
        self.drain_commands();

        let mut out = Vec::new();

        // 0. If closed and GONE hasn't been sent yet, send a report-only GONE packet.
        if self.is_closed() {
            if !self.gone_sent && self.token != 0 {
                self.gone_sent = true;
                out.push(encode_report_only(
                    self.token,
                    StreamReportHeader {
                        tally: None,
                        seen: None,
                        gone: true,
                        copied: false,
                    },
                )?);
            }
            return Ok(out);
        }

        // 1. Check RTO retransmissions.
        self.check_retransmits();
        self.end_streams();

        // 2. Emit queued control frames first (OPEN/MAXDATA/RESET must precede datagrams/data).
        while self.token != 0 && !self.pending_control.is_empty() && out.len() < MAX_TX_BURST {
            let mut batch = Vec::new();
            let mut approx_bytes = 0usize;
            while let Some(frame) = self.pending_control.front() {
                let sz = frame_approx_len(frame);
                if !batch.is_empty() && approx_bytes + sz > self.max_stream_chunk {
                    break;
                }
                approx_bytes += sz;
                batch.push(self.pending_control.pop_front().expect("front"));
            }
            self.emit_numbered_packet(batch, true, &mut out)?;
        }

        // 3. Drain §5.13 outer DATA datagrams (after control frames so OPEN arrives first).
        while out.len() < MAX_TX_BURST {
            let Some(dpkt) = self.pending_outer_dgrams.pop_front() else {
                break;
            };
            out.push(dpkt);
        }

        // 4. Emit queued data frames within in-flight & burst windows.
        while !self.pending_data.is_empty()
            && self.unacked.len() < MAX_IN_FLIGHT
            && out.len() < MAX_TX_BURST
        {
            let frame = self.pending_data.pop_front().expect("front");
            let reliable = !matches!(frame, StreamFrame::Datagram { .. });
            self.emit_numbered_packet(vec![frame], reliable, &mut out)?;
        }

        // If more ready work remains, re-notify wake so the event loop interleaves recv & send.
        // Control frames wait for the token; waking for them earlier spins the loop.
        if (self.token != 0 && !self.pending_control.is_empty())
            || !self.pending_outer_dgrams.is_empty()
            || (!self.pending_data.is_empty() && self.unacked.len() < MAX_IN_FLIGHT)
        {
            self.wake.notify_one();
        }

        // 5. Flush open FEC stripe if aged past STRIPE_FLUSH_DELAY.
        if let Some(stripe) = &self.current_stripe
            && stripe.created.elapsed() >= STRIPE_FLUSH_DELAY
        {
            self.flush_current_stripe(&mut out)?;
        }

        // 6. Advance loss-declaration watermark and send standalone TALLY report if needed.
        self.expire_rx_settled();
        if self.should_send_report() && self.token != 0 {
            let report = self.build_report_header();
            out.push(encode_report_only(self.token, report)?);
        }

        Ok(out)
    }

    /// True once after a `TALLY` was built: the path report must go with it.
    pub fn take_tally_sent(&mut self) -> bool {
        std::mem::take(&mut self.tally_sent)
    }

    /// Tear down the mux and wake all waiting streams/datagrams.
    pub fn shutdown_all(&mut self) {
        self.closed.store(true, Ordering::Release);
        self.conn_window.close();
        for (_, st) in self.tcp_streams.drain() {
            st.lock().on_mux_closed();
        }
        for (_, u) in self.udp_streams.drain() {
            u.closed.store(true, Ordering::Release);
            let _ = u.tx.send(Err(Error::Closed));
        }
        self.pending_early_dgrams.clear();
        self.early_tcp_streams.clear();
    }

    fn on_stream_packet(&mut self, raw: &[u8]) -> Result<(), Error> {
        let pkt = StreamPacket::decode(raw)?;

        // Process report header (TALLY / SEEN / GONE).
        if let Some(report) = pkt.report {
            self.on_report(report);
        }

        let Some(pn) = pkt.number else {
            return Ok(());
        };
        // Explicit v314.03 DoS guard (also enforced in StreamPacket::decode).
        if pn == 0 || pn == u64::MAX || pn >= PACKET_NUMBER_LIMIT {
            return Err(honk_proto_tsubasa::Error::Malformed("invalid stream pn").into());
        }

        // Track peer watermark (first packet of the oldest stripe peer still keeps)
        // and prune retired RX stripes so TALLY reports always reflect active stripes.
        if pkt.base > self.rx_peer_base {
            self.rx_peer_base = pkt.base;
            self.rx_stripes
                .retain(|&first, _| first >= self.rx_peer_base);
        }

        // Advance rx_next / rx_settled to at least pkt.base (the sender's watermark:
        // any packet number below pkt.base has been retired/retransmitted by the
        // sender and will never arrive, so neither next nor settled may stall behind it).
        if pkt.base > self.rx_next {
            self.rx_next = pkt.base;
            self.rx_received.retain(|&p| p >= self.rx_next);
            while self.rx_received.remove(&self.rx_next) {
                self.rx_next += 1;
            }
            if self.rx_next > self.rx_settled {
                self.rx_settled = self.rx_next;
            }
        }
        if pkt.base > self.rx_settled {
            self.rx_settled = pkt.base;
        }

        let is_new = self.record_rx_pn(pn, true);

        // Deliver frames if this pn wasn't already processed (or recovered via FEC).
        if is_new && !pkt.frames.is_empty() {
            self.deliver_frames(pkt.frames.clone());
        }

        // Record exact raw packet body (after optional 0x00 report prefix) for FEC recovery.
        if let Some(m) = pkt.membership {
            let raw_body = strip_report_prefix(raw)?;
            self.prune_rx_stripes();
            let entry = self.rx_stripes.entry(m.first).or_insert_with(|| RxStripe {
                sources: HashMap::new(),
                repairs: Vec::new(),
                count: None,
                span: 0,
                whole_coding: true,
                complete: false,
                created: Instant::now(),
            });
            entry
                .sources
                .entry(m.index)
                .or_insert_with(|| raw_body.to_vec());
            self.try_decode_rx_stripe(m.first);
        }

        // Record parity repair and attempt stripe recovery.
        if let Some(p) = pkt.parity {
            self.prune_rx_stripes();
            let entry = self.rx_stripes.entry(p.first).or_insert_with(|| RxStripe {
                sources: HashMap::new(),
                repairs: Vec::new(),
                count: Some(p.count),
                span: p.span,
                whole_coding: p.whole,
                complete: false,
                created: Instant::now(),
            });
            if entry.whole_coding
                && !p.whole
                && !p.brief
                && entry.count == Some(p.count)
                && entry.span == p.span
            {
                entry.repairs.clear();
                entry.whole_coding = false;
            }
            if entry.count.is_none() {
                entry.count = Some(p.count);
                entry.span = p.span;
                entry.whole_coding = p.whole;
            }
            if entry.count == Some(p.count)
                && entry.span == p.span
                && entry.whole_coding == p.whole
                && !entry.complete
                && !entry.repairs.iter().any(|(seed, _)| *seed == p.seed)
            {
                entry.repairs.push((p.seed, p.coded));
                self.try_decode_rx_stripe(p.first);
            }
        }

        Ok(())
    }

    fn try_decode_rx_stripe(&mut self, first: u64) {
        let recovered_raw: Vec<Vec<u8>> = {
            let Some(stripe) = self.rx_stripes.get_mut(&first) else {
                return;
            };
            if stripe.complete {
                return;
            }
            let Some(k) = stripe.count else {
                return;
            };
            if k == 0 || k > MAX_STRIPE_SIZE {
                return;
            }
            let missing = k.saturating_sub(stripe.sources.len());
            if missing == 0 {
                stripe.complete = true;
                return;
            }
            let needed_repairs = if stripe.whole_coding {
                missing
            } else {
                2 * missing
            };
            if stripe.repairs.len() < needed_repairs {
                return;
            }

            if stripe.whole_coding {
                let mut block = FecBlock::new(k, CoeffMode::Splitmix);
                for (&idx, data) in &stripe.sources {
                    if block.add_source(idx, data.clone()).is_err() {
                        return;
                    }
                }
                for (seed, coded) in &stripe.repairs {
                    if block.add_repair(*seed, coded.clone()).is_err() {
                        return;
                    }
                }
                match block.try_decode() {
                    Ok(true) => {
                        stripe.complete = true;
                        let mut newly_recovered = Vec::new();
                        for (idx, slot) in block.sources().iter().enumerate() {
                            if !stripe.sources.contains_key(&idx)
                                && let Some(bytes) = slot
                            {
                                stripe.sources.insert(idx, bytes.clone());
                                newly_recovered.push(bytes.clone());
                            }
                        }
                        newly_recovered
                    }
                    _ => Vec::new(),
                }
            } else {
                // 2-halves mode (matching upstream tsubasa / mihomo halves()):
                // each source packet is split at mid = (len + 1) / 2 into 2 symbols.
                let mut block = FecBlock::new(2 * k, CoeffMode::Splitmix);
                for (&idx, data) in &stripe.sources {
                    let mid = data.len().div_ceil(2);
                    if block.add_source(2 * idx, data[..mid].to_vec()).is_err()
                        || block.add_source(2 * idx + 1, data[mid..].to_vec()).is_err()
                    {
                        return;
                    }
                }
                for (seed, coded) in &stripe.repairs {
                    if block.add_repair(*seed, coded.clone()).is_err() {
                        return;
                    }
                }
                match block.try_decode() {
                    Ok(true) => {
                        stripe.complete = true;
                        let mut newly_recovered = Vec::new();
                        let slots = block.sources();
                        for idx in 0..k {
                            if !stripe.sources.contains_key(&idx)
                                && let (Some(left), Some(right)) =
                                    (&slots[2 * idx], &slots[2 * idx + 1])
                            {
                                let mut full = Vec::with_capacity(left.len() + right.len());
                                full.extend_from_slice(left);
                                full.extend_from_slice(right);
                                stripe.sources.insert(idx, full.clone());
                                newly_recovered.push(full);
                            }
                        }
                        newly_recovered
                    }
                    _ => Vec::new(),
                }
            }
        };

        for raw in recovered_raw {
            if let Ok(rec) = StreamPacket::decode(&raw)
                && let Some(rec_pn) = rec.number
                && self.record_rx_pn(rec_pn, false)
            {
                self.fec_recovered_packets += 1;
                tracing::debug!(
                    stripe_first = first,
                    recovered_pn = rec_pn,
                    total_recovered = self.fec_recovered_packets,
                    "tsubasa mux FEC recovered packet"
                );
                self.deliver_frames(rec.frames);
            }
        }
    }

    fn record_rx_pn(&mut self, pn: u64, wire_observed: bool) -> bool {
        if pn > self.rx_largest {
            self.rx_largest = pn;
            if wire_observed {
                if self.rx_high_marks.len() >= MAX_HIGH_MARKS
                    && let Some((oldest_pn, _)) = self.rx_high_marks.pop_front()
                {
                    self.rx_settled = self.rx_settled.max(oldest_pn + 1);
                }
                self.rx_high_marks.push_back((pn, Instant::now()));
            }
        }
        self.rx_dirty_count += 1;
        if pn < self.rx_next {
            return false;
        }
        let inserted = self.rx_received.insert(pn);
        while self.rx_received.remove(&self.rx_next) {
            self.rx_next += 1;
        }
        if self.rx_next > self.rx_settled {
            self.rx_settled = self.rx_next;
        }
        while let Some(&(mark_pn, _)) = self.rx_high_marks.front() {
            if mark_pn < self.rx_settled {
                self.rx_high_marks.pop_front();
            } else {
                break;
            }
        }
        inserted
    }

    fn expire_rx_settled(&mut self) {
        let now = Instant::now();
        let prev = self.rx_settled;
        while let Some(&(mark_pn, at)) = self.rx_high_marks.front() {
            if mark_pn < self.rx_settled {
                self.rx_high_marks.pop_front();
            } else if now.saturating_duration_since(at) >= GAP_SETTLE_WAIT {
                self.rx_settled = self.rx_settled.max(mark_pn + 1);
                self.rx_high_marks.pop_front();
            } else {
                break;
            }
        }
        if self.rx_settled > prev && self.rx_settled > self.rx_next {
            self.rx_dirty_count += 4;
        }
    }

    fn deliver_frames(&mut self, frames: Vec<StreamFrame>) {
        for frame in frames {
            match frame {
                StreamFrame::Open { id, target } => {
                    if self.tcp_streams.contains_key(&id)
                        || self.udp_streams.contains_key(&id)
                        || self.conn_recv.is_retired(id)
                    {
                        continue; // idempotent on retransmit, and never undoes a RESET
                    }
                    let Ok(target_str) = String::from_utf8(target) else {
                        self.pending_control.push_back(StreamFrame::Reset {
                            id,
                            code: RESET_NO_ADDRESS,
                        });
                        continue;
                    };
                    tracing::debug!(stream_id = id, target = %target_str, "tsubasa mux rx OPEN");
                    if let Some(udp_target) = target_str.strip_prefix("udp:") {
                        let (rx_tx, rx_rx) = mpsc::unbounded_channel();
                        let closed = Arc::new(AtomicBool::new(false));
                        self.udp_streams.insert(
                            id,
                            UdpStreamEntry {
                                tx: rx_tx,
                                closed: Arc::clone(&closed),
                                reassembler: DatagramReassembler::default(),
                            },
                        );
                        let datagram = TsubasaDatagram {
                            id,
                            max_chunk: self.max_dgram_chunk,
                            next_frag_id: AtomicU8::new(1),
                            cmd_tx: self.cmd_tx.clone(),
                            wake: Arc::clone(&self.wake),
                            rx: tokio::sync::Mutex::new(rx_rx),
                            closed,
                        };
                        if let Some(early) = self.pending_early_dgrams.remove(&id) {
                            for raw in early {
                                self.deliver_datagram(id, &raw);
                            }
                        }
                        if let Some(accept_tx) = &self.accept_tx {
                            let _ = accept_tx.send(AcceptedFlow::Udp {
                                target: udp_target.to_string(),
                                datagram,
                            });
                        }
                    } else {
                        let state = self
                            .early_tcp_streams
                            .remove(&id)
                            .unwrap_or_else(|| StreamState::new(self.stream_window));
                        let state = Arc::new(Mutex::new(state));
                        self.tcp_streams.insert(id, Arc::clone(&state));
                        self.pending_control.push_back(StreamFrame::MaxData {
                            id: 0,
                            max: self.conn_recv.advertised(),
                        });
                        self.pending_control.push_back(StreamFrame::MaxData {
                            id,
                            max: self.stream_window,
                        });
                        let stream = TsubasaStream {
                            id,
                            state,
                            conn_window: Arc::clone(&self.conn_window),
                            cmd_tx: self.cmd_tx.clone(),
                            wake: Arc::clone(&self.wake),
                            max_chunk: self.max_stream_chunk,
                        };
                        if let Some(accept_tx) = &self.accept_tx {
                            let _ = accept_tx.send(AcceptedFlow::Tcp {
                                target: target_str,
                                stream,
                            });
                        }
                    }
                }
                StreamFrame::Stream {
                    id,
                    offset,
                    fin,
                    data,
                } => {
                    let end = offset.saturating_add(data.len() as u64);
                    if let Some(st) = self.tcp_streams.get(&id) {
                        let unread = st.lock().push_incoming(offset, data, fin);
                        if unread > 0 {
                            self.unwanted.insert(id);
                            self.give_back(unread);
                        }
                        self.check_ending |= self.ending.contains(&id);
                    } else if let Some(unread) = self.conn_recv.late_data(id, end) {
                        self.give_back(unread);
                    } else if self.accept_tx.is_some() && !self.udp_streams.contains_key(&id) {
                        self.early_tcp_streams
                            .entry(id)
                            .or_insert_with(|| StreamState::new(self.stream_window))
                            .push_incoming(offset, data, fin);
                        if self.early_tcp_streams.len() > MAX_EARLY_TCP_STREAMS
                            && let Some((id, mut st)) = self.early_tcp_streams.pop_first()
                        {
                            self.conn_recv.retire(id, st.recv_high);
                            self.give_back(st.release_credit());
                            self.pending_control.push_back(StreamFrame::Reset {
                                id,
                                code: RESET_DIAL_FAILED,
                            });
                        }
                    }
                }
                StreamFrame::MaxData { id, max } => {
                    tracing::debug!(stream_id = id, max, "tsubasa mux rx MAXDATA");
                    if id == 0 {
                        self.conn_window.update_max(max);
                    } else if let Some(st) = self.tcp_streams.get(&id) {
                        st.lock().on_max_data(max);
                    }
                }
                StreamFrame::Windows {
                    id: stream_win,
                    window: conn_win,
                } => {
                    tracing::debug!(stream_win, conn_win, "tsubasa mux rx WINDOWS");
                    if conn_win > 0 {
                        self.conn_window.update_max(conn_win);
                    }
                    if stream_win > 0 {
                        for st in self.tcp_streams.values() {
                            st.lock().on_max_data(stream_win);
                        }
                    }
                }
                StreamFrame::Reset { id, code } => {
                    tracing::debug!(stream_id = id, code, "tsubasa mux rx RESET");
                    let (mut high, mut unread) = (0, 0);
                    if let Some(mut st) = self.early_tcp_streams.remove(&id) {
                        (high, unread) = (st.recv_high, st.release_credit());
                    }
                    if let Some(st) = self.remove_tcp_stream(id) {
                        let mut st = st.lock();
                        st.on_reset(code);
                        (high, unread) = (st.recv_high, st.release_credit());
                    }
                    self.conn_recv.retire(id, high);
                    self.give_back(unread);
                    self.pending_early_dgrams.remove(&id);
                    if let Some(u) = self.udp_streams.remove(&id) {
                        u.closed.store(true, Ordering::Release);
                        let _ = u.tx.send(Err(Error::StreamReset(code)));
                    }
                }
                StreamFrame::Datagram { id, data } => {
                    self.deliver_datagram(id, &data);
                }
                StreamFrame::Ping | StreamFrame::AckFreq { .. } => {
                    self.rx_dirty_count += 4;
                }
            }
        }
    }

    fn deliver_datagram(&mut self, stream_id: u64, raw: &[u8]) {
        if let Some(entry) = self.udp_streams.get_mut(&stream_id) {
            if let Some(complete) = entry.reassembler.push(raw) {
                let _ = entry.tx.send(Ok(complete));
            }
        } else if !self.tcp_streams.contains_key(&stream_id)
            && !self.conn_recv.is_retired(stream_id)
            && (self.pending_early_dgrams.contains_key(&stream_id)
                || self.pending_early_dgrams.len() < MAX_EARLY_DGRAM_STREAMS)
        {
            let queue = self.pending_early_dgrams.entry(stream_id).or_default();
            if queue.len() < MAX_EARLY_DGRAMS_PER_STREAM {
                queue.push(raw.to_vec());
            }
        }
    }

    fn on_report(&mut self, report: StreamReportHeader) {
        if report.gone {
            tracing::debug!("tsubasa mux rx GONE");
            self.shutdown_all();
            return;
        }
        if let Some(tally) = report.tally {
            tracing::debug!(
                largest = tally.largest,
                settled = tally.settled,
                next = tally.next,
                stripes = tally.stripes.len(),
                unacked = self.unacked.len(),
                "tsubasa mux rx TALLY"
            );
            self.resend.on_report(tally.largest);
            self.check_ending = true;
            // Only packets strictly below `next` are contiguously received by the peer;
            // packets in `[next, settled)` are missing and may still need repair/retransmit.
            self.unacked.retain(|&pn, _| pn >= tally.next);
            self.recent_tx_stripes
                .retain(|_, s| s.last_pn >= tally.next);

            for st in tally.stripes {
                if st.whole {
                    self.unacked.retain(|_, u| u.stripe_first != Some(st.first));
                    self.recent_tx_stripes.remove(&st.first);
                } else if self.fec
                    && let Some(tx_stripe) = self.recent_tx_stripes.get_mut(&st.first)
                    && st.packets + st.repairs < tx_stripe.sources.len()
                    && tx_stripe.last_extra_repair.elapsed() >= Duration::from_millis(30)
                {
                    tx_stripe.last_extra_repair = Instant::now();
                    // On-demand repair emission happens on next poll_outbound via pending_outer_dgrams
                    // (encoded as OuterFrame::Stream carrying LREPAIR).
                    let _ = self.emit_extra_stripe_repair(st.first);
                }
            }
        }
    }

    fn tx_base(&self, pn: u64) -> u64 {
        let mut base = self.unacked.keys().next().copied().unwrap_or(pn);
        if let Some(stripe) = &self.current_stripe {
            base = base.min(stripe.first_pn);
        }
        base.min(pn)
    }

    fn emit_extra_stripe_repair(&mut self, stripe_first: u64) -> Result<(), Error> {
        let Some(stripe) = self.recent_tx_stripes.get_mut(&stripe_first) else {
            return Ok(());
        };
        let count = stripe.sources.len();
        if count == 0 || self.token == 0 {
            return Ok(());
        }
        let pn = self.tx_next_pn;
        self.tx_next_pn += 1;
        // Not timed: it waits behind queued datagrams before it is sent.
        let base = self
            .unacked
            .keys()
            .next()
            .copied()
            .unwrap_or(pn)
            .min(stripe.first_pn)
            .min(pn);
        let span = stripe.last_pn.saturating_sub(stripe.first_pn);
        if stripe.first_pn + span >= pn {
            return Ok(());
        }
        let idx = stripe.next_repair_idx;
        stripe.next_repair_idx = stripe.next_repair_idx.wrapping_add(1);
        let seed = repair_seed(0, u32::from(idx));
        let refs: Vec<&[u8]> = stripe.sources.iter().map(Vec::as_slice).collect();
        let coded = encode_repair(&refs, seed, CoeffMode::Splitmix);

        let pkt = StreamPacket {
            report: None,
            number: Some(pn),
            base,
            frames: Vec::new(),
            membership: None,
            parity: Some(StreamParity {
                first: stripe.first_pn,
                span,
                count,
                seed,
                coded,
                whole: true,
                brief: false,
                compact_index: Some(idx),
            }),
        };
        let encoded = pkt.encode(false)?;
        self.pending_outer_dgrams
            .push_back(OuterPacket::new(OuterFrame::Stream {
                token: self.token,
                packet: encoded,
            }));
        Ok(())
    }

    fn emit_numbered_packet(
        &mut self,
        frames: Vec<StreamFrame>,
        reliable: bool,
        out: &mut Vec<OuterPacket>,
    ) -> Result<(), Error> {
        if self.token == 0 {
            return Ok(());
        }
        let pn = self.tx_next_pn;
        self.tx_next_pn += 1;
        self.resend.on_sent(pn);
        let base = self.tx_base(pn);

        let report = if self.rx_dirty_count > 0 {
            Some(self.build_report_header())
        } else {
            None
        };

        let mut stripe_first = None;
        let mut should_flush_stripe = false;

        let encoded = if self.fec && reliable {
            let stripe = self.current_stripe.get_or_insert_with(|| TxStripe {
                first_pn: pn,
                last_pn: pn,
                sources: Vec::with_capacity(STRIPE_MAX_PACKETS),
                next_repair_idx: 0,
                created: Instant::now(),
                last_extra_repair: Instant::now(),
            });
            let idx = stripe.sources.len();
            stripe_first = Some(stripe.first_pn);
            let membership = Some(StripeMembership {
                first: stripe.first_pn,
                index: idx,
                brief: false,
            });
            // Encode the exact packet body (without report prefix, with LAST/MEMBER)
            // so stripe FEC symbols match the wire body bytes bit-for-bit.
            let body = StreamPacket {
                report: None,
                number: Some(pn),
                base,
                frames: frames.clone(),
                membership,
                parity: None,
            }
            .encode(true)?;
            stripe.sources.push(body.clone());
            stripe.last_pn = pn;
            if stripe.sources.len() >= STRIPE_MAX_PACKETS {
                should_flush_stripe = true;
            }
            match report.as_ref() {
                Some(rep) => prepend_report_header(rep, &body)?,
                None => body,
            }
        } else {
            StreamPacket {
                report,
                number: Some(pn),
                base,
                frames: frames.clone(),
                membership: None,
                parity: None,
            }
            .encode(true)?
        };
        out.push(OuterPacket::new(OuterFrame::Stream {
            token: self.token,
            packet: encoded,
        }));

        if reliable {
            self.unacked.insert(
                pn,
                UnackedPacket {
                    frames,
                    sent_at: Instant::now(),
                    stripe_first,
                },
            );
        }

        if should_flush_stripe {
            self.flush_current_stripe(out)?;
        }

        Ok(())
    }

    fn flush_current_stripe(&mut self, out: &mut Vec<OuterPacket>) -> Result<(), Error> {
        let Some(mut stripe) = self.current_stripe.take() else {
            return Ok(());
        };
        let count = stripe.sources.len();
        if count == 0 || self.token == 0 {
            return Ok(());
        }
        // Emit 2 proactive repairs for stripes of >=4 packets, 1 repair for smaller stripes.
        let repair_count: usize = if count >= 4 { 2 } else { 1 };
        let span = stripe.last_pn.saturating_sub(stripe.first_pn);
        let refs: Vec<&[u8]> = stripe.sources.iter().map(Vec::as_slice).collect();

        for _ in 0..repair_count {
            let pn = self.tx_next_pn;
            self.tx_next_pn += 1;
            self.resend.on_sent(pn);
            let base = self.tx_base(pn).min(stripe.first_pn);
            let idx = stripe.next_repair_idx;
            stripe.next_repair_idx = stripe.next_repair_idx.wrapping_add(1);
            let seed = repair_seed(0, u32::from(idx));
            let coded = encode_repair(&refs, seed, CoeffMode::Splitmix);

            let pkt = StreamPacket {
                report: None,
                number: Some(pn),
                base,
                frames: Vec::new(),
                membership: None,
                parity: Some(StreamParity {
                    first: stripe.first_pn,
                    span,
                    count,
                    seed,
                    coded,
                    whole: true,
                    brief: false,
                    compact_index: Some(idx),
                }),
            };
            let encoded = pkt.encode(false)?;
            out.push(OuterPacket::new(OuterFrame::Stream {
                token: self.token,
                packet: encoded,
            }));
        }

        while self.recent_tx_stripes.len() >= MAX_RECENT_TX_STRIPES {
            if let Some(&oldest) = self.recent_tx_stripes.keys().next() {
                self.recent_tx_stripes.remove(&oldest);
            }
        }
        self.recent_tx_stripes.insert(stripe.first_pn, stripe);
        Ok(())
    }

    fn remove_tcp_stream(&mut self, id: u64) -> Option<Arc<Mutex<StreamState>>> {
        self.ending.remove(&id);
        self.unwanted.remove(&id);
        self.tcp_streams.remove(&id)
    }

    /// Forget streams that ended in both directions, and reset dropped ones the peer still sends
    /// to. Both only once the peer has everything we wrote: the last resend needs the stream, and
    /// a RESET that overtakes it would make the peer discard that data.
    fn end_streams(&mut self) {
        if !std::mem::take(&mut self.check_ending) {
            return;
        }
        let mut ended = BTreeMap::new();
        for &id in &self.ending {
            if let Some(st) = self.tcp_streams.get(&id).map(|st| st.lock())
                && (st.is_received() || self.unwanted.contains(&id))
            {
                ended.insert(id, (st.recv_high, st.is_received()));
            }
        }
        let unacked = self.unacked.values().flat_map(|u| &u.frames);
        remove_sending(&mut ended, unacked.chain(&self.pending_data));
        for (id, (high, received)) in ended {
            self.remove_tcp_stream(id);
            self.conn_recv.retire(id, high);
            if !received {
                self.pending_control.push_back(StreamFrame::Reset {
                    id,
                    code: RESET_STOPPED,
                });
            }
        }
    }

    fn check_retransmits(&mut self) {
        let now = Instant::now();
        let wait = self.resend.wait();
        let expired: Vec<u64> = self
            .unacked
            .iter()
            .filter(|(_, u)| now.saturating_duration_since(u.sent_at) >= wait)
            .map(|(&pn, _)| pn)
            .collect();
        if let Some(newest) = expired.last() {
            self.resend.on_expired(self.unacked[newest].sent_at);
        }
        for pn in expired {
            if let Some(u) = self.unacked.remove(&pn) {
                for f in u.frames.into_iter().rev() {
                    match f {
                        StreamFrame::Stream { .. } => self.pending_data.push_front(f),
                        _ => self.pending_control.push_front(f),
                    }
                }
            }
        }
    }

    fn should_send_report(&self) -> bool {
        if self.rx_largest == 0 {
            return false;
        }
        if self.rx_dirty_count >= 4 {
            return true;
        }
        (self.rx_dirty_count > 0 || self.rx_settled > self.rx_next)
            && self.last_tally_sent.elapsed() >= TALLY_INTERVAL
    }

    fn build_report_header(&mut self) -> StreamReportHeader {
        self.expire_rx_settled();
        self.rx_dirty_count = 0;
        self.last_tally_sent = Instant::now();
        self.tally_sent = true;

        let mut stripes = Vec::new();
        let mut more = false;
        for (&first, s) in &self.rx_stripes {
            if first == 0 || first < self.rx_peer_base || first > self.rx_largest {
                continue;
            }
            if stripes.len() >= 200 {
                more = true;
                break;
            }
            stripes.push(StripeStatus {
                first,
                packets: s.sources.len(),
                repairs: s.repairs.len(),
                whole: s.complete,
            });
        }

        let settled = self.rx_settled.min(self.rx_largest + 1);
        let next = self.rx_next.min(settled);
        tracing::debug!(
            largest = self.rx_largest,
            settled,
            next,
            stripes = stripes.len(),
            "tsubasa mux tx TALLY"
        );

        StreamReportHeader {
            tally: Some(StreamTally {
                largest: self.rx_largest,
                settled,
                next,
                more,
                stripes,
                again_per_mille: None,
                paths: None,
            }),
            seen: None,
            gone: false,
            copied: false,
        }
    }

    fn prune_rx_stripes(&mut self) {
        if self.rx_stripes.len() < MAX_RX_STRIPES {
            return;
        }
        let now = Instant::now();
        self.rx_stripes.retain(|_, s| {
            !s.complete && now.saturating_duration_since(s.created) < Duration::from_secs(10)
        });
        while self.rx_stripes.len() >= MAX_RX_STRIPES {
            if let Some(&oldest) = self.rx_stripes.keys().next() {
                self.rx_stripes.remove(&oldest);
            }
        }
    }
}
