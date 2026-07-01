use axum::{routing::get, Extension, Json, Router};
use serde_json::{json, Value};

use crate::config::Config;
use crate::db::DbPool;

// Future route submodules (to be implemented in later tasks):
// pub mod auth;
// pub mod projects;
// pub mod materials;
// pub mod progress;

/// Build the top-level API router.
///
/// Injects shared state (`DbPool`, `Config`) via Axum `Extension` layers so
/// that handler functions across all submodules can access them without
/// parameter plumbing.
pub fn router(pool: DbPool, config: Config) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .layer(Extension(pool))
        .layer(Extension(config))
}

/// Respond with `{"status": "ok"}` to confirm the server is running.
async fn health_check() -> Json<Value> {
    Json(json!({"status": "ok"}))
}
