# Task 10: 阶段 Checklist 页

**Goal:** 阶段详情页，显示三方任务清单（业主/公司/监理），支持勾选/取消任务，显示温馨提示。

**Files:**
- Modify: `miniprogram/pages/stage/index.wxml`
- Modify: `miniprogram/pages/stage/index.wxss`
- Modify: `miniprogram/pages/stage/index.js`
- Modify: `miniprogram/pages/stage/index.json`

**API 接口：**
```
GET /api/projects/:pid/stages/:sid
Response: {
  "id": 4, "sort_order": 4, "name": "瓦工/防水",
  "duration_min": 7, "duration_max": 15, "description": "防水施工...",
  "progress": "in_progress",
  "owner_tasks": [
    { "id": 41, "stage_id": 4, "role": "owner", "content": "选购瓷砖并确认到货时间", "contract_type": "half_only", "sort_order": 1, "is_done": 1, "done_at": "2026-07-02 10:00:00" },
    { "id": 42, "stage_id": 4, "role": "owner", "content": "确认铺贴方案", "contract_type": "all", "sort_order": 2, "is_done": 0, "done_at": null }
  ],
  "company_tasks": [ ... ],
  "supervisor_tasks": [ ... ],
  "completed_count": 3,
  "total_count": 8
}
```

**注意：** 使用了 `#[serde(flatten)]`，所以 stage 字段（id, name, duration_min...）和 progress/task lists 在同一层。

```
PUT /api/projects/:pid/tasks/:tid
Response: { "is_done": true/false }  (toggle 后新状态)
```

**页面设计：**

顶部：
- 阶段名称 + 进度（如 "瓦工/防水 7-15天"）
- 整体进度条

三个区块（按 role 分组）：
- 👤 **你要做的** (owner)
- 🏢 **装修公司要做的** (company)  
- 👁 **监理要做的** (supervisor) — 仅在 has_supervisor=true 时显示

每个区块：
- 标题 + 完成计数（如 "3项未完成"）
- 任务列表，每个任务带 checkbox
- checkbox 点击 → 调 API toggle → 更新 UI

底部：
- 💡 温馨提示区域（静态文案，从 JS data 中读取）

**JS 关键逻辑：**
```javascript
const api = require('../../utils/api');

const TIPS = {
  1: '🏠 全屋定制提前和设计师确认对接流程...',
  2: '⛔ 承重墙、剪力墙绝对不要动...',
  // ... 每个阶段的温馨提示
};

Page({
  data: { stage: null, loading: true, tips: '', statusText: '' },

  onLoad(options) {
    this.pid = options.pid;
    this.sid = options.sid;
    this.load();
  },

  async load() {
    this.setData({ loading: true });
    try {
      const stage = await api.get(`/projects/${this.pid}/stages/${this.sid}`);
      const statusText = { pending: '待开始', in_progress: '进行中', completed: '已完成', skipped: '已跳过' };
      this.setData({
        stage, loading: false,
        tips: TIPS[this.sid] || '',
        statusText: statusText[stage.progress] || '',
      });
    } catch (e) {
      wx.showToast({ title: e.message, icon: 'none' });
      this.setData({ loading: false });
    }
  },

  async toggleTask(e) {
    const taskId = e.currentTarget.dataset.id;
    try {
      const result = await api.put(`/projects/${this.pid}/tasks/${taskId}`);
      // 更新本地状态（直接修改 data 中对应项的 is_done）
      const stage = { ...this.data.stage };
      for (const group of ['owner_tasks', 'company_tasks', 'supervisor_tasks']) {
        const tasks = stage[group] || [];
        const idx = tasks.findIndex(t => t.id == taskId);
        if (idx !== -1) {
          tasks[idx] = { ...tasks[idx], is_done: result.is_done ? 1 : 0 };
          break;
        }
      }
      // 重新计算 completed_count
      stage.completed_count = [...stage.owner_tasks, ...stage.company_tasks, ...(stage.supervisor_tasks || [])]
        .filter(t => t.is_done).length;
      this.setData({ stage });
    } catch (e) {
      wx.showToast({ title: e.message, icon: 'none' });
    }
  },
});
```

**温馨提示内容：**
在每个阶段的 JS 中内置温馨提示文本数组，用 this.sid 索引。参照设计文档 Appendix B 中每个阶段的 "💡 温馨提示" 内容。

Work from: `d:\Code\SelfCode\zhuangxiu`
