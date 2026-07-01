use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Database row structs
// ---------------------------------------------------------------------------

/// WeChat Mini Program user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub openid: String,
    pub nickname: String,
    pub avatar_url: String,
    pub created_at: String,
}

/// A renovation project owned by a user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub address: String,
    pub area: f64,
    /// Contract type: `all` / `half_only` / `full_only`
    pub contract_type: String,
    /// Whether a supervisor (监理) is engaged
    pub has_supervisor: i32,
    /// active | completed | cancelled
    pub status: String,
    pub start_date: Option<String>,
    /// User-configurable sort order
    pub sort_order: i32,
    pub remark: String,
    pub created_at: String,
}

/// One of the 9 standard renovation stages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub id: i64,
    pub sort_order: i32,
    pub name: String,
    /// Minimum recommended duration in days
    pub duration_min: i32,
    /// Maximum recommended duration in days
    pub duration_max: i32,
    pub description: String,
}

/// A single checklist item within a stage, assigned to a specific role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageTask {
    pub id: i64,
    pub stage_id: i64,
    /// owner | company | supervisor
    pub role: String,
    pub content: String,
    /// all | half_only | full_only
    pub contract_type: String,
    pub sort_order: i32,
}

/// Tracks which stage a project is currently at.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStage {
    pub id: i64,
    pub project_id: i64,
    pub stage_id: i64,
    /// pending | in_progress | completed | skipped
    pub status: String,
    pub planned_start: Option<String>,
    pub actual_start: Option<String>,
    pub actual_end: Option<String>,
}

/// Per-task completion flag for a given project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskProgress {
    pub id: i64,
    pub project_id: i64,
    pub task_id: i64,
    pub is_done: i32,
    pub done_at: Option<String>,
}

/// AI provider configuration per-user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub id: i64,
    pub user_id: i64,
    pub provider: String,
    pub api_base: String,
    pub api_key: String,
    pub model: String,
    pub enabled: i32,
}

/// Sent notification record (for idempotency and auditing).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationLog {
    pub id: i64,
    pub user_id: i64,
    pub project_id: Option<i64>,
    pub stage_id: Option<i64>,
    pub event_type: String,
    pub content: String,
    pub sent_at: String,
    pub msg_id: Option<String>,
}

// ---------------------------------------------------------------------------
// API request / response structs
// ---------------------------------------------------------------------------

/// Payload for creating a new project.
#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub address: String,
    pub area: f64,
    /// all | half_only | full_only
    pub contract_type: String,
    pub has_supervisor: Option<bool>,
    /// ISO-8601 date string, e.g. "2026-07-01"
    pub start_date: Option<String>,
    pub remark: Option<String>,
}

/// Stage summary with progress counts (used in list endpoints).
#[derive(Debug, Serialize)]
pub struct StageWithProgress {
    #[serde(flatten)]
    pub stage: Stage,
    /// pending | in_progress | completed | skipped
    pub progress: String,
    pub completed_count: i32,
    pub total_count: i32,
}

/// A single task together with its completion status for the current project.
#[derive(Debug, Serialize)]
pub struct TaskWithProgress {
    #[serde(flatten)]
    pub task: StageTask,
    pub is_done: i32,
    pub done_at: Option<String>,
}

/// Detailed stage view grouping tasks by role.
#[derive(Debug, Serialize)]
pub struct StageDetail {
    #[serde(flatten)]
    pub stage: Stage,
    /// pending | in_progress | completed | skipped
    pub progress: String,
    pub owner_tasks: Vec<TaskWithProgress>,
    pub company_tasks: Vec<TaskWithProgress>,
    pub supervisor_tasks: Vec<TaskWithProgress>,
    pub completed_count: i32,
    pub total_count: i32,
}

/// Lightweight project card for the dashboard and list views.
#[derive(Debug, Serialize)]
pub struct ProjectSummary {
    #[serde(flatten)]
    pub project: Project,
    /// The sort_order of the current (latest in-progress) stage, or 0
    pub current_stage: i32,
    /// Percentage of completed tasks across all stages (0.0 – 100.0)
    pub total_percent: f64,
}

/// Login response returned after WeChat code exchange.
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
}

/// Payload for updating AI configuration.
#[derive(Debug, Deserialize)]
pub struct UpdateAiConfigRequest {
    pub provider: Option<String>,
    pub api_base: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub enabled: Option<bool>,
}

/// A single chat message in a conversation.
#[derive(Debug, Clone, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Request body for `POST /api/projects/:pid/ai/chat`.
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
}

/// Response body for the chat endpoint.
#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub reply: String,
    pub model: String,
}
