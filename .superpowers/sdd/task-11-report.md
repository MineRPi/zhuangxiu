# Task 11: AI 配置 + 聊天 API — Report

## Status

Completed. All 4 API endpoints are implemented and compile cleanly.

## Changes

### Files modified
- **`backend/src/config.rs`** — Added `encrypt_key: String` field (read from `ENCRYPT_KEY` env var, defaults to `"change-me-in-production"`).
- **`backend/src/error.rs`** — Added `AppError::LlmApi(String)` variant (maps to HTTP 502 Bad Gateway).
- **`backend/src/db/mod.rs`** — Added `pub mod ai_config;`.
- **`backend/src/service/mod.rs`** — Added `pub mod ai;`.
- **`backend/src/api/mod.rs`** — Registered 4 new routes:
  - `GET /api/ai/config`
  - `PUT /api/ai/config`
  - `POST /api/ai/config/test`
  - `POST /api/projects/:pid/ai/chat`
- **`backend/src/db/models.rs`** — Added `ChatMessage`, `ChatRequest`, and `ChatResponse` structs.

### Files created
- **`backend/src/db/ai_config.rs`** — Implements `get_config` (returns `Option<AiConfig>`) and `upsert_config` (partial-update-aware create-or-update).
- **`backend/src/service/ai.rs`** — Implements `test_config` and `chat` functions routing to OpenAI-compatible (`/chat/completions`) or Anthropic (`/messages`) APIs based on the `provider` field.
- **`backend/src/api/ai.rs`** — HTTP handlers:
  - `get_config` — GET, returns user's AI config.
  - `upsert_config` — PUT, partial-update upsert.
  - `test_config` — POST, sends "hello" to the configured LLM.
  - `chat` — POST, loads project/stages/ai config inside a sync block (avoids holding MutexGuard across `.await`), builds a Chinese system prompt with project context, then calls the LLM.

## `cargo check` result

**PASS** — 0 errors, 5 warnings, all pre-existing:
- `encrypt_key` (intentionally unused, reserved for v2 encryption)
- `ProjectStage`, `TaskProgress`, `NotificationLog` (pre-existing model structs)
- `session_key` (pre-existing field in wechat client)

## Concerns

1. **`encrypt_key` is unused** — The field is added to `Config` and read from env as a placeholder; actual API-key encryption is deferred to a future task.
2. **API keys stored in plaintext** — The `ai_configs` table stores `api_key` as-is (no encryption). The task brief explicitly notes this is acceptable for v1.
3. **No rate limiting / token counting** — Not in scope for this task.
