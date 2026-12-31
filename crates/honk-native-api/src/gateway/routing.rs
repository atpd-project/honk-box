//! Generation-pinned, non-publishing routing inspection.

use std::{
    net::IpAddr,
    time::{Duration, Instant, SystemTime},
};

use axum::{
    Json,
    extract::Request,
    http::{StatusCode, Uri},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use honk_core::observe::{
    rules::{RuleEvaluation, rule_evaluation, rule_id},
    timestamp,
};
use honk_router::{
    PredicateInput, Router,
    native::{self, TraceError},
};

use super::{
    ApiError, ErrorCode, NativeState, catalog::snapshot_unavailable, error, parse_query,
    security::REQUESTS_PER_MINUTE, types::RequestId,
};

/// Bounds each list, including its fallback.
pub(super) const MAX_RULES: usize = 4096;
/// Floor of the trace step limit, which grows with the loaded policy like `max_rules`.
const MIN_STEPS: usize = 4096;
const TIMEOUT: Duration = Duration::from_secs(5);

/// Never below the running policy's cost, so every accepted policy can be traced whole.
fn max_steps(router: &Router) -> usize {
    MIN_STEPS.max(router.trace_steps())
}

pub(crate) fn trace_capability(router: &Router) -> Value {
    json!({"available":true,"resolve_modes":["none"],"max_addresses":1,
        "max_rule_steps":max_steps(router),"timeout_ms":TIMEOUT.as_millis(),
        "per_principal_requests_per_minute":REQUESTS_PER_MINUTE,"global_requests_per_minute":REQUESTS_PER_MINUTE})
}

/// Never below the running dictionary, fallback included, so it is always served whole.
pub(crate) fn rules_capability(router: &Router) -> Value {
    json!({"available":true,"max_rules":MAX_RULES.max(router.route_count() + 1)})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceRequest {
    input: TraceInput,
    #[serde(default)]
    resolve: Resolve,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Resolve {
    #[default]
    None,
    Live,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Network {
    Tcp,
    Udp,
}

const MAX_PNAME_BYTES: usize = 512;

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
    dscp: Option<u8>,
    mark: Option<u32>,
}

impl TraceInput {
    fn validate(&self, id: &RequestId) -> Result<(), ApiError> {
        if self.mark.is_some() {
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorCode::UnsupportedValue,
                "Routing trace does not support matching on packet mark",
                id,
            ));
        }
        if self.dst_port == 0
            || self.src_port == Some(0)
            || self.dscp.is_some_and(|v| v > 63)
            || self
                .pname
                .as_deref()
                .is_some_and(|name| name.len() > MAX_PNAME_BYTES)
            || self
                .domain
                .as_deref()
                .is_some_and(|name| !super::dns::validate_name(name))
            || (self.domain.is_none() && self.dst_ip.is_none())
        {
            return Err(invalid(id));
        }
        Ok(())
    }

    fn predicates(&self) -> PredicateInput<'_> {
        PredicateInput {
            domain: self.domain.as_deref(),
            dst_ip: self.dst_ip,
            dst_port: Some(self.dst_port),
            src_ip: self.src_ip,
            src_port: self.src_port,
            protocol: match self.network {
                Network::Tcp => "tcp",
                Network::Udp => "udp",
            },
            process_name: self.pname.as_deref(),
            mac: None,
            dscp: self.dscp,
            clash_mode: None,
            inbound: None,
            inbound_type: None,
            auth_user: None,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RuleSource {
    file: String,
    source_id: String,
    line: usize,
    column: usize,
}

/// Split an accepted rule location into its public source and its expression.
pub(crate) fn located(
    (source_id, file, location): super::config::LocatedRule,
) -> (RuleSource, String) {
    (
        RuleSource {
            file,
            source_id,
            line: location.line,
            column: location.column,
        },
        location.expression,
    )
}

#[derive(Debug, Serialize)]
pub(crate) struct RoutingRule {
    pub(crate) rule_id: String,
    pub(crate) index: usize,
    pub(crate) expression: String,
    pub(crate) outbound: String,
    pub(crate) must: bool,
    pub(crate) source: Option<RuleSource>,
    pub(crate) kind: &'static str,
}

#[derive(Debug, Serialize)]
pub(crate) struct RuleFallback {
    pub(crate) outbound: String,
    pub(crate) source: Option<RuleSource>,
}

#[derive(Debug, Serialize)]
pub(crate) struct RuleList {
    pub(crate) generation_id: String,
    pub(crate) rules: Vec<RoutingRule>,
    pub(crate) fallback: RuleFallback,
}

#[derive(Debug, Serialize)]
pub(crate) struct RoutingEvaluation {
    pub(crate) dst_ip: Option<IpAddr>,
    pub(crate) decision: &'static str,
    pub(crate) outbound: Option<String>,
    pub(crate) missing_inputs: Vec<&'static str>,
    pub(crate) rules: Vec<RuleEvaluation>,
}

#[derive(Debug, Serialize)]
pub(crate) struct RoutingTraceResponse {
    pub(crate) mode: &'static str,
    pub(crate) instance_id: String,
    pub(crate) generation_id: String,
    pub(crate) observed_at: String,
    pub(crate) evaluations: Vec<RoutingEvaluation>,
    pub(crate) dns: Vec<Value>,
}

async fn evaluate_current(
    state: &NativeState,
    input: &TraceInput,
    deadline: Instant,
    id: &RequestId,
) -> Result<(RoutingEvaluation, u64), ApiError> {
    tokio::time::timeout_at(deadline.into(), async {
        let router = state.traffic_router.read().await;
        let config = state.config.read().await;
        let generation = state.diagnostics.read().generation;
        let mut evaluation =
            evaluate(&router, &state.instance_id, generation, input, deadline, id)?;
        let mut order: Vec<_> = config.routing.rules.iter().enumerate().collect();
        order.sort_by_key(|(_, rule)| rule.priority);
        for ((evaluated, compiled), (source_index, configured)) in evaluation
            .rules
            .iter_mut()
            .zip(router.compiled_routes())
            .zip(order)
        {
            check_deadline(deadline, id)?;
            evaluated.expression = state
                .observation
                .configuration
                .rule_source(Some(source_index))
                .and_then(|(_, _, source)| display_rule_expression(&source.expression))
                .unwrap_or_else(|| {
                    router.configured_rule_expression(&compiled.conditions, &configured.condition)
                });
            for (condition, compiled) in evaluated.conditions.iter_mut().zip(&compiled.conditions) {
                check_deadline(deadline, id)?;
                condition.expression = router.condition_display(compiled, &configured.condition);
            }
        }
        check_deadline(deadline, id)?;
        Ok((evaluation, generation))
    })
    .await
    .map_err(|_| snapshot_unavailable(id))?
}

pub(super) async fn trace(
    state: &NativeState,
    request: Request,
    id: &RequestId,
) -> Result<Response, ApiError> {
    let deadline = Instant::now() + TIMEOUT;
    parse_query(request.uri(), &[], id)?;
    super::config::json_type(&request)?;
    let bytes = super::body::buffered(request.into_body()).await;
    let request: TraceRequest = super::body::decode(&bytes, || invalid(id))?;
    request.input.validate(id)?;
    if matches!(request.resolve, Resolve::Live)
        && (request.input.domain.is_none() || request.input.dst_ip.is_some())
    {
        return Err(invalid(id));
    }
    if !matches!(request.resolve, Resolve::None) {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorCode::UnsupportedValue,
            "Live routing resolution is not supported",
            id,
        ));
    }
    state.observation.trace_rate.admit(id)?;
    let (evaluation, generation) = evaluate_current(state, &request.input, deadline, id).await?;
    let response = RoutingTraceResponse {
        mode: "simulation",
        instance_id: state.instance_id.clone(),
        generation_id: format!("{}:{generation}", state.instance_id),
        observed_at: timestamp(SystemTime::now()),
        evaluations: vec![evaluation],
        dns: Vec::new(),
    };
    Ok(Json(super::config::administrative_projection(
        state,
        json!(response),
    )?)
    .into_response())
}

/// The rule sets the running configuration declares, in the shape the userspace server uses.
pub(super) async fn rule_sets(
    state: &NativeState,
    uri: &Uri,
    id: &RequestId,
) -> Result<Response, ApiError> {
    parse_query(uri, &[], id)?;
    let config = state.config.read().await;
    let rule_sets: Vec<Value> = config
        .routing
        .rule_set
        .iter()
        .map(|rule_set| {
            json!({
                "tag": rule_set.tag,
                "type": rule_set.kind,
                "format": rule_set.format,
                "rule_count": rule_set.rules.len(),
                "url": rule_set.url,
                "path": rule_set.path,
                "update_interval": rule_set.update_interval,
            })
        })
        .collect();
    let mut value = json!({"rule_sets": rule_sets});
    honk_adapter::redact_mcp_result(&mut value);
    Ok(Json(super::config::administrative_projection(state, value)?).into_response())
}

pub(super) async fn rules(
    state: &NativeState,
    uri: &Uri,
    id: &RequestId,
) -> Result<Response, ApiError> {
    parse_query(uri, &[], id)?;
    let deadline = Instant::now() + TIMEOUT;
    let result = tokio::time::timeout_at(deadline.into(), async {
        let router = state.traffic_router.read().await;
        let config = state.config.read().await;
        let generation = state.diagnostics.read().generation;
        let mut result = dictionary(&router, &state.instance_id, generation, deadline, id)?;
        let source = |index| {
            state
                .observation
                .configuration
                .rule_source(index)
                .map(located)
        };
        let mut order: Vec<_> = config.routing.rules.iter().enumerate().collect();
        order.sort_by_key(|(_, rule)| rule.priority);
        for (rule, (source_index, configured)) in result
            .rules
            .iter_mut()
            .filter(|rule| rule.kind == "rule")
            .zip(order)
        {
            if let Some(compiled) = router.compiled_routes().get(rule.index) {
                rule.expression =
                    router.configured_rule_expression(&compiled.conditions, &configured.condition);
            }
            if let Some((source, expression)) = source(Some(source_index)) {
                rule.source = Some(source);
                if let Some(formatted) = display_rule_expression(&expression) {
                    rule.expression = formatted;
                }
            }
        }
        if let (Some(fallback), Some((source, expression))) =
            (result.rules.last_mut(), source(None))
        {
            fallback.source = Some(source);
            if !expression.is_empty() {
                fallback.expression = expression;
            }
        }
        result.fallback.source = result.rules.last().and_then(|rule| rule.source.clone());
        Ok::<_, ApiError>(result)
    })
    .await
    .map_err(|_| snapshot_unavailable(id))??;
    Ok(Json(super::config::administrative_projection(
        state,
        json!(result),
    )?)
    .into_response())
}

fn dictionary(
    router: &Router,
    instance: &str,
    generation: u64,
    deadline: Instant,
    id: &RequestId,
) -> Result<RuleList, ApiError> {
    let mut rules = Vec::with_capacity(router.route_count() + 1);
    for (index, rule) in router.compiled_routes().iter().enumerate() {
        check_deadline(deadline, id)?;
        rules.push(RoutingRule {
            rule_id: rule_id(instance, generation, Some(rule.id)),
            index,
            expression: rule.expression.clone(),
            outbound: rule.action.outbound.clone(),
            must: rule.action.must,
            source: None,
            kind: "rule",
        });
    }
    rules.push(RoutingRule {
        rule_id: rule_id(instance, generation, None),
        index: rules.len(),
        expression: honk_core::observe::rules::fallback_expression(router),
        outbound: router.fallback().outbound.clone(),
        must: router.fallback().must,
        source: None,
        kind: "fallback",
    });
    check_deadline(deadline, id)?;
    Ok(RuleList {
        generation_id: format!("{instance}:{generation}"),
        rules,
        fallback: RuleFallback {
            outbound: router.fallback().outbound.clone(),
            source: None,
        },
    })
}

fn evaluate(
    router: &Router,
    instance: &str,
    generation: u64,
    input: &TraceInput,
    deadline: Instant,
    id: &RequestId,
) -> Result<RoutingEvaluation, ApiError> {
    let evaluation = router
        .simulate(input.predicates(), max_steps(router), deadline)
        .map_err(|e| match e {
            TraceError::Steps => too_large(id),
            TraceError::Deadline => unavailable(id),
        })?;
    let mut missing_inputs = Vec::new();
    let mut rules = Vec::with_capacity(evaluation.rules.len());
    for (index, evaluated) in evaluation.rules.iter().enumerate() {
        check_deadline(deadline, id)?;
        let rule = rule_evaluation(instance, generation, router, index, evaluated);
        for name in &rule.missing_inputs {
            if !missing_inputs.contains(name) {
                missing_inputs.push(*name);
            }
        }
        rules.push(rule);
    }
    check_deadline(deadline, id)?;
    Ok(RoutingEvaluation {
        dst_ip: input.dst_ip,
        decision: if evaluation.outbound.is_some() {
            "determinate"
        } else {
            "indeterminate"
        },
        outbound: evaluation.outbound.map(str::to_owned),
        missing_inputs,
        rules,
    })
}

fn check_deadline(deadline: Instant, id: &RequestId) -> Result<(), ApiError> {
    native::check_deadline(deadline).map_err(|_| unavailable(id))
}
fn invalid(id: &RequestId) -> ApiError {
    error(
        StatusCode::BAD_REQUEST,
        ErrorCode::InvalidRequest,
        "Invalid routing trace input",
        id,
    )
}
fn too_large(id: &RequestId) -> ApiError {
    error(
        StatusCode::PAYLOAD_TOO_LARGE,
        ErrorCode::RequestTooLarge,
        "Routing trace exceeds its step limit",
        id,
    )
}
fn unavailable(id: &RequestId) -> ApiError {
    error(
        StatusCode::SERVICE_UNAVAILABLE,
        ErrorCode::TemporarilyUnavailable,
        "Routing inspection timed out",
        id,
    )
    .with_retry_after(1)
}

#[cfg(all(unix, feature = "ebpf", test))]
mod tests;

/// Format a stored rule source expression for `/api/v1/rules` and `/api/v1/routing/trace`.
///
/// JSON route rule objects (indexed by `honk_config::json_edit`) are rendered in
/// `sing-box` `DefaultRule.String()` / `LogicalRule.String()` style (`key=val`,
/// `key=[v1 v2]`, `&&`/`||`, `!(...)`), omitting action/outbound fields that are
/// already carried in dedicated response fields. Non-JSON expressions pass through.
fn display_rule_expression(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{')
        && let Ok(value) = serde_json::from_str::<Value>(trimmed)
    {
        return format_json_rule_expression(&value, false);
    }
    Some(trimmed.to_owned())
}

fn format_json_rule_expression(value: &Value, nested: bool) -> Option<String> {
    let obj = value.as_object()?;
    let invert = obj.get("invert").and_then(Value::as_bool).unwrap_or(false);
    let is_logical = obj
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t.eq_ignore_ascii_case("logical"));
    let body = if is_logical {
        let op = match obj.get("mode").and_then(Value::as_str) {
            Some(mode) if mode.eq_ignore_ascii_case("or") => " || ",
            _ => " && ",
        };
        let raw_rules = obj.get("rules").and_then(Value::as_array)?;
        let mut sub_rules = Vec::with_capacity(raw_rules.len());
        for sub in raw_rules {
            // Do not silently drop a sub-rule we cannot format; fall back to the
            // compiled router expression instead.
            sub_rules.push(format_json_rule_expression(sub, true)?);
        }
        if sub_rules.is_empty() {
            return None;
        }
        let joined = sub_rules.join(op);
        if nested && !invert && sub_rules.len() > 1 {
            format!("({joined})")
        } else {
            joined
        }
    } else {
        let mut items = Vec::new();
        for (key, val) in obj {
            if is_rule_action_or_meta_key(key) {
                continue;
            }
            if key == "not" {
                let not_obj = val.as_object()?;
                for (nk, nv) in not_obj {
                    if is_rule_action_or_meta_key(nk) {
                        continue;
                    }
                    if let Some(formatted) = format_rule_item(nk, nv) {
                        items.push(format!("!({formatted})"));
                    }
                }
                continue;
            }
            if let Some(formatted) = format_rule_item(key, val) {
                items.push(formatted);
            }
        }
        if items.is_empty() {
            return None;
        }
        items.join(" ")
    };
    if invert {
        Some(format!("!({body})"))
    } else {
        Some(body)
    }
}

fn is_rule_action_or_meta_key(key: &str) -> bool {
    key.starts_with('_')
        || matches!(
            key,
            "outbound"
                | "action"
                | "must"
                | "priority"
                | "name"
                | "mark"
                | "invert"
                | "type"
                | "mode"
                | "rules"
                | "override_address"
                | "override_port"
                | "timeout"
                | "sniffer"
                | "strategy"
                | "disable_cache"
                | "rewrite_ttl"
                | "client_subnet"
                | "method"
                | "no_drop"
        )
}

fn format_rule_item(key: &str, value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Bool(true) => Some(format!("{key}=true")),
        Value::Bool(false) => None,
        Value::Number(n) => Some(format!("{key}={n}")),
        Value::String(s) if !s.is_empty() => Some(format!("{key}={s}")),
        Value::String(_) => None,
        Value::Array(arr) => {
            let parts: Vec<String> = arr.iter().filter_map(format_scalar_item).collect();
            match parts.as_slice() {
                [] => None,
                [single] => Some(format!("{key}={single}")),
                many => Some(format!("{key}=[{}]", many.join(" "))),
            }
        }
        Value::Object(_) => Some(format!("{key}={value}")),
    }
}

