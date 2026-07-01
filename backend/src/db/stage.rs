use rusqlite::Connection;

use crate::db::models::{
    Stage, StageDetail, StageTask, StageWithProgress, TaskWithProgress,
};
use crate::error::AppError;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Look up the project's `contract_type` and `has_supervisor` while verifying
/// that the project belongs to the authenticated user.
///
/// Returns `AppError::NotFound` when the project does not exist or belongs to
/// another user.
fn get_project_info(
    conn: &Connection,
    project_id: i64,
    user_id: i64,
) -> Result<(String, i32), AppError> {
    let (contract_type, has_supervisor) = conn
        .query_row(
            "SELECT contract_type, has_supervisor
             FROM projects
             WHERE id = ?1 AND user_id = ?2",
            rusqlite::params![project_id, user_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound("Project not found".to_string())
            }
            other => AppError::from(other),
        })?;

    Ok((contract_type, has_supervisor))
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Return the full stage timeline for a project.
///
/// Every stage row is decorated with its `progress` status (from
/// `project_stages`) and the number of completed / total tasks, filtered by
/// the project's `contract_type`.
pub fn list_with_progress(
    conn: &Connection,
    project_id: i64,
    user_id: i64,
) -> Result<Vec<StageWithProgress>, AppError> {
    let (contract_type, _) = get_project_info(conn, project_id, user_id)?;

    let mut stmt = conn.prepare(
        "SELECT s.id, s.sort_order, s.name, s.duration_min, s.duration_max,
                s.description,
                ps.status,
                (
                    SELECT COUNT(*)
                    FROM task_progress tp
                    JOIN stage_tasks st ON tp.task_id = st.id
                    WHERE st.stage_id = s.id
                      AND tp.project_id = ?1
                      AND tp.is_done = 1
                      AND (?2 = 'all' OR st.contract_type = 'all' OR st.contract_type = ?2)
                ) AS completed_count,
                (
                    SELECT COUNT(*)
                    FROM stage_tasks st2
                    WHERE st2.stage_id = s.id
                      AND (?2 = 'all' OR st2.contract_type = 'all' OR st2.contract_type = ?2)
                ) AS total_count
         FROM stages s
         JOIN project_stages ps ON ps.stage_id = s.id AND ps.project_id = ?1
         ORDER BY s.sort_order",
    )?;

    let stages = stmt
        .query_map(rusqlite::params![project_id, contract_type], |row| {
            Ok(StageWithProgress {
                stage: Stage {
                    id: row.get(0)?,
                    sort_order: row.get(1)?,
                    name: row.get(2)?,
                    duration_min: row.get(3)?,
                    duration_max: row.get(4)?,
                    description: row.get(5)?,
                },
                progress: row.get(6)?,
                completed_count: row.get(7)?,
                total_count: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(stages)
}

/// Return a detailed view of a single stage, with all tasks grouped by role
/// (owner / company / supervisor) and their per-project completion status.
///
/// If the project has no supervisor (`has_supervisor = 0`) the `supervisor`
/// task list is set to an empty `Vec`.
pub fn detail(
    conn: &Connection,
    project_id: i64,
    stage_id: i64,
    user_id: i64,
) -> Result<StageDetail, AppError> {
    let (contract_type, has_supervisor) = get_project_info(conn, project_id, user_id)?;

    // --- Look up the stage definition ---
    let stage = conn
        .query_row(
            "SELECT id, sort_order, name, duration_min, duration_max, description
             FROM stages
             WHERE id = ?1",
            rusqlite::params![stage_id],
            |row| {
                Ok(Stage {
                    id: row.get(0)?,
                    sort_order: row.get(1)?,
                    name: row.get(2)?,
                    duration_min: row.get(3)?,
                    duration_max: row.get(4)?,
                    description: row.get(5)?,
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound("Stage not found".to_string())
            }
            other => AppError::from(other),
        })?;

    // --- Look up the project-stage status ---
    let progress: String = conn
        .query_row(
            "SELECT status
             FROM project_stages
             WHERE project_id = ?1 AND stage_id = ?2",
            rusqlite::params![project_id, stage_id],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound("Project stage not found".to_string())
            }
            other => AppError::from(other),
        })?;

    // --- Fetch all tasks for this stage, filtered by contract_type ---
    let mut stmt = conn.prepare(
        "SELECT st.id, st.stage_id, st.role, st.content, st.contract_type,
                st.sort_order,
                COALESCE(tp.is_done, 0) AS is_done,
                tp.done_at
         FROM stage_tasks st
         LEFT JOIN task_progress tp ON tp.task_id = st.id AND tp.project_id = ?1
         WHERE st.stage_id = ?2
           AND (?3 = 'all' OR st.contract_type = 'all' OR st.contract_type = ?3)
         ORDER BY st.sort_order",
    )?;

    let all_tasks: Vec<TaskWithProgress> = stmt
        .query_map(
            rusqlite::params![project_id, stage_id, contract_type],
            |row| {
                Ok(TaskWithProgress {
                    task: StageTask {
                        id: row.get(0)?,
                        stage_id: row.get(1)?,
                        role: row.get(2)?,
                        content: row.get(3)?,
                        contract_type: row.get(4)?,
                        sort_order: row.get(5)?,
                    },
                    is_done: row.get(6)?,
                    done_at: row.get(7)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;

    // --- Group tasks by role and compute counts ---
    let mut owner_tasks = Vec::new();
    let mut company_tasks = Vec::new();
    let mut supervisor_tasks = Vec::new();
    let mut completed_count = 0i32;

    for t in all_tasks {
        if t.is_done == 1 {
            completed_count += 1;
        }
        match t.task.role.as_str() {
            "owner" => owner_tasks.push(t),
            "company" => company_tasks.push(t),
            "supervisor" => supervisor_tasks.push(t),
            _ => {}
        }
    }

    let total_count = (owner_tasks.len() + company_tasks.len() + supervisor_tasks.len()) as i32;

    // When the project has no supervisor, discard their task list
    if has_supervisor == 0 {
        supervisor_tasks = Vec::new();
    }

    Ok(StageDetail {
        stage,
        progress,
        owner_tasks,
        company_tasks,
        supervisor_tasks,
        completed_count,
        total_count,
    })
}

/// Calculate overall project progress percentage and the current (in-progress)
/// stage's sort order.
///
/// - `total_percent`: sum of completed tasks across all stages divided by sum
///   of all tasks filtered by contract type, multiplied by 100.  Returns 0.0
///   when there are no tasks (division-by-zero guard).
/// - `current_stage`: the `sort_order` of the stage whose `project_stages`
///   status is `'in_progress'`, or 0 if none is in progress.
pub fn calculate_progress(
    conn: &Connection,
    project_id: i64,
    user_id: i64,
) -> Result<(i32, f64), AppError> {
    let (contract_type, _) = get_project_info(conn, project_id, user_id)?;

    // Aggregate counts across all stages
    let (total_completed, total_all): (i64, i64) = conn
        .query_row(
            "SELECT
                COALESCE((
                    SELECT COUNT(*)
                    FROM task_progress tp
                    JOIN stage_tasks st ON tp.task_id = st.id
                    JOIN project_stages ps ON ps.stage_id = st.stage_id
                        AND ps.project_id = ?1
                    WHERE tp.project_id = ?1
                      AND tp.is_done = 1
                      AND (?2 = 'all' OR st.contract_type = 'all' OR st.contract_type = ?2)
                ), 0),
                COALESCE((
                    SELECT COUNT(*)
                    FROM stage_tasks st
                    JOIN project_stages ps ON ps.stage_id = st.stage_id
                        AND ps.project_id = ?1
                    WHERE ?2 = 'all' OR st.contract_type = 'all' OR st.contract_type = ?2
                ), 0)",
            rusqlite::params![project_id, contract_type],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

    let total_percent = if total_all > 0 {
        (total_completed as f64 / total_all as f64) * 100.0
    } else {
        0.0
    };

    // Find the first stage with status = 'in_progress'
    let current_stage: i32 = conn
        .query_row(
            "SELECT COALESCE(s.sort_order, 0)
             FROM project_stages ps
             JOIN stages s ON s.id = ps.stage_id
             WHERE ps.project_id = ?1 AND ps.status = 'in_progress'
             LIMIT 1",
            rusqlite::params![project_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    Ok((current_stage, total_percent))
}

/// Update the status of a project stage with transition-rule validation.
///
/// Allowed transitions:
/// - `pending`    → `in_progress` | `skipped`
/// - `in_progress` → `completed`  | `skipped`
/// - `completed`  → terminal (no transitions allowed)
///
/// Timestamps are set automatically:
/// - `in_progress` sets `actual_start`
/// - `completed` / `skipped` sets `actual_end`
pub fn update_status(
    conn: &Connection,
    project_id: i64,
    stage_id: i64,
    user_id: i64,
    new_status: &str,
) -> Result<String, AppError> {
    // Verify project ownership
    crate::db::project::get_by_id(conn, project_id, user_id)?;

    // Read the current status
    let current_status: String = conn
        .query_row(
            "SELECT status FROM project_stages WHERE project_id = ?1 AND stage_id = ?2",
            rusqlite::params![project_id, stage_id],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound("Project stage not found".to_string())
            }
            other => AppError::from(other),
        })?;

    // Validate the transition
    let allowed = match (current_status.as_str(), new_status) {
        ("pending", "in_progress") => true,
        ("pending", "skipped") => true,
        ("in_progress", "completed") => true,
        ("in_progress", "skipped") => true,
        _ => false,
    };

    if !allowed {
        return Err(AppError::BadRequest(format!(
            "Cannot transition from '{}' to '{}'",
            current_status, new_status
        )));
    }

    // Apply the update with the appropriate timestamp column
    match new_status {
        "in_progress" => {
            conn.execute(
                "UPDATE project_stages
                 SET status = ?1, actual_start = datetime('now')
                 WHERE project_id = ?2 AND stage_id = ?3",
                rusqlite::params![new_status, project_id, stage_id],
            )?;
        }
        "completed" | "skipped" => {
            conn.execute(
                "UPDATE project_stages
                 SET status = ?1, actual_end = datetime('now')
                 WHERE project_id = ?2 AND stage_id = ?3",
                rusqlite::params![new_status, project_id, stage_id],
            )?;
        }
        _ => {
            conn.execute(
                "UPDATE project_stages
                 SET status = ?1
                 WHERE project_id = ?2 AND stage_id = ?3",
                rusqlite::params![new_status, project_id, stage_id],
            )?;
        }
    }

    Ok(new_status.to_string())
}
