use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

// Future route submodules (to be implemented in later tasks):
// pub mod auth;
// pub mod projects;
// pub mod materials;
// pub mod progress;

/// Build the top-level API router.
///
/// Currently only exposes a health-check endpoint.  Route-group submodules
/// will be registered here as they are implemented.
pub fn router() -> Router {
    Router::new().route("/health", get(health_check))
}

/// Respond with `{"status": "ok"}` to confirm the server is running.
async fn health_check() -> Json<Value> {
    Json(json!({"status": "ok"}))
}
