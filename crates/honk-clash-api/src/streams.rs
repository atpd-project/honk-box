//! `/connections`, `/traffic`, `/memory` and `/logs`, served by both engines.

#[cfg(feature = "clash_api")]
use crate::{MaybeWs, connection_addr_parts, error_response};
#[cfg(feature = "clash_api")]
use axum::{
    body::Body,
    extract::{
        Path, Query, State,
        ws::{Message, WebSocket},
    },
    http::{StatusCode, header},
    response::{IntoResponse, Json, Response},
};
#[cfg(feature = "clash_api")]
use bytes::Bytes;
#[cfg(feature = "clash_api")]
use honk_core::clash_log as logs;
#[cfg(feature = "clash_api")]
use honk_core::connection_tracker::CloseOutcome;
use honk_core::connection_tracker::ConnectionTracker;
use honk_core::stats::StatsManager;
use std::sync::Arc;
#[cfg(feature = "clash_api")]
use std::sync::Weak;
#[cfg(feature = "clash_api")]
use std::time::Duration;

#[cfg(feature = "clash_api")]
const STREAM_CHANNEL_CAPACITY: usize = 16;

/// Lazily populated fan-out for high-frequency API streams. A sampler checks
/// receiver count before it snapshots or serializes any data.
#[cfg(feature = "clash_api")]
pub struct StreamSamplers {
    connections: dashmap::DashMap<Duration, tokio::sync::broadcast::Sender<Arc<Bytes>>>,
    traffic: tokio::sync::broadcast::Sender<Arc<Bytes>>,
    traffic_started: std::sync::atomic::AtomicBool,
    memory: tokio::sync::broadcast::Sender<Arc<Bytes>>,
    memory_started: std::sync::atomic::AtomicBool,
}

#[cfg(feature = "clash_api")]
impl StreamSamplers {
    pub fn new() -> Self {
        let (traffic, _) = tokio::sync::broadcast::channel(STREAM_CHANNEL_CAPACITY);
        let (memory, _) = tokio::sync::broadcast::channel(STREAM_CHANNEL_CAPACITY);
        Self {
            connections: dashmap::DashMap::new(),
            traffic,
            traffic_started: std::sync::atomic::AtomicBool::new(false),
            memory,
            memory_started: std::sync::atomic::AtomicBool::new(false),
        }
    }
}

#[cfg(feature = "clash_api")]
impl Default for StreamSamplers {
    fn default() -> Self {
        Self::new()
    }
}

/// What the streaming endpoints read, whichever engine serves them.
#[derive(Clone)]
pub(crate) struct StreamContext {
    pub(crate) tracker: Arc<ConnectionTracker>,
    /// The eBPF gateway's counters; without them `/traffic` sums the tracker.
    pub(crate) stats: Option<Arc<StatsManager>>,
    #[cfg(feature = "clash_api")]
    pub(crate) samplers: Arc<StreamSamplers>,
    #[cfg(feature = "clash_api")]
    pub(crate) log_handle: Option<logs::ClashLogHandle>,
}

#[cfg(feature = "clash_api")]
const CONNECTION_INTERVAL_BUCKETS_MS: [u64; 9] =
    [100, 200, 500, 1_000, 2_000, 5_000, 10_000, 30_000, 60_000];

#[cfg(feature = "clash_api")]
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ConnectionsQuery {
    /// WS push interval in milliseconds (default 1000).
    #[serde(default)]
    interval: Option<u64>,
}

