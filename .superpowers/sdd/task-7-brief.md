# Task 7: 首页 - 项目列表

**Goal:** 实现首页，显示用户所有装修项目列表，支持自动登录、空状态引导、点击进入项目详情。

**Files:**
- Modify: `miniprogram/pages/index/index.wxml`
- Modify: `miniprogram/pages/index/index.wxss`
- Modify: `miniprogram/pages/index/index.js`
- Modify: `miniprogram/pages/index/index.json`

**API 接口：**
```
GET /api/projects
Response: [
  {
    "id": 1,
    "user_id": 1,
    "name": "万科城3栋",
    "address": "3栋2单元501",
    "area": 89.0,
    "contract_type": "half",
    "has_supervisor": 1,
    "status": "ongoing",
    "start_date": "2026-07-01",
    "sort_order": 0,
    "remark": "",
    "created_at": "2026-07-01 09:00:00",
    "current_stage": 4,
    "total_percent": 60.0
  }
]
```

**页面设计：**

首页结构：
1. 顶部 header："我的装修项目" + "+" 新建按钮
2. 加载中 → loading 状态
3. 空项目 → 引导创建
4. 项目列表 → 项目卡片列表

每个项目卡片：
- 名称（粗体）
- 标签：半包/全包 + 有监理（绿色徽章）
- 面积 + "当前：阶段名称"
- 进度条 + 百分比
- 点击卡片 → `wx.navigateTo({ url: '/pages/project/index?id=1' })`

**关键逻辑（index.js）：**
```javascript
const api = require('../../utils/api');
const auth = require('../../utils/auth');

Page({
  data: { projects: [], loading: true, user: null },

  onShow() {
    this.loadProjects();
    this.setData({ user: wx.getStorageSync('user') });
  },

  async loadProjects() {
    this.setData({ loading: true });
    try {
      await auth.checkLogin();  // 确保已登录
      const projects = await api.get('/projects');
      this.setData({ projects, loading: false });
    } catch (e) {
      wx.showToast({ title: e.message || '加载失败', icon: 'none' });
      this.setData({ loading: false });
    }
  },

  goToProject(e) {
    const id = e.currentTarget.dataset.id;
    wx.navigateTo({ url: `/pages/project/index?id=${id}` });
  },

  goToCreate() {
    wx.navigateTo({ url: '/pages/create/index' });
  },
});
```

**WXML 结构参考：**
```html
<view class="page">
  <view class="header">
    <text class="title">我的装修项目</text>
    <button class="add-btn" bindtap="goToCreate">+ 新建</button>
  </view>
  <view wx:if="{{loading}}" class="loading">加载中...</view>
  <view wx:elif="{{projects.length === 0}}" class="empty">
    <text>还没有装修项目</text>
    <text class="sub">点击下方按钮创建你的第一个装修项目</text>
    <button bindtap="goToCreate">创建项目</button>
  </view>
  <view wx:else class="project-list">
    <view class="project-card" wx:for="{{projects}}" wx:key="id"
          data-id="{{item.id}}" bindtap="goToProject">
      <view class="card-header">
        <text class="project-name">{{item.name}}</text>
        <text class="badge">{{item.contract_type === 'half' ? '半包' : '全包'}}</text>
        <text wx:if="{{item.has_supervisor}}" class="badge supervisor">有监理</text>
      </view>
      <view class="card-body">
        <text>{{item.area}}m²</text>
        <text>当前：阶段{{item.current_stage}}</text>
      </view>
      <view class="progress-bar">
        <view class="progress-fill" style="width: {{item.total_percent}}%"></view>
      </view>
      <text class="percent">{{item.total_percent}}%</text>
    </view>
  </view>
</view>
```

**WXSS 参考：**
```css
.page { padding: 30rpx; min-height: 100vh; background: #f5f5f5; }
.header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 30rpx; }
.title { font-size: 36rpx; font-weight: bold; }
.add-btn { background: #07c160; color: #fff; border: none; padding: 10rpx 30rpx; border-radius: 10rpx; font-size: 28rpx; }
.project-card { background: #fff; border-radius: 16rpx; padding: 30rpx; margin-bottom: 20rpx; box-shadow: 0 2rpx 12rpx rgba(0,0,0,0.06); }
.card-header { display: flex; align-items: center; gap: 12rpx; margin-bottom: 16rpx; }
.project-name { font-size: 32rpx; font-weight: bold; flex: 1; }
.badge { font-size: 22rpx; padding: 4rpx 16rpx; border-radius: 8rpx; background: #e8f5e9; color: #2e7d32; }
.badge.supervisor { background: #e3f2fd; color: #1565c0; }
.card-body { display: flex; align-items: center; gap: 16rpx; color: #666; font-size: 26rpx; margin-bottom: 20rpx; }
.progress-bar { height: 12rpx; background: #e0e0e0; border-radius: 6rpx; overflow: hidden; margin-bottom: 8rpx; }
.progress-fill { height: 100%; background: #07c160; border-radius: 6rpx; transition: width 0.3s; }
.percent { font-size: 24rpx; color: #999; text-align: right; }
.loading, .empty { text-align: center; padding: 200rpx 0; color: #999; }
```

**Global Constraints:**
- 使用 utils/api.js 封装的 HTTP 请求
- 使用 utils/auth.js 的 checkLogin 方法自动处理登录
- 工作目录：`d:\Code\SelfCode\zhuangxiu`
