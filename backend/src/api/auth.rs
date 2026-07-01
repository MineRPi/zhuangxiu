use axum::{Extension, Json};
use serde::Deserialize;

use crate::config::Config;
use crate::db::models::LoginResponse;
use crate::db::DbPool;
use crate::error::AppError;
use crate::service;

/// Request body for `POST /api/auth/login`.
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// WeChat Mini Program login code obtained from `wx.login()`.
    pub code: String,
}

/// Authenticate a user via their WeChat Mini Program login code.
///
/// On success returns `{ "token": "<jwt>", "user": { ... } }`.
pub async fn login(
    Extension(pool): Extension<DbPool>,
    Extension(config): Extension<Config>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let resp = service::auth::login_with_wechat(&pool, &config, &body.code).await?;
    Ok(Json(resp))
}
