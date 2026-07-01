# Task 5: 阶段 + 任务 API

**Goal:** 实现阶段时间线、阶段 checklist（三方任务按角色分组）、任务 toggle、进度计算。

**Files:**
- Create: `backend/src/db/stage.rs` — 阶段查询（时间线 + 详情）
- Create: `backend/src/db/task.rs` — 任务 toggle + 进度
- Create: `backend/src/api/stage.rs` — HTTP handlers
- Modify: `backend/src/db/mod.rs` — 添加 `pub mod stage; pub mod task;`
- Modify: `backend/src/api/mod.rs` — 注册 stage 路由
- Modify: `backend/src/api/projects.rs` — 在 list/get_one 中加入进度信息

**API 路由：**
```rust
// GET /api/projects/:pid/stages        → 阶段时间线
// GET /api/projects/:pid/stages/:sid   → 阶段详情（三方 checklist）
// PUT /api/projects/:pid/stages/:sid   → 更新阶段状态
// PUT /api/projects/:pid/tasks/:tid    → toggle 任务完成
```

**Schema 约束：** `project_stages.status` 取值: `'pending'`, `'in_progress'`, `'completed'`, `'skipped'`

**关键查询：**

1. 阶段时间线（stage.rs::list_with_progress）：
```sql
SELECT s.id, s.sort_order, s.name, s.duration_min, s.duration_max, s.description,
       ps.id, ps.status, ps.planned_start, ps.actual_start, ps.actual_end,
       (SELECT COUNT(*) FROM task_progress tp JOIN stage_tasks st ON tp.task_id = st.id
        WHERE st.stage_id = s.id AND tp.project_id = ?1 AND tp.is_done = 1) as done,
       (SELECT COUNT(*) FROM stage_tasks st2 WHERE st2.stage_id = s.id) as total
FROM stages s
JOIN project_stages ps ON ps.stage_id = s.id AND ps.project_id = ?1
ORDER BY s.sort_order
```

2. 阶段详情（stage.rs::detail）：
- 查该阶段所有 stage_tasks
- 对每个 task 查 task_progress 获取 is_done
- 根据 contract_type 过滤（all 全部显示，half_only 仅半包显示，full_only 仅全包显示）
- 按 role 分组为 owner/company/supervisor
- 如果没有监理（has_supervisor=false），跳过 supervisor 组

3. 任务 toggle（task.rs::toggle）：
- 查 task_progress 是否已存在
- 存在则 UPDATE is_done = NOT is_done
- 不存在则 INSERT is_done = 1

4. 进度计算（stage.rs::calculate_progress）：
- 已完成 task 数 / 总 task 数 × 100 = 阶段百分比
- 所有阶段百分比平均 = 总进度

**注意：**
- `pool.conn()` 返回同步 `MutexGuard<Connection>`
- `AuthUser` 提取器需要验证用户对项目的所有权（projects user_id 匹配）
- 在 project.rs 中已有 get_by_id 可用

**api/mod.rs 更新模板：**
```rust
pub mod auth;
pub mod projects;
pub mod stage;
// ...

pub fn router(pool: DbPool, config: Config) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/api/auth/login", post(auth::login))
        .route("/api/projects", get(projects::list).post(projects::create))
        .route("/api/projects/:id", get(projects::get_one).put(projects::update).delete(projects::delete))
        .route("/api/projects/:pid/stages", get(stage::list))
        .route("/api/projects/:pid/stages/:sid", get(stage::detail).put(stage::update_status))
        .route("/api/projects/:pid/tasks/:tid", put(stage::toggle_task))
        .layer(Extension(pool))
        .layer(Extension(config))
}
```

**Global Constraints:**
- 使用 rusqlite 手写 SQL
- 所有 API 返回 JSON，统一错误格式
- 需要 JWT 鉴权
- 工作目录：`d:\Code\SelfCode\zhuangxiu`
