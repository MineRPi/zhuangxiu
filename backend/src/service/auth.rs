use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};

use crate::config::Config;
use crate::db::models::{LoginResponse, User};
use crate::db::DbPool;
use crate::error::AppError;
use crate::extractors::Claims;

/// Login (or register) a user via WeChat Mini Program code exchange.
///
/// 1. Calls WeChat's `jscode2session` API to obtain the user's `openid`.
/// 2. Looks up the user by `openid` in the local database.
/// 3. If the user does not exist, creates a new row.
/// 4. Signs a JWT (HS256, 30-day expiry) containing the user ID.
/// 5. Returns the token together with the user record.
pub async fn login_with_wechat(
    pool: &DbPool,
    config: &Config,
    code: &str,
) -> Result<LoginResponse, AppError> {
    // Step 1: Exchange code for openid via the WeChat API.
    let session = crate::wechat::client::code2session(config, code).await?;

    let openid = session
        .openid
        .ok_or_else(|| AppError::WechatApi("WeChat did not return an openid".to_string()))?;

    // Step 2-3: Look up or create the user.
    // The mutex lock is scoped so it is not held across any `.await` point.
    let (user, token) = {
        let conn = pool.conn();

        // Try to find an existing user by openid.
        let user = conn
            .query_row(
                "SELECT id, openid, nickname, avatar_url, created_at \
                 FROM users WHERE openid = ?1",
                rusqlite::params![&openid],
                |row| {
                    Ok(User {
                        id: row.get(0)?,
                        openid: row.get(1)?,
                        nickname: row.get(2)?,
                        avatar_url: row.get(3)?,
                        created_at: row.get(4)?,
                    })
                },
            )
            .ok();

        let user = match user {
            Some(u) => u,
            None => {
                // Insert a new user with just the openid.
                conn.execute(
                    "INSERT INTO users (openid) VALUES (?1)",
                    rusqlite::params![&openid],
                )?;

                let id = conn.last_insert_rowid();

                // Read back the full row to get defaults (nickname, avatar_url, created_at).
                conn.query_row(
                    "SELECT id, openid, nickname, avatar_url, created_at \
                     FROM users WHERE id = ?1",
                    rusqlite::params![id],
                    |row| {
                        Ok(User {
                            id: row.get(0)?,
                            openid: row.get(1)?,
                            nickname: row.get(2)?,
                            avatar_url: row.get(3)?,
                            created_at: row.get(4)?,
                        })
                    },
                )?
            }
        };

        // Step 4: Sign a JWT.
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub: user.id.to_string(),
            iat: now,
            exp: now + 30 * 24 * 3600, // 30 days
        };

        let token = encode(
            &Header::new(jsonwebtoken::Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
        )?;

        (user, token)
    };

    Ok(LoginResponse { token, user })
}
