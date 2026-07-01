# 装修进度监控小程序 — 设计文档

> 日期：2026-06-29
> 状态：已定稿，待评审

---

## 1. 概述

为小户型普通住宅装修小白设计的装修进度监控工具，以微信小程序（前端）+ Rust 后端的方式运行。用户可以在每个装修环节清楚知道：**业主该干什么**、**装修公司该干什么**、**监理（可选）该干什么**，并根据时间推进收到提醒。

### 核心目标

- 小白用户无需装修经验，按清单执行即可
- 半包/全包两种模式适配不同的责任划分
- 支持有/无监理两种场景
- 预留 AI 顾问能力（用户自配 API Key）

---

## 2. 技术架构

```
┌──────────────────────┐      ┌──────────────────────────────┐
│   微信小程序 (前端)    │      │   Rust 后端服务               │
│                      │      │                              │
│  原生 WXML/WXSS/JS   │ HTTP │  ┌────────────────────────┐  │
│  自定义 tabBar        │◄────►│  │  Axum HTTP Server      │  │
│  本地存储聊天记录      │      │  │  (REST API + JWT)      │  │
│  订阅消息接收         │      │  └────────┬───────────────┘  │
│                      │      │           │                  │
│                      │      │  ┌────────▼───────────────┐  │
│                      │      │  │  Service Layer          │  │
│                      │      │  │  ├─ auth (微信登录)     │  │
│                      │      │  │  ├─ project (项目管理)  │  │
│                      │      │  │  ├─ stage (阶段管理)    │  │
│                      │      │  │  ├─ task (任务进度)     │  │
│                      │      │  │  ├─ notification (推送) │  │
│                      │      │  │  └─ ai (AI 代理)       │  │
│                      │      │  └────────┬───────────────┘  │
│                      │      │           │                  │
│                      │      │  ┌────────▼───────────────┐  │
│                      │      │  │  SQLite (rusqlite)     │  │
│                      │      │  │  单文件数据库           │  │
│                      │      │  └────────────────────────┘  │
│                      │      │                              │
│                      │      │  ┌────────────────────────┐  │
│                      │      │  │  Scheduler             │  │
│                      │      │  │  tokio-cron-scheduler  │  │
│                      │      │  │  定时检查 → 推送订阅消息 │  │
│                      │      │  └────────────────────────┘  │
│                      │      │                              │
│                      │      │  依赖: reqwest / serde       │
│                      │      │        tracing / dotenv      │
│                      │      └──────────────────────────────┘
```

## 3. 技术栈

| 组件 | 选型 | 理由 |
|------|------|------|
| Web 框架 | **Axum** | Rust 主流框架，tokio 原生 |
| 数据库 | **SQLite** (rusqlie) | 单文件，零运维，小范围用户足够 |
| 定时任务 | **tokio-cron-scheduler** | 轻量，支持持久化 |
| 微信 API | **reqwest** | Rust 标准 HTTP 客户端 |
| 序列化 | **serde** / **serde_json** | Rust 标配 |
| 认证 | **JWT** (jsonwebtoken) | 无状态鉴权 |
| 配置 | **dotenv** + 环境变量 | |
| 日志 | **tracing** | Axum 原生集成 |

## 4. 目录结构

```
zhuangxiu/
├── backend/
│   ├── Cargo.toml
│   ├── .env.example
│   ├── src/
│   │   ├── main.rs              # 入口，启动服务
│   │   ├── config.rs            # 配置管理
│   │   ├── error.rs             # 统一错误处理
│   │   ├── db/
│   │   │   ├── mod.rs
│   │   │   ├── migrate.rs       # 建表迁移
│   │   │   ├── models.rs        # 数据模型 struct
│   │   │   ├── project.rs       # 项目 CRUD
│   │   │   ├── stage.rs         # 阶段查询
│   │   │   ├── task.rs          # 任务进度
│   │   │   └── ai_config.rs     # AI 配置
│   │   ├── api/
│   │   │   ├── mod.rs           # 路由注册
│   │   │   ├── auth.rs          # 微信登录
│   │   │   ├── project.rs       # 项目管理
│   │   │   ├── stage.rs         # 阶段 + 任务
│   │   │   ├── ai.rs            # AI 聊天
│   │   │   └── notification.rs  # 订阅管理
│   │   ├── service/
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs          # 微信 code2session
│   │   │   ├── ai.rs            # LLM 调用（OpenAI / Anthropic）
│   │   │   └── scheduler.rs     # 定时提醒调度
│   │   └── wechat/
│   │       ├── mod.rs
│   │       └── client.rs        # 微信 API 封装
├── miniprogram/
│   ├── app.json
│   ├── app.wxss
│   ├── project.config.json
│   ├── pages/
│   │   ├── index/               # 首页：项目列表
│   │   ├── project/             # 项目详情：时间线
│   │   ├── stage/               # 阶段详情：checklist
│   │   ├── create/              # 新建项目
│   │   ├── ai/                  # AI 助手（可选 tab）
│   │   └── profile/             # 我的 + AI 配置
│   ├── components/
│   │   ├── stage-card/          # 阶段卡片组件
│   │   ├── task-item/           # 任务项组件
│   │   └── progress-bar/        # 进度条组件
│   ├── utils/
│   │   ├── api.js               # HTTP 请求封装
│   │   ├── auth.js              # 登录逻辑
│   │   └── storage.js           # 本地存储
│   └── custom-tab-bar/          # 自定义 tabBar
└── docs/
    └── superpowers/specs/
```

