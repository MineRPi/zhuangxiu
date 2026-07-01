# Task 3 Report: WeChat Login API

## Status: DONE

## Changes Made

### New Files Created
1. **`backend/src/wechat/client.rs`** — WeChat Mini Program `code2session` API client using `reqwest`. Exchanges login code for openid. Returns `Code2SessionResponse` struct.

2. **`backend/src/service/auth.rs`** — Business logic for WeChat login:
   - Calls `code2session` to get openid
   - Looks up existing user by openid, creates new user if not found
   - Signs JWT (HS256) with 30-day expiry using `jsonwebtoken`
   - Returns `LoginResponse { token, user }`

3. **`backend/src/api/auth.rs`** — `POST /api/auth/login` handler. Accepts `{ "code": "..." }` request body, calls service layer, returns `LoginResponse` JSON.

4. **`backend/src/extractors.rs`** — `AuthUser` extractor implementing `FromRequestParts<S>`:
   - Extracts JWT from `Authorization: Bearer <token>` header
   - Validates token with HS256 using config's `jwt_secret`
   - Returns `AuthUser { user_id }` on success, `401 Unauthorized` on failure

### Modified Files
5. **`backend/src/error.rs`** — Added `WechatApi(String)` variant (maps to 502 Bad Gateway), added `From<reqwest::Error>` impl.

6. **`backend/src/wechat/mod.rs`** — Added `pub mod client;`

7. **`backend/src/service/mod.rs`** — Added `pub mod auth;`

8. **`backend/src/api/mod.rs`** — Added `pub mod auth;` and registered `.route("/api/auth/login", post(auth::login))`

9. **`backend/src/main.rs`** — Added `mod extractors;`

## `cargo check` Result
Compilation succeeded with warnings only (unused structs/variants from future tasks — expected).

## Key Design Decisions
- Service layer is async (calls async WeChat API) but DB operations are sync (rusqlite `MutexGuard`) — lock is scoped to avoid holding across `.await`
- JWT claims use standard `sub` (user_id as string), `iat`, `exp` fields
- No `async-trait` crate dependency added — uses `#[axum::async_trait]` re-exported by axum
- New users are created with just their openid; `nickname` and `avatar_url` default to empty strings
