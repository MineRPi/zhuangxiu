use axum::{Extension, Json};
use serde_json::{json, Value};

use crate::db::models::NotificationLog;
use crate::db::DbPool;
use crate::error::AppError;
use crate::extractors::AuthUser;

/// `POST /api/subscribe` — placeholder for WeChat subscribe-message registration.
///
/// In production the frontend calls `wx.requestSubscribeMessage` directly; this
/// endpoint exists for future server-side subscription tracking.  Currently it
/// always returns success.
pub async fn subscribe(
    Extension(_pool): Extension<DbPool>,
    _user: AuthUser,
    Json(_body): Json<Value>,
) -> Result<Json<Value>, AppError> {
    Ok(Json(json!({"message": "Subscription registered"})))
}

/// `GET /api/notifications` — list all notification logs for the authenticated
/// user, most recent first.
pub async fn list(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
) -> Result<Json<Vec<NotificationLog>>, AppError> {
    let conn = pool.conn();

    let mut stmt = conn.prepare(
        "SELECT id, user_id, project_id, stage_id, event_type, content, sent_at, msg_id
         FROM notification_logs
         WHERE user_id = ?
         ORDER BY sent_at DESC",
    )?;

    let logs = stmt
        .query_map(rusqlite::params![user.user_id], |row| {
            Ok(NotificationLog {
                id: row.get(0)?,
                user_id: row.get(1)?,
                project_id: row.get(2)?,
                stage_id: row.get(3)?,
                event_type: row.get(4)?,
                content: row.get(5)?,
                sent_at: row.get(6)?,
                msg_id: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(logs))
}