/// Build the clash connections document from the tracker snapshot.
#[cfg(feature = "clash_api")]
fn connections_json(tracker: &ConnectionTracker) -> serde_json::Value {
    let snapshots = tracker.snapshot();
    let connections: Vec<serde_json::Value> = snapshots
        .iter()
        .map(|e| {
            let (src_ip, src_port) = connection_addr_parts(&e.source);
            let (dst_ip, dst_port) = connection_addr_parts(&e.destination);
            let start = std::time::SystemTime::now()
                .checked_sub(e.start_time.elapsed())
                .map(|time| {
                    jiff::Timestamp::try_from(time)
                        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
                        .to_string()
                })
                .unwrap_or_default();

            let mut metadata = serde_json::json!({
                "network": &e.network,
                "type": &e.network,
                "sourceIP": src_ip,
                "destinationIP": dst_ip,
                "sourcePort": src_port,
                "destinationPort": dst_port,
                "host": e.domain.clone().unwrap_or_default(),
                "dnsMode": "normal",
            });
            // mihomo always emits both process keys (empty when unattributed);
            // zashboard's accessor does processPath.replace(...) unguarded, so
            // omitting them breaks its connection detail dialog.
            metadata["process"] = serde_json::Value::String(e.process.clone().unwrap_or_default());
            metadata["processPath"] =
                serde_json::Value::String(e.process_path.clone().unwrap_or_default());

            serde_json::json!({
                "id": e.id,
                "metadata": metadata,
                "upload": e.upload,
                "download": e.download,
                "start": start,
                "chains": e.chains,
                "rule": e.rule,
                "rulePayload": e.rule_payload,
            })
        })
        .collect();

    let (active_upload, active_download) = snapshots.iter().fold((0u64, 0u64), |(up, down), e| {
        (up + e.upload, down + e.download)
    });
    let (closed_upload, closed_download) = tracker.closed_totals();
    let upload = closed_upload.saturating_add(active_upload);
    let download = closed_download.saturating_add(active_download);
    serde_json::json!({
        "downloadTotal": download,
        "uploadTotal": upload,
        "connections": connections,
        "memory": rss_bytes(),
    })
}

#[cfg(feature = "clash_api")]
pub(crate) async fn get_connections(
    State(s): State<StreamContext>,
    Query(query): Query<ConnectionsQuery>,
    ws: MaybeWs,
) -> Response {
    if let Some(ws) = ws.0 {
        let interval = normalize_connection_interval(query.interval);
        return ws.on_upgrade(move |socket| connections_ws(socket, s, interval));
    }
    Json(connections_json(&s.tracker)).into_response()
}

/// Push the full connections snapshot every `interval` until the client
/// disconnects.
#[cfg(feature = "clash_api")]
async fn connections_ws(mut socket: WebSocket, s: StreamContext, interval: Duration) {
    let mut frames = connection_sampler(&s, interval);
    loop {
        match frames.recv().await {
            Ok(frame) => {
                if socket
                    .send(Message::Text(
                        std::str::from_utf8(frame.as_ref())
                            .expect("connections JSON is UTF-8")
                            .into(),
                    ))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
        }
    }
}

#[cfg(feature = "clash_api")]
fn normalize_connection_interval(requested_ms: Option<u64>) -> Duration {
    let requested_ms = requested_ms.unwrap_or(1_000);
    let bucket_ms = CONNECTION_INTERVAL_BUCKETS_MS
        .iter()
        .copied()
        .find(|bucket| requested_ms <= *bucket)
        .unwrap_or(CONNECTION_INTERVAL_BUCKETS_MS[CONNECTION_INTERVAL_BUCKETS_MS.len() - 1]);
    Duration::from_millis(bucket_ms)
}

#[cfg(feature = "clash_api")]
fn connection_sampler(
    s: &StreamContext,
    interval: Duration,
) -> tokio::sync::broadcast::Receiver<Arc<Bytes>> {
    subscribe_connection_sampler(&s.samplers, Arc::clone(&s.tracker), interval)
}

#[cfg(feature = "clash_api")]
fn subscribe_connection_sampler(
    samplers: &Arc<StreamSamplers>,
    tracker: Arc<ConnectionTracker>,
    interval: Duration,
) -> tokio::sync::broadcast::Receiver<Arc<Bytes>> {
    match samplers.connections.entry(interval) {
        dashmap::mapref::entry::Entry::Occupied(entry) => entry.get().subscribe(),
        dashmap::mapref::entry::Entry::Vacant(entry) => {
            let (tx, receiver) =
                tokio::sync::broadcast::channel::<Arc<Bytes>>(STREAM_CHANNEL_CAPACITY);
            entry.insert(tx.clone());
            spawn_connection_sampler(Arc::downgrade(samplers), tracker, interval, tx);
            receiver
        }
    }
}

#[cfg(feature = "clash_api")]
struct ConnectionSamplerTaskGuard {
    samplers: Weak<StreamSamplers>,
    interval: Duration,
    tx: tokio::sync::broadcast::Sender<Arc<Bytes>>,
}

#[cfg(feature = "clash_api")]
impl Drop for ConnectionSamplerTaskGuard {
    fn drop(&mut self) {
        if let Some(samplers) = self.samplers.upgrade() {
            samplers
                .connections
                .remove_if(&self.interval, |_, current| current.same_channel(&self.tx));
        }
    }
}

#[cfg(feature = "clash_api")]
fn spawn_connection_sampler(
    samplers: Weak<StreamSamplers>,
    tracker: Arc<ConnectionTracker>,
    interval: Duration,
    tx: tokio::sync::broadcast::Sender<Arc<Bytes>>,
) {
    tokio::spawn(async move {
        let _task_guard = ConnectionSamplerTaskGuard {
            samplers: Weak::clone(&samplers),
            interval,
            tx: tx.clone(),
        };
        let mut tick = tokio::time::interval(interval);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            if tx.receiver_count() == 0 {
                let Some(samplers) = samplers.upgrade() else {
                    break;
                };
                if samplers
                    .connections
                    .remove_if(&interval, |_, current| {
                        current.same_channel(&tx) && current.receiver_count() == 0
                    })
                    .is_some()
                {
                    break;
                }
            }
            let frame = Arc::new(Bytes::from(connections_json(&tracker).to_string()));
            let _ = tx.send(frame);
        }
    });
}

