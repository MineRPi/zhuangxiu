use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Unified application error type.
///
/// Every variant carries a human-readable message.  The `IntoResponse` impl
/// serialises it as `{"error": "<message>"}` with the appropriate HTTP status
/// code, fulfilling the "all API responses are JSON" constraint.
#[derive(Debug)]
pub enum AppError {
    /// 401 — invalid or expired credentials
    Unauthorized(String),
    /// 404 — resource not found
    NotFound(String),
    /// 400 — bad request / validation failure
    BadRequest(String),
    /// 502 — WeChat API error (bad gateway)
    WechatApi(String),
    /// 502 — LLM API error (bad gateway)
    LlmApi(String),
    /// 500 — internal server error
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m),
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::WechatApi(m) => (StatusCode::BAD_GATEWAY, m),
            AppError::LlmApi(m) => (StatusCode::BAD_GATEWAY, m),
            AppError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };

        (status, Json(json!({"error": message}))).into_response()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Internal(format!("Database error: {}", e))
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(e: jsonwebtoken::errors::Error) -> Self {
        AppError::Unauthorized(format!("Token error: {}", e))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Internal(format!("Serialization error: {}", e))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::WechatApi(format!("WeChat request failed: {}", e))
    }
}
