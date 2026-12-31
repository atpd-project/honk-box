//! High-level [`TsubasaServer`] handling multi-user authentication, bounded
//! sessions with `v314.03` heaviest-user eviction, cloud-metadata SSRF guard,
//! and incoming TCP/UDP stream dispatch.

use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::wire::OuterFrame;
use parking_lot::Mutex;
use rand::RngExt as _;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::Error;
use crate::config::{ServerConfig, is_blocked_metadata_target};
use crate::datagram::TsubasaDatagram;
use crate::link::{LinkSession, ServerAuthTable, select_eviction_victim};
use crate::mux::{AcceptedFlow, RESET_NOT_GIVEN, StreamMux};
use crate::stream::TsubasaStream;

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
    peer: SocketAddr,
    last_activity: Instant,
    pkt_tx: mpsc::Sender<(Vec<u8>, SocketAddr, Arc<UdpSocket>)>,
    shutdown: CancellationToken,
}

struct ServerState {
    auth: ServerAuthTable,
    sessions: HashMap<u32, SessionSlot>,
    by_peer: HashMap<SocketAddr, u32>,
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

        let state = Arc::new(Mutex::new(ServerState {
            auth: ServerAuthTable::from_config(&self.config),
            sessions: HashMap::new(),
            by_peer: HashMap::new(),
        }));
        let handler = Arc::new(handler);
        let config = Arc::new(self.config.clone());