#[cfg(feature = "clash_api")]
pub(crate) async fn delete_connections(State(s): State<StreamContext>) -> StatusCode {
    let summary = s
        .tracker
        .close_matching(None, None, usize::MAX)
        .await
        .expect("all current tracked entries fit usize");
    if summary.failed {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::NO_CONTENT
    }
}

#[cfg(feature = "clash_api")]
pub(crate) async fn delete_connection(
    State(s): State<StreamContext>,
    Path(id): Path<String>,
) -> StatusCode {
    match s.tracker.close_id(&id).await {
        CloseOutcome::Closed | CloseOutcome::Gone => StatusCode::NO_CONTENT,
        CloseOutcome::NotClosable => StatusCode::CONFLICT,
        CloseOutcome::Failed => StatusCode::SERVICE_UNAVAILABLE,
    }
}

pub(crate) fn traffic_totals(s: &StreamContext) -> (u64, u64) {
    let Some(stats) = &s.stats else {
        return s
            .tracker
            .snapshot()
            .iter()
            .fold(s.tracker.closed_totals(), |(up, down), entry| {
                (up + entry.upload, down + entry.download)
            });
    };
    stats.snapshot().values().fold((0, 0), |(up, down), value| {
        (up + value.tx_bytes, down + value.rx_bytes)
    })
}

#[cfg(feature = "clash_api")]
pub(crate) async fn get_traffic(State(s): State<StreamContext>, ws: MaybeWs) -> Response {
    let Some(ws) = ws.0 else {
        return chunked_json_response(traffic_chunk_stream(s));
    };
    ws.on_upgrade(move |socket| traffic_ws(socket, s))
}

#[cfg(feature = "clash_api")]
async fn stream_ws_frames(
    mut socket: WebSocket,
    mut frames: tokio::sync::broadcast::Receiver<Arc<Bytes>>,
) {
    loop {
        match frames.recv().await {
            Ok(frame) => {
                if socket
                    .send(Message::Text(
                        std::str::from_utf8(frame.as_ref())
                            .expect("sampler JSON is UTF-8")
                            .into(),
                    ))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
        }
    }
}

#[cfg(feature = "clash_api")]
async fn traffic_ws(socket: WebSocket, s: StreamContext) {
    ensure_traffic_sampler(&s);
    stream_ws_frames(socket, s.samplers.traffic.subscribe()).await
}

#[cfg(feature = "clash_api")]
fn ensure_traffic_sampler(s: &StreamContext) {
    if s.samplers
        .traffic_started
        .swap(true, std::sync::atomic::Ordering::AcqRel)
    {
        return;
    }
    let s = s.clone();
    let tx = s.samplers.traffic.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut previous = traffic_totals(&s);
        loop {
            tick.tick().await;
            if tx.receiver_count() == 0 {
                continue;
            }
            let current = traffic_totals(&s);
            let frame = Arc::new(Bytes::from(
                serde_json::json!({
                    "up": current.0.saturating_sub(previous.0),
                    "down": current.1.saturating_sub(previous.1),
                })
                .to_string(),
            ));
            let _ = tx.send(frame);
            previous = match s.stats {
                Some(_) => current,
                // A connection closing between the two tracker reads is missing from `current`.
                None => (previous.0.max(current.0), previous.1.max(current.1)),
            };
        }
    });
}

