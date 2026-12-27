//! What the engine is, has and does now.

use std::collections::HashMap;

use super::*;
use axum::extract::{Path, Query};
use honk_adapter::redact::redact_url;
use honk_config::node::Node;
use honk_group::alive::{AliveDialerSet, IpVersion};
use honk_group::group::{GroupManager, SelectionNetwork};

const MAX_ROWS: usize = 1000;

type Params = Query<HashMap<String, String>>;

/// The `limit` parameter, at most `max`.
pub(super) fn limit(
    params: &HashMap<String, String>,
    max: usize,
) -> Result<Option<usize>, Refusal> {
    params
        .get("limit")
        .map(|limit| {
            limit
                .parse::<usize>()
                .ok()
                .filter(|limit| *limit > 0)
                .map(|limit| limit.min(max))
                .ok_or_else(|| refuse(StatusCode::BAD_REQUEST, "limit must be a positive number"))
        })
        .transpose()
}

fn now() -> String {
    timestamp(SystemTime::now())
}

pub(super) async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": honk_core::VERSION,
        "platform": std::env::consts::OS,
    }))
}

pub(super) async fn version() -> Json<Value> {
    Json(crate::version())
}

pub(super) async fn capabilities(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let mut resources: serde_json::Map<String, Value> = [
        "runtime",
        "runtime_memory",
        "runtime_outbounds",
        "nodes",
        "providers",
        "groups",
        "probes",
        "connections",
        "rules",
        "routing_trace",
        "dns_rules",
        "dns_query",
        "dns_cache",
        "config_validate",
        "reload",
    ]
    .into_iter()
    .map(|name| (name.to_owned(), json!({ "available": true })))
    .chain(
        [
            "traffic_history",
            "memory_history",
            "datapath",
            "flows",
            "events",
            "logs",
            "dns_log",
            "runtime_settings",
            "operations",
            "suspend",
            "resume",
        ]
        .into_iter()
        .map(|name| (name.to_owned(), json!({ "available": false }))),
    )
    .collect();
    resources.insert(
        "geodata".to_owned(),
        json!({"available": true, "can_update": true, "assets": [], "checksum": null, "activation": "next_reload"}),
    );
    resources.insert(
        "config".to_owned(),
        json!({
            "available": true,
            "writable": engine.config_writable,
            "create": false,
            "max_bytes": config::MAX_CONTENT_BYTES,
            "max_sources": 1,
        }),
    );
    resources.insert(
        "x-honk".to_owned(),
        json!({
            "datapath_diagnostics": { "available": true, "details": ["summary", "deep"] },
            "runtime_mode": { "available": true },
        }),
    );
    Json(json!({
        "observed_at": now(),
        "engine": "userspace",
        "resources": resources,
    }))
}

pub(super) async fn runtime(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let userspace = &engine.userspace;
    let mode = userspace.mode_state().read().mode.clone();
    let degradations: Vec<Value> = datapath::down(userspace)
        .into_iter()
        .map(|inbound| json!({ "component": format!("inbound:{inbound}") }))
        .collect();
    let uptime = u64::try_from(engine.started.elapsed().as_millis()).unwrap_or(u64::MAX);
    Json(json!({
        "observed_at": now(),
        "engine": "userspace",
        "version": honk_core::VERSION,
        "platform": std::env::consts::OS,
        "lifecycle": { "state": "running", "uptime_ms": uptime },
        "generation_id": engine.generation_id(),
        "mode": mode,
        "dns_enabled": userspace.config().dns.has_upstreams(),
        "groups": userspace.group_names().len(),
        "nodes": userspace.nodes().len(),
        "active_connections": userspace.connection_tracker().snapshot().len(),
        "degradations": degradations,
    }))
}

/// Resident memory as decimal text, like every byte count of this API.
pub(super) fn rss() -> Option<String> {
    honk_platform::process_rss_bytes().map(|bytes| bytes.to_string())
}

pub(super) async fn memory() -> Json<Value> {
    Json(json!({
        "observed_at": now(),
        "process": { "rss_bytes": rss() },
        "cgroup": null,
        "kernel": null,
    }))
}

/// Traffic of the connections that are open now, by outbound.
pub(super) async fn outbounds(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let mut outbounds: std::collections::BTreeMap<String, (usize, u64, u64)> = Default::default();
    for connection in engine.userspace.connection_tracker().snapshot() {
        let (count, upload, download) = outbounds.entry(connection.proxy).or_default();
        *count += 1;
        *upload = upload.saturating_add(connection.upload);
        *download = download.saturating_add(connection.download);
    }
    let outbounds: Vec<Value> = outbounds
        .into_iter()
        .map(|(name, (active, upload, download))| {
            json!({
                "name": name,
                "active_connections": active,
                "active_upload_bytes": upload.to_string(),
                "active_download_bytes": download.to_string(),
            })
        })
        .collect();
    Json(json!({ "observed_at": now(), "outbounds": outbounds }))
}

