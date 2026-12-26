//! DNS rules, live queries and the cache.

use std::collections::HashMap;

use super::*;
use axum::body::Bytes;
use axum::extract::Query;
use honk_dns::cache::{CacheInvalidation, CacheKey, ExactCacheEntry};
use honk_dns::forwarder::{CacheAccess, ResolveOptions};
use honk_dns::planner::UpstreamTag;
use honk_dns::query::IngressProfile;
use honk_dns::response::presentation;
use honk_dns::{DiagnosticError, DiagnosticFailure};
use serde::Deserialize;

use crate::dns_rule_text::{Action, display, request_action, response_action};

const TYPES: &[u16] = &[1, 2, 5, 6, 12, 15, 16, 28, 33, 64, 65, 257];
const MAX_QUERY_TYPES: usize = 8;
const QUERY_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_ANSWER_BYTES: usize = 256 * 1024;
const MAX_LISTED_BYTES: usize = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 1000;

pub(super) async fn rules(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let generation = engine.generation_id();
    let config = engine.userspace.config();
    let request = config.dns.routing.effective_request();
    let response = &config.dns.routing.response;
    let list = |name: &str, rules: Vec<(String, Action)>, fallback: Action| -> Vec<Value> {
        let count = rules.len();
        let row = |kind: &str, index: usize, conditions: Option<String>, action: Action| {
            let (action, upstream) = action;
            let target = upstream.as_deref().unwrap_or(action);
            json!({
                "rule_id": match kind {
                    "rule" => format!("{generation}:{name}:rule:{index}"),
                    _ => format!("{generation}:{name}:fallback"),
                },
                "index": index,
                "expression": match conditions {
                    Some(conditions) => format!("{conditions} -> {target}"),
                    None => format!("fallback: {target}"),
                },
                "action": action,
                "upstream": upstream,
                "kind": kind,
            })
        };
        rules
            .into_iter()
            .enumerate()
            .map(|(index, (conditions, action))| row("rule", index, Some(conditions), action))
            .chain([row("fallback", count, None, fallback)])
            .collect()
    };
    let request_rules = request
        .rules
        .iter()
        .map(|rule| (display(&rule.conditions), request_action(&rule.action)))
        .collect();
    let response_rules = response
        .rules
        .iter()
        .map(|rule| (display(&rule.conditions), response_action(&rule.action)))
        .collect();
    Json(json!({
        "generation_id": generation,
        "request": list("dns_request", request_rules, request_action(&request.fallback)),
        "response": list("dns_response", response_rules, response_action(&response.fallback)),
    }))
}

