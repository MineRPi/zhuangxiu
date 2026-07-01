# Task 6: 小程序脚手架 — Report

**Status:** Completed

## Files Created (30 files)

### Configuration
| File | Description |
|------|-------------|
| `miniprogram/app.json` | Mini Program config with 6 pages, green navigation bar, sitemap ref |
| `miniprogram/app.wxss` | Global styles (background, font-family, box-sizing) |
| `miniprogram/app.js` | App lifecycle — restores token from storage on launch |
| `miniprogram/project.config.json` | WeChat dev tools config (lib 3.7.0, urlCheck on) |
| `miniprogram/sitemap.json` | Allow all pages for search |

### Utilities
| File | Description |
|------|-------------|
| `miniprogram/utils/api.js` | `wx.request` wrapper with JWT token injection, 401 auto-redirect, unified error handling. Exports `get`, `post`, `put`, `del`. BASE_URL = `http://localhost:3000` |
| `miniprogram/utils/auth.js` | Auto-login: checks token, falls back to `wx.login` -> `POST /api/auth/login`, persists token |
| `miniprogram/utils/storage.js` | Sync storage wrapper: `get`, `set`, `remove`, `clear` with error handling |

### Pages (6 pages x 4 files each = 24 files)

| Page | Title | Features in skeleton |
|------|-------|---------------------|
| `pages/index/` | "装修进度管家" | onLoad, onShow hooks |
| `pages/project/` | "项目详情" | Accepts `?id=` param |
| `pages/stage/` | "施工阶段" | Accepts `?id=` param |
| `pages/create/` | "新建项目" | Basic skeleton |
| `pages/ai/` | "AI 助手" | Basic skeleton |
| `pages/profile/` | "个人设置" | Basic skeleton |

Each page has `index.wxml` (view + text), `index.wxss` (`.page { padding: 20rpx; }`), `index.js` (Page with data/onLoad skeleton), and `index.json` (navigationBarTitleText + empty usingComponents).

## Concerns

1. **`appid` placeholder** — `miniprogram/project.config.json` uses `"your-wechat-app-id"`; must be replaced with a real WeChat AppId before previewing or building.
2. **Backend dependency** — `utils/api.js` points to `http://localhost:3000` and `utils/auth.js` calls `POST /api/auth/login`. The backend must be running and implement that endpoint for login to work.
3. **No HTTPS in dev** — `urlCheck: true` in project.config.json plus `http://localhost` means dev tool will block requests unless "不校验合法域名" is toggled in the WeChat Dev Tools settings or `urlCheck` is set to `false`.
4. **No ES module syntax** — WeChat Mini Programs use CommonJS (`require`/`module.exports`), not ESM `import`/`export`. The scaffold follows this convention correctly.

## Report Path

`D:\Code\SelfCode\zhuangxiu\.superpowers\sdd\task-6-report.md`
