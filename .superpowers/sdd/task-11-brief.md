# Task 11: AI 配置 + 聊天 API

**Goal:** AI 配置 CRUD + AI 聊天 API（接收用户问题，查询项目进度上下文，调 LLM 返回回答）。

**Files:**
- Create: `backend/src/db/ai_config.rs` — AI 配置查询
- Create: `backend/src/service/ai.rs` — LLM 调用（OpenAI / Anthropic）
- Create: `backend/src/api/ai.rs` — HTTP handlers
- Modify: `backend/src/db/mod.rs` — 添加 `pub mod ai_config;`
- Modify: `backend/src/api/mod.rs` — 注册 AI 路由
- Modify: `backend/src/config.rs` — 添加 `encrypt_key` 字段

**API 路由：**
```
GET    /api/ai/config              — 获取当前用户 AI 配置
PUT    /api/ai/config              — 更新 AI 配置
POST   /api/ai/config/test         — 测试 LLM 连接
POST   /api/projects/:pid/ai/chat  — AI 聊天（带项目上下文）
```

**AI Chat 请求/响应：**
```
POST /api/projects/:pid/ai/chat
Body: { "messages": [{ "role": "user", "content": "闭水试验要注意什么？" }] }
Response: { "reply": "闭水试验需要做满48小时...", "model": "gpt-4o-mini" }
```

**service/ai.rs 核心逻辑：**
1. 查项目进度（当前阶段、已完成/未完成任务、面积、合同类型、有无监理）
2. 查 AI 配置（provider, api_base, api_key, model）
3. 拼 system prompt：
```
你是一个专业的装修顾问助手，根据用户装修项目的当前进度回答装修相关问题。
请用中文回答，语气友好、通俗易懂。

当前项目信息：
- 项目名称：万科城3栋
- 面积：89m²
- 装修方式：半包
- 是否有监理：是
- 当前阶段：#4 瓦工/防水（进行中）
- 已完成任务：确认铺贴方案
- 未完成任务：选购瓷砖、购买地漏门槛石
```
4. 根据 provider 调用对应 API：
   - `openai-compatible` → POST {api_base}/chat/completions (OpenAI 格式)
   - `anthropic` → POST {api_base}/messages (Anthropic Messages API)
5. 解析返回内容，返回 reply

**注意：**
- API key 先简单存储（不做加密，v2 再加 AES）
- `reqwest::Client` 需要用 `json!` 宏构造请求体
- 请求超时设为 60 秒
- 错误处理：LLM 调用失败返回 502

**config.rs 需要添加：**
```rust
pub encrypt_key: String,  // AI config API key 加密
// 从 ENCRYPT_KEY 环境变量读取
```

Work from: `d:\Code\SelfCode\zhuangxiu`
