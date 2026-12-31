//! sing-box's `services[type="api"]`, layered above `honk-core`.
//!
//! The service needs the `v2ray_api` feature. The helpers beside it answer the
//! same questions for `honk-clash-api`, which depends on this crate.

pub mod access;
#[cfg(feature = "v2ray_api")]
mod api;
pub mod archive;
pub mod proxies;
pub mod score;
pub mod traffic;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

#[cfg(feature = "v2ray_api")]
pub use api::{BoundListener, Engine, Listeners, component};

/// JSON error body in the clash `{"message": ...}` shape.
pub fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({"message": message}))).into_response()
}
