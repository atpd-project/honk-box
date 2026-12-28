//! Unified cross-platform L3 TUN inbound (`type: "tun"`), powered by `honk-tun` + `honk-netstack`.
//!
//! Bridges `honk-tun` (`Linux /dev/net/tun` multi-queue, `Android VpnService` fd,
//! `macOS utun` batch, `Windows Wintun` runtime-direct read) into [`InboundRouter`].

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use honk_adapter::PacketTransport;
use honk_config::inbound::TunInboundConfig;
use honk_outbound::proxy::{PacketErrorClass, packet_error_class};
use honk_transport::error::send_size_refusal;
use honk_tun::bridge::BridgedFlow;
use honk_tun::compat::{Address, BoxStream, FlowKey, Tasks, UdpReply};
use honk_tun::{
    Congestion, DeviceSource, DnsHijack, FlowSink, IdRange, L4Kind, Prefix, StackStats, TunDeps,
    TunOptions, TunRunner,
};
use parking_lot::Mutex;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::{debug, error, info, warn};

use crate::{InboundMeta, InboundRouter, InboundStatus, TargetAddr, relay_bidirectional};

mod bridge;
use bridge::BridgeSlot;

const DEFAULT_UDP_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_UDP_SESSIONS: usize = 4096;

/// Packets one flow may hold while its transport opens or is busy; further ones are dropped.
const UDP_SESSION_QUEUE_CAP: usize = 256;

type UdpSessionKey = (SocketAddr, SocketAddr);
type UdpSessions = HashMap<UdpSessionKey, UdpSession>;

struct UdpSession {
    state: Arc<UdpSessionState>,
    task: JoinHandle<()>,
}

struct UdpSessionState {
    transport: OnceLock<Arc<dyn PacketTransport>>,
    queue: mpsc::Sender<Vec<u8>>,
    /// Packets queued or being sent. A direct send while this is non-zero would overtake them.
    queued: AtomicUsize,
    last_active: Mutex<Instant>,
}

/// Closes the session `state` belongs to, but not a newer one for the same flow.
fn close_udp_session(
    sessions: &mut UdpSessions,
    key: &UdpSessionKey,
    state: &Arc<UdpSessionState>,
) {
    if sessions
        .get(key)
        .is_some_and(|session| Arc::ptr_eq(&session.state, state))
        && let Some(session) = sessions.remove(key)
    {
        session.task.abort();
    }
}

fn evict_oldest_udp_session(sessions: &mut UdpSessions) {
    if let Some(oldest) = sessions
        .iter()
        .min_by_key(|(_, session)| *session.state.last_active.lock())
        .map(|(&key, _)| key)
        && let Some(evicted) = sessions.remove(&oldest)
    {
        evicted.task.abort();
    }
}

async fn close_udp_session_when_idle(
    sessions: &Mutex<UdpSessions>,
    key: &UdpSessionKey,
    state: &Arc<UdpSessionState>,
    udp_timeout: Duration,
) {
    loop {
        let idle = state.last_active.lock().elapsed();
        tokio::time::sleep(udp_timeout.saturating_sub(idle)).await;
        // Uploads refresh `last_active` under this lock, so none can slip in before the removal.
        let mut sessions = sessions.lock();
        if state.last_active.lock().elapsed() >= udp_timeout {
            close_udp_session(&mut sessions, key, state);
            return;
        }
    }
}

/// `Ok` when only this packet was lost, `Err` when the transport is unusable.
fn check_udp_send_error(transport: &dyn PacketTransport, error: io::Error) -> io::Result<()> {
    let error = send_size_refusal(error);
    let packet_local = matches!(
        packet_error_class(&error),
        PacketErrorClass::Congestion | PacketErrorClass::Rejected
    ) || (error.kind() == io::ErrorKind::TimedOut
        && transport.send_timeout_is_congestion());
    if !packet_local {
        return Err(error);
    }
    debug!(error = %error, "tun UDP packet dropped");
    Ok(())
}

async fn send_udp_packets(
    transport: &dyn PacketTransport,
    state: &UdpSessionState,
    held: Vec<Vec<u8>>,
    mut packets: mpsc::Receiver<Vec<u8>>,
) -> io::Result<()> {
    let mut held = held.into_iter();
    loop {
        let payload = match held.next() {
            Some(payload) => payload,
            None => match packets.recv().await {
                Some(payload) => payload,
                None => return Ok(()),
            },
        };
        let timeout = transport.send_timeout().max(Duration::from_millis(1));
        let sent = tokio::time::timeout(timeout, transport.send_packet(&payload))
            .await
            .unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()));
        if let Err(error) = sent {
            check_udp_send_error(transport, error)?;
        }
        state.queued.fetch_sub(1, Ordering::Release);
    }
}

async fn receive_udp_packets(
    transport: &dyn PacketTransport,
    state: &UdpSessionState,
    reply: &dyn UdpReply,
) -> io::Result<()> {
    let mut buf = vec![0u8; 65535];
    loop {
        let (n, remote_src) = transport.recv_packet(&mut buf).await?;
        *state.last_active.lock() = Instant::now();
        reply
            .write_back(&buf[..n], &Address::Socket(remote_src))
            .await?;
    }
}

async fn run_udp_session(
    router: &dyn InboundRouter,
    meta: &InboundMeta,
    dst: SocketAddr,
    state: &UdpSessionState,
    mut packets: mpsc::Receiver<Vec<u8>>,
    reply: &dyn UdpReply,
) {
    let Some(first) = packets.recv().await else {
        return;
    };
    let mut held = vec![first];
    let transport = match router
        .open_udp_with_sniff(meta, &TargetAddr::Ip(dst), &mut held, Some(&mut packets))
        .await
    {
        Ok(transport) => transport,
        Err(err) => {
            debug!(inbound = %meta.inbound_name, dst = %dst, error = %err, "tun UDP dial failed");
            return;
        }
    };
    let _ = state.transport.set(Arc::clone(&transport));
    let result = tokio::select! {
        result = send_udp_packets(&*transport, state, held, packets) => result,
        result = receive_udp_packets(&*transport, state, reply) => result,
    };
    if let Err(err) = result {
        debug!(inbound = %meta.inbound_name, dst = %dst, error = %err, "tun UDP session failed");
    }
}

/// Bridges [`honk_tun::FlowSink`] TCP/UDP flows into any [`InboundRouter`].
pub struct RouterFlowSink {
    inbound_name: String,
    router: Arc<dyn InboundRouter>,
    udp_timeout: Duration,
    udp_sessions: Arc<Mutex<UdpSessions>>,
    bridge: Option<Arc<BridgeSlot>>,
}

