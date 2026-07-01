# Task 1: 后端项目初始化

**Goal:** 初始化 Rust 后端项目，搭建 Axum 服务器框架、配置管理、错误处理、数据库连接抽象。

**Files:**
- Create: `backend/Cargo.toml`
- Create: `backend/.env.example`
- Create: `backend/src/main.rs`
- Create: `backend/src/config.rs`
- Create: `backend/src/error.rs`
- Create: `backend/src/api/mod.rs`
- Create: `backend/src/db/mod.rs`
- Create: `backend/src/service/mod.rs` (空 mod)
- Create: `backend/src/wechat/mod.rs` (空 mod)

**Interfaces:**
- Consumes: 无
- Produces: `config::Config` — 配置 struct，`error::AppError` — 统一错误类型，`DbPool` — SQLite 连接池，`main.rs` 启动 Axum 服务

**Steps:**
1. 创建 Cargo.toml（依赖见下方）
2. 创建 config.rs（Config struct + from_env）
3. 创建 error.rs（AppError enum + IntoResponse + From 实现）
4. 创建 db/mod.rs（DbPool struct + new()）
5. 创建 api/mod.rs（基础 Router + 空子模块声明）
6. 创建 main.rs（入口 + tracing + 启动）
7. 创建 service/mod.rs 和 wechat/mod.rs（空模块声明）
8. 创建 .env.example
9. 创建 data/ 目录并添加 .gitkeep
10. `cargo check` 验证编译通过
11. git commit

**Cargo.toml 依赖：**
```toml
[package]
name = "zhuangxiu-backend"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = { version = "0.7", features = ["macros"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
jsonwebtoken = "9"
reqwest = { version = "0.12", features = ["json"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
dotenvy = "0.15"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4"] }
```

**Global Constraints (必须遵守):**
- 后端使用 SQLite 单文件数据库，不引入 Diesel/SQLx ORM，使用 rusqlite 手写 SQL
- 所有 API 返回 JSON，统一错误格式 `{"error": "message"}`
- JWT 鉴权，token 有效期 30 天
- 工作目录：`d:\Code\SelfCode\zhuangxiu`