fn full_detail(query: &HashMap<String, String>) -> Result<bool, Refusal> {
    match query.get("detail").map_or("summary", String::as_str) {
        "summary" => Ok(false),
        "full" => Ok(true),
        _ => Err(refuse(
            StatusCode::BAD_REQUEST,
            "detail must be summary or full",
        )),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QueryBody {
    domain: String,
    #[serde(rename = "type")]
    types: Option<Vec<String>>,
    upstream: Option<String>,
    cache_mode: Option<String>,
}

fn is_name(name: &str) -> bool {
    let labels = name.strip_suffix('.').unwrap_or(name);
    name == "."
        || labels.len() <= 253
            && labels.split('.').all(|label| {
                (1..=63).contains(&label.len())
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            })
}

pub(super) async fn query(
    State(engine): State<Arc<Engine>>,
    Query(params): Query<HashMap<String, String>>,
    raw: Bytes,
) -> Reply {
    let full = full_detail(&params)?;
    let request: QueryBody = body(&raw)?;
    let invalid = |message: &str| refuse(StatusCode::BAD_REQUEST, message);
    if !is_name(&request.domain) {
        return Err(invalid("domain is not a DNS name"));
    }
    let names = request.types.unwrap_or_else(|| vec!["A".to_owned()]);
    let mut types: Vec<u16> = Vec::with_capacity(names.len().min(MAX_QUERY_TYPES));
    for name in &names {
        let kind = presentation::parse_type(&name.to_ascii_uppercase())
            .filter(|kind| TYPES.contains(kind))
            .ok_or_else(|| invalid(&format!("record type '{name}' is not supported")))?;
        if !types.contains(&kind) {
            types.push(kind);
        }
    }
    if types.is_empty() || types.len() > MAX_QUERY_TYPES {
        return Err(invalid("a query takes one to eight record types"));
    }
    let options = ResolveOptions {
        cache: match request.cache_mode.as_deref().unwrap_or("normal") {
            "normal" => CacheAccess::Normal,
            "bypass" => CacheAccess::Bypass,
            _ => return Err(invalid("cache_mode must be normal or bypass")),
        },
        forced_upstream: request
            .upstream
            .as_deref()
            .map(UpstreamTag::new)
            .transpose()
            .map_err(|_| invalid("upstream is not a DNS server tag"))?,
        ..Default::default()
    };
    let started = timestamp(SystemTime::now());
    let answers = engine
        .userspace
        .dns_resolver()
        .service()
        .diagnostic(
            &request.domain.to_ascii_lowercase(),
            &types,
            &options,
            tokio::time::Instant::now() + QUERY_TIMEOUT,
        )
        .await
        .map_err(|error| match error {
            DiagnosticError::UnknownUpstream => refuse(
                StatusCode::UNPROCESSABLE_ENTITY,
                "no DNS server has this tag",
            ),
            DiagnosticError::Unavailable => {
                refuse(StatusCode::SERVICE_UNAVAILABLE, "DNS is not available now")
            }
        })?;
    let mut budget = MAX_ANSWER_BYTES;
    let mut rows = Vec::with_capacity(answers.len());
    for answer in answers {
        let unreadable = |_| {
            refuse(
                StatusCode::BAD_GATEWAY,
                "the DNS answer is malformed or too large",
            )
        };
        let question =
            presentation::question(&answer.query, IngressProfile::Api).map_err(unreadable)?;
        let elapsed = u64::try_from(answer.elapsed.as_millis()).unwrap_or(u64::MAX);
        let mut row = json!({
            "type": question.rtype,
            "question": question,
            "elapsed_ms": elapsed,
            "route": { "source": answer.route },
        });
        let mut records = Vec::new();
        match &answer.outcome {
            Ok(outcome) => {
                let cached = outcome.is_cached();
                row["cached"] = json!(cached);
                row["upstream"] = json!(outcome.final_upstream().filter(|_| !cached));
                row["status"] = json!(presentation::status(outcome.rendered()));
                if full {
                    records = presentation::project(
                        &answer.query,
                        outcome.rendered(),
                        IngressProfile::Api,
                        &mut budget,
                    )
                    .map_err(unreadable)?;
                }
            }
            Err(failure) => {
                row["cached"] = json!(false);
                row["upstream"] = Value::Null;
                row["status"] = json!(match failure {
                    DiagnosticFailure::Timeout => "TIMEOUT",
                    DiagnosticFailure::Refused => "REFUSED",
                    DiagnosticFailure::Error => "ERROR",
                });
            }
        }
        if full {
            row["answers"] = json!(records);
        }
        rows.push(row);
    }
    Ok(Json(json!({
        "domain": request.domain,
        "cache_mode": request.cache_mode.as_deref().unwrap_or("normal"),
        "query_time": started,
        "results": rows,
    })))
}

pub(super) async fn cache(
    State(engine): State<Arc<Engine>>,
    Query(params): Query<HashMap<String, String>>,
) -> Reply {
    let full = full_detail(&params)?;
    let limit = read::limit(&params, MAX_ENTRIES)?.unwrap_or(200);
    let now = Instant::now();
    let wall = SystemTime::now();
    let mut total = 0;
    let select = |_: &CacheKey, expires_at: Instant| {
        let fresh = expires_at > now;
        total += usize::from(fresh);
        fresh && total <= limit
    };
    let mut inspection = engine
        .userspace
        .dns_resolver()
        .service()
        .inspect_cache(MAX_LISTED_BYTES, now, select)
        .await
        .map_err(|_| {
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "the DNS cache entries are too large to list; ask for fewer",
            )
        })?;
    inspection
        .entries
        .sort_unstable_by(|left, right| left.id.cmp(&right.id));
    let mut budget = MAX_LISTED_BYTES;
    let rows: Vec<Value> = inspection
        .entries
        .iter()
        .filter_map(|entry| cache_row(entry, now, wall, full.then_some(&mut budget)))
        .collect();
    Ok(Json(json!({
        "observed_at": timestamp(wall),
        "entries": rows,
        "total": total,
        "truncated": total > limit,
        "usage": {
            "entries": inspection.usage.entries.to_string(),
            "entry_capacity": inspection.usage.entry_capacity.to_string(),
        },
    })))
}

fn cache_row(
    entry: &ExactCacheEntry,
    now: Instant,
    wall: SystemTime,
    answers: Option<&mut usize>,
) -> Option<Value> {
    let (query, ingress) = (entry.key.wire_identity(), entry.key.ingress());
    let question = presentation::question(query, ingress).ok()?;
    let status = match (entry.negative, &entry.response) {
        (Some(0), _) => "NODATA".to_owned(),
        (Some(2), _) => "SERVFAIL".to_owned(),
        (Some(3), _) => "NXDOMAIN".to_owned(),
        (Some(5), _) => "REFUSED".to_owned(),
        (Some(other), _) => format!("RCODE{other}"),
        (None, Some(response)) => presentation::status(response),
        (None, None) => return None,
    };
    let at = |instant: Instant| timestamp(wall + instant.saturating_duration_since(now));
    let mut row = json!({
        "entry_id": entry.id,
        "domain": question.name,
        "type": question.rtype,
        "status": status,
        "expires_at": at(entry.expires_at),
        "stale_until": entry.stale_until.map(at),
    });
    if let Some(budget) = answers {
        // Null when the answer no longer fits into the reply.
        row["answers"] = match (entry.negative, &entry.response) {
            (None, Some(response)) => {
                json!(presentation::project(query, response, ingress, budget).ok())
            }
            _ => json!([]),
        };
    }
    Some(row)
}

pub(super) async fn flush(State(engine): State<Arc<Engine>>) -> Reply {
    engine.userspace.clear_dns_names();
    let flushed = engine
        .userspace
        .dns_resolver()
        .service()
        .invalidate_cache(CacheInvalidation::All)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "DNS cache flush failed");
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "the DNS cache could not be flushed",
            )
        })?;
    Ok(Json(json!({ "deleted": flushed.deleted })))
}
