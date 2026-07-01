# Task 6: 小程序脚手架

**Goal:** 创建微信小程序项目基础结构：app 配置、HTTP 工具、登录逻辑、本地存储、空白页面骨架。

**Files:**
- Create: `miniprogram/app.json` — 小程序配置
- Create: `miniprogram/app.wxss` — 全局样式
- Create: `miniprogram/app.js` — 全局逻辑
- Create: `miniprogram/project.config.json` — 项目配置
- Create: `miniprogram/sitemap.json` — 搜索配置
- Create: `miniprogram/utils/api.js` — HTTP 请求封装
- Create: `miniprogram/utils/auth.js` — 微信登录
- Create: `miniprogram/utils/storage.js` — 本地存储
- Create: `miniprogram/pages/index/index.wxml/wxss/js/json` — 首页骨架
- Create: `miniprogram/pages/project/index.wxml/wxss/js/json` — 项目页骨架
- Create: `miniprogram/pages/stage/index.wxml/wxss/js/json` — 阶段页骨架
- Create: `miniprogram/pages/create/index.wxml/wxss/js/json` — 新建项目页骨架
- Create: `miniprogram/pages/ai/index.wxml/wxss/js/json` — AI 聊天页骨架
- Create: `miniprogram/pages/profile/index.wxml/wxss/js/json` — 个人设置页骨架

**Detailed Specs:**

### app.json
```json
{
  "pages": [
    "pages/index/index",
    "pages/project/index",
    "pages/stage/index",
    "pages/create/index",
    "pages/ai/index",
    "pages/profile/index"
  ],
  "window": {
    "navigationBarTitleText": "装修进度管家",
    "navigationBarBackgroundColor": "#07c160",
    "navigationBarTextStyle": "white"
  },
  "usingComponents": {},
  "sitemapLocation": "sitemap.json"
}
```

### utils/api.js
封装 wx.request，自动带 JWT token，统一错误处理，BASE_URL 可配置。

```javascript
const BASE_URL = 'http://localhost:3000';

const request = (path, options = {}) => {
  const token = wx.getStorageSync('token');
  return new Promise((resolve, reject) => {
    wx.request({
      url: BASE_URL + path,
      header: {
        'Content-Type': 'application/json',
        ...(token ? { Authorization: 'Bearer ' + token } : {}),
      },
      ...options,
      success: (res) => {
        if (res.statusCode === 401) {
          wx.removeStorageSync('token');
          wx.reLaunch({ url: '/pages/index/index' });
          reject(new Error('登录已过期'));
        } else if (res.statusCode >= 400) {
          reject(new Error(res.data?.error || '请求失败'));
        } else {
          resolve(res.data);
        }
      },
      fail: (err) => reject(new Error('网络错误: ' + err.errMsg)),
    });
  });
};

module.exports = {
  get: (path) => request(path),
  post: (path, data) => request(path, { method: 'POST', data }),
  put: (path, data) => request(path, { method: 'PUT', data }),
  del: (path) => request(path, { method: 'DELETE' }),
};
```

### utils/auth.js
自动登录逻辑：检查 token → 不存在则 wx.login → POST /api/auth/login → 存 token

### utils/storage.js
简单封装 wx.setStorageSync / getStorageSync / removeStorageSync

### Pages
每个页面骨架包含：
- index.wxml: `<view class="page"><text>页面名</text></view>`
- index.wxss: `.page { padding: 20rpx; }`
- index.js: `Page({ data: {} })` 基础结构
- index.json: `{ "usingComponents": {}, "navigationBarTitleText": "标题" }`

### project.config.json
```json
{
  "description": "装修进度管家 - 微信小程序",
  "packOptions": { "ignore": [] },
  "setting": {
    "urlCheck": true,
    "es6": true,
    "postcss": true,
    "minified": true
  },
  "compileType": "miniprogram",
  "libVersion": "3.7.0",
  "appid": "your-wechat-app-id",
  "projectname": "zhuangxiu-miniprogram"
}
```

**Global Constraints:**
- 工作目录：`d:\Code\SelfCode\zhuangxiu`
- 所有文件放在 `miniprogram/` 目录下
