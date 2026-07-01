# Task 8: 新建项目页

**Goal:** 实现新建装修项目表单页面，提交后创建项目并跳转到项目详情。

**Files:**
- Modify: `miniprogram/pages/create/index.wxml`
- Modify: `miniprogram/pages/create/index.wxss`
- Modify: `miniprogram/pages/create/index.js`
- Modify: `miniprogram/pages/create/index.json`

**API:**
```
POST /api/projects
Body: { "name": "...", "address": "...", "area": 89, "contract_type": "half", "has_supervisor": true, "start_date": "2026-07-01" }
Response: { "id": 1, "name": "...", ... }  // Project object
```

**表单字段：**
- 项目名称 (必填) — input
- 地址 — input
- 面积 (m²) — input type digit
- 装修方式 — picker: 半包 / 全包
- 是否有监理 — switch
- 开工日期 — date picker
- 提交按钮

**逻辑（index.js）：**
```javascript
const api = require('../../utils/api');
Page({
  data: {
    name: '', address: '', area: '',
    contractType: 'half',
    contractTypeIndex: 0,
    contractTypes: ['半包', '全包'],
    hasSupervisor: false,
    startDate: '',
    submitting: false,
  },
  onNameInput(e) { this.setData({ name: e.detail.value }); },
  // ... 类似的其他输入处理
  onContractTypeChange(e) {
    const idx = e.detail.value;
    this.setData({ contractTypeIndex: idx, contractType: idx === 0 ? 'half' : 'full' });
  },
  async submit() {
    if (!this.data.name.trim()) { wx.showToast({ title: '请输入项目名称', icon: 'none' }); return; }
    this.setData({ submitting: true });
    try {
      const project = await api.post('/projects', {
        name: this.data.name.trim(),
        address: this.data.address,
        area: parseFloat(this.data.area) || 0,
        contract_type: this.data.contractType,
        has_supervisor: this.data.hasSupervisor,
        start_date: this.data.startDate || undefined,
      });
      wx.showToast({ title: '创建成功' });
      wx.redirectTo({ url: `/pages/project/index?id=${project.id}` });
    } catch (e) {
      wx.showToast({ title: e.message || '创建失败', icon: 'none' });
    } finally {
      this.setData({ submitting: false });
    }
  },
});
```

Work from: `d:\Code\SelfCode\zhuangxiu`