fn node_json(
    node: &Node,
    alive: &AliveDialerSet,
    groups: &HashMap<String, Vec<String>>,
    origins: &HashMap<String, String>,
) -> Value {
    let millis = |latency: Option<Duration>| latency.map(|latency| latency.as_secs_f64() * 1000.0);
    let health: Vec<Value> = alive
        .health_samples(node.id)
        .into_iter()
        .map(|(sample, averages)| {
            json!({
                "transport": sample.transport,
                "purpose": sample.purpose,
                "ip_version": match sample.ip_version {
                    IpVersion::V4 => "ipv4",
                    IpVersion::V6 => "ipv6",
                },
                "warmth": sample.warmth,
                "measurement": sample.measurement,
                "state": sample.state,
                "latency_ms": millis(sample.latency),
                "moving_avg_ms": millis(averages.moving),
                "avg10_ms": millis(averages.avg10),
                "observed_at": timestamp(sample.observed_at),
                "error": sample.error,
            })
        })
        .collect();
    let origin = origins.get(&node.name);
    json!({
        "id": node.id,
        "name": node.name,
        "protocol": node.protocol().as_str(),
        "provider_id": origin,
        "subscription_tag": origin,
        "group_ids": groups.get(&node.name).cloned().unwrap_or_default(),
        "health": health,
    })
}

/// The groups that list each node, by node name.
fn memberships(userspace: &UserspaceRouter) -> HashMap<String, Vec<String>> {
    let manager = userspace.groups();
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for group in userspace.group_names() {
        for member in manager.node_names_in_group(&group) {
            groups.entry(member).or_default().push(group.clone());
        }
    }
    groups
}

pub(super) async fn nodes(State(engine): State<Arc<Engine>>, Query(params): Params) -> Reply {
    let limit = limit(&params, MAX_ROWS)?.unwrap_or(200);
    let offset = params
        .get("cursor")
        .map_or(Ok(0), |cursor| cursor.parse::<usize>())
        .map_err(|_| refuse(StatusCode::BAD_REQUEST, "invalid cursor"))?;
    let userspace = &engine.userspace;
    let groups = memberships(userspace);
    let origins = userspace.node_subscriptions();
    let config = userspace.config();
    let wanted = params.get("group_id");
    if let Some(group) = wanted
        && !userspace.group_names().contains(group)
    {
        return Err(refuse(StatusCode::NOT_FOUND, "group not found"));
    }
    let selected: Vec<&Node> = config
        .nodes()
        .filter(|node| {
            wanted.is_none_or(|group| {
                groups
                    .get(&node.name)
                    .is_some_and(|groups| groups.contains(group))
            })
        })
        .collect();
    let rows: Vec<Value> = selected
        .iter()
        .skip(offset)
        .take(limit)
        .map(|node| node_json(node, userspace.alive_set(), &groups, &origins))
        .collect();
    let end = offset.saturating_add(rows.len());
    Ok(Json(json!({
        "observed_at": now(),
        "nodes": rows,
        "total": selected.len(),
        "next_cursor": (end < selected.len()).then(|| end.to_string()),
    })))
}

pub(super) async fn node(State(engine): State<Arc<Engine>>, Path(id): Path<String>) -> Reply {
    let userspace = &engine.userspace;
    let config = userspace.config();
    let node = control::find_node(&config, &id)
        .ok_or_else(|| refuse(StatusCode::NOT_FOUND, "node not found"))?;
    let groups = memberships(userspace);
    let origins = userspace.node_subscriptions();
    Ok(Json(node_json(
        node,
        userspace.alive_set(),
        &groups,
        &origins,
    )))
}

fn group_json(manager: &GroupManager, name: &str) -> Value {
    let members = manager.node_names_in_group(name);
    // `[group, member, ..]`: just the group while its policy has not chosen yet.
    let selected = |network| {
        manager
            .selection_chain_for_network(name, network)
            .into_iter()
            .nth(1)
    };
    let tcp = selected(SelectionNetwork::Tcp);
    json!({
        "id": name,
        "name": name,
        "policy": manager
            .get_group_policy(name)
            .map(|policy| format!("{policy:?}"))
            .unwrap_or_default(),
        "current": tcp.as_ref().or(members.first()).cloned().unwrap_or_default(),
        "selection": { "tcp": tcp, "udp": selected(SelectionNetwork::Udp) },
        "members": members,
    })
}

