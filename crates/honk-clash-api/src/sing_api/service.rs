//! The calls of sing-box's `daemon.StartedService`, answered from the engine's
//! Clash routes and its connection tracker.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(feature = "clash_api")]
use axum::Router;
#[cfg(feature = "clash_api")]
use axum::body::Body;
#[cfg(feature = "clash_api")]
use axum::http::Request;
use axum::http::{Method, StatusCode};
use futures::StreamExt as _;
use futures::future::BoxFuture;
use futures::stream;
#[cfg(feature = "clash_api")]
use honk_core::clash_log::{self, ClashLogHandle};
use honk_core::connection_tracker::{CloseOutcome, ConnectionSnapshot};
use honk_provider::download_route::SharedOutbounds;
use parking_lot::Mutex;
use prost::Message;
use serde_json::{Map, Value, json};
use tokio::sync::broadcast;
#[cfg(feature = "clash_api")]
use tower::ServiceExt as _;

use super::grpc::{Code, Messages, Status};
use super::proto;
use crate::streams::{StreamContext, rss_bytes, traffic_totals};

/// The outbounds as they are now; a reload replaces them.
pub(crate) type OutboundsNow = Arc<dyn Fn() -> SharedOutbounds + Send + Sync>;

/// Backend used by [`Service`] to query and mutate engine state.
#[derive(Clone)]
pub(crate) enum EngineBackend {
    /// The Clash routes without their authentication, called in-process.
    #[cfg(feature = "clash_api")]
    Routes(Router),
    /// Direct [`honk_core::engine::EngineCore`] access (no `clash_api` feature or `ClashLogHandle` needed).
    Core(Arc<honk_core::engine::EngineCore>),
}

/// What the service reads and controls, whichever engine runs it.
#[derive(Clone)]
pub(crate) struct Engine {
    pub(crate) backend: EngineBackend,
    pub(crate) streams: StreamContext,
    #[cfg(feature = "clash_api")]
    pub(crate) log_handle: Option<ClashLogHandle>,
    pub(crate) outbounds: OutboundsNow,
}

impl Engine {
    pub(crate) fn from_core(core: Arc<honk_core::engine::EngineCore>) -> Self {
        let outbounds = SharedOutbounds {
            router: core.router_handle(),
            config: core.config_handle(),
            group_manager: core.group_manager(),
            proxy_registry: core.proxy_registry(),
            runtime_registry: core.runtime_registry(),
        };
        let streams = StreamContext {
            tracker: core.connection_tracker(),
            stats: Some(core.stats()),
            #[cfg(feature = "clash_api")]
            samplers: Arc::new(crate::streams::StreamSamplers::new()),
            #[cfg(feature = "clash_api")]
            log_handle: None,
        };
        Self {
            backend: EngineBackend::Core(core),
            streams,
            #[cfg(feature = "clash_api")]
            log_handle: None,
            outbounds: Arc::new(move || outbounds.clone()),
        }
    }
}

const LOG_LINES: usize = 1000;
const LOG_CHANNEL_CAPACITY: usize = 256;
/// How often group, outbound and mode subscriptions look for a change.
/// shortcut: polls while a client watches, publish changes if large node lists make it show.
const WATCH_INTERVAL: Duration = Duration::from_secs(1);

pub(super) struct Service {
    engine: Engine,
    started_at: SystemTime,
    log_level: i32,
    logs: Logs,
    /// shortcut: forgotten at a restart, store it in the state db if users miss it.
    expanded: Mutex<HashSet<String>>,
}

#[derive(Clone)]
struct Logs {
    lines: Arc<Mutex<VecDeque<proto::LogMessage>>>,
    /// `None` says that the lines were cleared.
    changes: broadcast::Sender<Option<proto::LogMessage>>,
}

impl Logs {
    fn new() -> Self {
        Self {
            lines: Arc::default(),
            changes: broadcast::channel(LOG_CHANNEL_CAPACITY).0,
        }
    }

    // Sent under the lock, so a new subscriber sees each line once.
    fn push(&self, message: proto::LogMessage) {
        let mut lines = self.lines.lock();
        if lines.len() == LOG_LINES {
            lines.pop_front();
        }
        lines.push_back(message.clone());
        let _ = self.changes.send(Some(message));
    }

