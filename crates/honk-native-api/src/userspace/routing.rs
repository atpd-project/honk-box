//! Traffic rules and dry runs of them.

use std::net::IpAddr;

use super::*;
use axum::body::Bytes;
use honk_dns::observe::rules::{RuleEvaluation, fallback_expression, rule_evaluation, rule_id};
use honk_router::{PredicateInput, RouteAction};
use serde::Deserialize;

const TRACE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_NAME_BYTES: usize = 512;

pub(super) async fn rules(State(engine): State<Arc<Engine>>) -> Json<Value> {
    let generation = engine.userspace.generation();
    let (_, router) = engine.userspace.routing_view();
    let instance = engine.instance.to_string();
    let row = |id: Option<u32>, index: usize, expression: String, action: &RouteAction| {
        json!({
            "rule_id": rule_id(&instance, generation, id),
            "index": index,
            "expression": expression,
            "outbound": action.outbound,
            "must": action.must,
            "kind": if id.is_some() { "rule" } else { "fallback" },
        })
    };
    let routes = router.compiled_routes();
    let mut rules: Vec<Value> = routes
        .iter()
        .enumerate()
        .map(|(index, rule)| row(Some(rule.id), index, rule.expression.clone(), &rule.action))
        .collect();
    rules.push(row(
        None,
        routes.len(),
        fallback_expression(&router),
        router.fallback(),
    ));
    Json(json!({
        "generation_id": engine.generation_id(),
        "rules": rules,
        "fallback": { "outbound": router.fallback().outbound },
    }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceRequest {
    input: TraceInput,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Network {
    Tcp,
    Udp,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceInput {
    network: Network,
    domain: Option<String>,
    dst_ip: Option<IpAddr>,
    dst_port: u16,
    src_ip: Option<IpAddr>,
    src_port: Option<u16>,
    pname: Option<String>,
}

pub(super) async fn trace(State(engine): State<Arc<Engine>>, raw: Bytes) -> Reply {
    let TraceRequest { input } = body(&raw)?;
    let too_long = |name: &Option<String>| {
        name.as_ref()
            .is_some_and(|name| name.is_empty() || name.len() > MAX_NAME_BYTES)
    };
    if input.dst_port == 0
        || (input.domain.is_none() && input.dst_ip.is_none())
        || too_long(&input.domain)
        || too_long(&input.pname)
    {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "a trace needs dst_port and a domain or dst_ip",
        ));
    }
    tokio::task::spawn_blocking(move || evaluate(&engine, &input))
        .await
        .unwrap_or_else(|_| {
            Err(refuse(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the trace stopped",
            ))
        })
}

fn evaluate(engine: &Engine, input: &TraceInput) -> Reply {
    let userspace = &engine.userspace;
    let (mode, mode_id) = {
        let mode = userspace.mode_state().read();
        (mode.mode.clone(), mode.mode_id)
    };
    let generation = userspace.generation();
    let (_, router) = userspace.routing_view();
    let predicates = PredicateInput {
        domain: input.domain.as_deref(),
        dst_ip: input.dst_ip,
        dst_port: Some(input.dst_port),
        src_ip: input.src_ip,
        src_port: input.src_port,
        protocol: match input.network {
            Network::Tcp => "tcp",
            Network::Udp => "udp",
        },
        process_name: input.pname.as_deref(),
        clash_mode: Some(mode_id),
        ..Default::default()
    };
    let evaluation = router
        .simulate(
            predicates,
            router.trace_steps(),
            Instant::now() + TRACE_TIMEOUT,
        )
        .map_err(|_| {
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "the trace took too long; try again",
            )
        })?;
    let instance = engine.instance.to_string();
    let rules: Vec<RuleEvaluation> = evaluation
        .rules
        .iter()
        .enumerate()
        .map(|(index, evaluated)| rule_evaluation(&instance, generation, &router, index, evaluated))
        .collect();
    let mut missing: Vec<&str> = Vec::new();
    // Every rule that may decide this flow, and where it sends it: as written, and in this mode.
    let mut outcomes: Vec<(&str, String)> = Vec::new();
    for (index, rule) in rules.iter().enumerate() {
        for name in &rule.missing_inputs {
            if !missing.contains(name) {
                missing.push(name);
            }
        }
        if matches!(rule.result, "matched" | "indeterminate") {
            let compiled = router.compiled_routes().get(index);
            let action = compiled.map_or(router.fallback(), |route| &route.action);
            outcomes.push((
                &action.outbound,
                userspace.effective_outbound(action, compiled.is_some()),
            ));
        }
    }
    let agreed = |pick: fn(&(&str, String)) -> String| {
        let mut names = outcomes.iter().map(pick);
        let first = names.next()?;
        names.all(|name| name == first).then_some(first)
    };
    let outbound = agreed(|(_, effective)| effective.clone());
    let rule_outbound = agreed(|(written, _)| (*written).to_owned());
    Ok(Json(json!({
        "mode": "simulation",
        "clash_mode": mode,
        "instance_id": instance,
        "generation_id": engine.generation_id(),
        "observed_at": timestamp(SystemTime::now()),
        "evaluations": [{
            "dst_ip": input.dst_ip,
            "decision": if outbound.is_some() { "determinate" } else { "indeterminate" },
            "outbound": outbound,
            "rule_outbound": rule_outbound,
            "missing_inputs": missing,
            "rules": rules,
        }],
        "dns": [],
    })))
}
