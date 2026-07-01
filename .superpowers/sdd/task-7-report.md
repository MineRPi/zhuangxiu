# Task 7: 首页 - 项目列表 — Report

**Status:** Completed

## Files Changed

| File | Change |
|---|---|
| `miniprogram/pages/index/index.js` | Full rewrite: added page logic with `loadProjects`, `goToProject`, `goToCreate`; uses `auth.checkLogin()` and `api.get('/projects')`; handles loading/error states |
| `miniprogram/pages/index/index.wxml` | Full rewrite: three-view structure — loading spinner, empty-state guide with create button, and project card list with name/badges/area/progress bar |
| `miniprogram/pages/index/index.wxss` | Full rewrite: all styles matching the brief — header, cards, badges (半包/全包/有监理), progress bar, empty/loading states, button reset |
| `miniprogram/pages/index/index.json` | Unchanged (already has correct title "装修进度管家") |
| `miniprogram/utils/auth.js` | Added `checkLogin()` export — delegates to `login()` so `await auth.checkLogin()` works as referenced in the brief |

## Key Details

- **Loading state:** `wx:if="{{loading}}"` shows "加载中..." text
- **Empty state:** `wx:elif="{{projects.length === 0}}"` shows guide text and a "创建项目" button
- **Project list:** Cards iterate via `wx:for` with `wx:key="id"`, each card shows name, contract type badge (半包/全包), supervisor badge (有监理), area, current stage, progress bar with percentage
- **Tap handler:** `goToProject` reads `e.currentTarget.dataset.id` and navigates to `/pages/project/index?id={id}`
- **Auto-login:** Every `onShow` calls `auth.checkLogin()` which ensures a token exists before fetching projects
- **Error handling:** API errors show a toast with the error message; `loading` is set to `false` in both success and error paths

## Concerns

- `auth.checkLogin()` was referenced in the brief but didn't exist in `auth.js` — added now as a thin wrapper around the existing `login()`
- The "创建项目" button navigates to `/pages/create/index` which needs to be implemented in a future task
- The project detail page at `/pages/project/index` also needs to be implemented separately

## Report Path

`d:\Code\SelfCode\zhuangxiu\.superpowers\sdd\task-7-report.md`