fn format_scalar_item(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod display_tests {
    use super::display_rule_expression;

    #[test]
    fn formats_default_json_rules_in_sing_box_style() {
        assert_eq!(
            display_rule_expression(
                r#"{"ip_cidr":["100.64.0.0/10","fd7a:115c:a1e0::/48"],"outbound":"Tailscale"}"#
            )
            .as_deref(),
            Some("ip_cidr=[100.64.0.0/10 fd7a:115c:a1e0::/48]")
        );
        assert_eq!(
            display_rule_expression(r#"{"network":"udp","outbound":"block","port":443}"#)
                .as_deref(),
            Some("network=udp port=443")
        );
        assert_eq!(
            display_rule_expression(r#"{"rule_set":["geosite/google"],"outbound":"Google"}"#)
                .as_deref(),
            Some("rule_set=geosite/google")
        );
    }

    #[test]
    fn formats_logical_and_inverted_json_rules() {
        assert_eq!(
            display_rule_expression(
                r#"{"mode":"and","outbound":"direct","rules":[{"ip_cidr":["127.0.0.0/8","10.0.0.0/8"]},{"invert":true,"port":53}],"type":"logical"}"#
            )
            .as_deref(),
            Some("ip_cidr=[127.0.0.0/8 10.0.0.0/8] && !(port=53)")
        );
        assert_eq!(
            display_rule_expression(
                r#"{"invert":true,"mode":"or","outbound":"Proxy","rules":[{"domain":["a.com"]},{"rule_set":["s1","s2"]}],"type":"logical"}"#
            )
            .as_deref(),
            Some("!(domain=a.com || rule_set=[s1 s2])")
        );
        assert_eq!(
            display_rule_expression(
                r#"{"mode":"and","outbound":"Proxy","rules":[{"mode":"or","rules":[{"port":1},{"port":2}],"type":"logical"},{"network":"udp"}],"type":"logical"}"#
            )
            .as_deref(),
            Some("(port=1 || port=2) && network=udp")
        );
        assert_eq!(
            display_rule_expression(
                r#"{"mode":"and","outbound":"Proxy","rules":[{"port":53},{"_comment":"empty"}],"type":"logical"}"#
            ),
            None
        );
    }

    #[test]
    fn skips_metadata_and_formats_honk_not_blocks() {
        assert_eq!(
            display_rule_expression(
                r#"{"name":"lan","mark":5,"_comment":"why","port":53,"outbound":"direct"}"#
            )
            .as_deref(),
            Some("port=53")
        );
        assert_eq!(
            display_rule_expression(r#"{"_comment":"catch-all","outbound":"block"}"#),
            None
        );
        assert_eq!(
            display_rule_expression(
                r#"{"domain_regex":["a->b#c"],"not":{"port":["53"],"network":"udp"},"outbound":"direct"}"#
            )
            .as_deref(),
            Some("domain_regex=a->b#c !(network=udp) !(port=53)")
        );
    }

    #[test]
    fn passes_through_plain_expressions_and_falls_back_on_empty_json() {
        assert_eq!(
            display_rule_expression("dip(10.0.0.0/8)").as_deref(),
            Some("dip(10.0.0.0/8)")
        );
        assert_eq!(display_rule_expression(r#"{"outbound":"direct"}"#), None);
        assert_eq!(display_rule_expression("   "), None);
    }
}
