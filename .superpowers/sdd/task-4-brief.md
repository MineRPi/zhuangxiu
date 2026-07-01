# Task 4: 项目 CRUD API

**Goal:** 实现项目管理 API——增删改查，创建时自动初始化 9 个阶段。

**Files:**
- Create: `backend/src/db/project.rs` — 数据库查询
- Create: `backend/src/api/projects.rs` — HTTP handlers
- Modify: `backend/src/api/mod.rs` — 注册 projects 路由

**Existing Interfaces:**
- `DbPool` — `pool.conn()` 返回 `MutexGuard<Connection>` (sync)
- `AuthUser` — `user_id: i64`，从 JWT 提取
- `models::Project` — `{ id, user_id, name, address, area, contract_type, has_supervisor, status, start_date, sort_order, remark, created_at }`
- `models::CreateProjectRequest` — `{ name, address?, area?, contract_type, has_supervisor?, start_date?, remark? }`
- `models::ProjectSummary` — `{ project, current_stage?, total_percent }` (StageWithProgress 尚不存在，先返回 project 即可)

**db/project.rs 需实现：**
```rust
pub fn list(conn: &rusqlite::Connection, user_id: i64) -> Result<Vec<Project>, AppError>
pub fn create(conn: &rusqlite::Connection, user_id: i64, req: CreateProjectRequest) -> Result<Project, AppError>
pub fn get_by_id(conn: &rusqlite::Connection, id: i64, user_id: i64) -> Result<Project, AppError>
pub fn update(conn: &rusqlite::Connection, id: i64, user_id: i64, req: CreateProjectRequest) -> Result<Project, AppError>
pub fn delete(conn: &rusqlite::Connection, id: i64, user_id: i64) -> Result<(), AppError>
```

**create 关键逻辑：**
1. INSERT project
2. 获取 project_id
3. 循环 i=1..9，INSERT project_stages (project_id, stage_id=i, status='pending')
4. UPDATE project_stages SET status='active', actual_start=datetime('now') WHERE stage_id=1
5. 回读并返回 Project

**api/projects.rs 路由：**
```rust
// GET /api/projects → list user's projects
// POST /api/projects → create new project
// GET /api/projects/:id → get single project
// PUT /api/projects/:id → update project
// DELETE /api/projects/:id → delete project

use axum::{extract::Path, Extension, Json};
// handlers receive Extension<DbPool>, AuthUser, and optionally Json<body>
// use pool.conn() to get the connection (sync, no await needed for the conn itself)
```

**注意：** `pool.conn()` 返回同步锁。handler 是 async fn，但获取连接后用同步方式查询：
```rust
async fn list(
    Extension(pool): Extension<DbPool>,
    user: AuthUser,
) -> Result<Json<Vec<Project>>, AppError> {
    let conn = pool.conn();
    let projects = db::project::list(&conn, user.user_id)?;
    Ok(Json(projects))
}
```

**api/mod.rs 更新：**
```rust
pub mod auth;
pub mod projects;

pub fn router(pool: DbPool, config: Config) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/api/auth/login", post(auth::login))
        .route("/api/projects", get(projects::list).post(projects::create))
        .route("/api/projects/:id", get(projects::get_one).put(projects::update).delete(projects::delete))
        .layer(Extension(pool))
        .layer(Extension(config))
}
```

**Global Constraints:**
- 使用 rusqlite 手写 SQL
- 所有 API 返回 JSON，统一错误格式 `{"error": "message"}`
- 需要 JWT 鉴权（AuthUser extractor）
- 工作目录：`d:\Code\SelfCode\zhuangxiu`
