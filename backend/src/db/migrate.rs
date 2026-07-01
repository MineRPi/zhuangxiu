use rusqlite::Connection;

use crate::db::DbPool;
use crate::error::AppError;

/// Run all database migrations and seed data.
///
/// This function is synchronous because `pool.conn()` returns a
/// `MutexGuard<Connection>` directly — there is no async connection API.
pub fn run(pool: &DbPool) -> Result<(), AppError> {
    let conn = pool.conn();

    create_tables(&conn)?;
    seed_stages(&conn)?;
    seed_tasks(&conn)?;

    tracing::info!("Database migration and seeding complete");
    Ok(())
}

/// Create all 8 application tables if they do not already exist.
fn create_tables(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS users (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            openid      TEXT    NOT NULL UNIQUE,
            nickname    TEXT    NOT NULL DEFAULT '',
            avatar_url  TEXT    NOT NULL DEFAULT '',
            created_at  TEXT    NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS projects (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id         INTEGER NOT NULL,
            name            TEXT    NOT NULL,
            address         TEXT    NOT NULL,
            area            REAL    NOT NULL,
            contract_type   TEXT    NOT NULL CHECK(contract_type IN ('all', 'half_only', 'full_only')),
            has_supervisor  INTEGER NOT NULL DEFAULT 0,
            status          TEXT    NOT NULL DEFAULT 'active' CHECK(status IN ('active', 'completed', 'cancelled')),
            start_date      TEXT,
            sort_order      INTEGER NOT NULL DEFAULT 0,
            remark          TEXT    NOT NULL DEFAULT '',
            created_at      TEXT    NOT NULL DEFAULT (datetime('now')),
            FOREIGN KEY (user_id) REFERENCES users(id)
        );

        CREATE TABLE IF NOT EXISTS stages (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            sort_order   INTEGER NOT NULL UNIQUE,
            name         TEXT    NOT NULL,
            duration_min INTEGER NOT NULL,
            duration_max INTEGER NOT NULL,
            description  TEXT    NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS stage_tasks (
            id             INTEGER PRIMARY KEY AUTOINCREMENT,
            stage_id       INTEGER NOT NULL,
            role           TEXT    NOT NULL CHECK(role IN ('owner', 'company', 'supervisor')),
            content        TEXT    NOT NULL,
            contract_type  TEXT    NOT NULL DEFAULT 'all' CHECK(contract_type IN ('all', 'half_only', 'full_only')),
            sort_order     INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (stage_id) REFERENCES stages(id)
        );

        CREATE TABLE IF NOT EXISTS project_stages (
            id             INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id     INTEGER NOT NULL,
            stage_id       INTEGER NOT NULL,
            status         TEXT    NOT NULL DEFAULT 'pending' CHECK(status IN ('pending', 'in_progress', 'completed', 'skipped')),
            planned_start  TEXT,
            actual_start   TEXT,
            actual_end     TEXT,
            FOREIGN KEY (project_id) REFERENCES projects(id),
            FOREIGN KEY (stage_id) REFERENCES stages(id),
            UNIQUE(project_id, stage_id)
        );

        CREATE TABLE IF NOT EXISTS task_progress (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id INTEGER NOT NULL,
            task_id    INTEGER NOT NULL,
            is_done    INTEGER NOT NULL DEFAULT 0,
            done_at    TEXT,
            FOREIGN KEY (project_id) REFERENCES projects(id),
            FOREIGN KEY (task_id) REFERENCES stage_tasks(id),
            UNIQUE(project_id, task_id)
        );

        CREATE TABLE IF NOT EXISTS ai_configs (
            id       INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id  INTEGER NOT NULL UNIQUE,
            provider TEXT    NOT NULL DEFAULT 'openai',
            api_base TEXT    NOT NULL DEFAULT '',
            api_key  TEXT    NOT NULL DEFAULT '',
            model    TEXT    NOT NULL DEFAULT '',
            enabled  INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (user_id) REFERENCES users(id)
        );

        CREATE TABLE IF NOT EXISTS notification_logs (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id    INTEGER NOT NULL,
            project_id INTEGER,
            stage_id   INTEGER,
            event_type TEXT    NOT NULL,
            content    TEXT    NOT NULL,
            sent_at    TEXT    NOT NULL DEFAULT (datetime('now')),
            msg_id     TEXT,
            FOREIGN KEY (user_id) REFERENCES users(id),
            FOREIGN KEY (project_id) REFERENCES projects(id),
            FOREIGN KEY (stage_id) REFERENCES stages(id)
        );
        ",
    )?;
    Ok(())
}

/// Seed the 9 standard renovation stages.
///
/// Only inserts rows when the `stages` table is empty (idempotent).
fn seed_stages(conn: &Connection) -> Result<(), AppError> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM stages", [], |row| row.get(0))?;

    if count > 0 {
        tracing::info!("Stages already seeded ({} rows), skipping", count);
        return Ok(());
    }

    let stages = [
        (1, "前期设计与准备", 7, 14, "确定装修方案、预算、选择装修公司并办理相关手续"),
        (2, "拆改", 3, 7, "墙体拆除、新建及垃圾清运"),
        (3, "水电改造", 5, 10, "水管铺设、电路改造及验收"),
        (4, "瓦工/防水", 10, 15, "防水施工、墙地砖铺贴"),
        (5, "木工", 7, 14, "吊顶、背景墙、柜体安装"),
        (6, "油漆/墙面", 7, 10, "墙面基层处理、乳胶漆涂刷"),
        (7, "安装", 5, 10, "灯具、洁具、橱柜、地板等安装"),
        (8, "软装", 3, 7, "家具、窗帘、装饰品进场布置"),
        (9, "竣工验收", 1, 3, "全屋验收、问题整改、尾款结算"),
    ];

    let mut stmt = conn.prepare(
        "INSERT INTO stages (sort_order, name, duration_min, duration_max, description) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;

    for (order, name, dmin, dmax, desc) in &stages {
        stmt.execute(rusqlite::params![order, name, dmin, dmax, desc])?;
    }

    tracing::info!("Seeded {} renovation stages", stages.len());
    Ok(())
}

/// Seed the task checklist from the external SQL file.
///
/// The file `data/seed_tasks.sql` contains all INSERT statements for the
/// `stage_tasks` table.  This is idempotent — if `stage_tasks` already has
/// rows the seed is skipped.
fn seed_tasks(conn: &Connection) -> Result<(), AppError> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM stage_tasks", [], |row| row.get(0))?;

    if count > 0 {
        tracing::info!("Tasks already seeded ({} rows), skipping", count);
        return Ok(());
    }

    let sql = include_str!("../../data/seed_tasks.sql");
    conn.execute_batch(sql)?;

    tracing::info!("Seeded tasks from seed_tasks.sql");
    Ok(())
}
