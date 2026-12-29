use super::{ClashState, error_response};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use bytes::Bytes;
use honk_core::configuration::ActivationFailure;
use std::sync::Arc;

/// GET / — health check; redirects browsers to the UI when one is hosted.
pub(super) async fn hello(State(s): State<Arc<ClashState>>, headers: HeaderMap) -> Response {
    crate::hello(!s.external_ui.is_empty(), &headers)
}

/// GET /version — version info enabling premium/meta features in dashboards.
pub(super) async fn version() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "version": format!("honk {}", honk_core::VERSION),
        "premium": true,
        "meta": true,
    }))
}

/// GET /configs — current configuration snapshot in Clash-compatible format.
pub(super) async fn get_configs(State(s): State<Arc<ClashState>>) -> Json<serde_json::Value> {
    // Reload publishes settings and diagnostic provenance under this lock.
    let config = s.config.read().await;
    let (mode, modes) = {
        let state = s.mode_state.read();
        (state.mode.clone(), state.modes().to_vec())
    };
    let diagnostics = s.diagnostics.read().snapshot(&config.subscriptions);
    Json(serde_json::json!({
        "mode": mode,
        "mode-list": modes,
        "modes": modes,
        "port": 0,
        "socks-port": 0,
        "mixed-port": 0,
        "redir-port": 0,
        "tproxy-port": 0,
        "allow-lan": false,
        "ipv6": false,
        "bind-address": "*",
        "log-level": config.log.effective_level(),
        "tun": {"enable": false},
        "honk-diagnostics": diagnostics,
    }))
}

#[derive(Default, serde::Deserialize)]
struct PutConfigBody {
    #[serde(default)]
    path: String,
    #[serde(default)]
    payload: String,
}

/// PUT /configs — reload the running configuration file, as SIGHUP does. Every later
/// reload reads that file again, so another path or an inline payload is refused.
pub(super) async fn put_configs(State(s): State<Arc<ClashState>>, body: Bytes) -> Response {
    let body = if body.is_empty() {
        PutConfigBody::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(body) => body,
            Err(e) => {
                return error_response(StatusCode::BAD_REQUEST, &format!("invalid body: {e}"));
            }
        }
    };
    if !body.payload.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "'payload' is not supported");
    }
    let Some(running) = s.reload.config() else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "honk runs from merged configuration sources; restart it to read them again",
        );
    };
    if !body.path.trim().is_empty() {
        let requested = tokio::fs::canonicalize(&body.path).await;
        let running = tokio::fs::canonicalize(running).await;
        if !matches!((requested, running), (Ok(requested), Ok(running)) if requested == running) {
            return error_response(
                StatusCode::BAD_REQUEST,
                "'path' is not the running configuration file; restart honk to use another file",
            );
        }
    }
    match s.reload.reload().await {
        // A degraded reload is active too; the log names what is degraded.
        Ok(_) | Err(ActivationFailure::Degraded(_)) => StatusCode::NO_CONTENT.into_response(),
        Err(ActivationFailure::Rejected) => error_response(
            StatusCode::BAD_REQUEST,
            "config reload rejected; the log has the reason",
        ),
        Err(_) => error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "config reload could not be completed",
        ),
    }
}

/// PATCH /configs — update specific fields; `{mode}` switches the clash
/// mode (any `mode-list` entry, ASCII case-insensitive) and persists it to
/// the state db.
/// The body is parsed regardless of Content-Type (dashboard parity).
pub(super) async fn patch_configs(State(s): State<Arc<ClashState>>, body: Bytes) -> Response {
    let body: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => return error_response(StatusCode::BAD_REQUEST, &format!("invalid body: {e}")),
    };
    if let Some(mode_value) = body.get("mode") {
        let Some(mode_str) = mode_value.as_str() else {
            return error_response(StatusCode::BAD_REQUEST, "mode must be a string");
        };
        let Some((mode, _)) = s.mode_state.read().resolve(mode_str) else {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid mode (expected a mode-list entry)",
            );
        };
        if let Some(engine) = &s.engine {
            return match engine.set_clash_mode(mode).await {
                Ok(_) => {
                    tracing::info!(message = "clash mode updated");
                    StatusCode::NO_CONTENT.into_response()
                }
                Err(honk_core::mode::ModeMutationError::Unsupported(msg)) => {
                    error_response(StatusCode::BAD_REQUEST, &msg)
                }
                Err(_) => error_response(StatusCode::SERVICE_UNAVAILABLE, "mode transition failed"),
            };
        }
        #[cfg(all(unix, feature = "ebpf"))]
        {
            if let Some(control) = &s.control {
                return match control
                    .mode(honk_core::engine::ModeRequest::ClashMode(mode))
                    .await
                {
                    Ok(_) => {
                        tracing::info!(message = "clash mode updated");
                        StatusCode::NO_CONTENT.into_response()
                    }
                    Err(_) => {
                        error_response(StatusCode::SERVICE_UNAVAILABLE, "mode transition failed")
                    }
                };
            }
            if let Some(datapath_flags) = &s.datapath_flags {
                if datapath_flags.snapshot().is_native() {
                    return error_response(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "control owner is unavailable",
                    );
                }
                if let Err(error) = datapath_flags.set_mode(&mode).await {
                    tracing::error!(%error, mode = %mode, "failed to update clash mode");
                    return error_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "failed to update clash mode",
                    );
                }
                tracing::info!(mode = mode.as_str(), message = "clash mode updated");
                return StatusCode::NO_CONTENT.into_response();
            }
        }
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "control owner is unavailable",
        );
    }
    StatusCode::NO_CONTENT.into_response()
}