impl RouterFlowSink {
    pub fn new(
        inbound_name: String,
        router: Arc<dyn InboundRouter>,
        udp_timeout: Duration,
    ) -> Self {
        Self {
            inbound_name,
            router,
            udp_timeout,
            udp_sessions: Arc::new(Mutex::new(HashMap::new())),
            bridge: BridgeSlot::for_system().map(Arc::new),
        }
    }

    /// Names the TUN that these flows come from, once it is there.
    pub fn set_device(&self, name: &str) {
        if let Some(slot) = &self.bridge {
            slot.set_device(name);
        }
    }

    /// The flow's session, opened if it has none.
    fn udp_session(&self, flow: FlowKey, reply: &Arc<dyn UdpReply>) -> Arc<UdpSessionState> {
        let key = (flow.src, flow.dst);
        // Held until the insert, so the new task cannot remove its entry before it exists.
        let mut sessions = self.udp_sessions.lock();
        if let Some(session) = sessions.get(&key) {
            *session.state.last_active.lock() = Instant::now();
            return Arc::clone(&session.state);
        }
        if sessions.len() >= MAX_UDP_SESSIONS {
            evict_oldest_udp_session(&mut sessions);
        }

        let (queue, packets) = mpsc::channel(UDP_SESSION_QUEUE_CAP);
        let state = Arc::new(UdpSessionState {
            transport: OnceLock::new(),
            queue,
            queued: AtomicUsize::new(0),
            last_active: Mutex::new(Instant::now()),
        });
        let meta = InboundMeta {
            inbound_name: self.inbound_name.clone(),
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: flow.src,
        };
        let router = Arc::clone(&self.router);
        let reply = Arc::clone(reply);
        let udp_timeout = self.udp_timeout;
        let task_sessions = Arc::clone(&self.udp_sessions);
        let task_state = Arc::clone(&state);
        let task = tokio::spawn(async move {
            tokio::select! {
                () = run_udp_session(&*router, &meta, flow.dst, &task_state, packets, &*reply) => {
                    close_udp_session(&mut task_sessions.lock(), &key, &task_state);
                }
                () = close_udp_session_when_idle(&task_sessions, &key, &task_state, udp_timeout) => {}
            }
        });
        sessions.insert(
            key,
            UdpSession {
                state: Arc::clone(&state),
                task,
            },
        );
        state
    }
}