    fn clear(&self) {
        let mut lines = self.lines.lock();
        lines.clear();
        let _ = self.changes.send(None);
    }

    fn subscribe(
        &self,
    ) -> (
        Vec<proto::LogMessage>,
        broadcast::Receiver<Option<proto::LogMessage>>,
    ) {
        let lines = self.lines.lock();
        (lines.iter().cloned().collect(), self.changes.subscribe())
    }
}

fn log_level(level: tracing::Level) -> i32 {
    match level {
        tracing::Level::ERROR => 2,
        tracing::Level::WARN => 3,
        tracing::Level::INFO => 4,
        tracing::Level::DEBUG => 5,
        tracing::Level::TRACE => 6,
    }
}

fn unix_millis(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

fn interval(nanoseconds: i64) -> Duration {
    match u64::try_from(nanoseconds) {
        Ok(0) | Err(_) => Duration::from_secs(1),
        Ok(nanoseconds) => Duration::from_nanos(nanoseconds).max(Duration::from_millis(100)),
    }
}

fn ticker(every: Duration) -> tokio::time::Interval {
    let mut ticker = tokio::time::interval(every);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    ticker
}

fn decode<M: Message + Default>(message: &[u8]) -> Result<M, Status> {
    M::decode(message).map_err(|_| Status::new(Code::InvalidArgument, "invalid request message"))
}

fn one(message: impl Message) -> Messages {
    stream::iter([Ok(message.encode_to_vec())]).boxed()
}

/// sing-box's name of a Clash proxy type.
fn outbound_type(clash: &str) -> String {
    match clash.to_ascii_lowercase().as_str() {
        "socks5" => "socks".to_owned(),
        "reject" => "block".to_owned(),
        "url_test" => "urltest".to_owned(),
        "load_balance" => "loadbalance".to_owned(),
        other => other.to_owned(),
    }
}

type Proxies = Map<String, Value>;

fn text<'a>(value: Option<&'a Value>, key: &str) -> &'a str {
    value
        .and_then(|value| value[key].as_str())
        .unwrap_or_default()
}

fn group_item(tag: &str, proxies: &Proxies) -> proto::GroupItem {
    // A group is shown with the delay of the node it uses.
    let mut used = tag;
    for _ in 0..proxies.len() {
        match text(proxies.get(used), "now") {
            "" => break,
            next => used = next,
        }
    }
    let sample = proxies
        .get(used)
        .and_then(|proxy| proxy["history"].as_array()?.last());
    let kind = match text(proxies.get(tag), "type") {
        "" => tag,
        kind => kind,
    };
    proto::GroupItem {
        tag: tag.to_owned(),
        kind: outbound_type(kind),
        url_test_time: text(sample, "time")
            .parse::<jiff::Timestamp>()
            .map_or(0, |time| time.as_second()),
        url_test_delay: sample
            .and_then(|sample| sample["delay"].as_i64())
            .unwrap_or(0) as i32,
    }
}

fn connection(entry: &ConnectionSnapshot, proxies: &Proxies) -> proto::Connection {
    let created = SystemTime::now()
        .checked_sub(entry.start_time.elapsed())
        .unwrap_or(UNIX_EPOCH);
    let destination = entry.destination.parse::<std::net::SocketAddr>();
    let outbound = entry.chains.first().unwrap_or(&entry.proxy);
    let process = entry.process_path.as_ref().or(entry.process.as_ref());
    proto::Connection {
        id: entry.id.clone(),
        ip_version: destination.map_or(0, |address| if address.is_ipv4() { 4 } else { 6 }),
        network: entry.network.clone(),
        source: entry.source.clone(),
        destination: entry.destination.clone(),
        domain: entry.domain.clone().unwrap_or_default(),
        created_at: unix_millis(created),
        uplink_total: entry.upload as i64,
        downlink_total: entry.download as i64,
        rule: entry.rule.clone(),
        outbound: outbound.clone(),
        outbound_type: outbound_type(text(proxies.get(outbound), "type")),
        chain_list: entry.chains.clone(),
        process_info: process.map(|path| proto::ProcessInfo {
            user_id: -1,
            process_path: path.clone(),
        }),
    }
}

/// Upload, download, and whether the last event reported traffic.
type Reported = HashMap<String, (u64, u64, bool)>;

