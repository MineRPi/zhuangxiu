# Task 2: 数据库 schema + seed 数据

**Goal:** 创建所有数据表、数据模型 struct、预置 9 个装修阶段 + 任务清单 seed 数据。

**Files:**
- Create: `backend/src/db/migrate.rs` — 建表迁移 + seed 数据
- Create: `backend/src/db/models.rs` — 数据模型 struct（User, Project, Stage, StageTask, ProjectStage, TaskProgress, AiConfig, 以及所有 API 响应 struct）
- Create: `backend/data/seed_tasks.sql` — 完整任务清单 INSERT 语句
- Modify: `backend/src/db/mod.rs` — 添加 `pub mod migrate; pub mod models;`
- Modify: `backend/src/main.rs` — `let pool` 去掉 `_` 前缀，调用 `db::migrate::run(&pool)`
- Modify: `backend/src/api/mod.rs` — 接受 `DbPool` + `Config` 参数

**Existing Interfaces (from Task 1):**
- `DbPool::new(config: &Config) -> Result<Self, AppError>` — 构造
- `pool.conn()` — 返回 `std::sync::MutexGuard<Connection>`（同步锁，无需 await）
- `AppError` — 统一错误，`From<rusqlite::Error>` 已实现
- `Config` — `host`, `port`, `database_url`, `jwt_secret`, `wechat_app_id`, `wechat_app_secret`

**Global Constraints:**
- 不引入 Diesel/SQLx ORM，使用 rusqlite 手写 SQL
- 所有 API 返回 JSON，统一错误格式 `{"error": "message"}`
- JWT 鉴权，token 有效期 30 天
- 阶段任务清单是系统预置数据，通过 seed migration 插入
- 工作目录：`d:\Code\SelfCode\zhuangxiu`

**Models 需要包含：**
```
User { id, openid, nickname, avatar_url, created_at }
Project { id, user_id, name, address, area, contract_type, has_supervisor, status, start_date, sort_order, remark, created_at }
Stage { id, sort_order, name, duration_min, duration_max, description }
StageTask { id, stage_id, role, content, contract_type, sort_order }
ProjectStage { id, project_id, stage_id, status, planned_start, actual_start, actual_end }
TaskProgress { id, project_id, task_id, is_done, done_at }
AiConfig { id, user_id, provider, api_base, api_key, model, enabled }
NotificationLog { id, user_id, project_id, stage_id, event_type, content, sent_at, msg_id }

// API 响应
CreateProjectRequest { name, address, area, contract_type, has_supervisor, start_date, remark }
StageWithProgress { stage, progress, completed_count, total_count }
TaskWithProgress { task, is_done, done_at }
StageDetail { stage, progress, owner_tasks, company_tasks, supervisor_tasks, completed_count, total_count }
ProjectSummary { project, current_stage, total_percent }
LoginResponse { token, user }
UpdateAiConfigRequest { provider, api_base, api_key, model, enabled }
```

**migrate.rs 需要：**
1. `pub async fn run(pool: &DbPool) -> Result<(), AppError>` 函数
2. 创建所有 8 张表 (users, projects, stages, stage_tasks, project_stages, task_progress, ai_configs, notification_logs)
3. INSERT 9 个阶段 seed 数据
4. 从 `include_str!("../../data/seed_tasks.sql")` 加载任务清单 seed
5. 检查是否已 seed（`SELECT COUNT(*) FROM stages`），避免重复 seed

**seed_tasks.sql 需要：**
- 阶段1: 6 条 owner + 5 条 company + 3 条 supervisor
- 阶段2-9: 每个阶段至少 3-6 条任务 per role
- content 字段用中文，contract_type 字段用 'all' / 'half_only' / 'full_only'
- 完整内容参照设计文档 Appendix B
