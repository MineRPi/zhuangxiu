use rusqlite::Connection;
use std::sync::{Arc, Mutex};

use crate::config::Config;
use crate::error::AppError;

pub mod migrate;
pub mod models;
pub mod project;
pub mod stage;
pub mod task;
pub mod ai_config;

/// A shared SQLite connection pool (single-connection, mutex-guarded).
///
/// For this application's expected concurrency a single connection behind a
/// `std::sync::Mutex` is sufficient.  If contention becomes a bottleneck
/// the connection should be replaced with `r2d2` / `deadpool` backed by WAL
/// mode.
#[derive(Debug, Clone)]
pub struct DbPool {
    conn: Arc<Mutex<Connection>>,
}

impl DbPool {
    /// Open (or create) the SQLite database at the path from `config`.
    ///
    /// Enables WAL journal mode and foreign-key enforcement on every new
    /// connection.
    pub fn new(config: &Config) -> Result<Self, AppError> {
        let conn = Connection::open(&config.database_url)?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;",
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Acquire the mutex-guarded connection.
    ///
    /// # Panics
    ///
    /// Panics if the mutex is poisoned (i.e. another thread panicked while
    /// holding the lock).
    pub fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("Database mutex was poisoned")
    }
}
