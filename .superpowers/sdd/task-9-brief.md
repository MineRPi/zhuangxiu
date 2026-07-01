# Task 9: 项目时间线页

**Goal:** 项目详情页，展示 9 个装修阶段的纵向时间轴，每个阶段显示状态、进度、时长。

**Files:**
- Modify: `miniprogram/pages/project/index.wxml`
- Modify: `miniprogram/pages/project/index.wxss`
- Modify: `miniprogram/pages/project/index.js`
- Modify: `miniprogram/pages/project/index.json`

**API 接口：**
```
GET /api/projects/:id/stages
Response: [
  {
    "id": 1, "sort_order": 1, "name": "前期设计与准备",
    "duration_min": 3, "duration_max": 7, "description": "...",
    "progress": "completed",
    "completed_count": 5, "total_count": 5
  },
  {
    "id": 2, "sort_order": 2, "name": "拆改",
    "duration_min": 3, "duration_max": 7, "description": "...",
    "progress": "in_progress",
    "completed_count": 2, "total_count": 5
  },
  ...  // 共 9 个阶段
]
```

**注意：** Response 中 stage 字段（id, name, duration_min, etc.）使用了 `#[serde(flatten)]`，所以和 progress/completed_count/total_count 在同一层。

**页面设计：**

顶部区域：
- 项目名称 + 装修方式标签 + 有监理标签

时间线（纵向）：
- 每个阶段一行，左侧有状态图标
- ✅ 绿色 — completed
- 🟢 绿色圆点 — in_progress (当前阶段)
- ⏳ 灰色 — pending
- 阶段名称 + 时长区间（如 "水电改造 5-10天"）
- 进度条 + 百分比（仅当前和已完成阶段显示）
- 点击进入阶段详情

**JS 逻辑：**
```javascript
const api = require('../../utils/api');

Page({
  data: {
    project: null,
    stages: [],
    loading: true,
  },

  onLoad(options) {
    this.projectId = options.id;
    this.load();
  },

  onShow() { this.load(); },

  async load() {
    this.setData({ loading: true });
    try {
      const project = await api.get(`/projects/${this.projectId}`);
      const stages = await api.get(`/projects/${this.projectId}/stages`);
      this.setData({ project, stages, loading: false });
    } catch (e) {
      wx.showToast({ title: e.message, icon: 'none' });
      this.setData({ loading: false });
    }
  },

  goToStage(e) {
    const sid = e.currentTarget.dataset.sid;
    wx.navigateTo({ url: `/pages/stage/index?pid=${this.projectId}&sid=${sid}` });
  },

  getStatusIcon(status) {
    return { completed: '✅', in_progress: '🟢', pending: '⏳', skipped: '⏭️' }[status] || '⏳';
  },
});
```

**WXML 结构参考：**
```html
<view class="page">
  <view wx:if="{{loading}}">加载中...</view>
  <view wx:else>
    <view class="project-info">
      <text class="project-name">{{project.name}}</text>
      <text class="tag">{{project.contract_type === 'half' ? '半包' : '全包'}}</text>
      <text wx:if="{{project.has_supervisor}}" class="tag supervisor">有监理</text>
      <text class="area">{{project.area}}m²</text>
    </view>

    <view class="timeline">
      <view class="stage-item" wx:for="{{stages}}" wx:key="id"
            data-sid="{{item.sort_order}}" bindtap="goToStage">
        <view class="stage-icon">{{getStatusIcon(item.progress)}}</view>
        <view class="stage-content">
          <view class="stage-header">
            <text class="stage-name">{{item.name}}</text>
            <text class="stage-duration">{{item.duration_min}}-{{item.duration_max}}天</text>
            <text class="stage-pct">{{item.total_count > 0 ? Math.round(item.completed_count/item.total_count*100) : 0}}%</text>
          </view>
          <view wx:if="{{item.total_count > 0}}" class="progress-bar">
            <view class="progress-fill {{item.progress}}" style="width:{{item.total_count > 0 ? (item.completed_count/item.total_count*100) : 0}}%"></view>
          </view>
        </view>
      </view>
    </view>
  </view>
</view>
```

**WXSS 参考：**
```css
.page { padding: 30rpx; min-height: 100vh; background: #f5f5f5; }
.project-info { background: #fff; border-radius: 16rpx; padding: 30rpx; margin-bottom: 30rpx; display: flex; align-items: center; gap: 12rpx; flex-wrap: wrap; }
.project-name { font-size: 36rpx; font-weight: bold; flex: 1; }
.tag { font-size: 22rpx; padding: 4rpx 16rpx; border-radius: 8rpx; background: #e8f5e9; color: #2e7d32; }
.tag.supervisor { background: #e3f2fd; color: #1565c0; }

.timeline { padding-left: 20rpx; }
.stage-item { display: flex; align-items: flex-start; margin-bottom: 30rpx; position: relative; }
.stage-icon { font-size: 32rpx; width: 50rpx; text-align: center; }
.stage-content { flex: 1; background: #fff; border-radius: 12rpx; padding: 24rpx; margin-left: 20rpx; box-shadow: 0 2rpx 8rpx rgba(0,0,0,0.04); }
.stage-header { display: flex; align-items: center; gap: 12rpx; margin-bottom: 12rpx; }
.stage-name { font-size: 28rpx; font-weight: bold; flex: 1; }
.stage-duration { font-size: 22rpx; color: #999; }
.stage-pct { font-size: 24rpx; color: #07c160; }
.progress-bar { height: 8rpx; background: #e0e0e0; border-radius: 4rpx; overflow: hidden; }
.progress-fill { height: 100%; border-radius: 4rpx; }
.progress-fill.completed { background: #07c160; }
.progress-fill.in_progress { background: #ff9800; }
```

Work from: `d:\Code\SelfCode\zhuangxiu`