fn connection_events(
    reported: &mut Reported,
    active: &[ConnectionSnapshot],
    proxies: &Proxies,
) -> Vec<proto::ConnectionEvent> {
    let mut events = Vec::new();
    for entry in active {
        let Some((upload, download, moving)) = reported.get_mut(&entry.id) else {
            reported.insert(entry.id.clone(), (entry.upload, entry.download, false));
            events.push(proto::ConnectionEvent {
                kind: proto::ConnectionEvent::NEW,
                id: entry.id.clone(),
                connection: Some(connection(entry, proxies)),
                ..Default::default()
            });
            continue;
        };
        let up = entry.upload.saturating_sub(*upload);
        let down = entry.download.saturating_sub(*download);
        let moves = up > 0 || down > 0;
        // One update without traffic brings the shown rate back to zero.
        if moves || *moving {
            events.push(proto::ConnectionEvent {
                kind: proto::ConnectionEvent::UPDATE,
                id: entry.id.clone(),
                uplink_delta: up as i64,
                downlink_delta: down as i64,
                ..Default::default()
            });
        }
        (*upload, *download, *moving) = (entry.upload, entry.download, moves);
    }
    let active: HashSet<&str> = active.iter().map(|entry| entry.id.as_str()).collect();
    reported.retain(|id, _| {
        let open = active.contains(id.as_str());
        if !open {
            events.push(proto::ConnectionEvent {
                kind: proto::ConnectionEvent::CLOSED,
                id: id.clone(),
                closed_at: unix_millis(SystemTime::now()),
                ..Default::default()
            });
        }
        open
    });
    events
}

fn parse_log_level(level: &str) -> Option<tracing::Level> {
    #[cfg(feature = "clash_api")]
    {
        clash_log::parse_level(level)
    }
    #[cfg(not(feature = "clash_api"))]
    {
        match level.to_ascii_lowercase().as_str() {
            "trace" => Some(tracing::Level::TRACE),
            "debug" => Some(tracing::Level::DEBUG),
            "info" => Some(tracing::Level::INFO),
            "warn" | "warning" => Some(tracing::Level::WARN),
            "error" => Some(tracing::Level::ERROR),
            _ => None,
        }
    }
}

impl Service {
    /// `level` is the configured log level.
    pub(super) fn new(engine: Engine, level: &str) -> Self {
        Self {
            engine,
            started_at: SystemTime::now(),
            log_level: parse_log_level(level).map_or(0, log_level),
            logs: Logs::new(),
            expanded: Mutex::default(),
        }
    }

