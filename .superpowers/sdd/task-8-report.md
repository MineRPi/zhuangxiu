# Task 8: 新建项目页 — Report

## Summary
Implemented the "Create Project" form page for the renovation app. The page collects project details and submits them to the API, then redirects to the project detail page on success.

## Files Modified

### `miniprogram/pages/create/index.wxml`
Full form template with all required fields:
- Project name (required) — text input with required indicator
- Address — text input
- Area (m²) — digit input
- Decoration type — picker (`半包` / `全包`)
- Has supervisor — switch toggle
- Start date — date picker with placeholder fallback
- Submit button — with loading state and disabled binding

### `miniprogram/pages/create/index.wxss`
Form styling consistent with the existing app theme (white card on `#f5f5f5` background, `#07c160` primary green, 16rpx border-radius cards with shadow). Uses flexbox layout with right-aligned inputs and picker values matching the WeChat design pattern.

### `miniprogram/pages/create/index.js`
Complete page logic including:
- 6 data fields initialized (name, address, area, contractType/contractTypeIndex, hasSupervisor, startDate)
- Input handlers for each field type
- `submit()` async method that:
  - Validates project name (required)
  - POSTs to `/api/projects` via the shared API utility
  - Maps form values to API fields (`contract_type`, `has_supervisor`, `start_date`, `area` as float)
  - On success: shows toast and redirects to `/pages/project/index?id={id}`
  - On error: shows error toast with the error message
  - Manages `submitting` state to prevent double-submission

### `miniprogram/pages/create/index.json`
Already configured with `navigationBarTitleText: "新建项目"` — no changes needed.

## API Contract
POST `/api/projects`
- Body: `{ name, address, area, contract_type, has_supervisor, start_date }`
- Response: Project object with `{ id, name, ... }`
