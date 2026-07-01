# Task 2 Report: 数据库 schema + seed 数据

## Status: DONE

## Summary
Implemented the complete database layer: 8 tables, data model structs, seed data for 9 renovation stages with 106 tasks.

## Files Created
- `backend/src/db/migrate.rs` — sync migration runner creating all 8 tables (users, projects, stages, stage_tasks, project_stages, task_progress, ai_configs, notification_logs), seeds 9 stages, loads task INSERTs from `seed_tasks.sql`. Idempotent (checks row count before seeding).
- `backend/src/db/models.rs` — 8 database structs + 7 API request/response structs, all with serde Serialize/Deserialize derives.
- `backend/data/seed_tasks.sql` — 106 INSERT statements across all 9 stages with appropriate role (owner/company/supervisor) and contract_type (all/half_only/full_only) assignments.

## Files Modified
- `backend/src/db/mod.rs` — added `pub mod migrate; pub mod models;`
- `backend/src/main.rs` — removed `_` prefix from pool, calls `db::migrate::run(&pool)` at startup, passes `pool` + `config.clone()` to router
- `backend/src/api/mod.rs` — `router()` now accepts `(DbPool, Config)`, injects both as Axum Extension layers

## Verification
- `cargo check` passed (0 errors; warnings only for structs not yet consumed — expected for this task)

## Commit
- `7dbd3b1` — task 2: 数据库 schema + seed 数据 (6 files, +574/-7)

## Seed Data Counts

| Stage | Owner | Company | Supervisor | Total |
|-------|-------|---------|------------|-------|
| 1 前期设计与准备 | 6 | 5 | 3 | 14 |
| 2 拆改 | 3 | 5 | 2 | 10 |
| 3 水电改造 | 5 | 6 | 4 | 15 |
| 4 瓦工/防水 | 4 | 6 | 3 | 13 |
| 5 木工 | 3 | 4 | 3 | 10 |
| 6 油漆/墙面 | 2 | 5 | 3 | 10 |
| 7 安装 | 5 | 7 | 3 | 15 |
| 8 软装 | 5 | 2 | 1 | 8 |
| 9 竣工验收 | 5 | 3 | 3 | 11 |
| **Total** | **38** | **43** | **25** | **106** |
