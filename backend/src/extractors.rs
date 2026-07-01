use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::Config;
use crate::error::AppError;

// ---------------------------------------------------------------------------
// JWT claims
// ---------------------------------------------------------------------------

/// Claims embedded in every application JWT.
///
/// Conforms to the standard JWT fields while carrying the user ID in `sub`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Subject — the user's database ID as a decimal string.
    pub sub: String,
    /// Issued-at timestamp (epoch seconds).
    pub iat: i64,
    /// Expiration timestamp (epoch seconds, always 30 days from `iat`).
    pub exp: i64,
}

// ---------------------------------------------------------------------------
// AuthUser extractor
// ---------------------------------------------------------------------------

/// Authenticated user identity extracted from the `Authorization` header.
///
/// The header must use the `Bearer <token>` scheme.  The token is decoded and
/// validated using HS256 with the application's `jwt_secret`.
///
/// # Errors
///
/// Returns `401 Unauthorized` if the header is missing, malformed, or the
/// token is invalid / expired.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // 1. Extract the "Authorization" header value.
        let auth_value = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "Missing Authorization header"})),
                )
                    .into_response()
            })?;

        // 2. Strip the "Bearer " prefix.
        let token = auth_value.strip_prefix("Bearer ").ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Authorization header must use Bearer scheme"})),
            )
                .into_response()
        })?;

        // 3. Retrieve the application config from request extensions.
        let config = parts.extensions.get::<Config>().ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Server configuration not available"})),
            )
                .into_response()
        })?;

        // 4. Decode and validate the JWT.
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            &Validation::new(jsonwebtoken::Algorithm::HS256),
        )
        .map_err(|e| {
            let err: AppError = e.into();
            err.into_response()
        })?;

        // 5. Parse the user ID from the subject claim.
        let user_id: i64 = token_data
            .claims
            .sub
            .parse()
            .map_err(|_| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "Invalid token: malformed subject"})),
                )
                    .into_response()
            })?;

        Ok(AuthUser { user_id })
    }
}
