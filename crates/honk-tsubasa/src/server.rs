//! High-level [`TsubasaServer`] handling multi-user authentication, bounded
//! sessions with `v314.03` heaviest-user eviction, cloud-metadata SSRF guard,
//! and incoming TCP/UDP stream dispatch.

use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::{MAX_PATHS, Role};
use honk_proto_tsubasa::look::data_connection_id;
use honk_proto_tsubasa::quic::{ConnectionId, is_long};
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};
use parking_lot::Mutex;
use rand::RngExt as _;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::Error;
use crate::cc::{OwdRateController, PathFeedback, SentPacket};
use crate::config::{ServerConfig, is_blocked_metadata_target};
use crate::datagram::TsubasaDatagram;
use crate::link::{IncomingReport, LinkSession, ServerAuthTable, select_eviction_victim};
use crate::look::{Flights, LookAccepted, LookInput};
use crate::multipath::{PathId, PathManager, PathRole, PathStatus, WeightedBandwidthScheduler};
use crate::mux::{AcceptedFlow, RESET_NOT_GIVEN, StreamMux};
use crate::sliding_fec::{
    SlidingFecConfig, SlidingFecReceiver, SlidingFecSender, deliver_along_inner,
    wrap_outbound_along,
};
use crate::socket::{first_link_payload, unspecified_for};
use crate::stream::TsubasaStream;

/// Each handshake retry leaves a session the client never uses. Four default keepalive intervals
/// are enough for a client that did pick the session but has nothing to send yet.
const UNCONFIRMED_TIMEOUT: Duration = Duration::from_secs(60);

/// Packets waiting for a second look at whether they are handshakes; clients retry what is dropped.
const MAX_UNOPENED: usize = 64;

/// A received datagram, its sender and the index of the socket it came to.
type Received = (Vec<u8>, SocketAddr, usize);

/// An incoming stream or datagram flow accepted by [`TsubasaServer`].
#[derive(Debug)]
pub enum IncomingStream {
    /// Reliable TCP stream (`OPEN "host:port"`).
    Tcp {
        target: String,
        user: String,
        stream: TsubasaStream,
    },
    /// UDP datagram flow (`OPEN "udp:host:port"`).
    Udp {
        target: String,
        user: String,
        datagram: TsubasaDatagram,
    },
}

struct SessionSlot {
    user: String,
    path_peers: [Option<SocketAddr>; MAX_PATHS],
    /// A packet under this session's keys has arrived, so the client has our handshake response.
    confirmed: bool,
    last_activity: Instant,
    pkt_tx: mpsc::Sender<Received>,
    shutdown: CancellationToken,
    /// What the client's packets carry under the QUIC look.
    look_cids: Vec<ConnectionId>,
}

struct ServerState {
    auth: ServerAuthTable,
    sessions: HashMap<u32, SessionSlot>,
    by_peer: HashMap<SocketAddr, u32>,
    by_cid: HashMap<ConnectionId, u32>,
}

/// What the task of a new session needs.
struct NewSession {
    link: LinkSession,
    pkt_rx: mpsc::Receiver<Received>,
    shutdown: CancellationToken,
    user: String,
}

impl ServerState {
    fn unused_sid(&self) -> u32 {
        loop {
            let cand: u32 = rand::rng().random();
            if cand != 0 && !self.sessions.contains_key(&cand) {
                return cand;
            }
        }
    }

    /// Register the session of `link`, evicting others if there are too many.
    fn add_session(
        &mut self,
        link: LinkSession,
        look_cids: Vec<ConnectionId>,
        max_sessions: usize,
        shutdown: &CancellationToken,
    ) -> NewSession {
        // v314.03: the oldest idle session of the user with the most.
        while self.sessions.len() >= max_sessions.max(1) {
            let victim = select_eviction_victim(
                (self.sessions.iter()).map(|(&sid, s)| (sid, s.user.as_str(), s.last_activity)),
            );
            let Some(evicted) = victim.and_then(|sid| self.remove_session(sid)) else {
                break;
            };
            evicted.shutdown.cancel();
        }

        let (sid, peer) = (link.session_id, link.peer_addr);
        let user = link.user.clone().unwrap_or_default();
        let (pkt_tx, pkt_rx) = mpsc::channel(2048);
        let shutdown = shutdown.child_token();
        let mut path_peers = [None; MAX_PATHS];
        path_peers[0] = Some(peer);
        self.by_cid.extend(look_cids.iter().map(|&cid| (cid, sid)));
        self.sessions.insert(
            sid,
            SessionSlot {
                user: user.clone(),
                path_peers,
                confirmed: false,
                last_activity: Instant::now(),
                pkt_tx,
                shutdown: shutdown.clone(),
                look_cids,
            },
        );
        self.by_peer.insert(peer, sid);
        NewSession {
            link,
            pkt_rx,
            shutdown,
            user,
        }
    }

