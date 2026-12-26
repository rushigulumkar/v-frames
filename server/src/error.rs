use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    /// A short word the web app can act on.
    pub code: &'static str,
    pub message: String,
    /// The version the project has after a refused edit was taken back. Nothing else changed it.
    pub now: Option<String>,
}

pub type Result<T> = std::result::Result<T, AppError>;

impl AppError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into(), now: None }
    }
    pub fn bad(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", message)
    }
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }
    pub fn busy(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, "busy", message)
    }
    pub fn stale(now: &str) -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "stale",
            format!("The project changed since you last read it, so nothing was edited. Read the timeline again; its version is now {now}."),
        )
    }
    /// The person pressed Stop.
    pub fn stopped() -> Self {
        Self::new(StatusCode::BAD_REQUEST, "stopped", "Stopped. Nothing was changed.")
    }
    /// There is no room on the disk.
    pub fn full(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INSUFFICIENT_STORAGE, "full", message)
    }
    pub fn internal(message: impl std::fmt::Display) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", message.to_string())
    }
}

impl From<filmcraft_engine::EngineError> for AppError {
    fn from(e: filmcraft_engine::EngineError) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, "refused", e.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::StorageFull {
            return Self::full("The disk is full, so this was not saved. Make some room, then try again.");
        }
        Self::internal(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({"error": self.message, "code": self.code}))).into_response()
    }
}
