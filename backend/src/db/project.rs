use rusqlite::Connection;

use crate::db::models::{CreateProjectRequest, Project};
use crate::error::AppError;

/// List all projects belonging to a user, ordered by sort_order then creation
/// date (newest first).
pub fn list(conn: &Connection, user_id: i64) -> Result<Vec<Project>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, user_id, name, address, area, contract_type,
                has_supervisor, status, start_date, sort_order, remark, created_at
         FROM projects
         WHERE user_id = ?
         ORDER BY sort_order ASC, created_at DESC",
    )?;

    let projects = stmt
        .query_map(rusqlite::params![user_id], |row| {
            Ok(Project {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                address: row.get(3)?,
                area: row.get(4)?,
                contract_type: row.get(5)?,
                has_supervisor: row.get(6)?,
                status: row.get(7)?,
                start_date: row.get(8)?,
                sort_order: row.get(9)?,
                remark: row.get(10)?,
                created_at: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(projects)
}

/// Create a new project and initialise its 9 standard renovation stages.
///
/// 1. INSERT the project row.
/// 2. INSERT 9 `project_stages` rows (stage 1 through 9) each with
///    `status = 'pending'`.
/// 3. Set stage 1 to `status = 'in_progress'` with `actual_start` set to the
///    current timestamp.
/// 4. Read back and return the full `Project` row.
pub fn create(
    conn: &Connection,
    user_id: i64,
    req: CreateProjectRequest,
) -> Result<Project, AppError> {
    let has_supervisor = if req.has_supervisor.unwrap_or(false) {
        1
    } else {
        0
    };
    let remark = req.remark.unwrap_or_default();

    // 1. Insert the project row.
    conn.execute(
        "INSERT INTO projects (user_id, name, address, area, contract_type, has_supervisor, start_date, remark)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            user_id,
            req.name,
            req.address,
            req.area,
            req.contract_type,
            has_supervisor,
            req.start_date,
            remark,
        ],
    )?;

    let project_id = conn.last_insert_rowid();

    // 2. Insert 9 project_stages with status = 'pending'.
    for stage_id in 1..=9 {
        conn.execute(
            "INSERT INTO project_stages (project_id, stage_id, status)
             VALUES (?1, ?2, 'pending')",
            rusqlite::params![project_id, stage_id],
        )?;
    }

    // 3. Mark stage 1 as in_progress with an actual_start timestamp.
    conn.execute(
        "UPDATE project_stages
         SET status = 'in_progress', actual_start = datetime('now')
         WHERE project_id = ?1 AND stage_id = 1",
        rusqlite::params![project_id],
    )?;

    // 4. Read back and return the project.
    get_by_id(conn, project_id, user_id)
}

/// Get a single project by id, scoped to the given user.
///
/// Returns `AppError::NotFound` when the row does not exist or does not belong
/// to `user_id`.
pub fn get_by_id(conn: &Connection, id: i64, user_id: i64) -> Result<Project, AppError> {
    let project = conn.query_row(
        "SELECT id, user_id, name, address, area, contract_type,
                has_supervisor, status, start_date, sort_order, remark, created_at
         FROM projects
         WHERE id = ?1 AND user_id = ?2",
        rusqlite::params![id, user_id],
        |row| {
            Ok(Project {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                address: row.get(3)?,
                area: row.get(4)?,
                contract_type: row.get(5)?,
                has_supervisor: row.get(6)?,
                status: row.get(7)?,
                start_date: row.get(8)?,
                sort_order: row.get(9)?,
                remark: row.get(10)?,
                created_at: row.get(11)?,
            })
        },
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound("Project not found".to_string())
        }
        other => AppError::from(other),
    })?;

    Ok(project)
}

/// Update an existing project's mutable fields.
///
/// Verifies ownership before applying changes.  Returns the updated `Project`
/// row.
pub fn update(
    conn: &Connection,
    id: i64,
    user_id: i64,
    req: CreateProjectRequest,
) -> Result<Project, AppError> {
    // Verify ownership (returns 404 if not found).
    get_by_id(conn, id, user_id)?;

    let has_supervisor = if req.has_supervisor.unwrap_or(false) {
        1
    } else {
        0
    };
    let remark = req.remark.unwrap_or_default();

    conn.execute(
        "UPDATE projects
         SET name = ?1, address = ?2, area = ?3, contract_type = ?4,
             has_supervisor = ?5, start_date = ?6, remark = ?7
         WHERE id = ?8 AND user_id = ?9",
        rusqlite::params![
            req.name,
            req.address,
            req.area,
            req.contract_type,
            has_supervisor,
            req.start_date,
            remark,
            id,
            user_id,
        ],
    )?;

    get_by_id(conn, id, user_id)
}

/// Delete a project by id.
///
/// Verifies ownership before deleting.  The cascading foreign-key setup means
/// related `project_stages` and `task_progress` rows are removed automatically
/// by SQLite (if enabled via PRAGMA foreign_keys = ON, which it is in
/// `DbPool::new`).
pub fn delete(conn: &Connection, id: i64, user_id: i64) -> Result<(), AppError> {
    // Verify ownership (returns 404 if not found).
    get_by_id(conn, id, user_id)?;

    conn.execute(
        "DELETE FROM projects WHERE id = ?1 AND user_id = ?2",
        rusqlite::params![id, user_id],
    )?;

    Ok(())
}
