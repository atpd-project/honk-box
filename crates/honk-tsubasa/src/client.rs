//! High-level [`TsubasaClient`] reusing a shared authenticated UDP session and
//! [`StreamMux`] across concurrent TCP and UDP requests with transparent reconnect.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::{MAX_PATHS, Role};
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};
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
use crate::sliding_fec::{
    SlidingFecConfig, SlidingFecReceiver, SlidingFecSender, deliver_along_inner,
    wrap_outbound_along,
};
use crate::socket::{UdpSocketFactory, first_link_payload, unspecified_for};
use crate::stream::TsubasaStream;

/// A browser's, with a request that waits for its answer (§5.6).
const LOOK_KEEPALIVE: Duration = Duration::from_secs(27);

/// How long a session sends nothing before a KEEPALIVE, and hears nothing before it ends. Several
/// of the former may be lost.
fn idle_times(config: &ClientConfig) -> (Duration, Duration) {
    match config.look_site {
        Some(_) => (LOOK_KEEPALIVE, config.idle_timeout.max(LOOK_KEEPALIVE * 4)),
        None => (config.keepalive, config.idle_timeout),
    }
}

struct ActiveSession {
    mux: StreamMux,
    shutdown: CancellationToken,
    path_snapshots: Arc<SyncMutex<Vec<PathSnapshot>>>,
    along_negotiated: bool,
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

    /// True if the active session negotiated `CAP_ALONG` (bit 17, sliding-window FEC).
    pub async fn supports_along(&self) -> bool {
        let guard = self.active.lock().await;
        guard.as_ref().is_some_and(|sess| sess.along_negotiated)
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

        let mut link = client_handshake(&socket, &self.config).await?;
        let server = self.config.server_addr;
        let server = SocketAddr::new(server.ip().to_canonical(), server.port());
        if let Ok(spare) = (self.socket_factory)
            .bind_udp(unspecified_for(server), server)
            .await
            && let Some(size) = first_link_payload(&spare, server).await
        {
            link.limit_to_first_link(size);
        }
        let along_negotiated = link.supports_along();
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
            along_negotiated,
        });
        Ok(mux)
    }
}

struct ClientPathSlot {
    socket: Arc<UdpSocket>,
    remote_addr: SocketAddr,
    last_tx_counter: u64,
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
    app_limited: bool,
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
            app_limited,
        },
    );
}

