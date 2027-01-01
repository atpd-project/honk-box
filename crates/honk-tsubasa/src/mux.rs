//! Shared `StreamMux` (Client & Server) for Tsubasa v2 `-streams` multiplexing,
//! `MAXDATA` flow control, stripe-level FEC (`MEMBER`/`LREPAIR`), `TALLY`/`SEEN`
//! loss reporting, reliable retransmission, and §5.13 / `0x0A` UDP datagrams.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use honk_proto_tsubasa::crypto::{PACKET_NUMBER_LIMIT, Role};
use honk_proto_tsubasa::fec::{CoeffMode, FecBlock};
use honk_proto_tsubasa::stream_wire::{
    MAX_STRIPE_SIZE, StreamFrame, StreamPacket, StreamReportHeader, StreamTally, StripeMembership,
    StripeStatus, prepend_report_header, strip_report_prefix,
};
use honk_proto_tsubasa::wire::{
    OuterFrame, OuterPacket, decode_stream_datagram_in_data, encode_stream_datagram_in_data,
};
use parking_lot::Mutex;
use tokio::sync::{Notify, mpsc};

use crate::Error;
use crate::conn_window::{ConnRecvWindow, ConnSendWindow};
use crate::datagram::{FragReassembler, TsubasaDatagram};
pub use crate::mux_wire::{
    AcceptedFlow, RESET_DIAL_FAILED, RESET_NO_ADDRESS, RESET_NOT_GIVEN, random_token,
};
use crate::mux_wire::{
    DATA_HEADERS, RESET_STOPPED, RxStripe, TxStripe, UnackedPacket, build_repair_packet, chunk_for,
    cut_frame, encode_report_only, frame_approx_len, queue_udp_reset, remove_sending,
    stripe_proactive_repairs,
};
use crate::resend::ResendTimer;
use crate::stream::{StreamState, TsubasaStream};

const STRIPE_MAX_PACKETS: usize = 48;
/// Frame type, length and token before a stream packet.
const STREAM_FRAME_HEADER: usize = 7;
/// Marker, token and a short stream number before a datagram in application data.
const STREAM_DATAGRAM_HEADER: usize = 8;
const STRIPE_FLUSH_DELAY: Duration = Duration::from_millis(3);
const TALLY_INTERVAL: Duration = Duration::from_millis(5);
const MAX_HIGH_MARKS: usize = 4096;
const MAX_IN_FLIGHT: usize = 8192;
const MAX_TX_BURST: usize = 64;
const MAX_RECENT_TX_STRIPES: usize = 512;
const MAX_RX_STRIPES: usize = 512;
const MAX_EARLY_TCP_STREAMS: usize = 64;
const MAX_EARLY_DGRAM_STREAMS: usize = 16;
const MAX_EARLY_DGRAMS_PER_STREAM: usize = 8;
/// Enough for the longest datagram.
const MAX_EARLY_BYTES_PER_STREAM: usize = 64 * 1024;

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
    /// How much data fits into one packet. Shared by the mux and its streams.
    chunk: Arc<AtomicUsize>,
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
        // The session sets the exact room once the headers of its packets are known.
        let room = usize::from(mtu).saturating_sub(30);
        let chunk = Arc::new(AtomicUsize::new(chunk_for(room)));

        let handle = Self {
            token,
            next_stream_id: Arc::new(AtomicU64::new(initial_id)),
            stream_window,
            chunk: Arc::clone(&chunk),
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
            chunk,
            room,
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
            rx_frags: FragReassembler::default(),
            unacked: BTreeMap::new(),
            resend: ResendTimer::default(),
            pending_control: VecDeque::from([StreamFrame::Windows {
                id: stream_window,
                window: conn_window_size,
            }]),
            pending_data: VecDeque::new(),
            pending_outer_dgrams: VecDeque::new(),
            pending_repairs: VecDeque::new(),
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
            tx_srtt: Duration::from_millis(200),
            tx_loss_rate: None,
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
            chunk: Arc::clone(&self.chunk),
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
}

