# Task 12: AI 聊天页 + 个人设置 + 自定义 tabBar

**Goal:** AI 聊天界面、个人设置页（含 AI 配置表单）、自定义 tabBar（根据 AI 状态显示/隐藏）。

**Files:**
- Modify: `miniprogram/pages/ai/index.wxml/wxss/js/json` — AI 聊天页
- Modify: `miniprogram/pages/profile/index.wxml/wxss/js/json` — 个人设置页
- Create: `miniprogram/custom-tab-bar/index.js` — 自定义 tabBar
- Create: `miniprogram/custom-tab-bar/index.json`

**API 接口：**
```
GET  /api/ai/config              → { provider, api_base, api_key, model, enabled }
PUT  /api/ai/config              → { provider, api_base, api_key, model, enabled }
POST /api/ai/config/test         → { ok: true/false, message: "..." }
POST /api/projects/:pid/ai/chat  → { reply: "...", model: "..." }
```

---

### AI 聊天页 (pages/ai/index)

**UI 状态：**
1. 未登录 → 提示 "请先登录"
2. 已登录未配置 AI → 引导提示 "🔧 请先在「我的」页面中配置 AI 密钥"
3. 已登录+已配置 → 聊天界面

**聊天界面：**
- 顶部显示当前项目选择（picker 选择项目）
- 消息列表（用户消息靠右，AI 回复靠左）
- 底部输入框 + 发送按钮
- 快捷提问按钮（3 个：当前阶段注意事项、该准备什么材料、常见坑）

**JS 逻辑：**
```javascript
const api = require('../../utils/api');
const STORAGE_KEY_PREFIX = 'ai_chat_';

Page({
  data: {
    configured: false,
    projects: [],
    currentProjectId: null,
    messages: [],
    inputText: '',
    loading: false,
    quickQuestions: [
      '当前阶段要注意什么？',
      '这个阶段需要准备什么材料？',
      '这个阶段有哪些常见坑？',
    ],
  },

  onShow() {
    this.checkConfig();
    this.loadProjects();
    this.loadMessages();
  },

  checkConfig() {
    const config = wx.getStorageSync('ai_config');
    this.setData({ configured: config?.enabled });
  },

  async loadProjects() {
    try {
      const projects = await api.get('/projects');
      this.setData({ projects });
      if (projects.length > 0 && !this.data.currentProjectId) {
        this.setData({ currentProjectId: projects[0].id });
      }
    } catch (e) { /* ignore */ }
  },

  loadMessages() {
    // 从本地存储读取聊天记录
    const key = STORAGE_KEY_PREFIX + (this.data.currentProjectId || '');
    const messages = wx.getStorageSync(key) || [];
    this.setData({ messages });
  },

  saveMessages(messages) {
    const key = STORAGE_KEY_PREFIX + (this.data.currentProjectId || '');
    wx.setStorageSync(key, messages.slice(-100));  // 最多保留 100 条
  },

  async sendMessage() {
    const text = this.data.inputText.trim();
    if (!text || !this.data.currentProjectId) return;

    const newMsg = { role: 'user', content: text, time: Date.now() };
    const messages = [...this.data.messages, newMsg];
    this.setData({ messages, inputText: '', loading: true });

    try {
      const result = await api.post(`/projects/${this.data.currentProjectId}/ai/chat`, {
        messages: messages.map(m => ({ role: m.role, content: m.content })),
      });
      const aiMsg = { role: 'assistant', content: result.reply, time: Date.now() };
      const allMsgs = [...messages, aiMsg];
      this.setData({ messages: allMsgs, loading: false });
      this.saveMessages(allMsgs);
    } catch (e) {
      wx.showToast({ title: e.message, icon: 'none' });
      this.setData({ loading: false });
    }
  },

  onProjectChange(e) {
    // 保存当前对话，切换到新项目
    this.saveMessages(this.data.messages);
    this.setData({ currentProjectId: this.data.projects[e.detail.value].id });
    this.loadMessages();
  },

  clearHistory() {
    wx.showModal({
      title: '确认',
      content: '清除所有聊天记录？',
      success: (res) => {
        if (res.confirm) {
          const key = STORAGE_KEY_PREFIX + (this.data.currentProjectId || '');
          wx.removeStorageSync(key);
          this.setData({ messages: [] });
        }
      },
    });
  },
});
```

**WXML 结构：**
未配置状态 → 引导提示
已配置状态 → 项目选择器 + 消息列表 + 快捷提问 + 输入区

