//! High-level [`TsubasaClient`] reusing a shared authenticated UDP session and
//! [`StreamMux`] across concurrent TCP and UDP requests with transparent reconnect.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::{MAX_PATHS, Role};
use honk_proto_tsubasa::wire::OuterFrame;
use parking_lot::Mutex as SyncMutex;
use tokio::net::UdpSocket;
use tokio::sync::{Mutex as AsyncMutex, mpsc};
use tokio_util::sync::CancellationToken;

use crate::Error;
use crate::cc::{OwdRateController, PathFeedback, SentPacket};
use crate::config::ClientConfig;
use crate::datagram::TsubasaDatagram;
use crate::link::{IncomingReport, LinkSession, client_handshake};
use crate::multipath::{
    PathId, PathManager, PathRole, PathSnapshot, PathStatus, WeightedBandwidthScheduler,
};
use crate::mux::{MuxDriver, StreamMux, random_token};
use crate::socket::UdpSocketFactory;
use crate::stream::TsubasaStream;

struct ActiveSession {
    mux: StreamMux,
    shutdown: CancellationToken,
    path_snapshots: Arc<SyncMutex<Vec<PathSnapshot>>>,
}

/// Asynchronous Tsubasa v2 client managing a shared UDP session & [`StreamMux`].
pub struct TsubasaClient {
    config: ClientConfig,
    socket_factory: Arc<dyn UdpSocketFactory>,
    active: AsyncMutex<Option<ActiveSession>>,
}

impl TsubasaClient {
    /// Create a new [`TsubasaClient`] using the supplied [`UdpSocketFactory`].
    pub fn new(config: ClientConfig, socket_factory: Arc<dyn UdpSocketFactory>) -> Self {
        Self {
            config,
            socket_factory,
            active: AsyncMutex::new(None),
        }
    }

    /// Open a multiplexed reliable TCP stream to `target` (`"host:port"`).
    ///
    /// Reuses the shared authenticated session across concurrent requests and
    /// transparently reconnects if the previous session went idle or closed.
    pub async fn open_tcp(&self, target: &str) -> Result<TsubasaStream, Error> {
        let mux = self.ensure_session().await?;
        mux.open_tcp(target)
    }

    /// Open a multiplexed UDP datagram flow to `target` (`"host:port"`).
    pub async fn open_udp(&self, target: &str) -> Result<TsubasaDatagram, Error> {
        let mux = self.ensure_session().await?;
        mux.open_udp(target)
    }

    /// Return a snapshot of the active session's multipath legs (empty if no
    /// session is currently active).
    pub async fn path_snapshots(&self) -> Vec<PathSnapshot> {
        let guard = self.active.lock().await;
        guard
            .as_ref()
            .map(|sess| sess.path_snapshots.lock().clone())
            .unwrap_or_default()
    }

    /// Gracefully close the active session (sending a Tsubasa farewell frame).
    pub async fn close(&self) {
        let mut guard = self.active.lock().await;
        if let Some(sess) = guard.take() {
            sess.mux.close();
            sess.shutdown.cancel();
        }
    }

    async fn ensure_session(&self) -> Result<StreamMux, Error> {
        let mut guard = self.active.lock().await;
        if let Some(sess) = guard.as_ref()
            && !sess.mux.is_closed()
            && !sess.shutdown.is_cancelled()
        {
            return Ok(sess.mux.clone());
        }

        let bind_addr = match self.config.server_addr.ip() {
            IpAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
            IpAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
        };
        let socket = self
            .socket_factory
            .bind_udp(bind_addr, self.config.server_addr)
            .await?;

        let link = client_handshake(&socket, &self.config).await?;
        let token = random_token();
        let (mux, driver) = StreamMux::new(
            Role::Initiator,
            token,
            self.config.mtu,
            self.config.fec,
            link.supports_datagram_packet(),
            self.config.stream_window,
            self.config.conn_window,
            None,
        );

        let shutdown = CancellationToken::new();
        let task_shutdown = shutdown.clone();
        let path_snapshots = Arc::new(SyncMutex::new(Vec::new()));
        let task_snapshots = Arc::clone(&path_snapshots);
        let socket_factory = Arc::clone(&self.socket_factory);
        let config = self.config.clone();
        tokio::spawn(run_client_session(
            socket,
            socket_factory,
            config,
            link,
            driver,
            task_snapshots,
            task_shutdown,
        ));

        *guard = Some(ActiveSession {
            mux: mux.clone(),
            shutdown,
            path_snapshots,
        });
        Ok(mux)
    }
}