    fn register_peer(&mut self, sid: u32, path_idx: usize, peer: SocketAddr) -> bool {
        if path_idx >= MAX_PATHS {
            return false;
        }
        if let Some(&owner_sid) = self.by_peer.get(&peer)
            && owner_sid != sid
            && let Some(owner) = self.sessions.get(&owner_sid)
            && !owner.shutdown.is_cancelled()
            && (owner.confirmed || self.sessions.get(&sid).is_none_or(|s| s.user != owner.user))
        {
            return false;
        }
        let Some(slot) = self.sessions.get_mut(&sid) else {
            return false;
        };
        slot.confirmed = true;
        let old_peer = slot.path_peers[path_idx];
        slot.path_peers[path_idx] = Some(peer);
        if let Some(old) = old_peer
            && old != peer
            && !slot.path_peers.contains(&Some(old))
            && self.by_peer.get(&old) == Some(&sid)
        {
            self.by_peer.remove(&old);
        }
        self.by_peer.insert(peer, sid);
        true
    }

    fn remove_session(&mut self, sid: u32) -> Option<SessionSlot> {
        let slot = self.sessions.remove(&sid)?;
        for peer in slot.path_peers.into_iter().flatten() {
            if self.by_peer.get(&peer) == Some(&sid) {
                self.by_peer.remove(&peer);
            }
        }
        for cid in &slot.look_cids {
            self.by_cid.remove(cid);
        }
        Some(slot)
    }
}

/// Asynchronous Tsubasa v2 server.
pub struct TsubasaServer {
    config: ServerConfig,
}

impl TsubasaServer {
    /// Create a new [`TsubasaServer`] from [`ServerConfig`].
    pub fn new(config: ServerConfig) -> Self {
        Self { config }
    }

    /// Serve Tsubasa v2 sessions across one or more bound UDP sockets until
    /// `shutdown` is cancelled.
    pub async fn serve<F, Fut>(
        &self,
        sockets: Vec<Arc<UdpSocket>>,
        handler: F,
        shutdown: CancellationToken,
    ) -> Result<(), Error>
    where
        F: Fn(IncomingStream) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        if sockets.is_empty() {
            return Err(Error::Config("at least one UDP socket is required"));
        }

        let mut effective_cfg = self.config.clone();
        if effective_cfg.advertised_ports.is_empty() && sockets.len() > 1 {
            let mut ports = Vec::with_capacity(sockets.len());
            for sock in &sockets {
                if let Ok(addr) = sock.local_addr()
                    && addr.port() != 0
                    && !ports.contains(&addr.port())
                {
                    ports.push(addr.port());
                }
            }
            effective_cfg.advertised_ports = ports;
        }

        let state = Arc::new(Mutex::new(ServerState {
            auth: ServerAuthTable::from_config(&effective_cfg),
            sessions: HashMap::new(),
            by_peer: HashMap::new(),
            by_cid: HashMap::new(),
        }));
        let handler = Arc::new(handler);
        let config = Arc::new(effective_cfg);
        let sockets = Arc::new(sockets);

        let mut join_handles = Vec::with_capacity(sockets.len());
        for sock_idx in 0..sockets.len() {
            let socks = Arc::clone(&sockets);
            let st = Arc::clone(&state);
            let h = Arc::clone(&handler);
            let cfg = Arc::clone(&config);
            let sd = shutdown.clone();
            join_handles.push(tokio::spawn(async move {
                serve_socket(sock_idx, socks, st, cfg, h, sd).await;
            }));
        }

        for jh in join_handles {
            let _ = jh.await;
        }

        // Cancel all remaining active sessions on server shutdown.
        let sessions: Vec<CancellationToken> = state
            .lock()
            .sessions
            .drain()
            .map(|(_, s)| s.shutdown)
            .collect();
        for sd in sessions {
            sd.cancel();
        }
        Ok(())
    }
}

