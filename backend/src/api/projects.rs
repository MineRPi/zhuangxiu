use axum::{extract::Path, Extension, Json};

use crate::db::models::{CreateProjectRequest, Project, ProjectSummary};
use crate::db::DbPool;
use crate::error::AppError;
use crate::extractors::AuthUser;

/// `GET /api/projects` — list all projects belonging to the authenticated user.
///
/// Results are ordered by `sort_order` ascending, then `created_at` descending
/// (newest first within the same sort position).  Each entry includes the
/// current in-progress stage and overall task-completion percentage.
pub async fn list(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
) -> Result<Json<Vec<ProjectSummary>>, AppError> {
    let conn = pool.conn();
    let projects = crate::db::project::list(&conn, user.user_id)?;

    let mut summaries = Vec::with_capacity(projects.len());
    for project in projects {
        let pid = project.id;
        let (current_stage, total_percent) =
            crate::db::stage::calculate_progress(&conn, pid, user.user_id)?;
        summaries.push(ProjectSummary {
            project,
            current_stage,
            total_percent,
        });
    }

    Ok(Json(summaries))
}

/// `POST /api/projects` — create a new project.
///
/// Automatically inserts 9 standard renovation stages and marks the first
/// stage as in-progress.
pub async fn create(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Json(body): Json<CreateProjectRequest>,
) -> Result<Json<Project>, AppError> {
    let conn = pool.conn();
    let project = crate::db::project::create(&conn, user.user_id, body)?;
    Ok(Json(project))
}

/// `GET /api/projects/:id` — get a single project by ID.
///
/// The project is scoped to the authenticated user (returns 404 if the project
/// does not exist or belongs to another user).  Includes the current stage and
/// task-completion percentage.
pub async fn get_one(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<ProjectSummary>, AppError> {
    let conn = pool.conn();
    let project = crate::db::project::get_by_id(&conn, id, user.user_id)?;
    let (current_stage, total_percent) =
        crate::db::stage::calculate_progress(&conn, project.id, user.user_id)?;
    Ok(Json(ProjectSummary {
        project,
        current_stage,
        total_percent,
    }))
}

/// `PUT /api/projects/:id` — update an existing project.
///
/// Only the mutable fields (name, address, area, contract_type, has_supervisor,
/// start_date, remark) can be changed.  Ownership is verified before the update.
pub async fn update(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(body): Json<CreateProjectRequest>,
) -> Result<Json<Project>, AppError> {
    let conn = pool.conn();
    let project = crate::db::project::update(&conn, id, user.user_id, body)?;
    Ok(Json(project))
}

/// `DELETE /api/projects/:id` — delete a project and its associated data.
///
/// Related `project_stages` and `task_progress` rows are removed by the
/// database's foreign-key cascade.
pub async fn delete(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let conn = pool.conn();
    crate::db::project::delete(&conn, id, user.user_id)?;
    Ok(Json(serde_json::json!({"message": "Project deleted"})))
}