## 5. 数据模型

### 5.1 users — 微信用户

```sql
CREATE TABLE users (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    openid      TEXT NOT NULL UNIQUE,
    nickname    TEXT NOT NULL DEFAULT '',
    avatar_url  TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### 5.2 projects — 装修项目

```sql
CREATE TABLE projects (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id         INTEGER NOT NULL REFERENCES users(id),
    name            TEXT NOT NULL,              -- 如"万科城3栋"
    address         TEXT NOT NULL DEFAULT '',
    area            REAL NOT NULL DEFAULT 0,    -- 面积 m²
    contract_type   TEXT NOT NULL CHECK(contract_type IN ('half', 'full')),
    has_supervisor  INTEGER NOT NULL DEFAULT 0, -- 0/1
    status          TEXT NOT NULL DEFAULT 'ongoing'
                    CHECK(status IN ('preparing', 'ongoing', 'paused', 'completed')),
    start_date      TEXT,                       -- 实际开工日期
    sort_order      INTEGER NOT NULL DEFAULT 0,
    remark          TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### 5.3 stages — 装修阶段（系统预置）

```sql
CREATE TABLE stages (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    sort_order   INTEGER NOT NULL UNIQUE,
    name         TEXT NOT NULL,
    duration_min INTEGER NOT NULL,  -- 最短天数
    duration_max INTEGER NOT NULL,  -- 最长天数
    description  TEXT NOT NULL DEFAULT ''
);
```

预置 9 个阶段数据见附录 A。

### 5.4 stage_tasks — 阶段任务清单（系统预置）

```sql
CREATE TABLE stage_tasks (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    stage_id      INTEGER NOT NULL REFERENCES stages(id),
    role          TEXT NOT NULL CHECK(role IN ('owner', 'company', 'supervisor')),
    content       TEXT NOT NULL,              -- 任务描述
    contract_type TEXT NOT NULL DEFAULT 'all'
                  CHECK(contract_type IN ('all', 'half_only', 'full_only')),
    sort_order    INTEGER NOT NULL DEFAULT 0
);
```

完整任务清单数据见附录 B。

### 5.5 project_stages — 项目阶段进度

```sql
CREATE TABLE project_stages (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id   INTEGER NOT NULL REFERENCES projects(id),
    stage_id     INTEGER NOT NULL REFERENCES stages(id),
    status       TEXT NOT NULL DEFAULT 'pending'
                 CHECK(status IN ('pending', 'active', 'completed')),
    planned_start TEXT,
    actual_start  TEXT,
    actual_end    TEXT,
    UNIQUE(project_id, stage_id)
);
```

### 5.6 task_progress — 任务完成记录

```sql
CREATE TABLE task_progress (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    task_id    INTEGER NOT NULL REFERENCES stage_tasks(id),
    is_done    INTEGER NOT NULL DEFAULT 0,
    done_at    TEXT,
    UNIQUE(project_id, task_id)
);
```

### 5.7 ai_configs — AI 配置

```sql
CREATE TABLE ai_configs (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id   INTEGER NOT NULL UNIQUE REFERENCES users(id),
    provider  TEXT NOT NULL DEFAULT 'disable'
              CHECK(provider IN ('disable', 'openai-compatible', 'anthropic')),
    api_base  TEXT NOT NULL DEFAULT '',    -- 如 https://api.openai.com/v1
    api_key   TEXT NOT NULL DEFAULT '',    -- AES 加密存储
    model     TEXT NOT NULL DEFAULT '',
    enabled   INTEGER NOT NULL DEFAULT 0,  -- 0/1
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### 5.8 实体关系图

```
User (1) ──── (N) Project (1) ──── (N) ProjectStage (N) ──── (1) Stage
                    │                                             │
                    │                                        StageTask (系统预置)
                    │                                             │
                    └─── (N) TaskProgress ───────── (1) ───────────┘

User (1) ──── (1) AiConfig
```

---

## 6. API 设计

### 6.1 认证

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/auth/login` | 微信 code → JWT token |

请求：
```json
{"code": "微信wx.login返回的code"}
```
响应：
```json
{"token": "jwt...", "user": {"id": 1, "nickname": "...", "avatar_url": "..."}}
```

### 6.2 项目

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/projects` | 获取用户所有项目列表 |
| POST | `/api/projects` | 创建新项目 |
| GET | `/api/projects/:id` | 项目详情 + 当前阶段 |
| PUT | `/api/projects/:id` | 更新项目信息 |
| DELETE | `/api/projects/:id` | 删除项目 |

POST 请求体：
```json
{
  "name": "万科城3栋",
  "address": "...",
  "area": 89,
  "contract_type": "half",
  "has_supervisor": true,
  "start_date": "2026-07-01"
}
```

### 6.3 阶段 & 任务

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/projects/:pid/stages` | 所有阶段及进度（时间线） |
| GET | `/api/projects/:pid/stages/:sid` | 阶段详情 + 三方 checklist + 完成状态 |
| PUT | `/api/projects/:pid/stages/:sid` | 更新阶段状态（开始/完成） |
| PUT | `/api/projects/:pid/tasks/:tid` | 勾选/取消任务（toggle） |

### 6.4 AI

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/projects/:pid/ai/chat` | 发送问题 → 获取 AI 回答 |
| GET | `/api/ai/config` | 获取当前用户 AI 配置 |
| PUT | `/api/ai/config` | 更新 AI 配置 |
| POST | `/api/ai/config/test` | 测试 API 连接 |

AI Chat 请求：
```json
{
  "messages": [
    {"role": "user", "content": "闭水试验要注意什么？"},
    {"role": "assistant", "content": "闭水试验需要做满48小时..."},
    {"role": "user", "content": "那做的时候要去楼下看着吗？"}
  ]
}
```

> **注意**：后端不存聊天记录，前端需要在每次请求时发送完整的对话历史（`messages` 数组）。
> 后端自动在第 0 位注入项目进度上下文作为 `system` 消息。

AI Chat 响应（v1 非流式）：
```json
{
  "reply": "最好能每隔2小时去楼下检查一次...",
  "used_model": "gpt-4o-mini"
}
```

### 6.5 推送通知

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/subscribe` | 注册订阅消息（存储用户订阅关系） |
| GET | `/api/notifications` | 历史通知记录（本地也存一份） |

---

---

## 7. 核心模块时序图

### 7.1 微信登录流程

```text
┌─────┐    ┌──────────┐    ┌─────────┐    ┌──────────┐    ┌──────────┐
│ 用户 │    │ 小程序前端 │    │ API层   │    │ AuthService│   │ 微信服务器 │
└──┬──┘    └─────┬────┘    └────┬────┘    └─────┬────┘    └─────┬────┘
   │             │              │               │              │
   │  点击登录    │              │               │              │
   │────────────>│              │               │              │
   │             │ wx.login()   │               │              │
   │             │─────────────>│               │              │
   │             │   {code}     │               │              │
   │             │ POST /auth/login              │              │
   │             │─────────────>│               │              │
   │             │              │ auth::login() │              │
   │             │              │──────────────>│              │
   │             │              │               │ code2session │
   │             │              │               │─────────────>│
   │             │              │               │              │
   │             │              │               │{openid, sk}  │
   │             │              │               │<─────────────│
   │             │              │               │              │
   │             │              │               │ 查/建用户    │
   │             │              │               │───> DB ──>   │
   │             │              │               │<── user <──  │
   │             │              │               │              │
   │             │              │  {token,user}  │              │
   │             │              │<──────────────│              │
   │             │ 存 token     │               │              │
   │             │<─────────────│               │              │
   │   登录成功   │              │               │              │
   │<────────────│              │               │              │
```

### 7.2 创建项目 + 阶段自动初始化

```text
┌─────┐    ┌──────────┐    ┌─────────┐    ┌─────────────┐   ┌──────┐
│ 用户 │    │ 小程序前端 │    │ API层   │    │ ProjectService│  │  DB  │
└──┬──┘    └─────┬────┘    └────┬────┘    └──────┬──────┘   └──┬───┘
   │             │              │               │             │
   │ 新建项目表单 │              │               │             │
   │ name/area/type/supervisor  │               │             │
   │────────────>│              │               │             │
   │             │ POST /api/projects           │             │
   │             │─────────────>│               │             │
   │             │              │ create()      │             │
   │             │              │──────────────>│             │
   │             │              │               │             │
   │             │              │               │ BEGIN TX    │
   │             │              │               │ ───────────>│
   │             │              │               │             │
   │             │              │               │ INSERT project
   │             │              │               │ ───────────>│
   │             │              │               │ project_id  │
   │             │              │               │ <───────────│
   │             │              │               │             │
   │             │              │               │ ┌─ 循环9次 ─┐│
   │             │              │               │ │INSERT     ││
   │             │              │               │ │ project_   ││
   │             │              │               │ │ stages    ││
   │             │              │               │ └───────────┘│
   │             │              │               │             │
   │             │              │               │ COMMIT      │
   │             │              │               │ ───────────>│
   │             │              │               │             │
   │             │              │               │ 查询全阶段  │
   │             │              │               │ ───────────>│
   │             │              │               │ <───────────│
   │             │              │               │             │
   │             │              │ {project +    │             │
   │             │              │  9 stages}    │             │
   │             │              │<──────────────│             │
   │             │ 跳转时间线页  │               │             │
   │             │<─────────────│               │             │
   │ 看到时间线   │              │               │             │
   │<────────────│              │               │             │
```

> 创建时自动生成 9 条 `project_stages`（status=`pending`），任务清单通过 JOIN 按需查询。

### 7.3 任务勾选 → 阶段进度更新

```text
┌─────┐    ┌──────────┐    ┌─────────┐    ┌──────────┐   ┌────────────┐
│ 用户 │    │ 小程序前端 │    │ API层   │    │TaskService│   │     DB     │
└──┬──┘    └─────┬────┘    └────┬────┘    └────┬─────┘   └──────┬─────┘
   │             │              │               │               │
   │ 勾选任务     │              │               │               │
   │────────────>│              │               │               │
   │             │ PUT /api/projects/:pid/tasks/:tid            │
   │             │─────────────>│               │               │
   │             │              │ toggle()      │               │
   │             │              │──────────────>│               │
   │             │              │               │               │
   │             │              │               │ SELECT task_progress
   │             │              │               │──────────────>│
   │             │              │               │ 存在? UPDATE  │
   │             │              │               │ 不存在? INSERT│
   │             │              │               │<──────────────│
   │             │              │               │               │
   │             │              │               │ 统计阶段完成率│
   │             │              │               │──────────────>│
   │             │              │               │<──────────────│
   │             │              │               │               │
   │             │              │               │ 计算总进度     │
   │             │              │               │──────────────>│
   │             │              │               │<──────────────│
   │             │              │               │               │
   │             │              │ {is_done,     │               │
   │             │              │  stage_percent, total_percent}│
   │             │              │<──────────────│               │
   │             │ 更新 checkbox + 进度条      │               │
   │             │<─────────────│               │               │
   │ 看到勾选状态 │              │               │               │
   │<────────────│              │               │               │
```

### 7.4 AI 聊天（上下文注入 + LLM 调用）

```text
┌─────┐    ┌──────────┐    ┌─────────┐    ┌─────────┐   ┌──────────┐
│ 用户 │    │ 小程序前端 │    │ API层   │    │AIService │   │ LLM API  │
└──┬──┘    └─────┬────┘    └────┬────┘    └────┬─────┘   └────┬─────┘
   │             │              │               │             │
   │ 输入问题     │              │               │             │
   │────────────>│              │               │             │
   │             │ POST /api/projects/:pid/ai/chat            │
   │  (messages[])│─────────────>│              │             │
   │             │              │ chat()        │             │
   │             │              │──────────────>│             │
   │             │              │               │             │
   │             │              │               │ 查项目进度   │
   │             │              │               │──> DB ──>   │
   │             │              │               │<── ctx <──  │
   │             │              │               │             │
   │             │              │               │ 查询 AI 配置 │
   │             │              │               │──> DB ──>   │
   │             │              │               │<── cfg <──  │
   │             │              │               │             │
   │             │              │               │ ┌─ 拼接 ──┐ │
   │             │              │               │ │System:   │ │
   │             │              │               │ │当前项目.. │ │
   │             │              │               │ │Messages: │ │
   │             │              │               │ │(from前端) │ │
   │             │              │               │ └─────────┘ │
   │             │              │               │             │
   │             │              │               │ 调 LLM API  │
   │             │              │               │─────────────>│
   │             │              │               │     reply    │
   │             │              │               │<─────────────│
   │             │              │               │             │
   │             │              │  {reply}      │             │
   │             │              │<──────────────│             │
   │             │ 显示回答     │               │             │
   │             │<─────────────│               │             │
   │ 看到 AI 回答│              │               │             │
   │<────────────│              │               │             │
```

> **关键设计决策**：聊天历史由前端维护（`wx.getStorageSync`），每次请求发全量 `messages[]`。后端只负责：查进度 → 拼上下文 → 调 LLM → 返回答。不存记录，无隐私合规问题。

## 8. 小程序页面设计

### 8.1 页面路由

```
/
├─ pages/index/index           # 首页：项目列表
├─ pages/project/index         # 项目详情：时间线
├─ pages/stage/index           # 阶段详情：三方 checklist
├─ pages/create/index          # 新建/编辑项目
├─ pages/ai/index              # AI 助手（条件显示）
└─ pages/profile/index         # 我的 + AI 配置
```

### 8.2 自定义 tabBar

- **状态 1：未配置 AI** → `[首页] [我的]`
- **状态 2：已配置 AI** → `[首页] [AI助手] [我的]`

通过 `custom-tab-bar/index.js` 中读取本地存储的 AI 配置状态动态控制。

### 9.3 页面交互说明

**首页（项目列表）**：
- 每个项目卡片显示：名称、面积、合同类型、当前阶段名称、进度百分比
- 点击进入项目详情，下滑刷新
- 空状态显示引导："点击下方按钮创建你的第一个装修项目"
- 右上角 "+" 按钮进入新建项目页

**项目详情（时间线）**：
- 纵向时间轴展示 9 个阶段
- 每个阶段显示：名称、时长区间、状态（✅/🟢/⏳）
- 当前阶段显示进度条和百分比
- 点击阶段卡片进入详情
- 底部"开始下一阶段"按钮（当前阶段完成后可触发）

**阶段详情（三方 checklist）**：
- 分三个区块：业主 / 装修公司 / 监理
- 每项任务前有 checkbox
- 根据 `contract_type` 过滤（半包/全包/通用）
- 没有监理时隐藏监理区块
- 每个区块头部显示完成计数："3项未完成"
- 底部显示"💡 小贴士"

**AI 助手**：
- 未配置 API 时显示引导页："🔧 请先在「我的 → AI 配置」中设置 API 密钥"
- 已配置时显示聊天界面
- 消息按时间排列，新消息在底部自动滚屏
- 快捷提问按钮：当前阶段常见问题
- 聊天记录存 `wx.getStorageSync`，不经过后端

**我的（设置）**：
- 微信用户信息展示
- 项目列表入口
- AI 配置表单（provider / api_base / api_key / model）
- 测试连接按钮

---

## 9. AI 集成设计

### 9.1 上下文拼接

当用户向 AI 提问时，后端自动在消息前注入项目进度上下文：

```
System:
你是一个专业的装修顾问助手，根据用户装修项目的当前进度回答装修相关的问题。
请用中文回答，语气友好、通俗易懂。

当前项目信息：
- 项目名称：万科城3栋
- 户型面积：89m²
- 装修方式：半包
- 是否有监理：是
- 当前阶段：#4 瓦工/防水
- 阶段状态：进行中（已进行 2 天）
- 本阶段预计时长：7-15天
- 本阶段已完成任务：确认铺贴方案、选购瓷砖
- 本阶段未完成任务：购买地漏门槛石、通知物业做闭水试验
- 上一阶段已完成的阶段：前期设计与准备、拆改、水电改造
- 下一阶段：木工
```

### 9.2 支持的 Provider

| provider | API 格式 | 示例服务 |
|----------|---------|---------|
| `openai-compatible` | OpenAI Chat Completions API | OpenAI / DeepSeek / 通义千问 / 硅基流动 / Groq |
| `anthropic` | Anthropic Messages API | Claude (Opus / Sonnet / Haiku) |

### 9.3 流式输出（v2 规划）

v1 使用非流式请求，等待完整回复后返回。v2 改为 SSE（Server-Sent Events）流式输出，用户体验更好。

### 9.4 安全

- API Key 在服务端使用 AES-256 加密存储
- 解密后仅驻留在内存中，不写日志
- 每次请求从 DB 读取，请求完成后立即丢弃

---

## 10. 通知推送设计

### 10.1 技术方案

使用微信小程序 **订阅消息**（SubscribeMessage）：

1. 用户在小程序中主动订阅某个阶段的提醒（一次性订阅）
2. 后端定时任务检查：当前阶段是否即将超时、下一阶段是否该开始了
3. 条件触发 → 调用微信 `wx.sendUniformMessage` 发送订阅消息

### 10.2 提醒场景

| 触发时机 | 提醒内容 | 接收者 |
|----------|---------|--------|
| 阶段开始第一天 | "📋 #4 瓦工/防水开始了！本周记得去选好瓷砖。" | 业主 |
| 阶段进行到 70% 时间 | "⚠️ 墙面工程已过半，记得提前预约下一阶段木工师傅" | 业主 |
| 阶段超出最长工期未完成 | "⏰ 水电改造已超过建议工期，建议和施工方确认进度" | 业主 |
| 有监理的项目关键节点 | "👁 请监理验收防水质量" | 业主+监理 |
| 半包业主需要采购 | "🛒 该买瓷砖和地漏了！清单：XXX" | 业主 |

### 10.3 通知数据表

```sql
CREATE TABLE notification_logs (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id    INTEGER NOT NULL REFERENCES users(id),
    project_id INTEGER NOT NULL REFERENCES projects(id),
    stage_id   INTEGER REFERENCES stages(id),
    event_type TEXT NOT NULL,   -- 'stage_start' / 'stage_warning' / 'stage_overdue' / 'purchase_reminder'
    content    TEXT NOT NULL,
    sent_at    TEXT NOT NULL DEFAULT (datetime('now')),
    msg_id     TEXT           -- 微信消息 ID
);
```

### 10.4 定时任务配置（v1 基础版）

使用 `tokio-cron-scheduler`：
- 每天上午 09:00 检查一次所有活跃项目
- 检查逻辑：
  1. 当前阶段是否刚刚开始 → 发送开始提醒
  2. 当前阶段的已用时间是否超过 `duration_min` → 发送进度提醒
  3. 当前阶段的已用时间是否超过 `duration_max` → 发送超时提醒
  4. 当前阶段是否接近完成 → 预提醒下一阶段准备工作

---

## 11. 实施阶段划分

### Phase 1: MVP（估算 2-3 周）

**后端（1-1.5 周）：**
- 项目初始化：Axum + SQLite + 路由框架搭建
- 数据库建表 + 预置 seed 数据（9 个阶段 + 任务清单）
- 微信登录 API
- 项目 CRUD API
- 阶段列表 + 进度 API
- 任务 toggle API

**前端（1-1.5 周）：**
- 微信小程序项目初始化
- 自定义 tabBar
- 首页：项目列表
- 新建项目页
- 项目时间线页
- 阶段 checklist 页
- 微信登录对接

### Phase 2: AI + 通知（+1 周）

- AI 配置页面 + API
- AI 聊天页面 + 后端上下文拼接
- 微信订阅消息对接
- 定时提醒调度服务

### Phase 3: 打磨（+1 周）

- 装修小贴士完善
- 错误处理与边界情况
- 性能优化
- 部署文档

---

## 12. 部署方案

### 服务器要求

| 配置 | 说明 |
|------|------|
| 类型 | 轻量云服务器（阿里云/腾讯云） |
| 规格 | 1核 2GB 起 |
| 存储 | 20GB SSD |
| 带宽 | 1Mbps |
| 月费 | ~49元 |
| OS | Ubuntu 22.04 / Debian 12 |

### 部署流程

1. 本地编译 Rust → 单二进制文件
2. SCP/rsync 传到服务器
3. 配置 systemd 服务（自动重启）
4. Nginx 反向代理 + SSL（Let's Encrypt）
5. 微信小程序后台配置合法域名

### 数据库备份

- 每日 crontab 备份 SQLite 文件到对象存储（如阿里云 OSS）
- 保留最近 7 天备份

---

## 附录 A：9 个装修阶段

| # | 阶段名称 | 最短(天) | 最长(天) | 说明 |
|---|----------|---------|---------|------|
| 1 | 前期设计与准备 | 3 | 7 | 量房、设计方案、物业手续、确定预算 |
| 2 | 拆改 | 3 | 7 | 墙体拆除、铲墙皮、垃圾清运 |
| 3 | 水电改造 | 5 | 10 | 布线布管、水路改造、强弱电 |
| 4 | 瓦工/防水 | 7 | 15 | 防水施工、闭水试验、贴砖、找平 |
| 5 | 木工 | 5 | 10 | 吊顶、背景墙、窗帘盒 |
| 6 | 油漆/墙面 | 7 | 10 | 刮腻子、打磨、刷乳胶漆 |
| 7 | 安装阶段 | 5 | 10 | 灯具、开关插座、洁具、门、地板 |
| 8 | 软装/开荒保洁 | 5 | 7 | 家具进场、窗帘安装、深度保洁 |
| 9 | 竣工验收 | 1 | 3 | 全面验收、整改、结算尾款 |

## 附录 B：阶段任务清单

> 以下标注说明：
> - `[all]` — 半包/全包均适用
> - `[half]` — 仅半包适用
> - `[full]` — 仅全包适用
> - `[sup]` — 有监理时适用

### 阶段1：前期设计与准备

**👤 业主**
1. [all] 确定装修预算总额和风格方向
2. [all] 对比至少 2-3 家装修公司/工长报价
3. [all] 实地量房，确认平面设计方案
4. [all] 办理物业装修手续，缴纳装修押金
5. [half] 自行购买好强弱电箱、临时马桶
6. [all] 确认是否聘请第三方监理

**🏢 装修公司**
1. [all] 提供详细设计方案和施工图纸
2. [all] 出具详细报价单（含材料品牌、型号、数量）
3. [all] 办理施工备案（如需）
4. [half] 列出业主自购材料清单及进场时间表
5. [all] 与业主确认施工合同条款

**👁 监理** [sup]
1. 审核报价单，检查漏项和重复收费
2. 审核施工合同条款
3. 确认施工图纸完整性

**💡 温馨提示**
- 🏠 全屋定制的话，提前和设计师确认对接流程——量尺、复尺、安装各阶段谁来配合，避免后期柜子装不上
- 💰 装修押金一般 2000-5000 元，保存好收据，完工后记得退
- 📋 半包的话，让装修公司列清楚"业主自购清单"——品牌、型号、数量、最晚进场时间，照着买不出错
- 🤝 多找几家报价对比，别只看总价，要看单价和项目明细

---

### 阶段2：拆改

**👤 业主**
1. [all] 确认拆改方案（哪些墙要拆）
2. [all] 确认垃圾清运方式
3. [all] 与邻居打招呼（提前告知可能会有噪音）

**🏢 装修公司**
1. [all] 进行墙体拆除
2. [all] 铲除原有墙面/顶面基层
3. [all] 垃圾装袋并清运到指定堆放点
4. [all] 新砌墙体施工（如需）
5. [all] 门洞尺寸确认

**👁 监理** [sup]
1. 确认拆除范围是否与图纸一致
2. 检查新砌墙体质量（垂直度、灰缝饱满度）

**💡 温馨提示**
- ⛔ 承重墙、剪力墙、梁柱绝对不要动！不确定哪堵是承重墙就问物业要结构图
- 🗑️ 垃圾清运费提前问清楚，有的小区指定清运队，价格可能差好几倍
- 🔌 拆改前先把地漏、下水口用盖子堵死，建筑垃圾掉进去后面很麻烦
- 📏 新砌墙体挂钢丝网再抹灰，不然以后会开裂

---

### 阶段3：水电改造

**👤 业主**
1. [all] 确认开关插座位置和数量
2. [all] 确认灯位布局和双控需求
3. [all] 确认热水器位置和管路走向
4. [half] 购买强弱电箱、空开、漏保
5. [half] 购买水管、电线、线管等材料

**🏢 装修公司**
1. [all] 墙面/地面开槽
2. [all] 布设线管、穿线
3. [all] 布设水管（冷热水分明）
4. [all] 强弱电分离施工
5. [all] 安装强弱电箱、空开
6. [all] 水路打压测试（打压 0.8-1.0MPa，保持30分钟）

**👁 监理** [sup]
1. 检查水电材料品牌是否与合同一致
2. 监督打压测试过程并确认合格
3. 检查强弱电间距是否达标（>30cm）
4. 验收水电并拍照存档（日后维修参考）

**💡 温馨提示**
- 🔌 插座宁可多不要少！厨房台面至少留 4 个带开关插座，沙发两侧、马桶旁都要留
- 📸 水电封槽前一定拍照+视频存档！以后打孔安装照着看，不然打穿水管线管就糟了
- 🚰 水管走顶比走墙好，多花一两千但漏水了不用砸地板，吊顶一拆就能修
- 🤝 强弱电交叉处包锡纸屏蔽，不然电视网络信号会有干扰
- 🚿 前置过滤器在总进水处装一个，保护全屋用水设备

---

### 阶段4：瓦工/防水

**👤 业主**
1. [half] 选购瓷砖（墙砖+地砖）并确认到货时间
2. [all] 确认铺贴方案（对缝、通铺等）
3. [half] 购买地漏、门槛石、窗台石
4. [all] 确认淋浴区隔断方式

**🏢 装修公司**
1. [all] 卫生间/阳台/厨房防水施工
2. [all] 闭水试验（至少 48 小时）
3. [all] 墙砖铺贴
4. [all] 地砖铺贴（含找坡）
5. [all] 门槛石安装
6. [half] 包立管、砌管井

**👁 监理** [sup]
1. 检查防水涂刷高度和遍数
2. 闭水试验 48 小时后去楼下检查是否漏水
3. 验收瓷砖铺贴质量（空鼓率、平整度、缝隙均匀）

**💡 温馨提示**
- 🌊 闭水试验一定要做满 48 小时！蓄水深度 20mm 以上，去楼下邻居家确认不漏再贴砖，顺便留个电话方便沟通
- 📐 瓷砖留缝至少 2mm，有地暖的话留 3mm，不然热胀冷缩容易崩瓷
- 🚿 卫生间地砖要选防滑的，淋浴区做拉槽处理下水更快
- 📦 瓷砖收货时开箱检查色差和破损，不同批次的瓷砖有色差，一次买够别补货
- 🧴 墙压地比地压墙好，水不会顺着墙缝往下渗

---

### 阶段5：木工

**👤 业主**
1. [all] 确认吊顶方案和造型
2. [all] 确认窗帘盒位置和宽度
3. [half] 购买石膏板、龙骨等材料（如半包自购）

**🏢 装修公司**
1. [all] 吊顶龙骨安装
2. [all] 石膏板封板
3. [all] 窗帘盒制作
4. [all] 背景墙造型（如需）

**👁 监理** [sup]
1. 检查龙骨间距和固定方式
2. 检查石膏板接缝处理
3. 确认吊顶水平度

**💡 温馨提示**
- 🪟 全屋定制的话，测量要在瓦工贴完砖之后进行，这时候尺寸才准，先初测出方案，瓷砖贴完再复测下单
- 🔩 吊顶石膏板要用防锈螺丝，螺丝头点防锈漆，不然后期会生锈泛黄
- 🧱 有中央空调/新风的话，木工阶段要留好检修口位置
- 📏 窗帘盒宽度要提前确认——罗马杆还是轨道？单层还是双层？

---

### 阶段6：油漆/墙面

**👤 业主**
1. [all] 确认墙面颜色和乳胶漆品牌
2. [half] 购买乳胶漆、腻子粉（如半包自购）
3. [all] 确认是否做艺术漆/墙布

**🏢 装修公司**
1. [all] 刮腻子（至少 2-3 遍）
2. [all] 墙面打磨
3. [all] 刷底漆（1遍）
4. [all] 刷面漆（2遍）
5. [all] 阴阳角处理

**👁 监理** [sup]
1. 检查腻子打磨后的平整度（2米靠尺）
2. 检查乳胶漆涂刷均匀度、有无流挂
3. 检查阴阳角垂直度

**💡 温馨提示**
- 🌬️ 每一遍腻子必须干透了再刮下一遍！一般夏天 1-2 天，冬天 3-5 天，不然后期大面积开裂
- 🛡️ 刷乳胶漆前把地板、门窗、柜子用保护膜包好，不然后期清理到崩溃
- 🎨 色卡和小面积试色差别很大，最好在墙上刷一块看看效果再决定
- 🪟 底漆一定要刷！能防潮、防泛碱、增加面漆附着力，别省这几百块

---

### 阶段7：安装阶段

**👤 业主**
1. [half] 购买灯具、开关面板、插座
2. [half] 购买洁具（马桶、花洒、浴室柜）
3. [half] 购买木门、踢脚线
4. [half] 购买地板

---

### 阶段6：油漆/墙面

**👤 业主**
1. [all] 确认墙面颜色和乳胶漆品牌
2. [half] 购买乳胶漆、腻子粉（如半包自购）
3. [all] 确认是否做艺术漆/墙布

**🏢 装修公司**
1. [all] 刮腻子（至少 2-3 遍）
2. [all] 墙面打磨
3. [all] 刷底漆（1遍）
4. [all] 刷面漆（2遍）
5. [all] 阴阳角处理

**👁 监理** [sup]
1. 检查腻子打磨后的平整度（2米靠尺）
2. 检查乳胶漆涂刷均匀度、有无流挂
3. 检查阴阳角垂直度

---

### 阶段7：安装阶段

**👤 业主**
1. [half] 购买灯具、开关面板、插座
2. [half] 购买洁具（马桶、花洒、浴室柜）
3. [half] 购买木门、踢脚线
4. [half] 购买地板
5. [all] 预约各个安装师傅的时间

**🏢 装修公司**
1. [all] 安装开关插座面板
2. [all] 安装灯具
3. [all] 安装洁具（马桶、花洒、浴室柜）
4. [all] 安装木门、门套
5. [all] 铺装地板
6. [all] 安装踢脚线
7. [all] 安装厨房/卫生间集成吊顶

**👁 监理** [sup]
1. 检查开关插座通电情况
2. 检查洁具安装稳固性和密封性
3. 检查地板铺装平整度和伸缩缝预留

**💡 温馨提示**
- 🪵 安装地板前确认地面找平是否达标（2米靠尺缝隙<3mm），不然地板踩上去会咯吱响
- 🚽 洁具装完立刻试水！马桶冲水、下水通畅度、角阀漏水都要试，趁师傅还在好整改
- 🚪 安装顺序有讲究：先装吊顶→橱柜→木门→地板→踢脚线→开关插座→灯具→洁具，搞反了可能返工
- ⏰ 各个安装师傅要提前 3-5 天预约，旺季可能要等一星期

---

### 阶段8：软装/开荒保洁

**👤 业主**
1. [all] 购买家具（沙发、床、餐桌椅、衣柜等）
2. [all] 购买窗帘、百叶窗
3. [all] 购买家电（冰箱、洗衣机、空调等）
4. [all] 预约开荒保洁
5. [all] 家具进场和摆放

**🏢 装修公司**
1. [all] 开荒保洁（或配合业主保洁）
2. [all] 安装剩余五金件

**👁 监理** [sup]
1. 检查安装有无磕碰和损坏

**💡 温馨提示**
- 🧹 开荒保洁建议找专业的（大概 300-600 元），窗户缝隙、吊顶上面的灰自己搞不干净
- 🛋️ 家具进场先装大件（沙发、床）再装小件（茶几、边几），装的时候注意别磕到墙面和地板
- 🌬️ 新家具进场后多通风，最好放 1-2 周再入住，特别是定制柜子的房间

---

### 阶段9：竣工验收

**👤 业主**
1. [all] 全面检查所有施工项目
2. [all] 检查所有电器和灯具功能
3. [all] 检查水路（各水龙头出水正常、无漏水）
4. [all] 检查门窗开合是否顺畅
5. [all] 确认结算尾款

**🏢 装修公司**
1. [all] 列出整改清单并承诺整改时间
2. [all] 提供装修质保卡或保修单
3. [all] 结算尾款并开具发票

**👁 监理** [sup]
1. 出具最终验收报告
2. 审核整改项是否全部完成
3. 确认质保条款和保修期限

**💡 温馨提示**
- 💵 装修合同里一般留 3%-5% 的质保金，等入住 1-3 个月确认没问题再付尾款
- 📁 保留好所有票据、保修卡、合同——水电路图照片存手机里，以后维修要用
- 📋 验收时拿个清单逐项打勾，别走马观花看一遍就签字了
- 🔧 小问题（墙面裂缝、开关不灵）入住后 1-2 个月集中整改一次，因为有些问题是使用后才暴露的
- 🎉 装修完了！记得去物业退装修押金（2000-5000 元不等）

---

## 附录 C：微信订阅消息模板

需要在微信公众平台申请以下订阅消息模板：

| 模板场景 | 模板内容示例 | 订阅时机 |
|----------|-------------|----------|
| 阶段开始 | 您的装修项目「xxx」已进入「阶段名称」阶段 | 项目创建时 |
| 阶段提醒 | 您当前「阶段名称」已进行 X 天，请关注进度 | 阶段激活时 |
| 采购提醒 | 您需要采购：xxx（材料清单） | 阶段开始时 |
| 验收提醒 | 「阶段名称」已完成，请安排验收 | 阶段完成时 |

---

## 附录 D：AI 模型推荐

| 服务商 | 推荐模型 | 特点 | API 兼容 |
|--------|---------|------|---------|
| DeepSeek | deepseek-chat | 性价比极高，中文好 | OpenAI 兼容 |
| OpenAI | gpt-4o-mini | 速度快，综合能力强 | OpenAI |
| Anthropic | claude-3-haiku-20240307 | 快速便宜，中文好 | Anthropic |
| 通义千问 | qwen-turbo | 国内速度快，免费额度高 | OpenAI 兼容 |
| 硅基流动 | 多种开源模型 | 注册送额度 | OpenAI 兼容 |