        let mut join_handles = Vec::with_capacity(sockets.len());
        for socket in sockets {
            let st = Arc::clone(&state);
            let h = Arc::clone(&handler);
            let cfg = Arc::clone(&config);
            let sd = shutdown.clone();
            join_handles.push(tokio::spawn(async move {
                serve_socket(socket, st, cfg, h, sd).await;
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
    socket: Arc<UdpSocket>,
    state: Arc<Mutex<ServerState>>,
    config: Arc<ServerConfig>,
    handler: Arc<F>,
    shutdown: CancellationToken,
) where
    F: Fn(IncomingStream) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let mut buf = vec![0u8; 65536];
    let mut cleanup = tokio::time::interval(Duration::from_secs(10));
    cleanup.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        tokio::select! {
            biased;

            _ = shutdown.cancelled() => break,

            _ = cleanup.tick() => {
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
                    if let Some(slot) = st.sessions.remove(&sid) {
                        if st.by_peer.get(&slot.peer) == Some(&sid) {
                            st.by_peer.remove(&slot.peer);
                        }
                        slot.shutdown.cancel();
                    }
                }
            }

            recv_res = socket.recv_from(&mut buf) => {
                let (n, peer) = match recv_res {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let datagram = buf[..n].to_vec();

                // 1. Fast-path: check if peer maps to an existing active session.
                let existing_tx = {
                    let mut st = state.lock();
                    let sid_opt = st.by_peer.get(&peer).copied().or_else(|| {
                        if datagram.len() >= 4 {
                            let cand = u32::from_be_bytes([
                                datagram[0],
                                datagram[1],
                                datagram[2],
                                datagram[3],
                            ]);
                            if cand != 0 && st.sessions.contains_key(&cand) {
                                Some(cand)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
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

                // Note: if the packet looks like a new handshake from the same peer
                // (e.g., client reconnected on the same port), try handshake auth if
                // existing_tx is None, OR let's check handshake first only when
                // peer is unknown or datagram starts with 0x00000000.
                let is_plain_init = datagram.len() >= 48 && datagram[..4] == [0, 0, 0, 0];
                if let Some(tx) = existing_tx
                    && !is_plain_init
                {
                    let _ = tx.try_send((datagram, peer, Arc::clone(&socket)));
                    continue;
                }

                // 2. Try handshake authentication across all configured users.
                let accepted = {
                    let mut st = state.lock();
                    let used_sids: Vec<u32> = st.sessions.keys().copied().collect();
                    let result = st.auth.try_accept_handshake(&datagram, peer, || {
                        loop {
                            let cand: u32 = rand::rng().random();
                            if cand != 0 && !used_sids.contains(&cand) {
                                return cand;
                            }
                        }
                    });

                    if let Some((link, resp_wire)) = result {
                        // Enforce max_sessions with v314.03 heaviest-user oldest-idle eviction.
                        while st.sessions.len() >= config.max_sessions.max(1) {
                            let victim = select_eviction_victim(
                                st.sessions
                                    .iter()
                                    .map(|(&sid, s)| (sid, s.user.as_str(), s.last_activity)),
                            );
                            if let Some(vsid) = victim {
                                if let Some(evicted) = st.sessions.remove(&vsid) {
                                    if st.by_peer.get(&evicted.peer) == Some(&vsid) {
                                        st.by_peer.remove(&evicted.peer);
                                    }
                                    evicted.shutdown.cancel();
                                }
                            } else {
                                break;
                            }
                        }

                        let sid = link.session_id;
                        let user = link.user.clone().unwrap_or_default();
                        let (pkt_tx, pkt_rx) = mpsc::channel(512);
                        let sess_shutdown = shutdown.child_token();
                        st.sessions.insert(
                            sid,
                            SessionSlot {
                                user: user.clone(),
                                peer,
                                last_activity: Instant::now(),
                                pkt_tx,
                                shutdown: sess_shutdown.clone(),
                            },
                        );
                        st.by_peer.insert(peer, sid);
                        Some((link, resp_wire, pkt_rx, sess_shutdown, user))
                    } else {
                        None
                    }
                };

                if let Some((link, resp_wire, pkt_rx, sess_shutdown, user)) = accepted {
                    let _ = socket.send_to(&resp_wire, peer).await;
                    let state_ref = Arc::clone(&state);
                    let cfg_ref = Arc::clone(&config);
                    let handler_ref = Arc::clone(&handler);
                    let sock_ref = Arc::clone(&socket);
                    tokio::spawn(run_server_session(
                        link,
                        user,
                        sock_ref,
                        pkt_rx,
                        state_ref,
                        cfg_ref,
                        handler_ref,
                        sess_shutdown,
                    ));
                }
                // Unauthenticated packets are silently dropped.
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_server_session<F, Fut>(
    mut link: LinkSession,
    user: String,
    mut reply_socket: Arc<UdpSocket>,
    mut pkt_rx: mpsc::Receiver<(Vec<u8>, SocketAddr, Arc<UdpSocket>)>,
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
    let wake = mux.wake_notifier();
    let mut tick = tokio::time::interval(Duration::from_millis(5));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        tokio::select! {
            biased;

            _ = shutdown.cancelled() => {
                if let Ok(farewell) = link.build_farewell() {
                    let _ = reply_socket.send_to(&farewell, link.peer_addr).await;
                }
                break;
            }

            incoming = pkt_rx.recv() => {
                let Some((wire, peer, sock)) = incoming else {
                    break;
                };
                match link.open_outer(&wire) {
                    Ok(outer) => {
                        link.peer_addr = peer;
                        reply_socket = sock;
                        match outer.frame {
                            OuterFrame::Kem { kind, n, index, seed, data } => {
                                match link.handle_kem_frame(kind, n, index, seed, data) {
                                    Ok(replies) => {
                                        for r in replies {
                                            let _ = reply_socket.send_to(&r, link.peer_addr).await;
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
                            break;
                        }
                    }
                    Err(err) => {
                        tracing::debug!(
                            sid,
                            peer = %peer,
                            len = wire.len(),
                            error = %err,
                            "tsubasa server open_outer error"
                        );
                    }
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

            _ = tick.tick() => {
                if link.last_activity.elapsed() >= config.idle_timeout {
                    break;
                }
            }
        }

        // §6: never send non-KEM frames until ML-KEM-768 completes.
        if link.is_ready() {
            match mux.poll_outbound() {
                Ok(pkts) => {
                    if mux.take_tally_sent() {
                        link.owe_report();
                    }
                    for pkt in pkts {
                        if let Ok(wire) = link.seal_outer(pkt) {
                            let _ = reply_socket.send_to(&wire, link.peer_addr).await;
                        }
                    }
                }
                Err(_) => break,
            }
            if let Ok(Some(wire)) = link.poll_standalone_report() {
                let _ = reply_socket.send_to(&wire, link.peer_addr).await;
            }
        }

        if mux.is_closed() {
            break;
        }
    }

    mux.shutdown_all();
    let mut st = server_state.lock();
    if let Some(slot) = st.sessions.remove(&sid)
        && st.by_peer.get(&slot.peer) == Some(&sid)
    {
        st.by_peer.remove(&slot.peer);
    }
}
