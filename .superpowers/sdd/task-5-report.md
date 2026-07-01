# Task 5: Stage + Task API Report

## Status: Complete

## Files Created
- `backend/src/db/stage.rs` — Stage query functions (list_with_progress, detail, calculate_progress, update_status)
- `backend/src/db/task.rs` — Task toggle function (upsert pattern, flips is_done)
- `backend/src/api/stage.rs` — HTTP handlers (list, detail, update_status, toggle_task)

## Files Modified
- `backend/src/db/mod.rs` — Added `pub mod stage; pub mod task;`
- `backend/src/api/mod.rs` — Added `pub mod stage;` and 3 new routes (stages timeline, stage detail + status update, task toggle)
- `backend/src/api/projects.rs` — `list` and `get_one` now return `ProjectSummary` with `current_stage` and `total_percent`

## API Routes Added
| Method | Path | Handler | Description |
|--------|------|---------|-------------|
| GET | `/api/projects/:pid/stages` | `stage::list` | Stage timeline with progress counts |
| GET | `/api/projects/:pid/stages/:sid` | `stage::detail` | Stage detail with tasks grouped by role |
| PUT | `/api/projects/:pid/stages/:sid` | `stage::update_status` | Update stage status (pending/in_progress/completed/skipped) |
| PUT | `/api/projects/:pid/tasks/:tid` | `stage::toggle_task` | Toggle task completion |

## Key Implementation Details

### Stage Timeline (`list_with_progress`)
- JOINs stages + project_stages + subqueries for task counts
- Tasks filtered by contract_type: `WHERE (? = 'all' OR st.contract_type = 'all' OR st.contract_type = ?)`
- Returns `Vec<StageWithProgress>`

### Stage Detail (`detail`)
- Fetches all stage_tasks with LEFT JOIN on task_progress
- Groups by role into owner/company/supervisor Vecs
- Supervisor tasks cleared when `has_supervisor = 0`
- Returns `StageDetail`

### Task Toggle (`toggle`)
- Upsert: INSERT with is_done=1 if missing, otherwise flips 0<->1
- Updates done_at to current time when is_done=1, clears when 0

### Stage Status Update (`update_status`)
- Validated transitions: pending->in_progress, pending->skipped, in_progress->completed, in_progress->skipped
- completed is terminal (no outgoing transitions)
- Sets actual_start when in_progress, actual_end when completed/skipped

### Progress Calculation (`calculate_progress`)
- total_completed / total_all * 100.0 across all stages
- Division-by-zero guard (returns 0.0)
- current_stage = sort_order of stage with status='in_progress' (or 0 if none)

## Build Result
- `cargo check` passes with no new warnings
- Only pre-existing dead_code warnings for unused structs

## Concerns
- `list_with_progress` verifies ownership via `get_project_info` (n+1 query pattern — one lookup per stage list call). Acceptable for single-connection SQLite at expected concurrency.
- `calculate_progress` in `projects::list` loops over every project with a separate DB trip. If a user has many projects, this could be optimized with a batch query, but fine for current scale.

## Report
`d:\Code\SelfCode\zhuangxiu\.superpowers\sdd\task-5-report.md`