/// State machine driving a [`StreamMux`] inside a client or server session loop.
pub struct MuxDriver {
    token: u32,
    fec: bool,
    use_datagram_packet: bool,
    stream_window: u64,
    /// How much data fits into one packet. Shared by the mux and its streams.
    chunk: Arc<AtomicUsize>,
    /// How long the plaintext of a packet may be.
    room: usize,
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
    /// Bounded buffer for datagrams arriving before their `OPEN` frame.
    pending_early_dgrams: HashMap<u64, Vec<Vec<u8>>>,
    tx_next_pn: u64,
    tx_dgram_seq: u32,
    rx_frags: FragReassembler,
    unacked: BTreeMap<u64, UnackedPacket>,
    resend: ResendTimer,
    pending_control: VecDeque<StreamFrame>,
    pending_data: VecDeque<StreamFrame>,
    pending_outer_dgrams: VecDeque<OuterPacket>,
    /// Stripes with repairs waiting to be sent.
    pending_repairs: VecDeque<u64>,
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
    tx_srtt: Duration,
    tx_loss_rate: Option<f64>,
}

impl MuxDriver {
    /// Update smoothed RTT estimate used for dynamic RTO and gap-settle timers.
    pub fn set_rtt(&mut self, srtt: Duration) {
        if !srtt.is_zero() {
            let clamped = srtt.clamp(Duration::from_millis(10), Duration::from_secs(2));
            self.tx_srtt = clamped;
            self.resend.seed_rtt(clamped);
        }
    }

    /// Update observed path loss rate (`0.0..=1.0`) used for adaptive stripe FEC.
    pub fn set_loss_rate(&mut self, loss: f64) {
        if loss.is_finite() {
            self.tx_loss_rate = Some(loss.clamp(0.0, 1.0));
        }
    }

    /// True if queued stream/datagram data is ready to transmit within `MAX_IN_FLIGHT`.
    #[inline]
    pub fn has_pending_data(&self) -> bool {
        !self.pending_outer_dgrams.is_empty()
            || !self.pending_repairs.is_empty()
            || (!self.pending_data.is_empty() && self.unacked.len() < MAX_IN_FLIGHT)
    }

    /// Number of currently unacknowledged reliable stream packets in flight.
    #[inline]
    pub fn unacked_len(&self) -> usize {
        self.unacked.len()
    }

    #[inline]
    fn use_stripe_fec(&self) -> bool {
        self.fec && !self.tx_loss_rate.is_some_and(|l| l < 0.005)
    }

