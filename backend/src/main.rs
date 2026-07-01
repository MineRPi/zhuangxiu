mod api;
mod config;
mod db;
mod error;
mod extractors;
mod service;
mod wechat;

use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // Initialise structured logging with environment-variable filtering.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Load `.env` file (if present) then read environment variables.
    dotenvy::dotenv().ok();

    let config = config::Config::from_env();
    let pool = db::DbPool::new(&config).expect("Failed to connect to database");

    db::migrate::run(&pool).expect("Database migration failed");

    // Clone state for the background scheduler.
    let sched_pool = pool.clone();
    let sched_config = config.clone();

    // Start the daily notification scheduler in a background task.
    tokio::spawn(async move {
        if let Err(e) = service::scheduler::start(sched_pool, sched_config).await {
            tracing::error!("Notification scheduler failed: {}", e);
        }
    });

    let app = api::router(pool, config.clone());

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("Invalid address");

    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind address");
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