async fn serve_socket<F, Fut>(
    sock_idx: usize,
    sockets: Arc<Vec<Arc<UdpSocket>>>,
    state: Arc<Mutex<ServerState>>,
    config: Arc<ServerConfig>,
    handler: Arc<F>,
    shutdown: CancellationToken,
) where
    F: Fn(IncomingStream) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let socket = Arc::clone(&sockets[sock_idx]);
    let mut buf = vec![0u8; 65536];
    let mut cleanup = tokio::time::interval(Duration::from_secs(10));
    cleanup.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    // What a session cannot open may be a handshake: a client that lost its session can come back
    // from the same address, and obfuscation hides which of the two a packet is.
    let (unopened_tx, mut unopened_rx) = mpsc::channel::<Received>(MAX_UNOPENED);
    let mut flights = Flights::default();

    loop {
        let (datagram, peer, sock_idx) = tokio::select! {
            biased;

            _ = shutdown.cancelled() => break,

            _ = cleanup.tick() => {
                flights.prune(Instant::now());
                let mut st = state.lock();
                st.auth.prune_replay_cache();
                let idle_timeout = config.idle_timeout;
                let expired: Vec<u32> = st
                    .sessions
                    .iter()
                    .filter(|(_, s)| s.last_activity.elapsed() >= idle_timeout || s.shutdown.is_cancelled())
                    .map(|(&sid, _)| sid)
                    .collect();
                for sid in expired {
                    if let Some(slot) = st.remove_session(sid) {
                        slot.shutdown.cancel();
                    }
                }
                continue;
            }

            Some(unopened) = unopened_rx.recv() => unopened,

            recv_res = socket.recv_from(&mut buf) => {
                let (n, peer) = match recv_res {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let datagram = buf[..n].to_vec();

                // 1. Fast-path: check if peer or packet session ID maps to an existing active session.
                // Until a session is confirmed its peer may still be retrying the handshake, and
                // may pick any of our responses, so only the packet's own session ID counts.
                let existing_tx = {
                    let mut st = state.lock();
                    let peer_sid = st
                        .by_peer
                        .get(&peer)
                        .copied()
                        .filter(|sid| st.sessions.get(sid).is_some_and(|s| s.confirmed));
                    let sid_opt = peer_sid.or_else(|| {
                        if datagram.len() >= 4 {
                            let cand = u32::from_be_bytes([
                                datagram[0],
                                datagram[1],
                                datagram[2],
                                datagram[3],
                            ]);
                            if cand != 0 && st.sessions.contains_key(&cand) {
                                return Some(cand);
                            }
                        }
                        if let Some(&sid) =
                            data_connection_id(&datagram).and_then(|cid| st.by_cid.get(cid))
                        {
                            return Some(sid);
                        }
                        st.auth.find_obfuscated_session_id(&datagram, |cand| {
                            st.sessions.contains_key(&cand)
                        })
                    });
                    if let Some(sid) = sid_opt
                        && let Some(slot) = st.sessions.get_mut(&sid)
                        && !slot.shutdown.is_cancelled()
                    {
                        slot.last_activity = Instant::now();
                        Some(slot.pkt_tx.clone())
                    } else {
                        None
                    }
                };

                let is_plain_init = datagram.len() >= 48 && datagram[..4] == [0, 0, 0, 0];
                if let Some(tx) = existing_tx
                    && !is_plain_init
                {
                    let _ = tx.try_send((datagram, peer, sock_idx));
                    continue;
                }

                (datagram, peer, sock_idx)
            }
        };

        // 2. Try handshake authentication across all configured users.
        let (accepted, answer) = if is_long(&datagram) {
            accept_look(&mut flights, &state, &config, &shutdown, &datagram, peer)
        } else {
            let mut st = state.lock();
            let sid = st.unused_sid();
            match st.auth.try_accept_handshake(&datagram, peer, || sid) {
                Some((link, response)) => {
                    let session = st.add_session(link, Vec::new(), config.max_sessions, &shutdown);
                    (Some(session), vec![response])
                }
                None => (None, Vec::new()),
            }
        };
        for datagram in &answer {
            let _ = sockets[sock_idx].send_to(datagram, peer).await;
        }

        if let Some(session) = accepted {
            // Under the QUIC look `flights` answers a hello that comes again.
            let resp_wire = match <[Vec<u8>; 1]>::try_from(answer) {
                Ok([response]) => Some(response),
                Err(_) => None,
            };
            let state_ref = Arc::clone(&state);
            let cfg_ref = Arc::clone(&config);
            let handler_ref = Arc::clone(&handler);
            let socks_ref = Arc::clone(&sockets);
            tokio::spawn(run_server_session(
                session.link,
                session.user,
                resp_wire,
                sock_idx,
                socks_ref,
                session.pkt_rx,
                unopened_tx.clone(),
                state_ref,
                cfg_ref,
                handler_ref,
                session.shutdown,
            ));
        }
        // Unauthenticated packets are silently dropped.
    }
}

