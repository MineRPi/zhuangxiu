use chrono::NaiveDate;
use rusqlite::params;
use tokio_cron_scheduler::{Job, JobScheduler};

use crate::config::Config;
use crate::db::DbPool;

/// Start the background notification scheduler.
///
/// The scheduler runs a check every day at 09:00.  It scans active projects,
/// evaluates each in-progress stage against its recommended duration, and
/// inserts `notification_logs` when a trigger condition is met (stage start,
/// stage halfway, or stage overdue).  Deduplication prevents the same
/// notification from being inserted multiple times on the same calendar date.
pub async fn start(pool: DbPool, config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let sched = JobScheduler::new().await?;

    let pool_clone = pool.clone();
    let config_clone = config.clone();

    // "0 9 * * * *" = second 0, minute 0, hour 9, every day (cron: sec min hour day month dow)
    let job = Job::new_async("0 9 * * * *", move |_uuid, _lock| {
        let pool = pool_clone.clone();
        let config = config_clone.clone();
        Box::pin(async move {
            tracing::info!("Running daily notification check");
            check_and_notify(&pool, &config).await;
        })
    })?;

    sched.add(job).await?;
    sched.start().await?;

    tracing::info!("Notification scheduler started (daily at 09:00)");
    Ok(())
}

/// Core check logic: find active projects and their in-progress stages, then
/// evaluate whether a notification should be inserted.
async fn check_and_notify(pool: &DbPool, _config: &Config) {
    let conn = pool.conn();

    // 1. Fetch all active projects.
    let mut proj_stmt = match conn.prepare(
        "SELECT id, user_id, name FROM projects WHERE status = 'active'",
    ) {
        Ok(stmt) => stmt,
        Err(e) => {
            tracing::error!("Failed to prepare project query: {}", e);
            return;
        }
    };

    let projects: Vec<(i64, i64, String)> = match proj_stmt
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => {
            tracing::error!("Failed to query active projects: {}", e);
            return;
        }
    };

    let today = chrono::Utc::now().date_naive();

    for (project_id, user_id, project_name) in &projects {
        // 2. Find all in-progress stages for this project.
        let mut stage_stmt = match conn.prepare(
            "SELECT ps.id, ps.stage_id, ps.actual_start,
                    s.name, s.duration_min, s.duration_max
             FROM project_stages ps
             JOIN stages s ON s.id = ps.stage_id
             WHERE ps.project_id = ?1 AND ps.status = 'in_progress'",
        ) {
            Ok(stmt) => stmt,
            Err(e) => {
                tracing::error!("Failed to prepare stage query: {}", e);
                continue;
            }
        };

        let stages: Vec<(i64, i64, String, String, i32, i32)> = match stage_stmt
            .query_map(params![project_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get::<_, String>(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            }) {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(e) => {
                tracing::error!("Failed to query stages for project {}: {}", project_id, e);
                continue;
            }
        };

        for (ps_id, stage_id, actual_start_str, stage_name, duration_min, duration_max) in &stages {
            // Parse the actual_start date (format: "YYYY-MM-DD HH:MM:SS" or "YYYY-MM-DD").
            let actual_start = match NaiveDate::parse_from_str(
                &actual_start_str[..10.min(actual_start_str.len())],
                "%Y-%m-%d",
            ) {
                Ok(d) => d,
                Err(_) => {
                    tracing::warn!(
                        "Cannot parse actual_start '{}' for project_stage {}",
                        actual_start_str,
                        ps_id
                    );
                    continue;
                }
            };

            let days = (today - actual_start).num_days() as i32;

            // Determine event type.
            let event_type: &str;
            let content: String;

            if days == 0 {
                // Stage just started today.
                event_type = "stage_start";
                content = format!(
                    "您的项目进入「{}」阶段，预计 {}-{} 天",
                    stage_name, duration_min, duration_max
                );
            } else if days > *duration_max {
                // Stage is overdue.
                event_type = "stage_overdue";
                let overdue_days = days - duration_max;
                content = format!(
                    "「{}」阶段已超过建议工期 {} 天",
                    stage_name, overdue_days
                );
            } else if days as f64 >= *duration_min as f64 * 0.7 {
                // Stage has passed 70% of minimum duration.
                event_type = "stage_halfway";
                content = format!(
                    "「{}」阶段已过半，请关注进度",
                    stage_name
                );
            } else {
                // No notification needed yet.
                continue;
            }

            // 4. Deduplication: check if a notification with the same
            //    project_id + stage_id + event_type was already sent today.
            let existing: i64 = match conn.query_row(
                "SELECT COUNT(*) FROM notification_logs
                 WHERE project_id = ?1
                   AND stage_id = ?2
                   AND event_type = ?3
                   AND date(sent_at) = date('now')",
                params![project_id, stage_id, event_type],
                |row| row.get(0),
            ) {
                Ok(count) => count,
                Err(e) => {
                    tracing::error!(
                        "Failed to check existing notification for project {} stage {}: {}",
                        project_id,
                        stage_id,
                        e
                    );
                    continue;
                }
            };

            if existing > 0 {
                tracing::debug!(
                    "Notification already sent today for project {} stage {} event {}",
                    project_id,
                    stage_id,
                    event_type
                );
                continue;
            }

            // 5. Insert the notification log.
            //    (WeChat template message sending requires template review,
            //     so for now we just log the notification.)
            if let Err(e) = conn.execute(
                "INSERT INTO notification_logs (user_id, project_id, stage_id, event_type, content)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![user_id, project_id, stage_id, event_type, content],
            ) {
                tracing::error!(
                    "Failed to insert notification log for project {} stage {}: {}",
                    project_id,
                    stage_id,
                    e
                );
                continue;
            }

            tracing::info!(
                "Notification logged: user={} project={} ({}), stage={} ({}), event={}",
                user_id,
                project_id,
                project_name,
                stage_id,
                stage_name,
                event_type,
            );
        }
    }
}
