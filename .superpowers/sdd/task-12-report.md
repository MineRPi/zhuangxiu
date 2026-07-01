# Task 12 完成报告

## 修改的文件

### 1. `miniprogram/app.json`
- 添加了 `tabBar` 配置：`custom: true`，包含两个默认 tab（首页、我的）

### 2. `miniprogram/pages/ai/index.js` — AI 聊天页逻辑
- 三种 UI 状态：未登录、已登录未配置 AI、已登录已配置
- 项目选择器（picker）切换项目时保存/加载对应聊天记录
- 消息存储用 `ai_chat_{projectId}` 前缀的 localStorage key，最多保留 100 条
- 快捷提问按钮（3 个）
- POST `/api/projects/:pid/ai/chat` 发送完整消息历史
- "清除聊天记录"按钮

### 3. `miniprogram/pages/ai/index.wxml` — AI 聊天页模板
- 未登录提示、未配置提示、聊天界面三种状态
- 顶部项目选择器 + 清除按钮
- 消息列表（用户靠右、AI 靠左，显示时间）
- 快捷提问按钮组 + 底部输入区

### 4. `miniprogram/pages/ai/index.wxss` — AI 聊天页样式
- 气泡消息样式（用户绿色靠右、AI 白色靠左）
- 安全区域适配

### 5. `miniprogram/pages/profile/index.js` — 个人设置页逻辑
- 用户信息展示（从 `wx.getStorageSync('user')` 读取）
- AI 配置表单：provider 选择、API 地址、API Key（password 类型）、模型名、启用开关
- GET/PUT `/api/ai/config` 加载/保存配置
- POST `/api/ai/config/test` 测试连接
- "清除配置"按钮（清除本地 `ai_config`）
- "退出登录"按钮（清除 token 和 user）

### 6. `miniprogram/pages/profile/index.wxml` — 个人设置页模板
- 用户信息区、项目入口、AI 配置表单、关于信息、底部操作

### 7. `miniprogram/pages/profile/index.wxss` — 个人设置页样式
- 区块卡片式布局、表单样式、按钮组

## 新增的文件

### 8. `miniprogram/custom-tab-bar/index.js` — 自定义 tabBar 组件
- `attached()` 时检查 `wx.getStorageSync('ai_config')?.enabled`
- 启用时显示 3 个 tab：首页 🏠、AI 助手 🤖、我的 👤
- 禁用时显示 2 个 tab：首页 🏠、我的 👤
- 使用 emoji 替代图片图标
- 通过 `getCurrentPages()` 自动检测当前页面高亮

### 9. `miniprogram/custom-tab-bar/index.json` — 组件声明
- `{ "component": true, "usingComponents": {} }`

### 10. `miniprogram/custom-tab-bar/index.wxml` — tabBar 模板
- 循环渲染 tab 项，选中态高亮

### 11. `miniprogram/custom-tab-bar/index.wxss` — tabBar 样式
- flex 水平布局、选中态绿色高亮
- 安全区域适配
