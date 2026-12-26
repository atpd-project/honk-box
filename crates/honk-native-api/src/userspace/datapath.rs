//! Which inbounds this engine should serve, and whether it does.

use std::collections::HashMap;

use super::*;
use axum::extract::Query;
use honk_adapter::InboundStatus;
use honk_config::inbound::InboundType;

/// An inbound of the running configuration, or one that `--tun` added.
struct Row {
    kind: &'static str,
    tag: String,
    listen: Option<SocketAddr>,
    status: Option<Arc<InboundStatus>>,
}

impl Row {
    fn is_up(&self) -> bool {
        self.state() == "listening"
    }

    fn state(&self) -> &'static str {
        match &self.status {
            Some(status) if (status.running)() => "listening",
            Some(_) => "stopped",
            None => "not_started",
        }
    }

    fn name(&self) -> &str {
        if self.tag.is_empty() {
            self.kind
        } else {
            &self.tag
        }
    }
}

fn rows(userspace: &UserspaceRouter) -> Vec<Row> {
    let mut started = userspace.inbounds();
    let mut rows: Vec<Row> = userspace
        .started_config()
        .inbounds
        .iter()
        .filter(|inbound| inbound.kind() != InboundType::Ebpf)
        .map(|inbound| {
            let kind = inbound.kind();
            let listen = (kind != InboundType::Tun)
                .then(|| inbound.listen_addr().ok())
                .flatten();
            let status = started
                .iter()
                .position(|status| {
                    status.kind == kind.as_str()
                        && status.tag == inbound.tag()
                        && status.listen == listen
                })
                .map(|index| started.remove(index));
            Row {
                kind: kind.as_str(),
                tag: inbound.tag().to_owned(),
                listen,
                status,
            }
        })
        .collect();
    rows.extend(started.into_iter().map(|status| Row {
        kind: status.kind,
        tag: status.tag.clone(),
        listen: status.listen,
        status: Some(status),
    }));
    rows
}

/// The inbounds that should serve traffic and do not.
pub(super) fn down(userspace: &UserspaceRouter) -> Vec<String> {
    rows(userspace)
        .iter()
        .filter(|row| !row.is_up())
        .map(|row| row.name().to_owned())
        .collect()
}

pub(super) async fn diagnostics(
    State(engine): State<Arc<Engine>>,
    Query(query): Query<HashMap<String, String>>,
) -> Reply {
    let detail = query.get("detail").map_or("summary", String::as_str);
    if !matches!(detail, "summary" | "deep") {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "detail must be summary or deep",
        ));
    }
    let userspace = &engine.userspace;
    let rows = rows(userspace);
    let (tuns, listeners): (Vec<_>, Vec<_>) = rows
        .iter()
        .partition(|row| row.kind == InboundType::Tun.as_str());
    let served_without_inbound =
        !userspace.endpoints().is_empty() || userspace.started_config().has_tailscales();
    let state = if rows.is_empty() {
        if served_without_inbound {
            "active"
        } else {
            "disabled"
        }
    } else if rows.iter().all(Row::is_up) {
        "active"
    } else if tuns.iter().all(|tun| tun.is_up())
        && (!tuns.is_empty() || listeners.iter().any(|listener| listener.is_up()))
    {
        "degraded"
    } else {
        // Without its TUN the device sends nothing through this engine.
        "failed"
    };
    let tun = tuns
        .iter()
        .find(|row| row.is_up())
        .or_else(|| tuns.first())
        .map(|row| {
            let mut tun = row
                .status
                .as_ref()
                .and_then(|status| status.tun.as_ref())
                .map_or_else(|| json!({ "adapter_name": null }), |settings| settings());
            tun["state"] = json!(row.state());
            tun
        });

    let tracker = userspace.connection_tracker();
    let (mut upload, mut download) = tracker.closed_totals();
    let (mut tcp, mut udp) = (0usize, 0usize);
    for connection in tracker.snapshot() {
        upload = upload.saturating_add(connection.upload);
        download = download.saturating_add(connection.download);
        if connection.network == "udp" {
            udp += 1;
        } else {
            tcp += 1;
        }
    }
    Ok(Json(json!({
        "schema_version": 1,
        "observed_at": timestamp(SystemTime::now()),
        "detail": detail,
        "backend": if tuns.is_empty() { "userspace_proxy" } else { "tun" },
        "kind": "userspace",
        "state": state,
        "inbounds": rows
            .iter()
            .map(|row| json!({
                "type": row.kind,
                "tag": row.tag,
                "listen": row.listen,
                "state": row.state(),
            }))
            .collect::<Vec<_>>(),
        "active_tcp": tcp,
        "active_udp": udp,
        "upload_bytes": upload.to_string(),
        "download_bytes": download.to_string(),
        "rss_bytes": read::rss(),
        "ebpf": null,
        "tun": tun,
    })))
}
