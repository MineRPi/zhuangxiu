use axum::{routing::{get, post, put}, Extension, Json, Router};
use serde_json::{json, Value};

use crate::config::Config;
use crate::db::DbPool;

pub mod auth;
pub mod projects;
pub mod stage;
pub mod ai;
pub mod notification;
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
        .route("/api/auth/login", post(auth::login))
        .route(
            "/api/projects",
            get(projects::list).post(projects::create),
        )
        .route(
            "/api/projects/:id",
            get(projects::get_one)
                .put(projects::update)
                .delete(projects::delete),
        )
        .route(
            "/api/projects/:pid/stages",
            get(stage::list),
        )
        .route(
            "/api/projects/:pid/stages/:sid",
            get(stage::detail).put(stage::update_status),
        )
        .route(
            "/api/projects/:pid/tasks/:tid",
            put(stage::toggle_task),
        )
        // ---- AI config & chat ----
        .route(
            "/api/ai/config",
            get(ai::get_config).put(ai::upsert_config),
        )
        .route("/api/ai/config/test", post(ai::test_config))
        .route("/api/projects/:pid/ai/chat", post(ai::chat))
        // ---- Notification ----
        .route("/api/subscribe", post(notification::subscribe))
        .route("/api/notifications", get(notification::list))
        .layer(Extension(pool))
        .layer(Extension(config))
}

/// Respond with `{"status": "ok"}` to confirm the server is running.
async fn health_check() -> Json<Value> {
    Json(json!({"status": "ok"}))
}
