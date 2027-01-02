//! sing-box's `services[type="api"]`, layered above `honk-core`.
#![cfg(feature = "sing_api")]

mod access;
mod api;
mod archive;
mod proxies;
mod score;
mod traffic;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

pub use api::component;

/// JSON error body in the clash `{"message": ...}` shape.
fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({"message": message}))).into_response()
}