pub(super) async fn groups(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let manager = engine.userspace.groups();
    let groups: Vec<Value> = engine
        .userspace
        .group_names()
        .iter()
        .map(|name| group_json(&manager, name))
        .collect();
    Json(json!({ "groups": groups }))
}

pub(super) async fn group(State(engine): State<Arc<Engine>>, Path(name): Path<String>) -> Reply {
    let userspace = &engine.userspace;
    let (_, manager, runtimes) = userspace.outbound_view();
    if manager.get_group_policy(&name).is_none() {
        return Err(refuse(StatusCode::NOT_FOUND, "group not found"));
    }
    let members: Vec<Value> = manager
        .node_names_in_group(&name)
        .into_iter()
        .map(|member| {
            let is_group = manager.get_group_policy(&member).is_some();
            let node = manager.node_by_name(&member).filter(|_| !is_group);
            let sample =
                node.and_then(|node| userspace.alive_set().clash_node_latency(node.id, &runtimes));
            json!({
                "id": member,
                "name": member,
                "kind": if is_group { "group" } else { "node" },
                "node_id": node.map(|node| node.id),
                "latency_ms": sample.map(|(latency, _)| latency.as_secs_f64() * 1000.0),
                "observed_at": sample.map(|(_, at)| timestamp(at)),
            })
        })
        .collect();
    let mut group = group_json(&manager, &name);
    group["member_details"] = json!(members);
    Ok(Json(group))
}

pub(super) async fn connections(State(engine): State<Arc<Engine>>, Query(params): Params) -> Reply {
    let limit = limit(&params, usize::MAX)?;
    let mut connections = engine.userspace.connection_tracker().snapshot();
    let total = connections.len();
    connections.sort_unstable_by_key(|connection| std::cmp::Reverse(connection.start_time));
    connections.truncate(limit.unwrap_or(total));
    let connections: Vec<Value> = connections
        .into_iter()
        .map(|connection| {
            json!({
                "id": connection.id,
                "network": connection.network,
                "src": connection.source,
                "dst": connection.destination,
                "domain": connection.domain,
                "process": connection.process,
                "proxy": connection.proxy,
                "rule": connection.rule,
                "upload": connection.upload,
                "download": connection.download,
            })
        })
        .collect();
    Ok(Json(json!({ "connections": connections, "total": total })))
}

pub(super) async fn providers(State(engine): State<Arc<Engine>>, Query(params): Params) -> Reply {
    let limit = limit(&params, MAX_ROWS)?.unwrap_or(200);
    let config = engine.userspace.config();
    let providers: Vec<Value> = config
        .subscriptions
        .iter()
        .take(limit)
        .map(|subscription| {
            let fetched = engine.userspace.subscription_node_count(&subscription.name);
            json!({
                "id": subscription.name,
                "name": subscription.name,
                "kind": subscription.kind,
                "url_redacted": redact_url(&subscription.url),
                "enabled": subscription.enabled,
                "update_interval": subscription.update_interval,
                "node_count": fetched,
                "status": match fetched {
                    _ if !subscription.enabled => "disabled",
                    Some(_) => "ready",
                    None => "pending",
                },
            })
        })
        .collect();
    Ok(Json(json!({
        "observed_at": now(),
        "providers": providers,
        "total": config.subscriptions.len(),
    })))
}

pub(super) async fn rule_sets(
    State(engine): State<Arc<Engine>>,
    anonymous: Option<Extension<AnonymousCaller>>,
) -> Json<Value> {
    // A subscription URL carries its token, and a path names local files.
    let anonymous = anonymous.is_some();
    let config = engine.userspace.config();
    let rule_sets: Vec<Value> = config
        .routing
        .rule_set
        .iter()
        .map(|rs| {
            json!({
                "tag": rs.tag,
                "type": rs.kind,
                "format": rs.format,
                "rule_count": rs.rules.len(),
                "url": if anonymous { redact_url(&rs.url) } else { Some(rs.url.clone()) },
                "path": (!anonymous).then_some(&rs.path),
                "update_interval": rs.update_interval,
            })
        })
        .collect();
    Json(json!({ "rule_sets": rule_sets }))
}

#[cfg(not(feature = "tailscale"))]
pub(super) async fn tailscale() -> Json<Value> {
    Json(json!({ "instances": [] }))
}

#[cfg(feature = "tailscale")]
pub(super) async fn tailscale(
    State(engine): State<Arc<Engine>>,
    anonymous: Option<Extension<AnonymousCaller>>,
) -> Json<Value> {
    let mut instances = json!(engine.userspace.tailscale_status());
    if anonymous.is_some() {
        for instance in instances.as_array_mut().into_iter().flatten() {
            crate::withhold_tailnet(instance);
        }
    }
    Json(json!({ "instances": instances }))
}
