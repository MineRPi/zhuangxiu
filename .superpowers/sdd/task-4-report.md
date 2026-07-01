# Task 4: 项目 CRUD API — 完成报告

## 实现内容

### 新建文件

1. **`backend/src/db/project.rs`** — 数据库查询层
   - `list(&Connection, user_id) -> Vec<Project>`: 按用户查询项目列表，按 sort_order ASC, created_at DESC 排序
   - `create(&Connection, user_id, req) -> Project`: 创建项目，自动 INSERT 9 条 project_stages (stage 1-9, status='pending')，然后 UPDATE stage 1 为 status='in_progress' + actual_start=datetime('now')
   - `get_by_id(&Connection, id, user_id) -> Project`: 按 ID + 用户查询，不存在返回 404
   - `update(&Connection, id, user_id, req) -> Project`: 验证所有权后更新可变字段（name, address, area, contract_type, has_supervisor, start_date, remark）
   - `delete(&Connection, id, user_id)`: 验证所有权后删除项目（外键级联删除关联数据）

2. **`backend/src/api/projects.rs`** — HTTP 处理器层
   - `GET /api/projects` -> `list`: 返回用户的项目列表
   - `POST /api/projects` -> `create`: 创建新项目
   - `GET /api/projects/:id` -> `get_one`: 获取单个项目
   - `PUT /api/projects/:id` -> `update`: 更新项目
   - `DELETE /api/projects/:id` -> `delete`: 删除项目

### 修改文件

3. **`backend/src/api/mod.rs`** — 注册路由
   - 取消注释 `pub mod projects`
   - 添加 `/api/projects` 路由（GET + POST）和 `/api/projects/:id` 路由（GET + PUT + DELETE）

4. **`backend/src/db/mod.rs`** — 暴露新 module
   - 添加 `pub mod project`

## 关键设计决策

- 创建时 `project_stages` 的 stage 1 状态设为 `in_progress`（符合 DB CHECK 约束 `('pending', 'in_progress', 'completed', 'skipped')`），而非 task brief 中提到的 `active`
- 所有 handler 使用 `pool.conn()` 获取同步连接，同一 handler 内所有查询共享一把锁
- DELETE 返回 `{"message": "Project deleted"}` 而非空响应
- 使用 `crate::db::project::xxx` 绝对路径调用，保持与 `api/auth.rs` 使用 `crate::service::auth` 的模式一致

## 编译结果

`cargo check` 通过，无新增警告。