struct ClientPathSlot {
    socket: Arc<UdpSocket>,
    remote_addr: SocketAddr,
    last_tx_counter: u64,
}

fn unspecified_for(target: SocketAddr) -> SocketAddr {
    match target.ip() {
        IpAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
        IpAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
    }
}

fn build_candidate_remotes(
    primary: SocketAddr,
    server_ports: &[u16],
    also: &[SocketAddr],
    peer_ports: &[u16],
) -> Vec<SocketAddr> {
    let mut out = vec![primary];
    for &port in server_ports {
        if port != 0 {
            let cand = SocketAddr::new(primary.ip(), port);
            if !out.contains(&cand) {
                out.push(cand);
            }
        }
    }
    for &addr in also {
        if addr.port() != 0 && !out.contains(&addr) {
            out.push(addr);
        }
    }
    for &port in peer_ports {
        if port != 0 {
            let cand = SocketAddr::new(primary.ip(), port);
            if !out.contains(&cand) {
                out.push(cand);
            }
        }
    }
    out
}

fn spawn_udp_reader(
    path_id: u8,
    socket: Arc<UdpSocket>,
    tx: mpsc::Sender<(u8, Vec<u8>, SocketAddr)>,
    cancel: CancellationToken,
) {
    tokio::spawn(async move {
        let mut buf = vec![0u8; 65536];
        loop {
            tokio::select! {
                biased;

                _ = cancel.cancelled() => break,
                res = socket.recv_from(&mut buf) => {
                    match res {
                        Ok((n, from)) => {
                            let pkt = buf[..n].to_vec();
                            tokio::select! {
                                biased;
                                _ = cancel.cancelled() => break,
                                send_res = tx.send((path_id, pkt, from)) => {
                                    if send_res.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
            }
        }
    });
}

async fn send_on_path(
    slot: &mut ClientPathSlot,
    pid: PathId,
    wire: Vec<u8>,
    counter: u64,
    path_mgr: &mut PathManager,
    now: Instant,
) {
    slot.last_tx_counter = counter;
    let len = wire.len();
    let _ = slot.socket.send_to(&wire, slot.remote_addr).await;
    path_mgr.record_tx(
        pid,
        SentPacket {
            counter,
            bytes: len,
            sent_at: now,
            app_limited: false,
        },
    );
}

fn feed_incoming_reports(
    link: &mut LinkSession,
    path_mgr: &mut PathManager,
    paths: &[Option<ClientPathSlot>; MAX_PATHS],
    now: Instant,
) {
    let now_us = link.elapsed_us(now);
    for report in link.take_incoming_reports() {
        match report {
            IncomingReport::Full(r) => {
                let pid = PathId(r.path);
                if path_mgr
                    .get_path(pid)
                    .is_some_and(|p| p.status == PathStatus::Probing)
                {
                    path_mgr.set_status(pid, PathStatus::Active);
                }
                path_mgr.on_path_report(pid, &PathFeedback::from_report(&r), now);
            }
            IncomingReport::Short(sr) => {
                let pid = PathId(sr.path);
                if path_mgr
                    .get_path(pid)
                    .is_some_and(|p| p.status == PathStatus::Probing)
                {
                    path_mgr.set_status(pid, PathStatus::Active);
                }
                let last_sent = paths
                    .get(usize::from(sr.path))
                    .and_then(Option::as_ref)
                    .map_or(0, |s| s.last_tx_counter);
                path_mgr.on_short_report(pid, &sr, last_sent, now_us, now);
            }
        }
    }
}

async fn run_client_session(
    socket: Arc<UdpSocket>,
    socket_factory: Arc<dyn UdpSocketFactory>,
    config: ClientConfig,
    mut link: LinkSession,
    mut mux: MuxDriver,
    path_snapshots: Arc<SyncMutex<Vec<PathSnapshot>>>,
    shutdown: CancellationToken,
) {
    let peer = link.peer_addr;
    let keepalive = config.keepalive;
    let idle_timeout = config.idle_timeout;
    let multipath_requested =
        config.paths > 1 || !config.server_ports.is_empty() || !config.also.is_empty();

    let rx_cancel = shutdown.child_token();
    let (rx_tx, mut rx_rx) = mpsc::channel::<(u8, Vec<u8>, SocketAddr)>(512);
    spawn_udp_reader(0, Arc::clone(&socket), rx_tx.clone(), rx_cancel.clone());

    let now = Instant::now();
    let mut path_mgr = PathManager::new(Box::new(WeightedBandwidthScheduler::new()));
    let local_addr0 = socket
        .local_addr()
        .unwrap_or_else(|_| unspecified_for(peer));
    let _ = path_mgr.add_path(
        PathId(0),
        PathRole::Primary,
        local_addr0,
        peer,
        Box::new(OwdRateController::default()),
        now,
    );
    path_mgr.set_status(PathId(0), PathStatus::Active);

    let mut paths: [Option<ClientPathSlot>; MAX_PATHS] = [const { None }; MAX_PATHS];
    paths[0] = Some(ClientPathSlot {
        socket: Arc::clone(&socket),
        remote_addr: peer,
        last_tx_counter: 0,
    });
    *path_snapshots.lock() = path_mgr.snapshots(0, now);
    let mut secondary_paths_spawned = false;

    let wake = mux.wake_notifier();
    let mut tick = tokio::time::interval(Duration::from_millis(5));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        tokio::select! {
            biased;

            _ = shutdown.cancelled() => {
                if let Ok(farewell) = link.build_farewell() {
                    let _ = socket.send_to(&farewell, peer).await;
                }
                break;
            }

            incoming = rx_rx.recv() => {
                let Some((slot_idx, wire, from)) = incoming else {
                    break;
                };
                let expected_remote = paths
                    .get(usize::from(slot_idx))
                    .and_then(Option::as_ref)
                    .map(|s| s.remote_addr);
                if expected_remote != Some(from) {
                    continue;
                }
                match link.open_outer(&wire) {
                    Ok(outer) => {
                        let rx_path = link.last_rx_path();
                        let now = Instant::now();
                        if usize::from(rx_path) < MAX_PATHS {
                            let pid = PathId(rx_path);
                            if path_mgr
                                .get_path(pid)
                                .is_some_and(|p| p.status == PathStatus::Probing)
                            {
                                path_mgr.set_status(pid, PathStatus::Active);
                            }
                            path_mgr.record_rx(pid, wire.len(), now);
                        }
                        feed_incoming_reports(&mut link, &mut path_mgr, &paths, now);

                        if multipath_requested
                            && secondary_paths_spawned
                            && let Some(new_ports) = link.take_new_peer_ports()
                        {
                            let remotes = build_candidate_remotes(
                                peer,
                                &config.server_ports,
                                &config.also,
                                &new_ports,
                            );
                            if remotes.len() > 1 {
                                for (idx, slot_opt) in paths.iter_mut().enumerate().skip(1) {
                                    let Some(slot) = slot_opt.as_mut() else {
                                        continue;
                                    };
                                    let target = remotes[idx % remotes.len()];
                                    if slot.remote_addr == peer && target != peer {
                                        slot.remote_addr = target;
                                        let pid = PathId(idx as u8);
                                        if let Some(p) = path_mgr.get_path_mut(pid) {
                                            p.remote_addr = target;
                                        }
                                        if let Ok((ka, counter)) =
                                            link.build_keepalive_on_path(idx as u8, true)
                                        {
                                            send_on_path(slot, pid, ka, counter, &mut path_mgr, now)
                                                .await;
                                        }
                                    }
                                }
                            }
                        }

                        match outer.frame {
                            OuterFrame::Kem { kind, n: kn, index, seed, data } => {
                                match link.handle_kem_frame(kind, kn, index, seed, data) {
                                    Ok(replies) => {
                                        for r in replies {
                                            let _ = socket.send_to(&r, peer).await;
                                        }
                                    }
                                    Err(err) => {
                                        tracing::warn!(
                                            sid = link.session_id,
                                            peer = %peer,
                                            error = %err,
                                            "tsubasa client KEM frame error"
                                        );
                                    }
                                }
                            }
                            OuterFrame::ProbeReq { round, entries } => {
                                if link.is_ready()
                                    && let Ok(replies) =
                                        link.build_probe_replies(rx_path, round, &entries)
                                {
                                    let tx_idx = if paths
                                        .get(usize::from(rx_path))
                                        .and_then(Option::as_ref)
                                        .is_some()
                                    {
                                        usize::from(rx_path)
                                    } else {
                                        0
                                    };
                                    if let Some(slot) = paths[tx_idx].as_mut() {
                                        let pid = PathId(tx_idx as u8);
                                        for (reply_wire, counter) in replies {
                                            send_on_path(
                                                slot,
                                                pid,
                                                reply_wire,
                                                counter,
                                                &mut path_mgr,
                                                now,
                                            )
                                            .await;
                                        }
                                    }
                                }
                            }
                            OuterFrame::Probe { .. } => {}
                            _ => {
                                if let Err(err) = mux.on_outer_packet(outer) {
                                    tracing::warn!(
                                        sid = link.session_id,
                                        peer = %peer,
                                        %err,
                                        "tsubasa client mux on_outer_packet failed"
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
                            sid = link.session_id,
                            peer = %from,
                            len = wire.len(),
                            error = %err,
                            "tsubasa client open_outer error"
                        );
                    }
                }
            }

            _ = wake.notified() => {}

            _ = tick.tick() => {
                if link.last_activity.elapsed() >= idle_timeout {
                    if link.is_ready()
                        && let Ok(farewell) = link.build_farewell()
                    {
                        let _ = socket.send_to(&farewell, peer).await;
                    }
                    break;
                }
                if let Ok(Some(kem_req)) = link.poll_kem_retry() {
                    let _ = socket.send_to(&kem_req, peer).await;
                }
                if link.is_ready() && link.last_tx.elapsed() >= keepalive {
                    let now = Instant::now();
                    if let Some(slot) = paths[0].as_mut()
                        && let Ok((ka, counter)) = link.build_keepalive_on_path(0, false)
                    {
                        send_on_path(slot, PathId(0), ka, counter, &mut path_mgr, now).await;
                    }
                    for (idx, slot_opt) in paths.iter_mut().enumerate().skip(1) {
                        let Some(slot) = slot_opt.as_mut() else {
                            continue;
                        };
                        let pid = PathId(idx as u8);
                        if path_mgr
                            .get_path(pid)
                            .is_some_and(|p| p.status == PathStatus::Probing)
                            && let Ok((ka, counter)) =
                                link.build_keepalive_on_path(idx as u8, true)
                        {
                            send_on_path(slot, pid, ka, counter, &mut path_mgr, now).await;
                        }
                    }
                }
            }
        }

        // Spawn secondary multipath sockets once ML-KEM-768 has completed.
        if link.is_ready() && !secondary_paths_spawned {
            secondary_paths_spawned = true;
            if multipath_requested {
                let remotes = build_candidate_remotes(
                    peer,
                    &config.server_ports,
                    &config.also,
                    link.peer_ports(),
                );
                let desired = usize::from(config.effective_paths())
                    .max(remotes.len().min(MAX_PATHS))
                    .clamp(1, MAX_PATHS);
                let now = Instant::now();
                for idx in 1..desired {
                    let target = remotes[idx % remotes.len()];
                    let bind_addr = unspecified_for(target);
                    match socket_factory.bind_udp(bind_addr, target).await {
                        Ok(sec_sock) => {
                            let local_addr = sec_sock.local_addr().unwrap_or(bind_addr);
                            let pid = PathId(idx as u8);
                            if path_mgr
                                .add_path(
                                    pid,
                                    PathRole::Secondary,
                                    local_addr,
                                    target,
                                    Box::new(OwdRateController::default()),
                                    now,
                                )
                                .is_ok()
                            {
                                spawn_udp_reader(
                                    idx as u8,
                                    Arc::clone(&sec_sock),
                                    rx_tx.clone(),
                                    rx_cancel.clone(),
                                );
                                let mut slot = ClientPathSlot {
                                    socket: sec_sock,
                                    remote_addr: target,
                                    last_tx_counter: 0,
                                };
                                if let Ok((wire, counter)) =
                                    link.build_keepalive_on_path(idx as u8, true)
                                {
                                    send_on_path(&mut slot, pid, wire, counter, &mut path_mgr, now)
                                        .await;
                                }
                                paths[idx] = Some(slot);
                            }
                        }
                        Err(err) => {
                            tracing::debug!(
                                sid = link.session_id,
                                path = idx,
                                target = %target,
                                error = %err,
                                "tsubasa client failed to bind secondary multipath socket"
                            );
                        }
                    }
                }
            }
        }

        // §6: never send non-KEM frames (OPEN/STREAM/DATA) until ML-KEM-768 completes.
        if link.is_ready() {
            match mux.poll_outbound() {
                Ok(pkts) => {
                    if mux.take_tally_sent() {
                        link.owe_report();
                    }
                    let est_len = usize::from(config.mtu);
                    for pkt in pkts {
                        let now = Instant::now();
                        let selected = path_mgr.select_path(est_len, now).unwrap_or(PathId(0));
                        let tx_idx = if paths
                            .get(usize::from(selected.0))
                            .and_then(Option::as_ref)
                            .is_some()
                        {
                            usize::from(selected.0)
                        } else {
                            0
                        };
                        let pid = PathId(tx_idx as u8);
                        if let Some(slot) = paths[tx_idx].as_mut()
                            && let Ok((wire, counter)) = link.seal_outer_on_path(pid.0, pkt)
                        {
                            send_on_path(slot, pid, wire, counter, &mut path_mgr, now).await;
                        }
                    }
                }
                Err(_) => break,
            }
            if link.should_send_report() {
                let now = Instant::now();
                let selected = path_mgr.select_path(64, now).unwrap_or(PathId(0));
                let tx_idx = if paths
                    .get(usize::from(selected.0))
                    .and_then(Option::as_ref)
                    .is_some()
                {
                    usize::from(selected.0)
                } else {
                    0
                };
                let pid = PathId(tx_idx as u8);
                if let Some(slot) = paths[tx_idx].as_mut()
                    && let Ok(Some((wire, counter))) = link.poll_standalone_report_on_path(pid.0)
                {
                    send_on_path(slot, pid, wire, counter, &mut path_mgr, now).await;
                }
            }
        }

        *path_snapshots.lock() = path_mgr.snapshots(0, Instant::now());

        if mux.is_closed() {
            if link.is_ready()
                && let Ok(farewell) = link.build_farewell()
            {
                let _ = socket.send_to(&farewell, peer).await;
            }
            break;
        }
    }

    rx_cancel.cancel();
    mux.shutdown_all();
    shutdown.cancel();
}
