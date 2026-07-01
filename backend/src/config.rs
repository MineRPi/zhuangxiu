use std::env;

/// Application configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    /// Server host address (default: 127.0.0.1)
    pub host: String,
    /// Server port (default: 3000)
    pub port: u16,
    /// SQLite database file path (default: data/zhuangxiu.db)
    pub database_url: String,
    /// Secret key for JWT signing/verification
    pub jwt_secret: String,
    /// WeChat Mini Program App ID
    pub wechat_app_id: String,
    /// WeChat Mini Program App Secret
    pub wechat_app_secret: String,
    /// Encryption key for AI config API keys (reserved for v2 encryption).
    pub encrypt_key: String,
}

impl Config {
    /// Build a Config from environment variables.
    ///
    /// # Panics
    ///
    /// Panics if `JWT_SECRET`, `WECHAT_APP_ID`, or `WECHAT_APP_SECRET` are not set
    /// (these have no sensible defaults).
    pub fn from_env() -> Self {
        Self {
            host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .expect("PORT must be a valid u16"),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "data/zhuangxiu.db".to_string()),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            wechat_app_id: env::var("WECHAT_APP_ID").expect("WECHAT_APP_ID must be set"),
            wechat_app_secret: env::var("WECHAT_APP_SECRET")
                .expect("WECHAT_APP_SECRET must be set"),
            encrypt_key: env::var("ENCRYPT_KEY")
                .unwrap_or_else(|_| "change-me-in-production".to_string()),
        }
    }
}