---

### 个人设置页 (pages/profile/index)

**内容：**
1. 用户信息展示（头像 + 昵称）
2. 项目列表入口（"我的项目 (N个)" → 跳转首页）
3. AI 配置区块（仅当已登录显示）：
   - 开关（enabled/disabled）
   - Provider 选择：openai-compatible / anthropic
   - API 地址输入
   - API Key 输入（password 类型）
   - 模型名输入
   - [测试连接] 按钮
   - [保存] 按钮
4. 关于信息

**JS 逻辑：**
```javascript
const api = require('../../utils/api');

Page({
  data: {
    user: null,
    projectCount: 0,
    provider: 'openai-compatible',
    apiBase: '',
    apiKey: '',
    model: 'gpt-4o-mini',
    enabled: false,
    testing: false,
  },

  onShow() {
    this.setData({ user: wx.getStorageSync('user') });
    this.loadConfig();
    this.loadProjectCount();
  },

  async loadConfig() {
    try {
      const cfg = await api.get('/ai/config');
      this.setData({
        provider: cfg.provider || 'openai-compatible',
        apiBase: cfg.api_base || '',
        apiKey: cfg.api_key || '',
        model: cfg.model || 'gpt-4o-mini',
        enabled: cfg.enabled || false,
      });
      wx.setStorageSync('ai_config', cfg);
    } catch (e) { /* not configured yet */ }
  },

  async saveConfig() {
    try {
      const cfg = await api.put('/ai/config', {
        provider: this.data.provider,
        api_base: this.data.apiBase,
        api_key: this.data.apiKey,
        model: this.data.model,
        enabled: this.data.enabled,
      });
      wx.setStorageSync('ai_config', cfg);
      wx.showToast({ title: '保存成功' });
    } catch (e) {
      wx.showToast({ title: e.message, icon: 'none' });
    }
  },

  async testConnection() {
    this.setData({ testing: true });
    try {
      const result = await api.post('/ai/config/test');
      wx.showToast({ title: result.ok ? '连接成功！' : '失败: ' + result.message, icon: result.ok ? 'success' : 'none' });
    } catch (e) {
      wx.showToast({ title: e.message, icon: 'none' });
    } finally {
      this.setData({ testing: false });
    }
  },

  logout() {
    wx.removeStorageSync('token');
    wx.removeStorageSync('user');
    wx.reLaunch({ url: '/pages/index/index' });
  },
});
```

---

### 自定义 tabBar (custom-tab-bar)

参考微信小程序自定义 tabBar 文档。需要：

**custom-tab-bar/index.json：**
```json
{ "component": true, "usingComponents": {} }
```

**custom-tab-bar/index.js：**
```javascript
Component({
  data: {
    selected: 0,
    list: [
      { pagePath: '/pages/index/index', text: '首页', iconPath: 'home.png', selectedIconPath: 'home-active.png' },
      // AI tab 动态添加
      { pagePath: '/pages/profile/index', text: '我的', iconPath: 'profile.png', selectedIconPath: 'profile-active.png' },
    ],
    showAi: false,
  },

  attached() {
    const aiConfig = wx.getStorageSync('ai_config');
    if (aiConfig?.enabled) {
      this.setData({
        showAi: true,
        list: [
          { pagePath: '/pages/index/index', text: '首页', iconPath: '/images/tab/home.png', selectedIconPath: '/images/tab/home-active.png' },
          { pagePath: '/pages/ai/index', text: 'AI助手', iconPath: '/images/tab/ai.png', selectedIconPath: '/images/tab/ai-active.png' },
          { pagePath: '/pages/profile/index', text: '我的', iconPath: '/images/tab/profile.png', selectedIconPath: '/images/tab/profile-active.png' },
        ],
      });
    }
  },

  methods: {
    switchTab(e) {
      const data = e.currentTarget.dataset;
      if (this.data.selected === data.index) return;
      wx.switchTab({ url: data.path });
    },
  },
});
```

**需要创建 tab 图标：** 简单起见，用纯文本或 unicode 图标替代图片，或者创建简单 SVG 图标。

**app.json 需要配置：**
```json
{
  "tabBar": {
    "custom": true,
    "list": [
      { "pagePath": "pages/index/index", "text": "首页" },
      { "pagePath": "pages/profile/index", "text": "我的" }
    ]
  }
}
```

Work from: `d:\Code\SelfCode\zhuangxiu`