pub(crate) fn rss_bytes() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status.lines().find_map(|line| {
                line.strip_prefix("VmRSS:")?
                    .trim()
                    .strip_suffix(" kB")?
                    .parse::<u64>()
                    .ok()
            })
        })
        .unwrap_or(0)
        * 1024
}

#[cfg(feature = "clash_api")]
pub(crate) async fn get_memory(State(s): State<StreamContext>, ws: MaybeWs) -> Response {
    ensure_memory_sampler(&s);
    let Some(ws) = ws.0 else {
        return chunked_json_response(sampler_chunk_stream(s.samplers.memory.subscribe()));
    };
    ws.on_upgrade(move |socket| stream_ws_frames(socket, s.samplers.memory.subscribe()))
}

#[cfg(feature = "clash_api")]
fn ensure_memory_sampler(s: &StreamContext) {
    if s.samplers
        .memory_started
        .swap(true, std::sync::atomic::Ordering::AcqRel)
    {
        return;
    }
    let tx = s.samplers.memory.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            if tx.receiver_count() == 0 {
                continue;
            }
            let frame = Arc::new(Bytes::from(
                serde_json::json!({
                    "inuse": rss_bytes(),
                    "oslimit": 0,
                })
                .to_string(),
            ));
            let _ = tx.send(frame);
        }
    });
}

/// Chunked-HTTP fallback for `/traffic`: the same per-second delta frames
/// as the WS stream, one JSON document per line.
#[cfg(feature = "clash_api")]
fn traffic_chunk_stream(
    s: StreamContext,
) -> impl futures::Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static {
    ensure_traffic_sampler(&s);
    sampler_chunk_stream(s.samplers.traffic.subscribe())
}