    /// Keeps the last log lines for clients that connect later.
    #[cfg(feature = "clash_api")]
    pub(super) fn record_logs(
        &self,
        handle: &ClashLogHandle,
        level: &str,
    ) -> impl Future<Output = ()> + Send + use<> {
        let logs = self.logs.clone();
        let subscription = clash_log::parse_level(level).map(|level| handle.subscribe(level));
        async move {
            let Some(mut subscription) = subscription else {
                return;
            };
            loop {
                match subscription.recv().await {
                    Ok(event) if subscription.includes(event.level) => {
                        logs.push(proto::LogMessage {
                            level: log_level(event.level),
                            message: event.payload,
                        });
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }
        }
    }

    async fn call(
        &self,
        method: Method,
        path: &[&str],
        body: Option<Value>,
    ) -> Result<Value, Status> {
        match &self.engine.backend {
            #[cfg(feature = "clash_api")]
            EngineBackend::Routes(routes) => {
                let mut uri = String::new();
                for segment in path {
                    uri.push('/');
                    uri.extend(percent_encoding::utf8_percent_encode(
                        segment,
                        percent_encoding::NON_ALPHANUMERIC,
                    ));
                }
                let unavailable = || Status::new(Code::Unavailable, "the engine did not answer");
                let request = Request::builder()
                    .method(method)
                    .uri(uri)
                    .body(body.map_or_else(Body::empty, |body| Body::from(body.to_string())))
                    .map_err(|_| unavailable())?;
                let Ok(response) = routes.clone().oneshot(request).await;
                response_json(response).await
            }
            EngineBackend::Core(core) => call_core(core, method, path, body).await,
        }
    }

    async fn proxies(&self) -> Result<Proxies, Status> {
        let mut document = self.call(Method::GET, &["proxies"], None).await?;
        match document["proxies"].take() {
            Value::Object(proxies) => Ok(proxies),
            _ => Err(Status::new(Code::Unknown, "the engine lists no outbounds")),
        }
    }

    async fn groups(&self) -> Result<proto::Groups, Status> {
        let proxies = self.proxies().await?;
        let document = self.call(Method::GET, &["group"], None).await?;
        let expanded = self.expanded.lock().clone();
        let group = document["proxies"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|group| {
                let tag = text(Some(group), "name");
                let kind = outbound_type(text(Some(group), "type"));
                proto::Group {
                    tag: tag.to_owned(),
                    selectable: kind == "selector",
                    kind,
                    selected: text(Some(group), "now").to_owned(),
                    is_expand: expanded.contains(tag),
                    items: group["all"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(|member| group_item(member, &proxies))
                        .collect(),
                }
            })
            .filter(|group| !group.items.is_empty())
            .collect();
        Ok(proto::Groups { group })
    }

    async fn outbounds(&self) -> Result<proto::OutboundList, Status> {
        let proxies = self.proxies().await?;
        Ok(proto::OutboundList {
            outbounds: proxies
                .keys()
                // Clash's own entries, which no configuration names.
                .filter(|tag| !matches!(tag.as_str(), "GLOBAL" | "DIRECT" | "REJECT"))
                .map(|tag| group_item(tag, &proxies))
                .collect(),
        })
    }

    async fn mode(&self) -> Result<proto::ClashModeStatus, Status> {
        let document = self.call(Method::GET, &["configs"], None).await?;
        Ok(proto::ClashModeStatus {
            mode_list: document["modes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|mode| Some(mode.as_str()?.to_owned()))
                .collect(),
            current_mode: text(Some(&document), "mode").to_owned(),
        })
    }

    async fn test_url(self: Arc<Self>, tag: String) -> Result<(), Status> {
        let proxies = self.proxies().await?;
        let Some(proxy) = proxies.get(&tag) else {
            return Err(Status::new(
                Code::NotFound,
                format!("outbound not found: {tag}"),
            ));
        };
        let list = match proxy["all"].is_array() {
            true => "group",
            false => "proxies",
        };
        // The result arrives through the subscriptions.
        tokio::spawn(async move {
            if let Err(error) = self.call(Method::GET, &[list, &tag, "delay"], None).await {
                tracing::debug!(outbound = %tag, error = %error.message, "requested delay test failed");
            }
        });
        Ok(())
    }

    async fn select(&self, request: proto::SelectOutboundRequest) -> Result<(), Status> {
        let proxies = self.proxies().await?;
        let group = proxies.get(&request.group_tag);
        let missing = |what: &str, tag: &str| Status::new(Code::NotFound, format!("{what}: {tag}"));
        if group.is_none() {
            return Err(missing("selector not found", &request.group_tag));
        }
        if text(group, "type") != "selector" {
            return Err(Status::new(
                Code::InvalidArgument,
                format!("outbound is not a selector: {}", request.group_tag),
            ));
        }
        let member = group
            .and_then(|group| group["all"].as_array())
            .is_some_and(|all| all.iter().any(|tag| *tag == *request.outbound_tag));
        if !member {
            return Err(missing(
                "outbound not found in selector",
                &request.outbound_tag,
            ));
        }
        self.call(
            Method::PUT,
            &["proxies", &request.group_tag],
            Some(json!({ "name": request.outbound_tag })),
        )
        .await?;
        Ok(())
    }

    fn status(&self) -> proto::Status {
        let (uplink, downlink) = traffic_totals(&self.engine.streams);
        let connections = self.engine.streams.tracker.snapshot().len() as i32;
        proto::Status {
            memory: rss_bytes(),
            goroutines: tokio::runtime::Handle::current()
                .metrics()
                .num_alive_tasks() as i32,
            connections_in: connections,
            connections_out: connections,
            traffic_available: true,
            uplink_total: uplink as i64,
            downlink_total: downlink as i64,
            ..Default::default()
        }
    }

    fn watch_status(self: Arc<Self>, every: Duration) -> Messages {
        let state = (self, ticker(every), None::<(i64, i64)>);
        stream::unfold(state, |(service, mut tick, last)| async move {
            tick.tick().await;
            let mut status = service.status();
            let mut totals = (status.uplink_total, status.downlink_total);
            if let Some(last) = last {
                // A connection that closes while it is counted may be missing once.
                totals = (totals.0.max(last.0), totals.1.max(last.1));
                status.uplink = totals.0 - last.0;
                status.downlink = totals.1 - last.1;
            }
            Some((Ok(status.encode_to_vec()), (service, tick, Some(totals))))
        })
        .boxed()
    }

    /// Sends what `read` returns whenever it changed.
    fn watch<M: Message + PartialEq + 'static>(
        self: Arc<Self>,
        read: fn(Arc<Self>) -> BoxFuture<'static, Result<M, Status>>,
    ) -> Messages {
        let tick = ticker(WATCH_INTERVAL);
        stream::unfold(
            (self, tick, None::<M>),
            move |(service, mut tick, mut last)| async move {
                loop {
                    tick.tick().await;
                    match read(Arc::clone(&service)).await {
                        Err(status) => return Some((Err(status), (service, tick, last))),
                        Ok(message) if last.as_ref() != Some(&message) => {
                            let encoded = message.encode_to_vec();
                            last = Some(message);
                            return Some((Ok(encoded), (service, tick, last)));
                        }
                        Ok(_) => {}
                    }
                }
            },
        )
        .boxed()
    }

    /// shortcut: a connection that opens and closes between two looks is not
    /// reported, and a closed one lacks its last bytes; use close events of the
    /// tracker if users miss them.
    fn watch_connections(self: Arc<Self>, every: Duration) -> Messages {
        let state = (self, ticker(every), None::<Reported>);
        stream::unfold(state, |(service, mut tick, mut reported)| async move {
            loop {
                tick.tick().await;
                let active = service.engine.streams.tracker.snapshot();
                let reset = reported.is_none();
                let known = reported.get_or_insert_default();
                let proxies = match active.iter().all(|entry| known.contains_key(&entry.id)) {
                    true => Proxies::new(),
                    false => match service.proxies().await {
                        Ok(proxies) => proxies,
                        Err(status) => return Some((Err(status), (service, tick, reported))),
                    },
                };
                let events = connection_events(known, &active, &proxies);
                if reset || !events.is_empty() {
                    let message = proto::ConnectionEvents { events, reset };
                    return Some((Ok(message.encode_to_vec()), (service, tick, reported)));
                }
            }
        })
        .boxed()
    }

    fn watch_logs(&self) -> Messages {
        let level = Some(self.log_level);
        let (messages, changes) = self.logs.subscribe();
        let first = proto::Log {
            messages,
            reset: true,
            default_level: level,
        };
        let rest = stream::unfold(changes, move |mut changes| async move {
            loop {
                let change = match changes.recv().await {
                    Ok(change) => change,
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return None,
                };
                let mut log = proto::Log::default();
                let mut next = Some(change);
                while let Some(change) = next {
                    match change {
                        Some(message) => log.messages.push(message),
                        None => {
                            log.messages.clear();
                            log.reset = true;
                            log.default_level = level;
                        }
                    }
                    next = changes.try_recv().ok();
                }
                return Some((Ok(log.encode_to_vec()), changes));
            }
        });
        one(first).chain(rest).boxed()
    }

    pub(super) async fn answer(
        self: &Arc<Self>,
        path: &str,
        message: &[u8],
    ) -> Result<Messages, Status> {
        let done = || one(proto::Empty {});
        let service = Arc::clone(self);
        let method = match path.strip_prefix("/daemon.StartedService/") {
            Some(method) => method,
            None if path == "/grpc.health.v1.Health/Check" => {
                return Ok(one(proto::Health {
                    status: proto::Health::SERVING,
                }));
            }
            None => return Err(Status::new(Code::Unimplemented, "unknown service")),
        };
        Ok(match method {
            "GetVersion" => one(proto::Version {
                version: format!("honk {}", honk_core::VERSION),
                api_version: proto::API_VERSION,
            }),
            "SubscribeServiceStatus" => one(proto::ServiceStatus {
                status: proto::ServiceStatus::STARTED,
            })
            .chain(stream::pending())
            .boxed(),
            "GetStartedAt" => one(proto::StartedAt {
                started_at: unix_millis(self.started_at),
            }),
            // honk reports outdated settings when it loads them, not here.
            "GetDeprecatedWarnings" => done(),
            "SubscribeLog" => self.watch_logs(),
            "GetDefaultLogLevel" => one(proto::DefaultLogLevel {
                level: self.log_level,
            }),
            "ClearLogs" => {
                self.logs.clear();
                done()
            }
            "SubscribeStatus" => {
                let every = decode::<proto::Interval>(message)?;
                service.watch_status(interval(every.nanoseconds))
            }
            "SubscribeGroups" => service
                .watch::<proto::Groups>(|service| Box::pin(async move { service.groups().await })),
            "SubscribeOutbounds" => service.watch::<proto::OutboundList>(|service| {
                Box::pin(async move { service.outbounds().await })
            }),
            "GetClashModeStatus" => one(self.mode().await?),
            "SubscribeClashMode" => service.watch::<proto::ClashMode>(|service| {
                Box::pin(async move {
                    let mode = service.mode().await?.current_mode;
                    Ok(proto::ClashMode { mode })
                })
            }),
            "SetClashMode" => {
                let mode = decode::<proto::ClashMode>(message)?.mode;
                self.call(Method::PATCH, &["configs"], Some(json!({ "mode": mode })))
                    .await?;
                done()
            }
            "URLTest" => {
                service
                    .test_url(decode::<proto::Named>(message)?.name)
                    .await?;
                done()
            }
            "SelectOutbound" => {
                self.select(decode(message)?).await?;
                done()
            }
            "SetGroupExpand" => {
                let request = decode::<proto::SetGroupExpandRequest>(message)?;
                if request.is_expand {
                    // Only groups that exist, so requests cannot fill the memory.
                    if self.proxies().await?.contains_key(&request.group_tag) {
                        self.expanded.lock().insert(request.group_tag);
                    }
                } else {
                    self.expanded.lock().remove(&request.group_tag);
                }
                done()
            }
            "SubscribeConnections" => {
                let every = decode::<proto::Interval>(message)?;
                service.watch_connections(interval(every.nanoseconds))
            }
            "CloseConnection" => {
                let id = decode::<proto::Named>(message)?.name;
                match self.engine.streams.tracker.close_id(&id).await {
                    CloseOutcome::Closed | CloseOutcome::Gone => done(),
                    CloseOutcome::NotClosable | CloseOutcome::Failed => {
                        return Err(Status::new(
                            Code::Unavailable,
                            "the connection could not be closed",
                        ));
                    }
                }
            }
            "CloseAllConnections" => {
                self.call(Method::DELETE, &["connections"], None).await?;
                done()
            }
            _ => {
                return Err(Status::new(
                    Code::Unimplemented,
                    format!("honk does not implement {method}"),
                ));
            }
        })
    }
}

async fn call_core(
    core: &Arc<honk_core::engine::EngineCore>,
    method: Method,
    path: &[&str],
    body: Option<Value>,
) -> Result<Value, Status> {
    match (method, path) {
        (Method::GET, ["proxies"]) => {
            let config_handle = core.config_handle();
            let config = config_handle.read().await;
            let mode = core.mode_controller().snapshot();
            let group_manager = core.group_manager().read().clone();
            let runtime_handle = core.runtime_registry();
            let registry = runtime_handle.read();
            let proxies = crate::proxies::build_proxies_map(
                &config,
                mode.global_selection(),
                &group_manager,
                &core.alive_set(),
                &registry,
            );
            Ok(json!({ "proxies": proxies }))
        }
        (Method::GET, ["group"]) => {
            let config_handle = core.config_handle();
            let config = config_handle.read().await;
            let group_manager = core.group_manager().read().clone();
            let alive_set = core.alive_set();
            let proxies: Vec<Value> = config
                .groups()
                .map(|group| {
                    crate::proxies::build_group_proxy_info(group, &group_manager, &alive_set)
                })
                .collect();
            Ok(json!({ "proxies": proxies }))
        }
        (Method::GET, ["configs"]) => {
            let state = core.mode_controller().snapshot();
            let modes = state.modes().to_vec();
            Ok(json!({
                "mode": state.mode,
                "mode-list": modes,
                "modes": modes,
            }))
        }
        (Method::PATCH, ["configs"]) => {
            let mode = body
                .as_ref()
                .and_then(|value| value.get("mode"))
                .and_then(Value::as_str)
                .ok_or_else(|| Status::new(Code::InvalidArgument, "missing mode"))?
                .to_owned();
            core.set_clash_mode(mode)
                .await
                .map_err(|error| match error {
                    honk_core::mode::ModeMutationError::InvalidMode(msg)
                    | honk_core::mode::ModeMutationError::Unsupported(msg) => {
                        Status::new(Code::InvalidArgument, msg)
                    }
                    _ => Status::new(Code::Unavailable, "mode transition failed"),
                })?;
            Ok(Value::Null)
        }
        (Method::GET, ["proxies", tag, "delay"]) => {
            let context = crate::proxies::DelayContext {
                alive_set: core.alive_set(),
                group_manager: core.group_manager(),
                runtime_registry: core.runtime_registry(),
                proxy_registry: core.proxy_registry(),
            };
            let config_handle = core.config_handle();
            let owner = core.alive_set();
            let tag = (*tag).to_owned();
            let response = owner
                .run_external_probe(move |cancel| async move {
                    let config = config_handle.read().await;
                    crate::proxies::proxy_delay(
                        context,
                        config,
                        tag,
                        crate::proxies::DelayQuery::default(),
                        cancel,
                    )
                    .await
                })
                .await
                .unwrap_or_else(crate::proxies::health_probe_error);
            response_json(response).await
        }
        (Method::GET, ["group", tag, "delay"]) => {
            let context = crate::proxies::DelayContext {
                alive_set: core.alive_set(),
                group_manager: core.group_manager(),
                runtime_registry: core.runtime_registry(),
                proxy_registry: core.proxy_registry(),
            };
            let config_handle = core.config_handle();
            let owner = core.alive_set();
            let tag = (*tag).to_owned();
            let response = owner
                .run_external_probe(move |cancel| async move {
                    let config = config_handle.read().await;
                    crate::proxies::group_delay(
                        &context,
                        config,
                        &tag,
                        &crate::proxies::DelayQuery::default(),
                        cancel,
                        crate::proxies::GroupDelayView::Members,
                    )
                    .await
                })
                .await
                .unwrap_or_else(crate::proxies::health_probe_error);
            response_json(response).await
        }
        (Method::PUT, ["proxies", group]) => {
            let name = body
                .as_ref()
                .and_then(|value| value.get("name"))
                .and_then(Value::as_str)
                .ok_or_else(|| Status::new(Code::InvalidArgument, "missing proxy name"))?
                .to_owned();
            if *group == "GLOBAL" {
                core.set_clash_global_selection(name)
                    .await
                    .map_err(|error| match error {
                        honk_core::mode::ModeMutationError::Unsupported(_) => {
                            Status::new(Code::InvalidArgument, "unknown proxy name")
                        }
                        _ => Status::new(
                            Code::Unavailable,
                            "GLOBAL selection transition could not be confirmed",
                        ),
                    })?;
                return Ok(Value::Null);
            }
            let manager = core.group_manager().read().clone();
            let selected = manager
                .selector_member_by_name(group, &name)
                .map_err(|_| Status::new(Code::InvalidArgument, "selection is unsupported"))?;
            let config_handle = core.config_handle();
            let config = config_handle.read().await;
            let group_cfg = config
                .groups()
                .filter(|g| g.name == *group)
                .last()
                .ok_or_else(|| Status::new(Code::NotFound, "group not found"))?;
            let overridden = group_cfg.policy != honk_config::group::GroupPolicy::Selector;
            let group_id = group_cfg.id.to_string();
            let interrupt = group_cfg.interrupt_connections;
            let update = if overridden {
                manager.publish_override(
                    group,
                    &selected,
                    honk_group::group::SelectorNetworks::Both,
                )
            } else {
                manager.publish_selector_choice(
                    group,
                    &selected,
                    honk_group::group::SelectorNetworks::Both,
                )
            }
            .map_err(|_| Status::new(Code::InvalidArgument, "selection is unsupported"))?;
            let tracker = core.connection_tracker();
            let to_close = if interrupt {
                let mut list = Vec::new();
                for (network, label) in [
                    (honk_group::group::SelectionNetwork::Tcp, "tcp"),
                    (honk_group::group::SelectionNetwork::Udp, "udp"),
                ] {
                    if update.changed_networks.contains(network) {
                        list.extend(tracker.snapshot_group(&group_id, Some(label)));
                    }
                }
                list
            } else {
                Vec::new()
            };
            drop(config);
            update.run_callbacks_without_interrupt();
            let mut failed = false;
            for connection in to_close {
                if !matches!(
                    tracker.start_close(connection).wait().await,
                    CloseOutcome::Closed | CloseOutcome::Gone
                ) {
                    failed = true;
                }
            }
            if failed {
                return Err(Status::new(
                    Code::Unavailable,
                    "selection transition could not be confirmed",
                ));
            }
            Ok(Value::Null)
        }
        (Method::DELETE, ["connections"]) => {
            let summary = core
                .connection_tracker()
                .close_matching(None, None, usize::MAX)
                .await
                .map_err(|_| Status::new(Code::Unavailable, "failed to close connections"))?;
            if summary.failed {
                Err(Status::new(
                    Code::Unavailable,
                    "failed to close connections",
                ))
            } else {
                Ok(Value::Null)
            }
        }
        _ => Err(Status::new(Code::Unimplemented, "unsupported route")),
    }
}

async fn response_json(response: axum::response::Response) -> Result<Value, Status> {
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .map_err(|_| Status::new(Code::Unavailable, "the engine did not answer"))?;
    let body = serde_json::from_slice::<Value>(&body).unwrap_or_default();
    if status.is_success() {
        return Ok(body);
    }
    let code = match status {
        StatusCode::NOT_FOUND => Code::NotFound,
        StatusCode::BAD_REQUEST => Code::InvalidArgument,
        StatusCode::GATEWAY_TIMEOUT => Code::DeadlineExceeded,
        StatusCode::SERVICE_UNAVAILABLE => Code::Unavailable,
        _ => Code::Unknown,
    };
    Err(Status::new(code, text(Some(&body), "message")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, upload: u64) -> ConnectionSnapshot {
        let connection = honk_core::connection_tracker::ConnectionEntry {
            id: id.to_owned(),
            destination: "[2001:db8::1]:443".to_owned(),
            chains: vec!["node".to_owned(), "group".to_owned()],
            ..Default::default()
        };
        connection
            .upload
            .store(upload, std::sync::atomic::Ordering::Relaxed);
        connection.snapshot()
    }

    #[test]
    fn connections_are_reported_once_and_then_by_their_traffic() {
        let proxies = Map::from_iter([("node".to_owned(), json!({ "type": "Socks5" }))]);
        let mut reported = Reported::new();
        let mut step =
            |active: &[ConnectionSnapshot]| connection_events(&mut reported, active, &proxies);

        let new = step(&[entry("a", 10)]);
        let connection = new[0].connection.as_ref().unwrap();
        assert_eq!((new.len(), new[0].kind), (1, proto::ConnectionEvent::NEW));
        assert_eq!((connection.uplink_total, connection.ip_version), (10, 6));
        assert_eq!(connection.outbound, "node");
        assert_eq!(connection.outbound_type, "socks");

        let moved = step(&[entry("a", 15)]);
        assert_eq!(moved[0].kind, proto::ConnectionEvent::UPDATE);
        assert_eq!(moved[0].uplink_delta, 5);
        let idle = step(&[entry("a", 15)]);
        assert_eq!((idle.len(), idle[0].uplink_delta), (1, 0));
        assert!(step(&[entry("a", 15)]).is_empty());

        let closed = step(&[]);
        assert_eq!(closed[0].kind, proto::ConnectionEvent::CLOSED);
        assert!(step(&[]).is_empty());
    }

    #[test]
    fn a_group_shows_the_delay_of_the_node_it_uses() {
        let proxies = Map::from_iter([
            (
                "node".to_owned(),
                json!({ "type": "Vless", "history": [{ "time": "2026-01-01T00:00:00Z", "delay": 42 }] }),
            ),
            (
                "auto".to_owned(),
                json!({ "type": "url_test", "now": "node" }),
            ),
            (
                "loop".to_owned(),
                json!({ "type": "selector", "now": "loop" }),
            ),
        ]);
        let item = group_item("auto", &proxies);
        assert_eq!((item.kind.as_str(), item.url_test_delay), ("urltest", 42));
        assert_eq!(item.url_test_time, 1_767_225_600);
        assert_eq!(group_item("loop", &proxies).url_test_delay, 0);
        assert_eq!(group_item("direct", &proxies).kind, "direct");
    }
}
