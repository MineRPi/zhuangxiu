# Task 1: 后端项目初始化 — Report

## What Was Implemented

Initialized a Rust backend project for the WeChat Mini Program renovation progress tracker using the Axum web framework.

### Files Created

| File | Description |
|------|-------------|
| `backend/Cargo.toml` | Project manifest with all required dependencies |
| `backend/.env.example` | Template for environment variables |
| `backend/.gitignore` | Rust build artifacts, editor files, .env, data/*.db |
| `backend/src/main.rs` | Entry point — tracing, dotenvy, config load, DbPool init, Axum server |
| `backend/src/config.rs` | `Config` struct with `from_env()` — host, port, database_url, jwt_secret, wechat ids |
| `backend/src/error.rs` | `AppError` enum (Unauthorized/NotFound/BadRequest/Internal) + `IntoResponse` + `From` impls for `rusqlite::Error`, `jsonwebtoken::errors::Error`, `serde_json::Error` |
| `backend/src/db/mod.rs` | `DbPool` — `Arc<Mutex<Connection>>` with WAL/foreign-keys pragmas |
| `backend/src/api/mod.rs` | `GET /health` endpoint returning `{"status":"ok"}`; future submodule stubs |
| `backend/src/service/mod.rs` | Empty module stub |
| `backend/src/wechat/mod.rs` | Empty module stub |
| `backend/data/.gitkeep` | Placeholder for SQLite database directory |

### Key Design Decisions

- **Config**: Required vars (`JWT_SECRET`, `WECHAT_APP_ID`, `WECHAT_APP_SECRET`) panic at startup if unset; optional vars (`HOST`, `PORT`, `DATABASE_URL`) have defaults.
- **Error handling**: Unified `AppError` enum serializes as `{"error": "message"}` JSON with appropriate HTTP status codes.
- **Database**: Single `rusqlite::Connection` behind `std::sync::Mutex` + `Arc`. WAL mode and foreign keys enabled on connect. Suitable for expected concurrency; can be swapped for r2d2/deadpool if contention becomes an issue.
- **Router**: Stateless for now (`Router<()>`). DbPool is initialized in `main()` but not yet wired into routes (will be added when route handlers need it).
- **Dependencies pinned per brief** (axum 0.7, rusqlite 0.31, jsonwebtoken 9, reqwest 0.12, etc.) even though newer versions exist.

## Testing

- **`cargo check`**: Passed (exit code 0) after first-time dependency download and compilation (~11 min).
- 4 expected warnings (all `dead_code`):
  - `Config.jwt_secret`, `Config.wechat_app_id`, `Config.wechat_app_secret` — unused until auth/wechat modules are implemented
  - `DbPool.conn` — unused until DB-interacting routes are added
  - `AppError::NotFound`, `AppError::BadRequest` — unused until validation/404 handlers are added

## Files Changed

12 files created, 0 modified.

## Self-Review Findings

1. **Dead-code warnings are acceptable** — all flagged items will be used by later tasks. Suppressing them with `#[allow(dead_code)]` would hide legitimate warnings for genuinely unused code.
2. **Cargo.lock committed** — correct practice for application projects (ensures reproducible builds).
3. **No `.env` committed** — `.env.example` serves as documentation; `.env` is gitignored.
4. **CRLF warnings** — Git on Windows auto-converts; no functional impact.
5. The `_pool` prefix in `main.rs` suppresses the unused-variable warning for the DbPool, keeping the initialization active (DB file gets created at startup).

## Issues or Concerns

None. The project compiles cleanly and all structural scaffolding is in place for subsequent tasks.