#[cfg(feature = "clash_api")]
fn sampler_chunk_stream(
    receiver: tokio::sync::broadcast::Receiver<Arc<Bytes>>,
) -> impl futures::Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static {
    futures::stream::unfold(receiver, |mut receiver| async move {
        loop {
            match receiver.recv().await {
                Ok(frame) => {
                    let mut line = Vec::with_capacity(frame.len() + 1);
                    line.extend_from_slice(frame.as_ref());
                    line.push(b'\n');
                    return Some((Ok(Bytes::from(line)), receiver));
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
}

/// Wrap a JSON-lines stream into a chunked `application/json` response.
#[cfg(feature = "clash_api")]
fn chunked_json_response<S>(stream: S) -> Response
where
    S: futures::Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static,
{
    Response::builder()
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from_stream(stream))
        .expect("chunked stream response")
}

#[cfg(feature = "clash_api")]
#[derive(Debug, serde::Deserialize)]
pub(crate) struct LogsQuery {
    #[serde(default)]
    level: Option<String>,
}

#[cfg(feature = "clash_api")]
pub(crate) async fn get_logs(
    State(s): State<StreamContext>,
    Query(query): Query<LogsQuery>,
    ws: MaybeWs,
) -> Response {
    let level_text = query.level.as_deref().unwrap_or("info");
    let Some(level) = logs::parse_level(level_text) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid log level");
    };
    let Some(log_handle) = &s.log_handle else {
        return error_response(StatusCode::SERVICE_UNAVAILABLE, "log stream unavailable");
    };
    let subscription = log_handle.subscribe(level);
    let Some(ws) = ws.0 else {
        return chunked_json_response(logs_chunk_stream(subscription));
    };
    ws.on_upgrade(move |socket| logs_ws(socket, subscription))
}

/// Stream broadcast log events as `{"type": level, "payload": line}`.
#[cfg(feature = "clash_api")]
async fn logs_ws(mut socket: WebSocket, mut subscription: logs::LogSubscription) {
    loop {
        match subscription.recv().await {
            Ok(event) => {
                if !subscription.includes(event.level) {
                    continue;
                }
                let msg = serde_json::json!({
                    "type": event.level.as_str().to_lowercase(),
                    "payload": event.payload,
                });
                if socket
                    .send(Message::Text(msg.to_string().into()))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
        }
    }
}

/// Chunked-HTTP fallback for `/logs`: the same event documents as the WS
/// stream, one JSON object per line.
#[cfg(feature = "clash_api")]
fn logs_chunk_stream(
    subscription: logs::LogSubscription,
) -> impl futures::Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static {
    futures::stream::unfold(subscription, |mut subscription| async move {
        loop {
            match subscription.recv().await {
                Ok(event) => {
                    if !subscription.includes(event.level) {
                        continue;
                    }
                    let line = format!(
                        "{}\n",
                        serde_json::json!({
                            "type": event.level.as_str().to_lowercase(),
                            "payload": event.payload,
                        })
                    );
                    return Some((Ok(Bytes::from(line)), subscription));
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
}

#[cfg(all(test, feature = "clash_api"))]
mod sampler_tests {
    use super::*;

    #[test]
    fn connection_intervals_use_bounded_ceiling_buckets() {
        let cases = [
            (None, 1_000),
            (Some(0), 100),
            (Some(100), 100),
            (Some(101), 200),
            (Some(201), 500),
            (Some(999), 1_000),
            (Some(1_001), 2_000),
            (Some(2_001), 5_000),
            (Some(5_001), 10_000),
            (Some(10_001), 30_000),
            (Some(30_001), 60_000),
            (Some(u64::MAX), 60_000),
        ];
        for (requested, expected_ms) in cases {
            assert_eq!(
                normalize_connection_interval(requested),
                Duration::from_millis(expected_ms)
            );
        }
    }

    #[test]
    fn traffic_without_gateway_counters_is_what_the_tracker_saw() {
        use honk_core::connection_tracker::ConnectionEntry;
        let s = StreamContext {
            tracker: Arc::new(ConnectionTracker::new()),
            stats: None,
            samplers: Arc::new(StreamSamplers::new()),
            log_handle: Some(logs::layer::<tracing_subscriber::Registry>().1),
        };
        s.tracker.enable();
        let open = s.tracker.register(ConnectionEntry::default());
        let closed = s.tracker.register(ConnectionEntry::default());
        s.tracker.update_bytes(&open, 1, 20);
        s.tracker.update_bytes(&closed, 300, 4_000);
        s.tracker.remove(&closed);
        assert_eq!(traffic_totals(&s), (301, 4_020));
    }

    #[tokio::test]
    async fn concurrent_subscribers_share_one_sampler_and_idle_task_is_reclaimed() {
        const SUBSCRIBERS: usize = 16;
        let samplers = Arc::new(StreamSamplers::new());
        let tracker = Arc::new(ConnectionTracker::new());
        let barrier = Arc::new(tokio::sync::Barrier::new(SUBSCRIBERS));
        let interval = Duration::from_millis(10);
        let mut tasks = Vec::with_capacity(SUBSCRIBERS);

        for _ in 0..SUBSCRIBERS {
            let samplers = Arc::clone(&samplers);
            let tracker = Arc::clone(&tracker);
            let barrier = Arc::clone(&barrier);
            tasks.push(tokio::spawn(async move {
                barrier.wait().await;
                subscribe_connection_sampler(&samplers, tracker, interval)
            }));
        }

        let mut receivers = Vec::with_capacity(SUBSCRIBERS);
        for task in tasks {
            receivers.push(task.await.unwrap());
        }
        assert_eq!(samplers.connections.len(), 1);
        assert_eq!(
            samplers
                .connections
                .get(&interval)
                .unwrap()
                .receiver_count(),
            SUBSCRIBERS
        );
        for receiver in &mut receivers {
            tokio::time::timeout(Duration::from_millis(100), receiver.recv())
                .await
                .expect("shared sampler frame")
                .unwrap();
        }

        drop(receivers);
        tokio::time::sleep(Duration::from_millis(30)).await;
        assert!(samplers.connections.is_empty());
    }

    #[tokio::test]
    async fn reconnect_after_reclamation_uses_a_new_live_channel() {
        let samplers = Arc::new(StreamSamplers::new());
        let tracker = Arc::new(ConnectionTracker::new());
        let interval = Duration::from_millis(10);
        let mut first = subscribe_connection_sampler(&samplers, Arc::clone(&tracker), interval);
        let old_tx = samplers.connections.get(&interval).unwrap().clone();
        tokio::time::timeout(Duration::from_millis(100), first.recv())
            .await
            .expect("first sampler frame")
            .unwrap();
        drop(first);

        tokio::time::sleep(Duration::from_millis(30)).await;
        assert!(samplers.connections.is_empty());

        let mut second = subscribe_connection_sampler(&samplers, tracker, interval);
        let new_tx = samplers.connections.get(&interval).unwrap().clone();
        assert!(!old_tx.same_channel(&new_tx));
        tokio::time::timeout(Duration::from_millis(100), second.recv())
            .await
            .expect("replacement sampler frame")
            .unwrap();
    }
}