    /// Set how long the plaintext of a packet may be. What is sent again is cut to fit.
    pub fn set_room(&mut self, room: usize) {
        if room == self.room {
            return;
        }
        let shrunk = room < self.room;
        self.room = room;
        let chunk = chunk_for(room);
        self.chunk.store(chunk, Ordering::Relaxed);
        if !shrunk {
            return;
        }
        // Parity is as long as the longest packet it covers.
        let fits = |stripe: &TxStripe| {
            (stripe.sources.iter()).all(|source| source.len() <= chunk + DATA_HEADERS / 2)
        };
        self.current_stripe = self.current_stripe.take().filter(fits);
        self.recent_tx_stripes.retain(|_, stripe| fits(stripe));
    }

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
                    self.udp_streams
                        .insert(id, UdpStreamEntry { tx: rx_tx, closed });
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
                        self.queue_application_data(encode_stream_datagram_in_data(
                            self.token, id, &payload,
                        ));
                    } else if payload.len() > self.chunk.load(Ordering::Relaxed) {
                        tracing::debug!(
                            len = payload.len(),
                            "tsubasa datagram too long for the peer"
                        );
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

    /// Queue one application datagram, in pieces if it is longer than a packet holds (§5.1).
    fn queue_application_data(&mut self, body: Vec<u8>) {
        let seq = self.tx_dgram_seq;
        self.tx_dgram_seq = seq.wrapping_add(1);
        let most = self.chunk.load(Ordering::Relaxed) + STREAM_DATAGRAM_HEADER;
        if body.len() <= most {
            let frame = OuterFrame::Data { seq, data: body };
            self.pending_outer_dgrams.push_back(OuterPacket::new(frame));
            return;
        }
        for (i, piece) in body.chunks(most).enumerate() {
            let frame = OuterFrame::Frag {
                message: seq as u16,
                seq,
                offset: (i * most) as u16,
                total: body.len() as u16,
                data: piece.to_vec(),
            };
            self.pending_outer_dgrams.push_back(OuterPacket::new(frame));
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
                self.on_application_data(&data);
                Ok(())
            }
            OuterFrame::Frag {
                message,
                seq,
                offset,
                total,
                data,
            } => {
                if let Some(body) = self.rx_frags.push((message, seq), offset, total, data) {
                    self.on_application_data(&body);
                }
                Ok(())
            }
            // shortcut: FECREPAIR is ignored, so a lost source stays lost; decode it when outer
            // datagram recovery is needed.
            OuterFrame::FecData { inner, .. } | OuterFrame::ShortFecData { inner, .. } => {
                match OuterPacket::decode(&inner) {
                    Ok(source)
                        if matches!(
                            source.frame,
                            OuterFrame::Data { .. }
                                | OuterFrame::ShortData { .. }
                                | OuterFrame::Frag { .. }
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

    fn on_application_data(&mut self, body: &[u8]) {
        let Ok((token, stream_id, datagram)) = decode_stream_datagram_in_data(body) else {
            return;
        };
        if self.token == 0 {
            self.token = token;
        }
        if token == self.token {
            self.deliver_datagram(stream_id, datagram);
        }
    }

    /// Produce all ready outgoing [`OuterPacket`]s (up to `MAX_TX_BURST` data packets).
    pub fn poll_outbound(&mut self) -> Result<Vec<OuterPacket>, Error> {
        self.poll_outbound_budget(MAX_TX_BURST)
    }

    /// Produce ready outgoing [`OuterPacket`]s with a caller-supplied data-packet budget.
    pub fn poll_outbound_budget(
        &mut self,
        max_data_packets: usize,
    ) -> Result<Vec<OuterPacket>, Error> {
        self.drain_commands();

        let mut out = Vec::new();

        // 0. If closed and GONE hasn't been sent yet, send a report-only GONE packet.
        if self.is_closed() {
            if !self.gone_sent && self.token != 0 {
                self.gone_sent = true;
                let report = StreamReportHeader {
                    tally: None,
                    seen: None,
                    gone: true,
                    copied: false,
                };
                out.push(encode_report_only(self.token, report)?);
            }
            return Ok(out);
        }

        // 1. Check RTO retransmissions.
        self.check_retransmits();
        self.end_streams();

        // 2. Emit queued control frames first (OPEN/MAXDATA/RESET must precede datagrams/data).
        let chunk = self.chunk.load(Ordering::Relaxed);
        while self.token != 0 && !self.pending_control.is_empty() && out.len() < MAX_TX_BURST {
            let mut batch = Vec::new();
            let mut approx_bytes = 0usize;
            while let Some(frame) = self.pending_control.front() {
                let sz = frame_approx_len(frame);
                if !batch.is_empty() && approx_bytes + sz > chunk {
                    break;
                }
                approx_bytes += sz;
                batch.push(self.pending_control.pop_front().expect("front"));
            }
            self.emit_numbered_packet(batch, true, &mut out)?;
        }

        // 3. Drain §5.13 outer DATA datagrams, then on-demand extra repairs, within budget.
        let data_cap = max_data_packets.min(MAX_TX_BURST);
        while out.len() < data_cap {
            let Some(dpkt) = self.pending_outer_dgrams.pop_front() else {
                break;
            };
            out.push(dpkt);
        }
        while out.len() < data_cap
            && let Some(&first) = self.pending_repairs.front()
        {
            match self.next_extra_repair(first)? {
                Some(repair) => out.push(repair),
                None => drop(self.pending_repairs.pop_front()),
            }
        }

        // 4. Emit queued data frames (counting stripe flush repairs inside max_data_packets).
        while !self.pending_data.is_empty()
            && self.unacked.len() < MAX_IN_FLIGHT
            && out.len() < data_cap
        {
            let mut frame = self.pending_data.pop_front().expect("front");
            if let Some(rest) = cut_frame(&mut frame, chunk) {
                self.pending_data.push_front(rest);
            }
            let reliable = !matches!(frame, StreamFrame::Datagram { .. });
            self.emit_numbered_packet(vec![frame], reliable, &mut out)?;
        }

        // Re-notify wake only for immediately actionable work (avoid busy-spin when paced).
        if (self.token != 0 && !self.pending_control.is_empty())
            || (max_data_packets > 0 && self.has_pending_data())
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
            let entry = self
                .rx_stripes
                .entry(m.first)
                .or_insert_with(|| RxStripe::new(None, 0, true));
            entry
                .sources
                .entry(m.index)
                .or_insert_with(|| raw_body.to_vec());
            self.try_decode_rx_stripe(m.first);
        }

        // Record parity repair and attempt stripe recovery.
        if let Some(p) = pkt.parity {
            self.prune_rx_stripes();
            let entry = self
                .rx_stripes
                .entry(p.first)
                .or_insert_with(|| RxStripe::new(Some(p.count), p.span, p.whole));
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
        let gap_settle_wait =
            (self.tx_srtt / 2).clamp(Duration::from_millis(25), Duration::from_millis(120));
        while let Some(&(mark_pn, at)) = self.rx_high_marks.front() {
            if mark_pn < self.rx_settled {
                self.rx_high_marks.pop_front();
            } else if now.saturating_duration_since(at) >= gap_settle_wait {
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
                            },
                        );
                        let datagram = TsubasaDatagram {
                            id,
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
                            chunk: Arc::clone(&self.chunk),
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
        if let Some(entry) = self.udp_streams.get(&stream_id) {
            let _ = entry.tx.send(Ok(Bytes::copy_from_slice(raw)));
        } else if !self.tcp_streams.contains_key(&stream_id)
            && !self.conn_recv.is_retired(stream_id)
            && (self.pending_early_dgrams.contains_key(&stream_id)
                || self.pending_early_dgrams.len() < MAX_EARLY_DGRAM_STREAMS)
        {
            let queue = self.pending_early_dgrams.entry(stream_id).or_default();
            let held: usize = queue.iter().map(Vec::len).sum();
            if queue.len() < MAX_EARLY_DGRAMS_PER_STREAM
                && held + raw.len() <= MAX_EARLY_BYTES_PER_STREAM
            {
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
        if let Some(seen) = report.seen {
            self.check_ending = true;
            self.unacked.retain(|&pn, _| {
                !(pn <= seen.top
                    && seen.top - pn < 64
                    && (seen.mask & (1u64 << (seen.top - pn))) != 0)
            });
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
            self.unacked = self.unacked.split_off(&tally.next);
            self.recent_tx_stripes
                .retain(|_, s| s.last_pn >= tally.next);

            // A repair takes a round trip to show up in a report.
            let repair_cooldown = self.tx_srtt.max(Duration::from_millis(25)) * 5 / 4;
            let mut forgotten = BTreeSet::new();
            for st in tally.stripes {
                if st.whole {
                    let Some(stripe) = self.recent_tx_stripes.remove(&st.first) else {
                        forgotten.insert(st.first);
                        continue;
                    };
                    self.unacked
                        .extract_if(st.first..=stripe.last_pn.max(st.first), |_, u| {
                            u.stripe_first == Some(st.first)
                        })
                        .for_each(drop);
                } else if self.fec
                    && let Some(stripe) = self.recent_tx_stripes.get_mut(&st.first)
                    && stripe.ask_repairs(&st, tally.settled, repair_cooldown, self.tx_loss_rate)
                    && !self.pending_repairs.contains(&st.first)
                {
                    self.pending_repairs.push_back(st.first);
                }
            }
            if !forgotten.is_empty() {
                self.unacked.retain(|_, u| {
                    !u.stripe_first
                        .is_some_and(|first| forgotten.contains(&first))
                });
            }
            if tally.next < tally.settled && self.tx_loss_rate.is_some_and(|l| l < 0.01) {
                let min_age = self.tx_srtt.max(Duration::from_millis(20));
                let fast: Vec<u64> = self
                    .unacked
                    .range(tally.next..tally.settled)
                    .filter(|(_, u)| u.sent_at.elapsed() >= min_age)
                    .filter(|(_, u)| self.stripe_of(u).is_none())
                    .map(|(&pn, _)| pn)
                    .collect();
                self.requeue_unacked(fast);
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

    /// Build the next waiting repair of a stripe, unless it is complete or has none left.
    fn next_extra_repair(&mut self, stripe_first: u64) -> Result<Option<OuterPacket>, Error> {
        let pn = self.tx_next_pn;
        let base = self.tx_base(pn).min(stripe_first);
        let Some(stripe) = (self.recent_tx_stripes.get_mut(&stripe_first))
            .filter(|stripe| stripe.repairs_waiting > 0 && self.token != 0)
        else {
            return Ok(None);
        };
        self.tx_next_pn += 1;
        self.resend.on_sent(pn);
        stripe.repairs_waiting -= 1;
        stripe.last_extra_repair = Some(Instant::now());
        let idx = stripe.next_repair_idx;
        stripe.next_repair_idx = idx.wrapping_add(1);
        let refs: Vec<&[u8]> = stripe.sources.iter().map(Vec::as_slice).collect();
        build_repair_packet(self.token, pn, base, stripe, idx, &refs).map(Some)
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

        let membership = if self.use_stripe_fec() && reliable {
            let stripe = self.current_stripe.get_or_insert_with(|| TxStripe {
                first_pn: pn,
                last_pn: pn,
                sources: Vec::with_capacity(STRIPE_MAX_PACKETS),
                next_repair_idx: 0,
                created: Instant::now(),
                repairs_waiting: 0,
                last_extra_repair: None,
            });
            let idx = stripe.sources.len();
            stripe_first = Some(stripe.first_pn);
            Some(StripeMembership {
                first: stripe.first_pn,
                index: idx,
                brief: false,
            })
        } else {
            None
        };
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
        if membership.is_some()
            && let Some(stripe) = &mut self.current_stripe
        {
            stripe.sources.push(body.clone());
            stripe.last_pn = pn;
            should_flush_stripe = stripe.sources.len() >= STRIPE_MAX_PACKETS;
        }
        let mut encoded = body;
        if let Some(report) = report {
            let with_report = prepend_report_header(&report, &encoded)?;
            if with_report.len() + STREAM_FRAME_HEADER <= self.room {
                encoded = with_report;
            } else {
                out.push(encode_report_only(self.token, report)?);
            }
        }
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
        // With less than a flight left, later data cannot hide the round trip a repair takes.
        let is_tail = count < STRIPE_MAX_PACKETS || self.pending_data.len() < self.unacked.len();
        let repair_count = stripe_proactive_repairs(self.tx_loss_rate, count, is_tail);
        let start_idx = stripe.next_repair_idx;
        stripe.next_repair_idx = start_idx.wrapping_add(repair_count as u16);
        let refs: Vec<&[u8]> = stripe.sources.iter().map(Vec::as_slice).collect();
        for offset in 0..repair_count {
            let pn = self.tx_next_pn;
            self.tx_next_pn += 1;
            self.resend.on_sent(pn);
            let base = self.tx_base(pn).min(stripe.first_pn);
            let idx = start_idx.wrapping_add(offset as u16);
            out.push(build_repair_packet(
                self.token, pn, base, &stripe, idx, &refs,
            )?);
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
        let covered_wait = self.resend.covered_wait();
        let expired: Vec<u64> = self
            .unacked
            .iter()
            .take_while(|(_, u)| now.saturating_duration_since(u.sent_at) >= wait)
            .filter(|(_, u)| {
                self.stripe_of(u).is_none_or(|stripe| {
                    // While repairs are on their way, a resend would send the data twice.
                    // A peer that gave the stripe up can use only a resend, though.
                    let last = stripe.last_extra_repair.unwrap_or(u.sent_at);
                    (stripe.repairs_waiting == 0
                        && now.saturating_duration_since(last) >= covered_wait)
                        || now.saturating_duration_since(u.sent_at) >= covered_wait * 4
                })
            })
            .map(|(&pn, _)| pn)
            .collect();
        if let Some(newest) = expired.last() {
            self.resend.on_expired(self.unacked[newest].sent_at);
        }
        self.requeue_unacked(expired);
    }

    /// The stripe that can still repair this packet.
    fn stripe_of(&self, packet: &UnackedPacket) -> Option<&TxStripe> {
        self.recent_tx_stripes.get(&packet.stripe_first?)
    }

    fn requeue_unacked(&mut self, pns: Vec<u64>) {
        for pn in pns {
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
        for (&first, s) in &mut self.rx_stripes {
            if first == 0
                || first < self.rx_peer_base
                || first > self.rx_largest
                || (s.complete && s.reported_complete >= 8)
            {
                continue;
            }
            if stripes.len() >= (self.room / 6).min(200) {
                more = true;
                break;
            }
            if s.complete {
                s.reported_complete = s.reported_complete.saturating_add(1);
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

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncReadExt;

    #[tokio::test]
    async fn tcp_stream_frame_arriving_before_open_is_buffered_and_delivered() {
        let (accept_tx, mut accept_rx) = mpsc::unbounded_channel();
        let (_mux, mut driver) = StreamMux::new(
            Role::Responder,
            0x1234_5678,
            1350,
            false,
            false,
            64 * 1024,
            256 * 1024,
            Some(accept_tx),
        );

        // Deliver Stream(id=1, offset=0, data="hello", fin=true) BEFORE Open(id=1).
        let early_pkt = StreamPacket {
            report: None,
            number: Some(2),
            base: 1,
            frames: vec![StreamFrame::Stream {
                id: 1,
                offset: 0,
                fin: true,
                data: b"hello-before-open".to_vec(),
            }],
            membership: None,
            parity: None,
        }
        .encode(true)
        .expect("encode early stream");
        driver
            .on_outer_packet(OuterPacket::new(OuterFrame::Stream {
                token: 0x1234_5678,
                packet: early_pkt,
            }))
            .expect("deliver early stream");
        assert!(accept_rx.try_recv().is_err());

        // Now deliver Open(id=1).
        let open_pkt = StreamPacket {
            report: None,
            number: Some(1),
            base: 1,
            frames: vec![StreamFrame::Open {
                id: 1,
                target: b"example.com:80".to_vec(),
            }],
            membership: None,
            parity: None,
        }
        .encode(true)
        .expect("encode open");
        driver
            .on_outer_packet(OuterPacket::new(OuterFrame::Stream {
                token: 0x1234_5678,
                packet: open_pkt,
            }))
            .expect("deliver open");

        let AcceptedFlow::Tcp { mut stream, .. } = accept_rx.recv().await.expect("accepted flow")
        else {
            panic!("expected TCP flow");
        };
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await.expect("read buffered");
        assert_eq!(buf, b"hello-before-open");
    }

    fn report_on_stripe(packets: usize, whole: bool) -> StreamReportHeader {
        StreamReportHeader {
            tally: Some(StreamTally {
                largest: 20,
                settled: 20,
                next: 1,
                more: false,
                stripes: vec![StripeStatus {
                    first: 10,
                    packets,
                    repairs: 0,
                    whole,
                }],
                again_per_mille: None,
                paths: None,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn a_stripe_waits_for_repairs_only_once() {
        let (_mux, mut driver) =
            StreamMux::new(Role::Initiator, 7, 1350, true, true, 1 << 16, 1 << 18, None);
        driver.recent_tx_stripes.insert(
            10,
            TxStripe {
                first_pn: 10,
                last_pn: 17,
                sources: vec![Vec::new(); 8],
                next_repair_idx: 0,
                created: Instant::now(),
                repairs_waiting: 0,
                last_extra_repair: None,
            },
        );
        for _ in 0..5 {
            driver.on_report(report_on_stripe(5, false));
            driver.on_report(report_on_stripe(8, false));
        }
        assert_eq!(driver.pending_repairs, [10]);
    }

    #[test]
    fn a_complete_stripe_is_done_even_without_its_record() {
        let (_mux, mut driver) =
            StreamMux::new(Role::Initiator, 7, 1350, true, true, 1 << 16, 1 << 18, None);
        for (number, stripe_first) in [(10, Some(10)), (11, Some(10)), (12, Some(12)), (13, None)] {
            let packet = UnackedPacket {
                frames: Vec::new(),
                sent_at: Instant::now(),
                stripe_first,
            };
            driver.unacked.insert(number, packet);
        }
        driver.on_report(report_on_stripe(2, true));
        assert!(driver.unacked.keys().eq(&[12, 13]));
    }
}