impl Drop for RouterFlowSink {
    fn drop(&mut self) {
        for (_, session) in self.udp_sessions.lock().drain() {
            session.task.abort();
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
async fn relay_tun_direct_io(
    stream: &mut BoxStream,
    tcp: &mut tokio::net::TcpStream,
    close: Option<&honk_adapter::StreamClose>,
    label: &str,
) -> (u64, u64) {
    use std::future::Future as _;
    use std::task::Poll;
    use tokio::io::AsyncWrite as _;

    const POLL_BUDGET: usize = 2 * 1024 * 1024;

    let mut up_bytes = 0u64;
    let mut down_bytes = 0u64;
    let mut up_done = false;
    let mut down_done = false;
    let mut closed = std::pin::pin!(close.map(honk_adapter::StreamClose::closed));

    let res = tokio::task::coop::unconstrained(std::future::poll_fn(|cx| {
        if let Some(Err(err)) = close.map(honk_adapter::StreamClose::check) {
            return Poll::Ready(Err(err));
        }
        let mut moved = 0usize;
        if !up_done {
            loop {
                let Some(io) = stream.as_direct_io() else {
                    up_done = true;
                    break;
                };
                match io.poll_send_to(cx, tcp) {
                    Poll::Ready(Ok(0)) => {
                        let _ = Pin::new(&mut *tcp).poll_shutdown(cx);
                        up_done = true;
                        break;
                    }
                    Poll::Ready(Ok(n)) => {
                        up_bytes += n as u64;
                        moved += n;
                        if moved >= POLL_BUDGET {
                            cx.waker().wake_by_ref();
                            return Poll::Pending;
                        }
                    }
                    Poll::Ready(Err(err)) => return Poll::Ready(Err(err)),
                    Poll::Pending => break,
                }
            }
        }
        if !down_done {
            loop {
                let Some(io) = stream.as_direct_io() else {
                    down_done = true;
                    break;
                };
                match io.poll_recv_from(cx, tcp) {
                    Poll::Ready(Ok(0)) => {
                        let _ = Pin::new(&mut *stream).poll_shutdown(cx);
                        down_done = true;
                        break;
                    }
                    Poll::Ready(Ok(n)) => {
                        down_bytes += n as u64;
                        moved += n;
                        if moved >= POLL_BUDGET {
                            cx.waker().wake_by_ref();
                            return Poll::Pending;
                        }
                    }
                    Poll::Ready(Err(err)) => return Poll::Ready(Err(err)),
                    Poll::Pending => break,
                }
            }
        }
        if up_done && down_done {
            Poll::Ready(Ok(()))
        } else if let Some(closed) = closed.as_mut().as_pin_mut() {
            closed.poll(cx).map(Err)
        } else {
            Poll::Pending
        }
    }))
    .await;
    if let Err(err) = res {
        debug!(inbound = label, error = %err, "tun direct-io TCP relay ended");
    }
    (up_bytes, down_bytes)
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
async fn relay_tun_tcp(
    mut stream: BoxStream,
    upstream: Box<dyn honk_adapter::AsyncReadWrite>,
    label: &str,
) {
    // Keep Windows Wintun (no GSO) on caller-driven async tasks (not driver-inlined
    // `attach_owned`) so multi-core DirectTx runs concurrently with the RX ACK loop,
    // while using `DirectIo::poll_recv_from` / `poll_send_to` to eliminate the extra
    // 288 KiB intermediate relay buffer copy on plain TCP upstreams.
    if stream.as_direct_io().is_some() {
        if (*upstream).as_any().is::<honk_adapter::GuardedPlainTcp>() {
            let guarded = upstream
                .into_any()
                .downcast::<honk_adapter::GuardedPlainTcp>()
                .ok();
            if let Some(mut guarded) = guarded {
                let (up, down) = relay_tun_direct_io(
                    &mut stream,
                    &mut guarded.stream,
                    Some(&guarded.close),
                    label,
                )
                .await;
                if up > 0 {
                    guarded.upload.fetch_add(up, Ordering::Relaxed);
                }
                if down > 0 {
                    guarded.download.fetch_add(down, Ordering::Relaxed);
                }
            }
            return;
        }
        match honk_outbound::proxy::try_unwrap_plain_tcp(upstream) {
            Ok((mut tcp, _guard)) => {
                let _ = relay_tun_direct_io(&mut stream, &mut tcp, None, label).await;
                return;
            }
            Err(upstream) => {
                relay_bidirectional(stream, upstream, label).await;
                return;
            }
        }
    }
    relay_bidirectional(stream, upstream, label).await;
}

#[cfg(any(target_os = "linux", target_os = "android"))]
async fn relay_tun_tcp(
    mut stream: BoxStream,
    upstream: Box<dyn honk_adapter::AsyncReadWrite>,
    label: &str,
) {
    if stream.as_direct_io().is_some() {
        if (*upstream).as_any().is::<honk_adapter::GuardedPlainTcp>() {
            let guarded = upstream
                .into_any()
                .downcast::<honk_adapter::GuardedPlainTcp>()
                .ok();
            if let Some(guarded) = guarded {
                let guard: Arc<dyn Send + Sync> = Arc::new(Mutex::new(guarded.guard));
                let mut owned = Some(honk_tun::compat::OwnedTcp::new(guarded.stream, Some(guard)));
                if let Some(mut attached) = stream
                    .as_direct_io()
                    .and_then(|io| io.attach_owned(&mut owned))
                {
                    let mut closed = std::pin::pin!(guarded.close.closed());
                    let res = std::future::poll_fn(|cx| {
                        if let Err(err) = guarded.close.check() {
                            return std::task::Poll::Ready(Err(err));
                        }
                        if let std::task::Poll::Ready(res) = attached.poll_done(cx) {
                            return std::task::Poll::Ready(res);
                        }
                        closed.as_mut().poll(cx).map(Err)
                    })
                    .await;
                    let (up, down) = attached.moved();
                    if up > 0 {
                        guarded.upload.fetch_add(up, Ordering::Relaxed);
                    }
                    if down > 0 {
                        guarded.download.fetch_add(down, Ordering::Relaxed);
                    }
                    if let Err(err) = res {
                        debug!(inbound = label, error = %err, "tun direct TCP passthrough ended");
                    }
                    return;
                }
                if let Some(owned) = owned {
                    tokio::select! {
                        biased;
                        _ = guarded.close.closed() => {}
                        () = relay_bidirectional(stream, owned, label) => {}
                    }
                }
            }
            return;
        }
        match honk_outbound::proxy::try_unwrap_plain_tcp(upstream) {
            Ok((tcp, guard)) => {
                let arc_guard = guard.map(|g| Arc::new(Mutex::new(g)) as Arc<dyn Send + Sync>);
                let mut owned = Some(honk_tun::compat::OwnedTcp::new(tcp, arc_guard));
                if let Some(mut attached) = stream
                    .as_direct_io()
                    .and_then(|io| io.attach_owned(&mut owned))
                {
                    if let Err(err) = std::future::poll_fn(|cx| attached.poll_done(cx)).await {
                        debug!(inbound = label, error = %err, "tun direct TCP passthrough ended");
                    }
                    return;
                }
                if let Some(owned) = owned {
                    relay_bidirectional(stream, owned, label).await;
                }
                return;
            }
            Err(upstream) => {
                relay_bidirectional(stream, upstream, label).await;
                return;
            }
        }
    }
    relay_bidirectional(stream, upstream, label).await;
}

impl FlowSink for RouterFlowSink {
    fn tcp(&self, flow: FlowKey, mut stream: BoxStream) {
        let router = Arc::clone(&self.router);
        let name = self.inbound_name.clone();
        tokio::spawn(async move {
            let meta = InboundMeta {
                inbound_name: name.clone(),
                inbound_type: "tun",
                protocol: "tun",
                auth_user: None,
                src_addr: flow.src,
            };
            let target = TargetAddr::Ip(flow.dst);
            match router
                .open_tcp_with_sniff(&meta, &target, &mut stream)
                .await
            {
                Ok((mut upstream, buffered)) => {
                    if let Err(err) = crate::send_sniffed(&mut upstream, &buffered).await {
                        debug!(inbound = %name, dst = %flow.dst, error = %err, "tun TCP prefix write failed");
                        return;
                    }
                    relay_tun_tcp(stream, upstream, &name).await;
                }
                Err(err) => {
                    debug!(inbound = %name, dst = %flow.dst, error = %err, "tun TCP dial failed");
                }
            }
        });
    }

    fn may_bridge(&self) -> bool {
        let slot = self.bridge.as_ref();
        slot.is_some_and(|slot| slot.follow(self.router.bridges()))
    }

    fn bridge(
        &self,
        kind: L4Kind,
        src: SocketAddr,
        dst: SocketAddr,
        first: &[u8],
    ) -> Option<Pin<Box<dyn Future<Output = Option<BridgedFlow>> + Send>>> {
        let slot = Arc::clone(self.bridge.as_ref()?);
        let router = Arc::clone(&self.router);
        let (name, first) = (self.inbound_name.clone(), first.to_vec());
        let timeout = self.udp_timeout;
        Some(Box::pin(async move {
            slot.flow(&*router, name, (kind, src, dst), &first, timeout)
                .await
        }))
    }

    fn udp(&self, flow: FlowKey, payload: &[u8], reply: &Arc<dyn UdpReply>) {
        let state = self.udp_session(flow, reply);
        if state.queued.load(Ordering::Acquire) == 0
            && let Some(transport) = state.transport.get()
        {
            match transport.try_send_packet(payload) {
                Ok(Some(())) => return,
                Ok(None) => {}
                Err(err) => {
                    if let Err(err) = check_udp_send_error(&**transport, err) {
                        debug!(inbound = %self.inbound_name, dst = %flow.dst, error = %err, "tun UDP session failed");
                        close_udp_session(
                            &mut self.udp_sessions.lock(),
                            &(flow.src, flow.dst),
                            &state,
                        );
                    }
                    return;
                }
            }
        }
        if let Ok(slot) = state.queue.try_reserve() {
            state.queued.fetch_add(1, Ordering::Release);
            slot.send(payload.to_vec());
        }
    }
}

/// Convert [`TunInboundConfig`] into [`honk_tun::TunOptions`] and [`Congestion`].
pub fn build_tun_options(
    inbound_name: &str,
    tun: &TunInboundConfig,
) -> anyhow::Result<(TunOptions, Congestion)> {
    if !tun.include_android_user.is_empty()
        || !tun.include_package.is_empty()
        || !tun.exclude_package.is_empty()
    {
        anyhow::bail!(
            "tun inbound '{inbound_name}': Android per-app TUN routing (include_android_user/include_package/exclude_package) is not implemented yet"
        );
    }
    if let Some(stack) = tun.stack.as_deref()
        && stack.eq_ignore_ascii_case("system")
    {
        tracing::warn!(
            inbound = %inbound_name,
            stack,
            "tun.stack='system' is not supported; honk TUN always runs the built-in userspace netstack"
        );
    }
    if tun.dns_mode.is_some() || !tun.dns_address.is_empty() {
        tracing::warn!(
            inbound = %inbound_name,
            dns_mode = ?tun.dns_mode,
            dns_address = ?tun.dns_address,
            "tun.dns_mode/dns_address are not wired on TUN; use dns_hijack or auto_redirect instead"
        );
    }
    if tun.multi_queue {
        tracing::warn!(
            inbound = %inbound_name,
            "tun.multi_queue is currently ignored; queue count is managed automatically by honk-tun"
        );
    }

    let mut opts = TunOptions {
        device: tun.interface_name.clone(),
        inbound_name: inbound_name.to_owned(),
        auto_route: tun.auto_route,
        strict_route: tun.strict_route,
        include_interface: tun.include_interface.clone(),
        exclude_interface: tun.exclude_interface.clone(),
        dns_hijack: tun.dns_hijack.clone(),
        disable_icmp_forwarding: tun.disable_icmp_forwarding,
        exclude_mark: tun.auto_route.then(honk_transport::util::bypass_mark),
        ..TunOptions::default()
    };

    if tun.mtu != 0 {
        opts.mtu = tun.mtu;
    }
    if tun.iproute2_table_index != 0 {
        opts.iproute2_table_index = tun.iproute2_table_index;
    }
    if tun.iproute2_rule_index != 0 {
        opts.iproute2_rule_index = tun.iproute2_rule_index;
    }
    if let Some(max_flows) = tun.max_tcp_flows {
        opts.max_tcp_flows = max_flows;
    }
    if let Some(raw_timeout) = tun.udp_timeout.as_deref()
        && let Some(secs) = honk_config::types::parse_duration_secs(raw_timeout)
        && secs > 0
    {
        opts.udp_timeout = Duration::from_secs(secs);
    } else {
        opts.udp_timeout = DEFAULT_UDP_TIMEOUT;
    }

    for raw in &tun.address {
        let prefix = Prefix::parse(raw)
            .ok_or_else(|| anyhow::anyhow!("invalid tun address CIDR '{raw}'"))?;
        if prefix.is_ipv4() {
            opts.inet4_address.push(prefix);
        } else {
            opts.inet6_address.push(prefix);
        }
    }
    for raw in &tun.route_address {
        let prefix = Prefix::parse(raw)
            .ok_or_else(|| anyhow::anyhow!("invalid tun route_address CIDR '{raw}'"))?;
        opts.route_address.push(prefix);
    }
    for raw in &tun.route_exclude_address {
        let prefix = Prefix::parse(raw)
            .ok_or_else(|| anyhow::anyhow!("invalid tun route_exclude_address CIDR '{raw}'"))?;
        opts.route_exclude_address.push(prefix);
    }
    for &uid in &tun.include_uid {
        opts.include_uid.push(IdRange::single(uid));
    }
    for raw in &tun.include_uid_range {
        let range = IdRange::parse(raw)
            .ok_or_else(|| anyhow::anyhow!("invalid tun include_uid_range '{raw}'"))?;
        opts.include_uid.push(range);
    }
    for &uid in &tun.exclude_uid {
        opts.exclude_uid.push(IdRange::single(uid));
    }
    for raw in &tun.exclude_uid_range {
        let range = IdRange::parse(raw)
            .ok_or_else(|| anyhow::anyhow!("invalid tun exclude_uid_range '{raw}'"))?;
        opts.exclude_uid.push(range);
    }

    let congestion = match tun
        .congestion
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
    {
        Some(ref s) if s == "bbr" => Congestion::Bbr,
        Some(ref s) if s == "bbr3" => Congestion::Bbr3,
        Some(ref s) if s == "reno" => Congestion::Reno,
        Some(ref s) if s == "cubic" => Congestion::Cubic,
        None => Congestion::Bbr,
        Some(other) => anyhow::bail!("unsupported tun congestion controller '{other}'"),
    };

    Ok((opts, congestion))
}

/// Keeps honk's own direct connections off the TUN that `opts` describes. Windows only: other
/// systems route by socket mark.
pub fn keep_direct_off_tun(opts: &mut TunOptions) {
    if !cfg!(windows) || !opts.auto_route {
        return;
    }
    exclude_off_tun_ranges(opts);
    let addresses = opts.inet4_address.iter().chain(&opts.inet6_address);
    honk_transport::util::keep_off_tun(addresses.map(Prefix::addr));
}

fn exclude_off_tun_ranges(opts: &mut TunOptions) {
    let ranges = honk_transport::util::OFF_TUN_RANGES;
    opts.route_exclude_address.extend(
        ranges
            .into_iter()
            .filter_map(|(ip, len)| Prefix::new(ip, len)),
    );
}

/// A started TUN with what redirects traffic to it, which goes first.
struct Running {
    auto_redirect: Option<AutoRedirect>,
    runner: TunRunner,
}

struct AutoRedirect {
    _guard: crate::auto_redirect::AutoRedirectGuard,
    shutdown: tokio::sync::watch::Sender<bool>,
    redirect: JoinHandle<()>,
    dns: Option<JoinHandle<()>>,
}

impl Drop for AutoRedirect {
    fn drop(&mut self) {
        let _ = self.shutdown.send(true);
        self.redirect.abort();
        if let Some(dns) = &self.dns {
            dns.abort();
        }
    }
}

const RESTART_DELAY_MIN: Duration = Duration::from_secs(1);
const RESTART_DELAY_MAX: Duration = Duration::from_secs(30);

/// Starts the TUN again whenever its stack ends on its own, as it does when the system takes
/// the device away. `ended` returns once the old one is undone.
async fn keep_running<R, E, S>(
    tag: &str,
    mut running: R,
    mut ended: impl FnMut(R) -> E,
    mut start: impl FnMut() -> S,
) where
    E: Future<Output = ()>,
    S: Future<Output = anyhow::Result<R>>,
{
    let mut delay = RESTART_DELAY_MIN;
    loop {
        let started = Instant::now();
        ended(running).await;
        warn!(inbound = tag, "TUN stopped on its own, starting it again");
        // One that ends soon after each start keeps the longer delay.
        if started.elapsed() >= RESTART_DELAY_MAX {
            delay = RESTART_DELAY_MIN;
        }
        running = loop {
            tokio::time::sleep(delay).await;
            delay = (delay * 2).min(RESTART_DELAY_MAX);
            match start().await {
                Ok(running) => break running,
                Err(error) => debug!(inbound = tag, %error, "TUN did not start again"),
            }
        };
    }
}

/// `tracker` is empty again once every device and route this took has been given back, which
/// goes on after the returned task is aborted.
pub(crate) async fn spawn(
    tun: TunInboundConfig,
    router: Arc<dyn InboundRouter>,
    tracker: TaskTracker,
) -> anyhow::Result<JoinHandle<()>> {
    let running = start(&tun, &router, &tracker).await?;
    let ended = |running: Running| async move {
        running.runner.ended().await;
        drop(running.auto_redirect);
        running.runner.stop().await;
    };
    Ok(tokio::spawn(async move {
        // The descriptor went with the stack, and only its opener can make another.
        if tun.fd.is_some() {
            ended(running).await;
            error!(inbound = %tun.tag, "TUN stopped on its own");
            return;
        }
        let start = || start(&tun, &router, &tracker);
        keep_running(&tun.tag, running, ended, start).await;
    }))
}

/// Tells the router about the TUN that `runner` serves.
pub fn report_started(
    router: &Arc<dyn InboundRouter>,
    tag: &str,
    opts: &TunOptions,
    dns_hijack: bool,
    runner: &TunRunner,
) {
    let stats = Arc::clone(runner.stats());
    let ended = runner.ended_signal();
    let device = runner.device_name();
    report(router, tag, opts, dns_hijack, device, stats, ended);
}

fn report(
    router: &Arc<dyn InboundRouter>,
    tag: &str,
    opts: &TunOptions,
    dns_hijack: bool,
    device: &str,
    stats: Arc<StackStats>,
    ended: CancellationToken,
) {
    let device = device.to_owned();
    let (mtu, auto_route) = (opts.mtu, opts.auto_route);
    router.inbound_started(InboundStatus {
        tag: tag.to_owned(),
        kind: "tun",
        listen: None,
        running: Box::new(move || !ended.is_cancelled()),
        tun: Some(Box::new(move || {
            let stats = stats.snapshot();
            serde_json::json!({
                "adapter_name": device,
                "mtu": mtu,
                "stack": "honk-netstack",
                "auto_route": auto_route,
                "dns_hijack": dns_hijack,
                "tcp_active": stats.tcp_active,
                "udp_sessions": stats.udp_sessions,
                "rx_packets": stats.rx_packets.to_string(),
                "rx_dropped": stats.rx_dropped.to_string(),
                "tcp_refused": stats.tcp_refused.to_string(),
                "udp_oversize": stats.udp_oversize.to_string(),
                "tx_errors": stats.tx_errors.to_string(),
                "dns_hijacked": stats.dns_hijacked.to_string(),
            })
        })),
    });
}

/// Answers the DNS a TUN hijacks through the router's DNS servers.
struct RouterDns(Arc<dyn InboundRouter>);

#[async_trait::async_trait]
impl DnsHijack for RouterDns {
    async fn answer(&self, query: &[u8], source: SocketAddr) -> Option<Vec<u8>> {
        self.0.handle_dns(query, source, false).await
    }

    async fn answer_stream(&self, query: &[u8], source: SocketAddr) -> Option<Vec<u8>> {
        self.0.handle_dns(query, source, true).await
    }
}

/// What answers DNS on the TUN of `opts`; `None` leaves DNS to the routing rules. honk's own
/// lookups avoid the TUN's DNS addresses from here on.
pub fn dns_hijack(
    router: &Arc<dyn InboundRouter>,
    opts: &TunOptions,
) -> Option<Arc<dyn DnsHijack>> {
    if !router.supports_dns() {
        return None;
    }
    let addresses = opts.inet4_address.iter().chain(&opts.inet6_address);
    honk_transport::system_dns::register_tun_servers(addresses.filter_map(Prefix::next_host));
    Some(Arc::new(RouterDns(Arc::clone(router))))
}

static STARTUP_BYPASS_IPS: OnceLock<Vec<std::net::Ipv4Addr>> = OnceLock::new();

/// Records the startup-only IPv4 bypass snapshot applied to TUN route exclusions
/// without mutating source config, effective config, config hash, or reload diffs.
/// Subsequent calls are ignored so the snapshot stays immutable for the process lifetime.
pub fn set_startup_bypass_ips(ips: Vec<std::net::Ipv4Addr>) -> bool {
    STARTUP_BYPASS_IPS.set(ips).is_ok()
}

/// Appends unique, non-loopback, non-unspecified IPv4 `/32` host exclusions
/// to `opts.route_exclude_address`.
pub fn apply_bypass_ips(opts: &mut TunOptions, bypass_ips: &[std::net::Ipv4Addr]) {
    for &ip in bypass_ips {
        if ip.is_loopback() || ip.is_unspecified() {
            continue;
        }
        let prefix = Prefix::host(std::net::IpAddr::V4(ip));
        if !opts.route_exclude_address.contains(&prefix) {
            opts.route_exclude_address.push(prefix);
        }
    }
}

async fn start(
    tun: &TunInboundConfig,
    router: &Arc<dyn InboundRouter>,
    tracker: &TaskTracker,
) -> anyhow::Result<Running> {
    let (mut opts, congestion) = build_tun_options(&tun.tag, tun)?;
    if opts.auto_route
        && let Some(bypass_ips) = STARTUP_BYPASS_IPS.get()
    {
        apply_bypass_ips(&mut opts, bypass_ips);
    }
    keep_direct_off_tun(&mut opts);

    #[cfg(unix)]
    let source = if let Some(raw_fd) = tun.fd {
        use std::os::fd::FromRawFd;
        // SAFETY: Caller hands over ownership of a pre-opened TUN file descriptor (e.g. Android VpnService).
        DeviceSource::Adopt(unsafe { std::os::fd::OwnedFd::from_raw_fd(raw_fd) })
    } else {
        DeviceSource::Create
    };
    #[cfg(not(unix))]
    let source = DeviceSource::Create;

    let tasks = Tasks::current(tracker.clone(), CancellationToken::new());
    let sink = Arc::new(RouterFlowSink::new(
        tun.tag.clone(),
        Arc::clone(router),
        opts.udp_timeout,
    ));
    let dns = dns_hijack(router, &opts);
    let hijacks_dns = dns.is_some();
    let deps = TunDeps {
        sink: Arc::clone(&sink) as Arc<dyn FlowSink>,
        dns,
        congestion,
        exclusion: None,
        tasks,
    };

    if cfg!(target_os = "linux") && opts.auto_route {
        honk_transport::util::mark_direct_sockets();
    }
    let runner = TunRunner::start(&opts, source, deps).wait().await?;
    sink.set_device(runner.device_name());
    // The stack alone holds it from here on.
    drop(sink);
    let auto_redirect = if tun.auto_redirect {
        let redirect = start_auto_redirect(tun, router, &opts, runner.device_name()).await;
        match redirect {
            Ok(redirect) => Some(redirect),
            Err(error) => {
                // The next attempt must not meet the routes and rules of this one.
                runner.stop().await;
                return Err(error);
            }
        }
    } else {
        None
    };
    info!(
        inbound = %tun.tag,
        device = %runner.device_name(),
        mtu = opts.mtu,
        auto_route = opts.auto_route,
        auto_redirect = tun.auto_redirect,
        "TUN inbound started via honk-tun"
    );
    report_started(router, &tun.tag, &opts, hijacks_dns, &runner);

    Ok(Running {
        auto_redirect,
        runner,
    })
}

async fn start_auto_redirect(
    tun: &TunInboundConfig,
    router: &Arc<dyn InboundRouter>,
    opts: &TunOptions,
    device: &str,
) -> anyhow::Result<AutoRedirect> {
    let (redirect_shutdown_tx, redirect_shutdown) = crate::InboundShutdown::new_pair();
    let (redirect_addr, redirect_task) = crate::redirect::spawn_ephemeral(
        format!("{}-redirect", tun.tag),
        Arc::clone(router),
        redirect_shutdown,
    )
    .await?;
    let dns_redirect = if router.supports_dns() {
        let sock = Arc::new(tokio::net::UdpSocket::bind("0.0.0.0:0").await?);
        let dns_port = sock.local_addr()?.port();
        let dns_router = Arc::clone(router);
        let dns_task = tokio::spawn(async move {
            let mut buf = vec![0u8; 4096];
            loop {
                let Ok((n, src)) = sock.recv_from(&mut buf).await else {
                    break;
                };
                let query = buf[..n].to_vec();
                let r = Arc::clone(&dns_router);
                let s = Arc::clone(&sock);
                tokio::spawn(async move {
                    if let Some(resp) = r.handle_dns(&query, src, false).await {
                        let _ = s.send_to(&resp, src).await;
                    }
                });
            }
        });
        Some((dns_port, dns_task))
    } else {
        None
    };
    let dns_port = dns_redirect.as_ref().map(|(p, _)| *p);
    match crate::auto_redirect::AutoRedirectGuard::install(
        device,
        opts,
        redirect_addr.port(),
        dns_port,
    ) {
        Ok(guard) => {
            info!(
                inbound = %tun.tag,
                device = %device,
                redirect_port = redirect_addr.port(),
                dns_redirect_port = ?dns_port,
                "TUN auto_redirect enabled"
            );
            Ok(AutoRedirect {
                _guard: guard,
                shutdown: redirect_shutdown_tx,
                redirect: redirect_task,
                dns: dns_redirect.map(|(_, task)| task),
            })
        }
        Err(err) => {
            let _ = redirect_shutdown_tx.send(true);
            redirect_task.abort();
            if let Some((_, dns_task)) = dns_redirect {
                dns_task.abort();
            }
            Err(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use honk_tun::compat::Network;
    use tokio::sync::{Notify, Semaphore};

    use super::*;

    /// Answers with the client's port and whether it asked over a stream.
    struct DnsRouter(bool);

    #[async_trait::async_trait]
    impl InboundRouter for DnsRouter {
        async fn open_tcp(
            &self,
            _: &InboundMeta,
            _: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            Err(io::ErrorKind::Unsupported.into())
        }

        async fn open_udp(
            &self,
            _: &InboundMeta,
            _: &TargetAddr,
        ) -> io::Result<Arc<dyn PacketTransport>> {
            Err(io::ErrorKind::Unsupported.into())
        }

        fn supports_dns(&self) -> bool {
            self.0
        }

        async fn handle_dns(&self, _: &[u8], src: SocketAddr, stream: bool) -> Option<Vec<u8>> {
            Some(vec![src.port() as u8, u8::from(stream)])
        }
    }

    #[tokio::test]
    async fn a_restarting_tun_reports_that_it_is_down() {
        #[derive(Default)]
        struct Reported(Mutex<Option<InboundStatus>>);

        #[async_trait::async_trait]
        impl InboundRouter for Reported {
            async fn open_tcp(
                &self,
                _: &InboundMeta,
                _: &TargetAddr,
            ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
                Err(io::ErrorKind::Unsupported.into())
            }

            async fn open_udp(
                &self,
                _: &InboundMeta,
                _: &TargetAddr,
            ) -> io::Result<Arc<dyn PacketTransport>> {
                Err(io::ErrorKind::Unsupported.into())
            }

            fn inbound_started(&self, status: InboundStatus) {
                *self.0.lock() = Some(status);
            }
        }

        let ended = CancellationToken::new();
        let stats = Arc::new(StackStats::default());
        let reported = Arc::new(Reported::default());
        let router: Arc<dyn InboundRouter> = Arc::clone(&reported) as _;
        let opts = TunOptions {
            mtu: 1400,
            auto_route: true,
            ..Default::default()
        };
        report(
            &router,
            "tun-in",
            &opts,
            true,
            "honk0",
            stats,
            ended.clone(),
        );
        let status = reported.0.lock().take().unwrap();
        assert!((status.running)());
        let tun = (status.tun.as_ref().unwrap())();
        assert_eq!(tun["adapter_name"], "honk0");
        assert_eq!(tun["mtu"], 1400);
        assert_eq!(tun["auto_route"], true);
        assert_eq!(tun["dns_hijack"], true);
        assert_eq!(tun["udp_sessions"], 0);
        assert_eq!(tun["rx_dropped"], "0");
        ended.cancel();
        assert!(!(status.running)());
    }

    #[tokio::test]
    async fn hijacked_dns_goes_to_a_router_that_has_dns() {
        let opts = TunOptions::default();
        let without: Arc<dyn InboundRouter> = Arc::new(DnsRouter(false));
        assert!(dns_hijack(&without, &opts).is_none());
        let router: Arc<dyn InboundRouter> = Arc::new(DnsRouter(true));
        let dns = dns_hijack(&router, &opts).unwrap();
        let source = "172.19.0.1:7".parse().unwrap();
        assert_eq!(dns.answer(b"", source).await.unwrap(), [7, 0]);
        assert_eq!(dns.answer_stream(b"", source).await.unwrap(), [7, 1]);
    }

    #[test]
    fn build_tun_options_maps_singbox_fields_and_congestion() {
        let tun = TunInboundConfig {
            interface_name: Some("honk0".into()),
            mtu: 9000,
            address: vec!["172.19.0.1/30".into(), "fdfe:dcba:9876::1/126".into()],
            auto_route: true,
            strict_route: true,
            route_address: vec!["0.0.0.0/1".into()],
            route_exclude_address: vec!["192.168.0.0/16".into()],
            include_uid: vec![1000],
            exclude_uid_range: vec!["2000:2010".into()],
            iproute2_table_index: 2022,
            iproute2_rule_index: 9000,
            dns_hijack: vec!["any:53".into()],
            disable_icmp_forwarding: true,
            max_tcp_flows: Some(2048),
            congestion: Some("bbr".into()),
            udp_timeout: Some("2m".into()),
            ..Default::default()
        };

        let (opts, cc) = build_tun_options("tun-in", &tun).expect("valid tun options");
        assert_eq!(opts.device.as_deref(), Some("honk0"));
        assert_eq!(opts.mtu, 9000);
        assert_eq!(opts.inet4_address.len(), 1);
        assert_eq!(opts.inet6_address.len(), 1);
        assert!(opts.auto_route && opts.strict_route);
        assert_eq!(opts.exclude_mark, Some(honk_transport::util::bypass_mark()));
        assert_eq!(opts.route_address.len(), 1);
        assert_eq!(opts.route_exclude_address.len(), 1);
        assert_eq!(opts.include_uid.len(), 1);
        assert_eq!(opts.exclude_uid.len(), 1);
        assert_eq!(opts.max_tcp_flows, 2048);
        assert_eq!(opts.udp_timeout, Duration::from_secs(120));
        assert!(opts.disable_icmp_forwarding);
        assert_eq!(cc, Congestion::Bbr);
    }

    #[test]
    fn bbr3_runs_only_when_the_configuration_names_it() {
        for (name, expected) in [(None, Congestion::Bbr), (Some("bbr3"), Congestion::Bbr3)] {
            let tun = TunInboundConfig {
                address: vec!["172.19.0.1/30".into()],
                congestion: name.map(Into::into),
                ..Default::default()
            };
            let (_, congestion) = build_tun_options("tun-in", &tun).expect("valid tun options");
            assert_eq!(congestion, expected);
        }
    }

    #[test]
    fn off_tun_ranges_are_excluded_in_both_families() {
        let mut opts = TunOptions::default();
        exclude_off_tun_ranges(&mut opts);
        for (ip, _) in honk_transport::util::OFF_TUN_RANGES {
            assert!(opts.route_exclude_address.iter().any(|p| p.contains(ip)));
        }
    }

    #[test]
    fn apply_bypass_ips_appends_unique_routable_host_prefixes() {
        let mut opts = TunOptions::default();
        let ip1 = std::net::Ipv4Addr::new(203, 0, 113, 10);
        let ip2 = std::net::Ipv4Addr::new(198, 51, 100, 20);
        apply_bypass_ips(
            &mut opts,
            &[
                std::net::Ipv4Addr::LOCALHOST,
                std::net::Ipv4Addr::UNSPECIFIED,
                ip1,
                ip2,
                ip1,
            ],
        );
        assert_eq!(opts.route_exclude_address.len(), 2);
        assert!(
            opts.route_exclude_address
                .contains(&Prefix::host(std::net::IpAddr::V4(ip1)))
        );
        assert!(
            opts.route_exclude_address
                .contains(&Prefix::host(std::net::IpAddr::V4(ip2)))
        );
    }

    #[test]
    fn build_tun_options_rejects_invalid_cidr() {
        let tun = TunInboundConfig {
            address: vec!["not-a-cidr".into()],
            ..Default::default()
        };
        assert!(build_tun_options("tun-bad", &tun).is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn a_tun_that_ends_on_its_own_is_started_until_it_runs_again() {
        let started_at = Instant::now();
        let ended = AtomicUsize::new(0);
        let starts = Mutex::new(Vec::new());
        let running = keep_running(
            "tun-in",
            0,
            |generation| {
                ended.fetch_add(1, Ordering::Relaxed);
                async move {
                    if generation != 0 {
                        std::future::pending::<()>().await;
                    }
                }
            },
            || {
                let mut starts = starts.lock();
                starts.push(started_at.elapsed().as_secs());
                let attempt = starts.len();
                async move {
                    anyhow::ensure!(attempt > 7, "no device yet");
                    Ok::<_, anyhow::Error>(attempt)
                }
            },
        );
        tokio::time::timeout(Duration::from_secs(600), running)
            .await
            .expect_err("it runs until the inbound closes");
        assert_eq!(*starts.lock(), [1, 3, 7, 15, 31, 61, 91, 121]);
        assert_eq!(ended.load(Ordering::Relaxed), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn a_tun_that_keeps_ending_is_started_less_often_until_it_lasts() {
        let begin = Instant::now();
        let starts = Mutex::new(Vec::new());
        let running = keep_running(
            "tun-in",
            0,
            |generation| async move {
                match generation {
                    0..=3 => {}
                    4 => tokio::time::sleep(RESTART_DELAY_MAX).await,
                    _ => std::future::pending().await,
                }
            },
            || {
                let mut starts = starts.lock();
                starts.push(begin.elapsed().as_secs());
                let generation = starts.len();
                async move { Ok::<_, anyhow::Error>(generation) }
            },
        );
        tokio::time::timeout(Duration::from_secs(600), running)
            .await
            .expect_err("it runs until the inbound closes");
        assert_eq!(*starts.lock(), [1, 3, 7, 15, 46]);
    }

    #[derive(Debug)]
    struct MockTransport {
        sent: Mutex<Vec<Vec<u8>>>,
        fail_send: AtomicBool,
        fail_recv: Notify,
        send_gate: Arc<Semaphore>,
    }

    impl MockTransport {
        fn record(&self, data: &[u8]) -> io::Result<()> {
            if self.fail_send.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.sent.lock().push(data.to_vec());
            Ok(())
        }
    }

    #[async_trait::async_trait]
    impl PacketTransport for MockTransport {
        fn relay_addr(&self) -> SocketAddr {
            "127.0.0.1:0".parse().unwrap()
        }
        fn try_send_packet(&self, data: &[u8]) -> io::Result<Option<()>> {
            self.record(data).map(Some)
        }
        async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
            let _permit = self.send_gate.acquire().await.unwrap();
            self.record(data)
        }
        async fn recv_packet(&self, _buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
            self.fail_recv.notified().await;
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }

    struct MockRouter {
        dials: AtomicUsize,
        dial_gate: Semaphore,
        send_gate: Arc<Semaphore>,
        fail_send: AtomicBool,
        opened: Mutex<Vec<Arc<MockTransport>>>,
    }

    impl MockRouter {
        fn new(dial_permits: usize, send_permits: usize) -> Arc<Self> {
            Arc::new(Self {
                dials: AtomicUsize::new(0),
                dial_gate: Semaphore::new(dial_permits),
                send_gate: Arc::new(Semaphore::new(send_permits)),
                fail_send: AtomicBool::new(false),
                opened: Mutex::new(Vec::new()),
            })
        }

        fn last_opened(&self) -> Arc<MockTransport> {
            Arc::clone(self.opened.lock().last().unwrap())
        }
    }

    #[async_trait::async_trait]
    impl InboundRouter for MockRouter {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            Err(io::ErrorKind::Unsupported.into())
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            _target: &TargetAddr,
        ) -> io::Result<Arc<dyn PacketTransport>> {
            self.dials.fetch_add(1, Ordering::Relaxed);
            let _permit = self.dial_gate.acquire().await.unwrap();
            let transport = Arc::new(MockTransport {
                sent: Mutex::new(Vec::new()),
                fail_send: AtomicBool::new(self.fail_send.load(Ordering::Relaxed)),
                fail_recv: Notify::new(),
                send_gate: Arc::clone(&self.send_gate),
            });
            self.opened.lock().push(Arc::clone(&transport));
            Ok(transport)
        }
    }

    struct MockReply;

    impl UdpReply for MockReply {
        fn poll_write_back(
            &self,
            _cx: &mut std::task::Context<'_>,
            _payload: &[u8],
            _from: &Address,
        ) -> std::task::Poll<io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
    }

    const IDLE: Duration = Duration::from_secs(10);

    fn sink(router: &Arc<MockRouter>) -> RouterFlowSink {
        let router: Arc<dyn InboundRouter> = Arc::<MockRouter>::clone(router);
        RouterFlowSink::new("tun-in".into(), router, IDLE)
    }

    fn send(sink: &RouterFlowSink, payload: &[u8]) {
        let flow = FlowKey {
            network: Network::Udp,
            src: "10.0.0.2:5000".parse().unwrap(),
            dst: "192.0.2.1:443".parse().unwrap(),
        };
        let reply: Arc<dyn UdpReply> = Arc::new(MockReply);
        sink.udp(flow, payload, &reply);
    }

    /// Paused time advances only once every task is waiting.
    async fn settle() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    #[tokio::test(start_paused = true)]
    async fn failed_udp_session_is_replaced_by_the_next_packet() {
        let router = MockRouter::new(1, 1);
        let sink = sink(&router);

        router.fail_send.store(true, Ordering::Relaxed);
        send(&sink, b"queued send fails");
        settle().await;
        assert!(sink.udp_sessions.lock().is_empty());

        router.fail_send.store(false, Ordering::Relaxed);
        send(&sink, b"a");
        settle().await;
        assert_eq!(router.dials.load(Ordering::Relaxed), 2);
        assert_eq!(*router.last_opened().sent.lock(), [b"a"]);
        let (key, old) = sink
            .udp_sessions
            .lock()
            .iter()
            .map(|(&key, session)| (key, Arc::clone(&session.state)))
            .next()
            .unwrap();

        router.last_opened().fail_recv.notify_one();
        settle().await;
        send(&sink, b"b");
        settle().await;
        assert_eq!(router.dials.load(Ordering::Relaxed), 3);
        assert_eq!(*router.last_opened().sent.lock(), [b"b"]);

        close_udp_session(&mut sink.udp_sessions.lock(), &key, &old);
        assert_eq!(sink.udp_sessions.lock().len(), 1);

        router
            .last_opened()
            .fail_send
            .store(true, Ordering::Relaxed);
        send(&sink, b"direct send fails");
        send(&sink, b"c");
        settle().await;
        assert_eq!(router.dials.load(Ordering::Relaxed), 4);
        assert_eq!(*router.last_opened().sent.lock(), [b"c"]);
    }

    #[tokio::test(start_paused = true)]
    async fn idle_udp_session_closes_and_releases_its_transport() {
        let router = MockRouter::new(1, 1);
        let sink = sink(&router);
        send(&sink, b"a");
        tokio::time::sleep(IDLE * 2 / 3).await;
        send(&sink, b"b");
        tokio::time::sleep(IDLE * 2 / 3).await;
        assert_eq!(sink.udp_sessions.lock().len(), 1);

        tokio::time::sleep(IDLE).await;
        assert!(sink.udp_sessions.lock().is_empty());
        assert_eq!(router.dials.load(Ordering::Relaxed), 1);
        assert_eq!(Arc::strong_count(&router.opened.lock()[0]), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn a_packet_does_not_overtake_the_first_one_while_it_is_sent() {
        let router = MockRouter::new(1, 0);
        let sink = sink(&router);
        send(&sink, b"a");
        settle().await;
        send(&sink, b"b");
        router.send_gate.add_permits(1);
        settle().await;
        assert_eq!(*router.last_opened().sent.lock(), [b"a", b"b"]);
    }

    #[tokio::test(start_paused = true)]
    async fn udp_burst_dials_once_and_keeps_packet_order() {
        let router = MockRouter::new(0, 0);
        let sink = sink(&router);
        let mut expected: Vec<Vec<u8>> = (0..UDP_SESSION_QUEUE_CAP)
            .map(|i| i.to_be_bytes().to_vec())
            .collect();
        for payload in &expected {
            send(&sink, payload);
        }
        send(&sink, b"over the limit");
        settle().await;
        assert_eq!(router.dials.load(Ordering::Relaxed), 1);

        router.dial_gate.add_permits(1);
        settle().await;
        send(&sink, b"after open");
        expected.push(b"after open".to_vec());
        router.send_gate.add_permits(1);
        settle().await;
        assert_eq!(router.dials.load(Ordering::Relaxed), 1);
        assert_eq!(*router.last_opened().sent.lock(), expected);
    }

    #[tokio::test(start_paused = true)]
    async fn dropping_the_sink_stops_a_pending_udp_dial() {
        let router = MockRouter::new(0, 1);
        let sink = sink(&router);
        send(&sink, b"a");
        settle().await;
        assert_eq!(router.dials.load(Ordering::Relaxed), 1);
        drop(sink);
        settle().await;
        assert_eq!(Arc::strong_count(&router), 1);
    }

    #[tokio::test]
    async fn tun_udp_session_eviction_aborts_oldest() {
        let mut map = UdpSessions::new();
        let now = Instant::now();
        let dst: SocketAddr = "1.1.1.1:53".parse().unwrap();
        for i in 0..3u16 {
            let (queue, _) = mpsc::channel(1);
            let state = Arc::new(UdpSessionState {
                transport: OnceLock::new(),
                queue,
                queued: AtomicUsize::new(0),
                last_active: Mutex::new(now + Duration::from_millis(u64::from(i))),
            });
            let task = tokio::spawn(std::future::pending::<()>());
            map.insert(
                (SocketAddr::from(([10, 0, 0, 1], 10000 + i)), dst),
                UdpSession { state, task },
            );
        }
        let oldest_key = (SocketAddr::from(([10, 0, 0, 1], 10000)), dst);
        let oldest_task = map[&oldest_key].task.abort_handle();

        evict_oldest_udp_session(&mut map);
        tokio::task::yield_now().await;

        assert_eq!(map.len(), 2);
        assert!(!map.contains_key(&oldest_key));
        assert!(oldest_task.is_finished());
    }

    #[tokio::test(start_paused = true)]
    async fn tun_udp_sessions_stay_within_the_hard_cap() {
        let router = MockRouter::new(0, 0);
        let sink = sink(&router);
        let reply: Arc<dyn UdpReply> = Arc::new(MockReply);
        for i in 0..=MAX_UDP_SESSIONS as u16 {
            let flow = FlowKey {
                network: Network::Udp,
                src: SocketAddr::from(([10, 0, 0, 2], 10000 + i)),
                dst: "192.0.2.1:443".parse().unwrap(),
            };
            sink.udp(flow, b"a", &reply);
        }
        assert_eq!(sink.udp_sessions.lock().len(), MAX_UDP_SESSIONS);
    }
}