fn feed_incoming_reports(
    link: &mut LinkSession,
    path_mgr: &mut PathManager,
    paths: &[Option<ClientPathSlot>; MAX_PATHS],
    along_tx: &mut Option<SlidingFecSender>,
    mux: &mut MuxDriver,
    now: Instant,
) {
    let now_us = link.elapsed_us(now);
    let reports = link.take_incoming_reports();
    if reports.is_empty() {
        return;
    }
    for report in reports {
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
    let (srtt, loss) = path_mgr.aggregate_rtt_and_loss();
    if let Some(rtt) = srtt {
        mux.set_rtt(rtt);
    }
    mux.set_loss_rate(loss);
    if let Some(tx) = along_tx.as_mut() {
        tx.update_loss_rate(loss);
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
    let (keepalive, idle_timeout) = idle_times(&config);
    let multipath_requested =
        config.paths > 1 || !config.server_ports.is_empty() || !config.also.is_empty();

    let rx_cancel = shutdown.child_token();
    let (rx_tx, mut rx_rx) = mpsc::channel::<(u8, Vec<u8>, SocketAddr)>(2048);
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

    let along_enabled = link.supports_along() && config.fec;
    let mut along_tx = along_enabled.then(|| SlidingFecSender::new(SlidingFecConfig::default()));
    let mut along_rx = along_enabled.then(|| SlidingFecReceiver::new(128));

    let wake = mux.wake_notifier();
    let mut tick = tokio::time::interval(Duration::from_millis(1));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_probe_retry = Instant::now();
    let mut last_stats_log = Instant::now();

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
                    let _ = socket.send_to(&farewell, peer).await;
                }
                break;
            }

            incoming = rx_rx.recv() => {
                let Some(first) = incoming else {
                    break;
                };
                let mut rx_batch = Vec::with_capacity(32);
                rx_batch.push(first);
                while rx_batch.len() < 32 {
                    match rx_rx.try_recv() {
                        Ok(next) => rx_batch.push(next),
                        Err(_) => break,
                    }
                }
                let mut should_break = false;
                for (slot_idx, wire, from) in rx_batch {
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
                            feed_incoming_reports(
                                &mut link,
                                &mut path_mgr,
                                &paths,
                                &mut along_tx,
                                &mut mux,
                                now,
                            );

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
                                                send_on_path(
                                                    slot,
                                                    pid,
                                                    ka,
                                                    counter,
                                                    &mut path_mgr,
                                                    !mux.has_pending_data(),
                                                    now,
                                                )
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
                                                    !mux.has_pending_data(),
                                                    now,
                                                )
                                                .await;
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
                                        deliver_along_inner(&mut mux, &inner, link.session_id, peer);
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
                                                        link.session_id,
                                                        peer,
                                                    );
                                                }
                                            }
                                            Err(err) => {
                                                tracing::debug!(
                                                    sid = link.session_id,
                                                    peer = %peer,
                                                    error = %err,
                                                    "tsubasa client ALONG repair decode error"
                                                );
                                            }
                                        }
                                    }
                                }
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
                                should_break = true;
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
                if should_break {
                    break;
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
                if link.last_activity.elapsed() >= idle_timeout {
                    if link.is_ready()
                        && let Ok(farewell) = link.build_farewell()
                    {
                        let _ = socket.send_to(&farewell, peer).await;
                    }
                    break;
                }
                if let Ok(kem_reqs) = link.poll_kem_retry() {
                    for kem_req in kem_reqs {
                        let _ = socket.send_to(&kem_req, peer).await;
                    }
                }
                if link.is_ready() && last_probe_retry.elapsed() >= Duration::from_millis(250) {
                    let now = Instant::now();
                    last_probe_retry = now;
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
                            send_on_path(
                                slot,
                                pid,
                                ka,
                                counter,
                                &mut path_mgr,
                                !mux.has_pending_data(),
                                now,
                            )
                            .await;
                        }
                    }
                }
                if link.is_ready() && link.last_tx.elapsed() >= keepalive {
                    let now = Instant::now();
                    if let Some(slot) = paths[0].as_mut()
                        && let Ok((ka, counter)) = link.build_keepalive_on_path(0, false)
                    {
                        send_on_path(
                            slot,
                            PathId(0),
                            ka,
                            counter,
                            &mut path_mgr,
                            !mux.has_pending_data(),
                            now,
                        )
                        .await;
                    }
                }
                if link.is_ready() && last_stats_log.elapsed() >= Duration::from_secs(2) {
                    last_stats_log = Instant::now();
                    let t = path_mgr.telemetry_summary();
                    tracing::info!(
                        sid = link.session_id,
                        active_paths = t.active_paths,
                        probing_paths = t.probing_paths,
                        total_bw_mbps = format_args!("{:.1}", t.total_bw_mbps),
                        total_inflight_kb = t.total_inflight_kb,
                        max_loss_pct = format_args!("{:.1}", t.max_loss_pct),
                        min_srtt_ms = t.min_srtt_ms,
                        unacked = mux.unacked_len(),
                        fec_rec = mux.fec_recovered_packets(),
                        "tsubasa client telemetry"
                    );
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
                                    send_on_path(
                                        &mut slot,
                                        pid,
                                        wire,
                                        counter,
                                        &mut path_mgr,
                                        !mux.has_pending_data(),
                                        now,
                                    )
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
            let now = Instant::now();
            path_mgr.watch_sizes(link.size_rules());
            for (pid, packet) in path_mgr.size_packets(now) {
                if let Some(slot) = paths[usize::from(pid.0)].as_mut()
                    && let Ok((wire, counter)) = link.seal_outer_on_path(pid.0, packet)
                {
                    send_on_path(slot, pid, wire, counter, &mut path_mgr, true, now).await;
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
                                && let Ok((wire, counter)) = link.seal_outer_on_path(pid.0, out_pkt)
                            {
                                send_on_path(
                                    slot,
                                    pid,
                                    wire,
                                    counter,
                                    &mut path_mgr,
                                    !mux.has_pending_data(),
                                    now,
                                )
                                .await;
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
                        && let Ok((wire, counter)) =
                            link.seal_outer_on_path(pid.0, OuterPacket::new(repair_frame))
                    {
                        send_on_path(
                            slot,
                            pid,
                            wire,
                            counter,
                            &mut path_mgr,
                            !mux.has_pending_data(),
                            now,
                        )
                        .await;
                    }
                }
            }
            if link.should_send_report() {
                let now = Instant::now();
                let selected = path_mgr.path_for_now(64, now);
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
                    send_on_path(
                        slot,
                        pid,
                        wire,
                        counter,
                        &mut path_mgr,
                        !mux.has_pending_data(),
                        now,
                    )
                    .await;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_is_as_quiet_as_a_browser() {
        let mut config = ClientConfig::new(([127, 0, 0, 1], 1).into(), "pw");
        let secs = |config: &ClientConfig| {
            let (keepalive, idle) = idle_times(config);
            (keepalive.as_secs(), idle.as_secs())
        };
        assert_eq!(secs(&config), (15, 60));
        config.look_site = Some("www.example.com".into());
        assert_eq!(secs(&config), (27, 108));
    }
}
