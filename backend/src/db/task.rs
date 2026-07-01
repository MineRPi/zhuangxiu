use rusqlite::Connection;

use crate::error::AppError;

/// Toggle the completion status of a single task for a given project.
///
/// **Upsert semantics:**
/// - If no `task_progress` row exists yet: INSERT with `is_done = 1`.
/// - If a row already exists: flip `is_done` (0 ↔ 1).
///
/// The `done_at` timestamp is set to the current time whenever `is_done` is
/// set to 1, and cleared when it is set back to 0.
///
/// Ownership of the project is verified before any mutation.
pub fn toggle(
    conn: &Connection,
    project_id: i64,
    task_id: i64,
    user_id: i64,
) -> Result<i32, AppError> {
    // Verify project ownership (404 if not found or wrong user).
    crate::db::project::get_by_id(conn, project_id, user_id)?;

    // Check for an existing progress row.
    let existing: Option<i32> = conn
        .query_row(
            "SELECT is_done FROM task_progress WHERE project_id = ?1 AND task_id = ?2",
            rusqlite::params![project_id, task_id],
            |row| row.get(0),
        )
        .ok();

    let new_is_done = match existing {
        Some(current) => {
            // Flip the bit.
            let flipped = 1 - current;
            conn.execute(
                "UPDATE task_progress
                 SET is_done = ?1,
                     done_at = CASE WHEN ?1 = 1 THEN datetime('now') ELSE NULL END
                 WHERE project_id = ?2 AND task_id = ?3",
                rusqlite::params![flipped, project_id, task_id],
            )?;
            flipped
        }
        None => {
            // First time — insert as done.
            conn.execute(
                "INSERT INTO task_progress (project_id, task_id, is_done, done_at)
                 VALUES (?1, ?2, 1, datetime('now'))",
                rusqlite::params![project_id, task_id],
            )?;
            1
        }
    };

    Ok(new_is_done)
}
