use axum::{extract::Path, Extension, Json};

use crate::db::models::{
    AiConfig, ChatRequest, Project, StageWithProgress, UpdateAiConfigRequest,
};
use crate::db::DbPool;
use crate::error::AppError;
use crate::extractors::AuthUser;

/// `GET /api/ai/config` — retrieve the authenticated user's AI provider
/// configuration.
pub async fn get_config(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
) -> Result<Json<AiConfig>, AppError> {
    let conn = pool.conn();
    let config = crate::db::ai_config::get_config(&conn, user.user_id)?
        .ok_or_else(|| AppError::NotFound("AI config not found".to_string()))?;
    Ok(Json(config))
}

/// `PUT /api/ai/config` — create or update the authenticated user's AI
/// provider configuration.
///
/// Supports partial updates: only the fields present in the request body are
/// changed; omitted fields retain their current values (or defaults when
/// creating a new config).
pub async fn upsert_config(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Json(body): Json<UpdateAiConfigRequest>,
) -> Result<Json<AiConfig>, AppError> {
    let conn = pool.conn();
    let config = crate::db::ai_config::upsert_config(&conn, user.user_id, body)?;
    Ok(Json(config))
}

/// `POST /api/ai/config/test` — test the LLM connection by sending a simple
/// "hello" message to the configured provider.
pub async fn test_config(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let config = {
        let conn = pool.conn();
        crate::db::ai_config::get_config(&conn, user.user_id)?
            .ok_or_else(|| {
                AppError::NotFound(
                    "AI config not found. Please configure AI settings first.".to_string(),
                )
            })?
    };

    let reply = crate::service::ai::test_config(&config).await?;
    Ok(Json(serde_json::json!({"reply": reply, "model": config.model})))
}

/// `POST /api/projects/:pid/ai/chat` — send a chat message to the AI assistant
/// with the current project's renovation progress as context.
///
/// Request body:
/// ```json
/// { "messages": [{ "role": "user", "content": "..." }] }
/// ```
///
/// Response:
/// ```json
/// { "reply": "...", "model": "gpt-4o-mini" }
/// ```
pub async fn chat(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
    Path(pid): Path<i64>,
    Json(body): Json<ChatRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    // ---- Synchronous DB work inside a block scope ----
    // The MutexGuard returned by pool.conn() is !Send and must NOT be held
    // across the .await call below.  We drop it by exiting this block.
    let (config, system_prompt) = {
        let conn = pool.conn();

        // 1. Verify project ownership (404 if not found).
        let project = crate::db::project::get_by_id(&conn, pid, user.user_id)?;

        // 2. Load all stages with progress counts.
        let stages =
            crate::db::stage::list_with_progress(&conn, pid, user.user_id)?;

        // 3. Load the user's AI config.
        let cfg = crate::db::ai_config::get_config(&conn, user.user_id)?.ok_or_else(
            || {
                AppError::NotFound(
                    "AI config not found. Please configure AI settings first."
                        .to_string(),
                )
            },
        )?;

        // 4. Build the system prompt from project context.
        let prompt = build_system_prompt(&project, &stages);

        (cfg, prompt)
    };

    // ---- Async LLM call ----
    let result = crate::service::ai::chat(&config, &system_prompt, &body.messages).await?;
    Ok(Json(serde_json::json!({"reply": result.reply, "model": result.model})))
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Construct a system prompt that describes the project's current renovation
/// progress in natural Chinese.
fn build_system_prompt(project: &Project, stages: &[StageWithProgress]) -> String {
    let contract_type_label = match project.contract_type.as_str() {
        "all" => "全部",
        "half_only" => "半包",
        "full_only" => "全包",
        _ => &project.contract_type,
    };

    let supervisor_label = if project.has_supervisor == 1 {
        "是"
    } else {
        "否"
    };

    // Find the in-progress stage, if any.
    let current_stage = stages.iter().find(|s| s.progress == "in_progress");

    let current_stage_info = match current_stage {
        Some(s) => format!("#{} {}（进行中）", s.stage.sort_order, s.stage.name),
        None => "无进行中的阶段".to_string(),
    };

    let completed_tasks = current_stage.map(|s| s.completed_count).unwrap_or(0);
    let total_tasks = current_stage.map(|s| s.total_count).unwrap_or(0);
    let remaining_tasks = total_tasks - completed_tasks;

    format!(
        "你是一个专业的装修顾问助手，根据用户装修项目的当前进度回答装修相关问题。\n\
         请用中文回答，语气友好、通俗易懂。\n\n\
         当前项目信息：\n\
         - 项目名称：{}\n\
         - 面积：{}m²\n\
         - 装修方式：{}\n\
         - 是否有监理：{}\n\
         - 当前阶段：{}\n\
         - 已完成任务数：{}\n\
         - 未完成任务数：{}",
        project.name,
        project.area,
        contract_type_label,
        supervisor_label,
        current_stage_info,
        completed_tasks,
        remaining_tasks,
    )
}
