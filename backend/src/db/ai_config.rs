use rusqlite::Connection;

use crate::db::models::{AiConfig, UpdateAiConfigRequest};
use crate::error::AppError;

/// Retrieve the AI configuration for a given user.
///
/// Returns `Ok(None)` when no config row exists yet.
pub fn get_config(conn: &Connection, user_id: i64) -> Result<Option<AiConfig>, AppError> {
    let result = conn.query_row(
        "SELECT id, user_id, provider, api_base, api_key, model, enabled
         FROM ai_configs
         WHERE user_id = ?1",
        rusqlite::params![user_id],
        |row| {
            Ok(AiConfig {
                id: row.get(0)?,
                user_id: row.get(1)?,
                provider: row.get(2)?,
                api_base: row.get(3)?,
                api_key: row.get(4)?,
                model: row.get(5)?,
                enabled: row.get(6)?,
            })
        },
    );

    match result {
        Ok(config) => Ok(Some(config)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(AppError::from(e)),
    }
}

/// Create or update the AI configuration for a given user.
///
/// - When a config row already exists, each `Some` field in `req` overwrites the
///   stored value (partial update).
/// - When no row exists, a new row is inserted using the provided values (or
///   sensible defaults when a field is `None`).
///
/// Returns the full `AiConfig` row after the write.
pub fn upsert_config(
    conn: &Connection,
    user_id: i64,
    req: UpdateAiConfigRequest,
) -> Result<AiConfig, AppError> {
    let existing = get_config(conn, user_id)?;

    if let Some(current) = existing {
        // Partial update: keep existing values for `None` fields.
        let provider = req.provider.unwrap_or(current.provider);
        let api_base = req.api_base.unwrap_or(current.api_base);
        let api_key = req.api_key.unwrap_or(current.api_key);
        let model = req.model.unwrap_or(current.model);
        let enabled = match req.enabled {
            Some(e) => {
                if e {
                    1
                } else {
                    0
                }
            }
            None => current.enabled,
        };

        conn.execute(
            "UPDATE ai_configs
             SET provider = ?1, api_base = ?2, api_key = ?3, model = ?4, enabled = ?5
             WHERE user_id = ?6",
            rusqlite::params![provider, api_base, api_key, model, enabled, user_id],
        )?;
    } else {
        // Insert new row with defaults for missing fields.
        let provider = req
            .provider
            .unwrap_or_else(|| "openai-compatible".to_string());
        let api_base = req.api_base.unwrap_or_default();
        let api_key = req.api_key.unwrap_or_default();
        let model = req.model.unwrap_or_else(|| "gpt-4o-mini".to_string());
        let enabled = if req.enabled.unwrap_or(false) {
            1
        } else {
            0
        };

        conn.execute(
            "INSERT INTO ai_configs (user_id, provider, api_base, api_key, model, enabled)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![user_id, provider, api_base, api_key, model, enabled],
        )?;
    }

    // Read back and return the updated row.
    get_config(conn, user_id)?
        .ok_or_else(|| AppError::Internal("Failed to read AI config after upsert".to_string()))
}
