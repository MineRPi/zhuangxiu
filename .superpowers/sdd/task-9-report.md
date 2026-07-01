# Task 9: 项目时间线页 — Implementation Report

## Files Modified

All four files under `miniprogram/pages/project/`:

### `index.js`
- Fetches both `/projects/:id` (project info) and `/projects/:id/stages` (9 stages) on `onLoad` and `onShow`, using `Promise.all` for parallel loading.
- Stores `projectId` from options for use in navigation and reload.
- `goToStage(e)` navigates to `/pages/stage/index?pid=...&sid=...` with the stage's `sort_order`.
- `getStatusIcon(status)` maps `completed`/`in_progress`/`pending`/`skipped` to emoji icons.

### `index.wxml`
- **Loading state**: Shows centered "加载中..." when `loading` is true.
- **Project info header**: Name, contract type tag (`半包`/`全包`), supervisor badge, area.
- **Timeline list**: Iterates `stages`, each item showing:
  - Left-side status icon (emoji) on a vertical connector line.
  - Stage name + duration range (e.g. "5-10天").
  - Progress bar + percentage when `total_count > 0`; description text when no sub-tasks.
  - Tap handler bound with `data-sid` for stage detail navigation.
- Current (`in_progress`) stage highlighted with orange border.

### `index.wxss`
- Clean card-based timeline design with a vertical line (`::before`) connecting stage icons.
- Stage content cards are white with subtle shadow. `in_progress` cards get an orange border.
- Progress bar uses `transition` for smooth width animation, with green for completed and orange for in-progress.
- Consistent spacing, font sizes, and color palette matching the brief.

### `index.json`
- Navigation bar title changed from "项目详情" to "项目时间线".

## Key Design Decisions
- **Parallel API fetching**: Both project info and stages loaded simultaneously via `Promise.all` to minimize load time.
- **Vertical connector line**: CSS `::before` pseudo-element draws the timeline, keeping markup clean.
- **Status icon background**: Set to page background color so icons appear to sit *on* the line rather than obscuring it.
- **Edge cases**: Handles missing stages (`total_count === 0` shows description), loading errors (toast + stop loading), and contract type display.