/// Take a datagram of a handshake under the QUIC look. Returns the session it makes, if any, and
/// what to answer.
fn accept_look(
    flights: &mut Flights,
    state: &Mutex<ServerState>,
    config: &ServerConfig,
    shutdown: &CancellationToken,
    datagram: &[u8],
    peer: SocketAddr,
) -> (Option<NewSession>, Vec<Vec<u8>>) {
    let now = Instant::now();
    let flight = match flights.take(datagram, peer, now) {
        LookInput::Nothing => return (None, Vec::new()),
        LookInput::Again(answer) => return (None, answer),
        LookInput::Hello(flight) => flight,
    };
    let mut st = state.lock();
    let sid = st.unused_sid();
    let Some(LookAccepted {
        session,
        answer,
        cids,
    }) = st.auth.accept_look(&flight, peer, || sid)
    else {
        flights.forget(peer, flight.dcid);
        return (None, Vec::new());
    };
    let session = st.add_session(session, cids.to_vec(), config.max_sessions, shutdown);
    (
        Some(session),
        flights.answered(peer, flight.dcid, answer, now),
    )
}

#[allow(clippy::too_many_arguments)]
async fn run_server_session<F, Fut>(
    mut link: LinkSession,
    user: String,
    server_hello_wire: Option<Vec<u8>>,
    initial_sock_idx: usize,
    sockets: Arc<Vec<Arc<UdpSocket>>>,
    mut pkt_rx: mpsc::Receiver<Received>,
    unopened_tx: mpsc::Sender<Received>,
    server_state: Arc<Mutex<ServerState>>,
    config: Arc<ServerConfig>,
    handler: Arc<F>,
    shutdown: CancellationToken,
) where
    F: Fn(IncomingStream) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let sid = link.session_id;
    let (accept_tx, mut accept_rx) = mpsc::unbounded_channel::<AcceptedFlow>();
    let (_mux_handle, mut mux) = StreamMux::new(
        Role::Responder,
        0, // learned from client's first STREAM / DATA packet
        config.mtu,
        config.fec,
        link.supports_datagram_packet(),
        config.stream_window,
        config.conn_window,
        Some(accept_tx),
    );

    let now = Instant::now();
    let mut path_endpoints: [Option<(usize, SocketAddr)>; MAX_PATHS] = [None; MAX_PATHS];
    let mut confirmed = false;
    let mut last_tx_counters = [0u64; MAX_PATHS];
    let mut path_mgr = PathManager::new(Box::new(WeightedBandwidthScheduler::new()));
    path_endpoints[0] = Some((initial_sock_idx, link.peer_addr));
    let local_addr0 = sockets[initial_sock_idx]
        .local_addr()
        .unwrap_or(link.peer_addr);
    let _ = path_mgr.add_path(
        PathId(0),
        PathRole::Primary,
        local_addr0,
        link.peer_addr,
        Box::new(OwdRateController::default()),
        now,
    );
    path_mgr.set_status(PathId(0), PathStatus::Active);
    let peer = SocketAddr::new(link.peer_addr.ip().to_canonical(), link.peer_addr.port());
    if let Ok(spare) = UdpSocket::bind(unspecified_for(peer)).await
        && let Some(size) = first_link_payload(&spare, peer).await
    {
        link.limit_to_first_link(size);
    }

    let along_enabled = link.supports_along() && config.fec;
    let mut along_tx = along_enabled.then(|| SlidingFecSender::new(SlidingFecConfig::default()));
    let mut along_rx = along_enabled.then(|| SlidingFecReceiver::new(128));

    let wake = mux.wake_notifier();
    let mut tick = tokio::time::interval(Duration::from_millis(1));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_stats_log = Instant::now();
    let mut received_valid_outer = false;
    let mut last_hello_resend = Instant::now();

    loop {
        let pacing_sleep = if link.is_ready() && mux.has_pending_data() {
            path_mgr
                .next_pacing_deadline(Instant::now())
                .map(|dl| tokio::time::sleep_until(tokio::time::Instant::from_std(dl)))
        } else {
            None
        };
        tokio::select! {
            _ = shutdown.cancelled() => {
                if let Ok(farewell) = link.build_farewell() {
                    let (tx_idx, tx_peer) =
                        path_endpoints[0].unwrap_or((initial_sock_idx, link.peer_addr));
                    let _ = sockets[tx_idx].send_to(&farewell, tx_peer).await;
                }
                break;
            }

            incoming = pkt_rx.recv() => {
                let Some(first) = incoming else {
                    break;
                };
                let mut rx_batch = Vec::with_capacity(32);
                rx_batch.push(first);
                while rx_batch.len() < 32 {
                    match pkt_rx.try_recv() {
                        Ok(next) => rx_batch.push(next),
                        Err(_) => break,
                    }
                }
                let mut should_break = false;
                for (wire, peer, sock_idx) in rx_batch {
                    match link.open_outer(&wire) {
                        Ok(outer) => {
                            received_valid_outer = true;
                            let rx_path = link.last_rx_path();
                            let rx_idx = usize::from(rx_path);
                            let now = Instant::now();
                            if rx_idx < MAX_PATHS {
                                let is_new_peer = !confirmed
                                    || path_endpoints[rx_idx].is_none_or(|(_, p)| p != peer);
                                let peer_allowed = if is_new_peer {
                                    server_state.lock().register_peer(sid, rx_idx, peer)
                                } else {
                                    true
                                };
                                if peer_allowed {
                                    confirmed = true;
                                    path_endpoints[rx_idx] = Some((sock_idx, peer));
                                    if rx_path == 0 {
                                        link.peer_addr = peer;
                                    }
                                    let pid = PathId(rx_path);
                                    if let Some(p) = path_mgr.get_path_mut(pid) {
                                        p.remote_addr = peer;
                                    } else {
                                        let local_addr =
                                            sockets[sock_idx].local_addr().unwrap_or(peer);
                                        let role = if rx_path == 0 {
                                            PathRole::Primary
                                        } else {
                                            PathRole::Secondary
                                        };
                                        let _ = path_mgr.add_path(
                                            pid,
                                            role,
                                            local_addr,
                                            peer,
                                            Box::new(OwdRateController::default()),
                                            now,
                                        );
                                    }
                                    path_mgr.set_status(pid, PathStatus::Active);
                                    path_mgr.record_rx(pid, wire.len(), now);
                                }
                            }

                            let now_us = link.elapsed_us(now);
                            let reports = link.take_incoming_reports();
                            let had_reports = !reports.is_empty();
                            for report in reports {
                                match report {
                                    IncomingReport::Full(r) => {
                                        let pid = PathId(r.path);
                                        path_mgr.on_path_report(
                                            pid,
                                            &PathFeedback::from_report(&r),
                                            now,
                                        );
                                    }
                                    IncomingReport::Short(sr) => {
                                        let pid = PathId(sr.path);
                                        let idx = usize::from(sr.path);
                                        let last_sent = last_tx_counters
                                            .get(idx)
                                            .copied()
                                            .unwrap_or(0);
                                        path_mgr.on_short_report(
                                            pid,
                                            &sr,
                                            last_sent,
                                            now_us,
                                            now,
                                        );
                                    }
                                }
                            }
                            if had_reports {
                                let (srtt, loss) = path_mgr.aggregate_rtt_and_loss();
                                if let Some(rtt) = srtt {
                                    mux.set_rtt(rtt);
                                }
                                mux.set_loss_rate(loss);
                                if let Some(tx) = along_tx.as_mut() {
                                    tx.update_loss_rate(loss);
                                }
                            }

                            match outer.frame {
                                OuterFrame::Kem { kind, n, index, seed, data } => {
                                    match link.handle_kem_frame(kind, n, index, seed, data) {
                                        Ok(replies) => {
                                            for r in replies {
                                                let _ = sockets[sock_idx].send_to(&r, peer).await;
                                            }
                                        }
                                        Err(err) => {
                                            tracing::warn!(
                                                sid,
                                                peer = %peer,
                                                error = %err,
                                                "tsubasa server KEM frame error"
                                            );
                                        }
                                    }
                                }
                                OuterFrame::ProbeReq { round, entries } => {
                                    if link.is_ready()
                                        && let Ok(replies) =
                                            link.build_probe_replies(rx_path, round, &entries)
                                    {
                                        for (reply_wire, counter) in replies {
                                            let len = reply_wire.len();
                                            let _ =
                                                sockets[sock_idx].send_to(&reply_wire, peer).await;
                                            if rx_idx < MAX_PATHS {
                                                last_tx_counters[rx_idx] = counter;
                                                path_mgr.record_tx(
                                                    PathId(rx_path),
                                                    SentPacket {
                                                        counter,
                                                        bytes: len,
                                                        sent_at: now,
                                                        app_limited: !mux.has_pending_data(),
                                                    },
                                                );
                                            }
                                        }
                                    }
                                }
                                OuterFrame::Probe { .. } => {}
                                OuterFrame::Source { n_lo, inner } => {
                                    let inners = match along_rx.as_mut() {
                                        Some(rx) => rx.take_source(n_lo, inner),
                                        None => vec![inner],
                                    };
                                    for inner in inners {
                                        deliver_along_inner(&mut mux, &inner, sid, peer);
                                    }
                                }
                                OuterFrame::Repair {
                                    last_lo,
                                    how,
                                    coded,
                                } => {
                                    if let Some(rx) = along_rx.as_mut() {
                                        match rx.on_repair(last_lo, how, coded) {
                                            Ok(recovered) => {
                                                for (_, rec_inner) in recovered {
                                                    deliver_along_inner(
                                                        &mut mux,
                                                        &rec_inner,
                                                        sid,
                                                        peer,
                                                    );
                                                }
                                            }
                                            Err(err) => {
                                                tracing::debug!(
                                                    sid,
                                                    peer = %peer,
                                                    error = %err,
                                                    "tsubasa server ALONG repair decode error"
                                                );
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    if let Err(err) = mux.on_outer_packet(outer) {
                                        tracing::warn!(
                                            sid,
                                            peer = %peer,
                                            %err,
                                            "tsubasa server mux on_outer_packet failed"
                                        );
                                    }
                                }
                            }
                            if link.farewell_received || mux.is_closed() {
                                should_break = true;
                                break;
                            }
                        }
                        Err(err) => {
                            if !received_valid_outer
                                && last_hello_resend.elapsed() >= Duration::from_millis(100)
                                && let Some(server_hello) = &server_hello_wire
                            {
                                let _ = sockets[sock_idx].send_to(server_hello, peer).await;
                                last_hello_resend = Instant::now();
                                tracing::debug!(
                                    sid,
                                    peer = %peer,
                                    len = wire.len(),
                                    "tsubasa server resent ServerHello on pre-data mismatch"
                                );
                            } else {
                                tracing::debug!(
                                    sid,
                                    peer = %peer,
                                    len = wire.len(),
                                    error = %err,
                                    "tsubasa server open_outer error"
                                );
                            }
                            if !matches!(err, Error::Proto(honk_proto_tsubasa::Error::Replay)) {
                                let _ = unopened_tx.try_send((wire, peer, sock_idx));
                            }
                        }
                    }
                }
                if should_break {
                    break;
                }
            }

            flow = accept_rx.recv() => {
                if let Some(flow) = flow {
                    match flow {
                        AcceptedFlow::Tcp { target, stream } => {
                            if config.block_cloud_metadata && is_blocked_metadata_target(&target) {
                                tracing::debug!(target = %target, user = %user, "tsubasa blocked cloud metadata TCP target");
                                stream.reset(RESET_NOT_GIVEN);
                                continue;
                            }
                            let h = Arc::clone(&handler);
                            let u = user.clone();
                            tokio::spawn(async move {
                                h(IncomingStream::Tcp { target, user: u, stream }).await;
                            });
                        }
                        AcceptedFlow::Udp { target, datagram } => {
                            if config.block_cloud_metadata && is_blocked_metadata_target(&target) {
                                tracing::debug!(target = %target, user = %user, "tsubasa blocked cloud metadata UDP target");
                                datagram.reset(RESET_NOT_GIVEN);
                                continue;
                            }
                            let h = Arc::clone(&handler);
                            let u = user.clone();
                            tokio::spawn(async move {
                                h(IncomingStream::Udp { target, user: u, datagram }).await;
                            });
                        }
                    }
                }
            }

            _ = wake.notified() => {}

            _ = async {
                if let Some(sleep) = pacing_sleep {
                    sleep.await;
                } else {
                    std::future::pending::<()>().await;
                }
            } => {}

            _ = tick.tick() => {
                path_mgr.expire_stale_inflight(Instant::now());
                let idle_timeout = if confirmed {
                    config.idle_timeout
                } else {
                    config.idle_timeout.min(UNCONFIRMED_TIMEOUT)
                };
                if link.last_activity.elapsed() >= idle_timeout {
                    break;
                }
                if link.is_ready() && last_stats_log.elapsed() >= Duration::from_secs(2) {
                    last_stats_log = Instant::now();
                    let t = path_mgr.telemetry_summary();
                    tracing::info!(
                        sid,
                        active_paths = t.active_paths,
                        probing_paths = t.probing_paths,
                        total_bw_mbps = format_args!("{:.1}", t.total_bw_mbps),
                        total_inflight_kb = t.total_inflight_kb,
                        max_loss_pct = format_args!("{:.1}", t.max_loss_pct),
                        min_srtt_ms = t.min_srtt_ms,
                        unacked = mux.unacked_len(),
                        fec_rec = mux.fec_recovered_packets(),
                        "tsubasa server telemetry"
                    );
                }
            }
        }

        // §6: never send non-KEM frames until ML-KEM-768 completes.
        if link.is_ready() {
            let now = Instant::now();
            path_mgr.watch_sizes(link.size_rules());
            for (pid, packet) in path_mgr.size_packets(now) {
                let Some((sock_idx, peer)) = path_endpoints[usize::from(pid.0)] else {
                    continue;
                };
                if let Ok((wire, counter)) = link.seal_outer_on_path(pid.0, packet) {
                    let _ = sockets[sock_idx].send_to(&wire, peer).await;
                    last_tx_counters[usize::from(pid.0)] = counter;
                    path_mgr.record_tx(
                        pid,
                        SentPacket {
                            counter,
                            bytes: wire.len(),
                            sent_at: now,
                            app_limited: true,
                        },
                    );
                }
            }
            link.set_path_limit(path_mgr.packet_limit());
            mux.set_room(link.packet_room());
            if link.avoids_a_range() {
                along_tx = None; // Its packets cannot be padded out of the range.
            }
            let est_len = link.packet_limit();
            let data_budget = path_mgr.sendable_packet_budget(est_len, Instant::now(), 32);
            match mux.poll_outbound_budget(data_budget) {
                Ok(pkts) => {
                    if mux.take_tally_sent() {
                        link.owe_report();
                    }
                    for pkt in pkts {
                        for out_pkt in wrap_outbound_along(&mut along_tx, pkt) {
                            let now = Instant::now();
                            let selected = path_mgr.path_for_now(est_len, now);
                            let (pid, tx_sock_idx, tx_peer) = match path_endpoints
                                .get(usize::from(selected.0))
                                .copied()
                                .flatten()
                            {
                                Some((sidx, addr)) => (selected, sidx, addr),
                                None => {
                                    let (sidx, addr) = path_endpoints[0]
                                        .unwrap_or((initial_sock_idx, link.peer_addr));
                                    (PathId(0), sidx, addr)
                                }
                            };
                            if let Ok((wire, counter)) = link.seal_outer_on_path(pid.0, out_pkt) {
                                let len = wire.len();
                                let _ = sockets[tx_sock_idx].send_to(&wire, tx_peer).await;
                                last_tx_counters[usize::from(pid.0)] = counter;
                                path_mgr.record_tx(
                                    pid,
                                    SentPacket {
                                        counter,
                                        bytes: len,
                                        sent_at: now,
                                        app_limited: !mux.has_pending_data(),
                                    },
                                );
                            }
                        }
                    }
                }
                Err(_) => break,
            }
            if let Some(tx) = along_tx.as_mut() {
                for repair_frame in tx.poll_repairs() {
                    let now = Instant::now();
                    let selected = path_mgr.path_for_now(est_len, now);
                    let (pid, tx_sock_idx, tx_peer) = match path_endpoints
                        .get(usize::from(selected.0))
                        .copied()
                        .flatten()
                    {
                        Some((sidx, addr)) => (selected, sidx, addr),
                        None => {
                            let (sidx, addr) =
                                path_endpoints[0].unwrap_or((initial_sock_idx, link.peer_addr));
                            (PathId(0), sidx, addr)
                        }
                    };
                    if let Ok((wire, counter)) =
                        link.seal_outer_on_path(pid.0, OuterPacket::new(repair_frame))
                    {
                        let len = wire.len();
                        let _ = sockets[tx_sock_idx].send_to(&wire, tx_peer).await;
                        last_tx_counters[usize::from(pid.0)] = counter;
                        path_mgr.record_tx(
                            pid,
                            SentPacket {
                                counter,
                                bytes: len,
                                sent_at: now,
                                app_limited: !mux.has_pending_data(),
                            },
                        );
                    }
                }
            }
            if link.should_send_report() {
                let now = Instant::now();
                let selected = path_mgr.path_for_now(64, now);
                let (pid, tx_sock_idx, tx_peer) = match path_endpoints
                    .get(usize::from(selected.0))
                    .copied()
                    .flatten()
                {
                    Some((sidx, addr)) => (selected, sidx, addr),
                    None => {
                        let (sidx, addr) =
                            path_endpoints[0].unwrap_or((initial_sock_idx, link.peer_addr));
                        (PathId(0), sidx, addr)
                    }
                };
                if let Ok(Some((wire, counter))) = link.poll_standalone_report_on_path(pid.0) {
                    let len = wire.len();
                    let _ = sockets[tx_sock_idx].send_to(&wire, tx_peer).await;
                    last_tx_counters[usize::from(pid.0)] = counter;
                    path_mgr.record_tx(
                        pid,
                        SentPacket {
                            counter,
                            bytes: len,
                            sent_at: now,
                            app_limited: !mux.has_pending_data(),
                        },
                    );
                }
            }
        }

        if mux.is_closed() {
            break;
        }
    }

    mux.shutdown_all();
    let _ = server_state.lock().remove_session(sid);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_state_with_sessions(entries: &[(u32, SocketAddr)]) -> ServerState {
        let cfg = ServerConfig::new(vec![("alice".into(), "test-pw".into())]);
        let mut st = ServerState {
            auth: ServerAuthTable::from_config(&cfg),
            sessions: HashMap::new(),
            by_peer: HashMap::new(),
            by_cid: HashMap::new(),
        };
        for &(sid, peer) in entries {
            let (pkt_tx, _pkt_rx) = mpsc::channel(8);
            let mut path_peers = [None; MAX_PATHS];
            path_peers[0] = Some(peer);
            st.sessions.insert(
                sid,
                SessionSlot {
                    user: "alice".to_owned(),
                    path_peers,
                    confirmed: true,
                    last_activity: Instant::now(),
                    pkt_tx,
                    shutdown: CancellationToken::new(),
                    look_cids: Vec::new(),
                },
            );
            st.by_peer.insert(peer, sid);
        }
        st
    }

    #[test]
    fn a_look_makes_a_session_once_its_password_may_be_tried() {
        let mut state = make_state_with_sessions(&[]);
        let config = ServerConfig::new(Vec::new());
        let mut flights = Flights::default();
        let mut client = crate::look::tests::flight(None);
        let peer = "192.0.2.1:5000".parse().unwrap();
        let mut send = |state: ServerState| {
            let state = Mutex::new(state);
            let [first, second] = client.datagrams();
            let shutdown = CancellationToken::new();
            let mut take = |d| accept_look(&mut flights, &state, &config, &shutdown, d, peer);
            assert!(take(&first).0.is_none());
            let (session, answer) = take(&second);
            (session.is_some(), answer.len(), state.into_inner())
        };

        state.auth.look_tries = crate::look::tests::no_tries();
        let (made, answers, mut state) = send(state);
        assert_eq!((made, answers), (false, 0), "no tries are left");
        state.auth.look_tries = Default::default();
        let (made, answers, mut state) = send(state);
        assert_eq!((made, answers), (true, 2), "the same hello, sent again");

        assert_eq!(state.by_cid.len(), MAX_PATHS);
        let sid = *state.sessions.keys().next().unwrap();
        state.remove_session(sid);
        assert!(state.by_cid.is_empty());
    }

    #[test]
    fn register_peer_prevents_cross_session_hijack() {
        let p1: SocketAddr = "127.0.0.1:40001".parse().unwrap();
        let p2: SocketAddr = "127.0.0.1:40002".parse().unwrap();
        let mut st = make_state_with_sessions(&[(1, p1), (2, p2)]);

        assert!(!st.register_peer(2, 1, p1));
        assert_eq!(st.by_peer.get(&p1), Some(&1));
        assert_eq!(st.sessions[&2].path_peers[1], None);

        // Once session 1 is cancelled, session 2 may claim the address.
        st.sessions[&1].shutdown.cancel();
        assert!(st.register_peer(2, 1, p1));
        assert_eq!(st.by_peer.get(&p1), Some(&2));
        assert_eq!(st.sessions[&2].path_peers[1], Some(p1));
    }

    #[test]
    fn unconfirmed_session_yields_its_peer_to_the_same_user_only() {
        let p1: SocketAddr = "127.0.0.1:40001".parse().unwrap();
        let p2: SocketAddr = "127.0.0.1:40002".parse().unwrap();
        let mut st = make_state_with_sessions(&[(1, p2), (2, p1)]);
        st.sessions.get_mut(&2).unwrap().confirmed = false;

        st.sessions.get_mut(&1).unwrap().user = "bob".to_owned();
        assert!(!st.register_peer(1, 0, p1));
        st.sessions.get_mut(&1).unwrap().user = "alice".to_owned();
        assert!(st.register_peer(1, 0, p1));
        assert_eq!(st.by_peer.get(&p1), Some(&1));
    }

    #[test]
    fn register_peer_is_bounded_and_evicts_stale_migrated_addresses() {
        let p0: SocketAddr = "127.0.0.1:50000".parse().unwrap();
        let mut st = make_state_with_sessions(&[(1, p0)]);

        for i in 1..50u16 {
            let addr: SocketAddr = format!("127.0.0.1:{}", 50000 + i).parse().unwrap();
            assert!(st.register_peer(1, 1, addr));
            assert!(st.by_peer.len() <= 2);
            if i > 1 {
                let prev: SocketAddr = format!("127.0.0.1:{}", 50000 + i - 1).parse().unwrap();
                assert!(!st.by_peer.contains_key(&prev));
            }
        }

        for path_idx in 0..MAX_PATHS {
            let addr: SocketAddr = format!("127.0.0.1:{}", 51000 + path_idx).parse().unwrap();
            assert!(st.register_peer(1, path_idx, addr));
        }
        assert_eq!(st.by_peer.len(), MAX_PATHS);
        assert!(!st.register_peer(1, MAX_PATHS, "127.0.0.1:52000".parse().unwrap()));

        assert!(st.remove_session(1).is_some());
        assert!(st.by_peer.is_empty());
    }
}
