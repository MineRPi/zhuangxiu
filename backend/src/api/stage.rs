use axum::{extract::Path, Extension, Json};

use crate::db::models::{StageDetail, StageWithProgress};
use crate::db::DbPool;
use crate::error::AppError;
use crate::extractors::AuthUser;

/// `GET /api/projects/:pid/stages` — stage timeline.
///
/// Returns every renovation stage for the project, decorated with its current
/// progress status and completed / total task counts.
pub async fn list(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path(pid): Path<i64>,
) -> Result<Json<Vec<StageWithProgress>>, AppError> {
    let conn = pool.conn();
    let stages = crate::db::stage::list_with_progress(&conn, pid, user.user_id)?;
    Ok(Json(stages))
}

/// `GET /api/projects/:pid/stages/:sid` — stage detail (checklist).
///
/// Returns a single stage with all of its tasks grouped by role
/// (owner / company / supervisor) and the per-task completion status for the
/// current project.  Tasks are filtered by the project's `contract_type`.
pub async fn detail(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path((pid, sid)): Path<(i64, i64)>,
) -> Result<Json<StageDetail>, AppError> {
    let conn = pool.conn();
    let detail = crate::db::stage::detail(&conn, pid, sid, user.user_id)?;
    Ok(Json(detail))
}

/// `PUT /api/projects/:pid/stages/:sid` — update stage status.
///
/// Request body: `{"status": "in_progress"}` (or `"completed"`, `"skipped"`).
///
/// Validates the transition rules before applying.  Returns the new status on
/// success.
pub async fn update_status(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path((pid, sid)): Path<(i64, i64)>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let new_status = body
        .get("status")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("Missing 'status' field".to_string()))?;

    let conn = pool.conn();
    let status =
        crate::db::stage::update_status(&conn, pid, sid, user.user_id, new_status)?;

    Ok(Json(serde_json::json!({"status": status})))
}

/// `PUT /api/projects/:pid/tasks/:tid` — toggle a task's completion.
///
/// Uses an upsert pattern: creates a `task_progress` row with `is_done = 1`
/// if one does not yet exist, otherwise flips the bit.
pub async fn toggle_task(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path((pid, tid)): Path<(i64, i64)>,
) -> Result<Json<serde_json::Value>, AppError> {
    let conn = pool.conn();
    let is_done = crate::db::task::toggle(&conn, pid, tid, user.user_id)?;
    Ok(Json(serde_json::json!({"is_done": is_done})))
}
