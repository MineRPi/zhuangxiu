# Task 3: 微信登录 API

**Goal:** 实现微信小程序登录，通过 code2session 换取 openid，签发 JWT token。

**Files:**
- Create: `backend/src/wechat/client.rs` — 微信 API 客户端（code2session）
- Create: `backend/src/service/auth.rs` — 登录业务逻辑 + JWT 签发
- Create: `backend/src/api/auth.rs` — `POST /api/auth/login` 路由
- Create: `backend/src/extractors.rs` — `AuthUser` JWT 提取器
- Modify: `backend/src/error.rs` — 添加 `WechatApi` variant
- Modify: `backend/src/api/mod.rs` — 注册 auth 路由
- Modify: `backend/src/wechat/mod.rs` — 暴露 `pub mod client;`

**Existing Interfaces:**
- `DbPool` — `pool.conn()` 返回 `MutexGuard<Connection>` (sync)
- `AppError` — 现有 `Unauthorized`, `NotFound`, `BadRequest`, `Internal` variant
- `Config` — 有 `jwt_secret`, `wechat_app_id`, `wechat_app_secret` 字段
- Router 使用 `Extension` 注入 `DbPool` 和 `Config`

**代码参考：**

wechat/client.rs:
```rust
use reqwest::Client as HttpClient;
use serde::Deserialize;
use crate::config::Config;
use crate::error::AppError;

#[derive(Deserialize)]
pub struct Code2SessionResponse {
    pub openid: Option<String>,
    pub session_key: Option<String>,
    pub errcode: Option<i64>,
    pub errmsg: Option<String>,
}

pub async fn code2session(config: &Config, code: &str) -> Result<Code2SessionResponse, AppError> {
    let url = format!(
        "https://api.weixin.qq.com/sns/jscode2session?appid={}&secret={}&js_code={}&grant_type=authorization_code",
        config.wechat_app_id, config.wechat_app_secret, code
    );
    let resp = HttpClient::new()
        .get(&url).send().await
        .map_err(|e| AppError::WechatApi(e.to_string()))?
        .json::<Code2SessionResponse>().await
        .map_err(|e| AppError::WechatApi(e.to_string()))?;
    if resp.openid.is_none() && resp.errcode.is_some() {
        return Err(AppError::WechatApi(format!("WeChat errcode:{} msg:{}",
            resp.errcode.unwrap_or(0), resp.errmsg.unwrap_or_default())));
    }
    Ok(resp)
}
```

service/auth.rs — 使用 `jsonwebtoken` 签发 JWT (HS256)，30 天有效期。
查用户表 openid 匹配，不存在则插入新用户。返回 (token, user)。

api/auth.rs — `POST /api/auth/login { "code": "..." }` → `{ "token": "...", "user": {...} }`

extractors.rs — `AuthUser` struct with `user_id: i64`，实现 `FromRequestParts<S>`，从 Authorization header 解析 JWT。

**error.rs 需添加：**
```rust
WechatApi(String),  // 502 Bad Gateway
```

**api/mod.rs 需注册：**
```rust
pub mod auth;
// 在 router() 中
.route("/api/auth/login", post(auth::login))
```

**Global Constraints:**
- 不引入 Diesel/SQLx ORM，使用 rusqlite 手写 SQL
- 所有 API 返回 JSON，统一错误格式 `{"error": "message"}`
- JWT 鉴权，token 有效期 30 天
- 工作目录：`d:\Code\SelfCode\zhuangxiu`
