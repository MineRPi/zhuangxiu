const api = require('../../utils/api');

Page({
  data: {
    user: null,
    projectCount: 0,

    // AI config form
    provider: 'openai-compatible',
    apiBase: '',
    apiKey: '',
    model: 'gpt-4o-mini',
    enabled: false,
    testing: false,

    // Provider picker
    providers: ['openai-compatible', 'anthropic'],
    providerIndex: 0,
  },

  onShow() {
    this.setData({ user: wx.getStorageSync('user') });
    this.loadConfig();
    this.loadProjectCount();
  },

  async loadConfig() {
    try {
      const cfg = await api.get('/ai/config');
      const provider = cfg.provider || 'openai-compatible';
      const providerIdx = this.data.providers.indexOf(provider);
      this.setData({
        provider,
        providerIndex: providerIdx >= 0 ? providerIdx : 0,
        apiBase: cfg.api_base || '',
        apiKey: cfg.api_key || '',
        model: cfg.model || 'gpt-4o-mini',
        enabled: cfg.enabled || false,
      });
      wx.setStorageSync('ai_config', cfg);
    } catch (e) {
      // not configured yet — use defaults
    }
  },

  async loadProjectCount() {
    try {
      const projects = await api.get('/projects');
      this.setData({ projectCount: projects.length });
    } catch (e) {
      // ignore
    }
  },

  onProviderChange(e) {
    const idx = e.detail.value;
    this.setData({ provider: this.data.providers[idx], providerIndex: idx });
  },

  onApiBaseInput(e) {
    this.setData({ apiBase: e.detail.value });
  },

  onApiKeyInput(e) {
    this.setData({ apiKey: e.detail.value });
  },

  onModelInput(e) {
    this.setData({ model: e.detail.value });
  },

  onEnabledChange(e) {
    this.setData({ enabled: e.detail.value });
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
      wx.showToast({ title: e.message || '保存失败', icon: 'none' });
    }
  },

  async testConnection() {
    this.setData({ testing: true });
    try {
      const result = await api.post('/ai/config/test');
      wx.showToast({
        title: result.ok ? '连接成功！' : '失败: ' + (result.message || '未知错误'),
        icon: result.ok ? 'success' : 'none',
      });
    } catch (e) {
      wx.showToast({ title: e.message || '测试失败', icon: 'none' });
    } finally {
      this.setData({ testing: false });
    }
  },

  goToHome() {
    wx.switchTab({ url: '/pages/index/index' });
  },

  clearConfig() {
    wx.showModal({
      title: '确认',
      content: '清除本地 AI 配置？',
      success: (res) => {
        if (res.confirm) {
          wx.removeStorageSync('ai_config');
          this.setData({
            provider: 'openai-compatible',
            apiBase: '',
            apiKey: '',
            model: 'gpt-4o-mini',
            enabled: false,
          });
          wx.showToast({ title: '已清除' });
        }
      },
    });
  },

  logout() {
    wx.showModal({
      title: '确认',
      content: '确定退出登录？',
      success: (res) => {
        if (res.confirm) {
          wx.removeStorageSync('token');
          wx.removeStorageSync('user');
          wx.reLaunch({ url: '/pages/index/index' });
        }
      },
    });
  },
});
