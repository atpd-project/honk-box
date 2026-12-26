//! Messages of sing-box's `daemon/started_service.proto` that honk answers.

/// The API revision whose messages these are.
pub(super) const API_VERSION: i32 = 7;

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Empty {}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Version {
    #[prost(string, tag = "1")]
    pub version: String,
    #[prost(int32, tag = "2")]
    pub api_version: i32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct ServiceStatus {
    #[prost(int32, tag = "1")]
    pub status: i32,
}

impl ServiceStatus {
    pub const STARTED: i32 = 2;
}

/// `SubscribeStatusRequest` and `SubscribeConnectionsRequest`.
#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Interval {
    #[prost(int64, tag = "1")]
    pub nanoseconds: i64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Log {
    #[prost(message, repeated, tag = "1")]
    pub messages: Vec<LogMessage>,
    #[prost(bool, tag = "2")]
    pub reset: bool,
    #[prost(int32, optional, tag = "3")]
    pub default_level: Option<i32>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct LogMessage {
    #[prost(int32, tag = "1")]
    pub level: i32,
    #[prost(string, tag = "2")]
    pub message: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct DefaultLogLevel {
    #[prost(int32, tag = "1")]
    pub level: i32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Status {
    #[prost(uint64, tag = "1")]
    pub memory: u64,
    #[prost(int32, tag = "2")]
    pub goroutines: i32,
    #[prost(int32, tag = "3")]
    pub connections_in: i32,
    #[prost(int32, tag = "4")]
    pub connections_out: i32,
    #[prost(bool, tag = "5")]
    pub traffic_available: bool,
    #[prost(int64, tag = "6")]
    pub uplink: i64,
    #[prost(int64, tag = "7")]
    pub downlink: i64,
    #[prost(int64, tag = "8")]
    pub uplink_total: i64,
    #[prost(int64, tag = "9")]
    pub downlink_total: i64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Groups {
    #[prost(message, repeated, tag = "1")]
    pub group: Vec<Group>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Group {
    #[prost(string, tag = "1")]
    pub tag: String,
    #[prost(string, tag = "2")]
    pub kind: String,
    #[prost(bool, tag = "3")]
    pub selectable: bool,
    #[prost(string, tag = "4")]
    pub selected: String,
    #[prost(bool, tag = "5")]
    pub is_expand: bool,
    #[prost(message, repeated, tag = "6")]
    pub items: Vec<GroupItem>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct GroupItem {
    #[prost(string, tag = "1")]
    pub tag: String,
    #[prost(string, tag = "2")]
    pub kind: String,
    #[prost(int64, tag = "3")]
    pub url_test_time: i64,
    #[prost(int32, tag = "4")]
    pub url_test_delay: i32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct OutboundList {
    #[prost(message, repeated, tag = "1")]
    pub outbounds: Vec<GroupItem>,
}

/// `URLTestRequest` and `CloseConnectionRequest`.
#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Named {
    #[prost(string, tag = "1")]
    pub name: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct SelectOutboundRequest {
    #[prost(string, tag = "1")]
    pub group_tag: String,
    #[prost(string, tag = "2")]
    pub outbound_tag: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct SetGroupExpandRequest {
    #[prost(string, tag = "1")]
    pub group_tag: String,
    #[prost(bool, tag = "2")]
    pub is_expand: bool,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct ClashMode {
    #[prost(string, tag = "3")]
    pub mode: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct ClashModeStatus {
    #[prost(string, repeated, tag = "1")]
    pub mode_list: Vec<String>,
    #[prost(string, tag = "2")]
    pub current_mode: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct ConnectionEvents {
    #[prost(message, repeated, tag = "1")]
    pub events: Vec<ConnectionEvent>,
    #[prost(bool, tag = "2")]
    pub reset: bool,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct ConnectionEvent {
    #[prost(int32, tag = "1")]
    pub kind: i32,
    #[prost(string, tag = "2")]
    pub id: String,
    #[prost(message, optional, tag = "3")]
    pub connection: Option<Connection>,
    #[prost(int64, tag = "4")]
    pub uplink_delta: i64,
    #[prost(int64, tag = "5")]
    pub downlink_delta: i64,
    #[prost(int64, tag = "6")]
    pub closed_at: i64,
}

impl ConnectionEvent {
    pub const NEW: i32 = 0;
    pub const UPDATE: i32 = 1;
    pub const CLOSED: i32 = 2;
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Connection {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(int32, tag = "4")]
    pub ip_version: i32,
    #[prost(string, tag = "5")]
    pub network: String,
    #[prost(string, tag = "6")]
    pub source: String,
    #[prost(string, tag = "7")]
    pub destination: String,
    #[prost(string, tag = "8")]
    pub domain: String,
    #[prost(int64, tag = "12")]
    pub created_at: i64,
    #[prost(int64, tag = "16")]
    pub uplink_total: i64,
    #[prost(int64, tag = "17")]
    pub downlink_total: i64,
    #[prost(string, tag = "18")]
    pub rule: String,
    #[prost(string, tag = "19")]
    pub outbound: String,
    #[prost(string, tag = "20")]
    pub outbound_type: String,
    #[prost(string, repeated, tag = "21")]
    pub chain_list: Vec<String>,
    #[prost(message, optional, tag = "22")]
    pub process_info: Option<ProcessInfo>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct ProcessInfo {
    #[prost(int32, tag = "2")]
    pub user_id: i32,
    #[prost(string, tag = "4")]
    pub process_path: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct StartedAt {
    #[prost(int64, tag = "1")]
    pub started_at: i64,
}

/// `grpc.health.v1.HealthCheckResponse`.
#[derive(Clone, PartialEq, prost::Message)]
pub(super) struct Health {
    #[prost(int32, tag = "1")]
    pub status: i32,
}

impl Health {
    pub const SERVING: i32 = 1;
}
