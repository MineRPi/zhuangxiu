const api = require('../../utils/api');
const STORAGE_KEY_PREFIX = 'ai_chat_';

Page({
  data: {
    // UI states
    configured: false,
    hasUser: false,

    // Project
    projects: [],
    currentProjectId: null,
    currentProjectIndex: 0,
    currentProjectName: '',

    // Chat
    messages: [],
    inputText: '',
    loading: false,

    // Quick questions
    quickQuestions: [
      '当前阶段要注意什么？',
      '这个阶段需要准备什么材料？',
      '这个阶段有哪些常见坑？',
    ],
  },

  onShow() {
    this.checkUser();
    this.checkConfig();
    this.loadProjects();
  },

  checkUser() {
    const user = wx.getStorageSync('user');
    this.setData({ hasUser: !!user });
  },

  checkConfig() {
    const config = wx.getStorageSync('ai_config');
    this.setData({ configured: config?.enabled === true });
  },

  updateCurrentProjectMeta() {
    const idx = this.data.projects.findIndex(p => p.id === this.data.currentProjectId);
    this.setData({
      currentProjectIndex: idx >= 0 ? idx : 0,
      currentProjectName: idx >= 0 ? this.data.projects[idx].name : '',
    });
  },

  async loadProjects() {
    try {
      const projects = await api.get('/projects');
      this.setData({ projects });
      if (projects.length > 0 && !this.data.currentProjectId) {
        this.setData({ currentProjectId: projects[0].id });
        this.updateCurrentProjectMeta();
        this.loadMessages();
      } else {
        this.updateCurrentProjectMeta();
      }
    } catch (e) {
      // ignore silently
    }
  },

  loadMessages() {
    const key = STORAGE_KEY_PREFIX + (this.data.currentProjectId || '');
    const messages = wx.getStorageSync(key) || [];
    this.setData({ messages });
  },

  saveMessages(messages) {
    const key = STORAGE_KEY_PREFIX + (this.data.currentProjectId || '');
    wx.setStorageSync(key, messages.slice(-100));
  },

  onProjectChange(e) {
    // Save current conversation before switching
    this.saveMessages(this.data.messages);
    const pid = this.data.projects[e.detail.value].id;
    this.setData({ currentProjectId: pid });
    this.updateCurrentProjectMeta();
    this.loadMessages();
  },

  onInput(e) {
    this.setData({ inputText: e.detail.value });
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
      wx.showToast({ title: e.message || '请求失败', icon: 'none' });
      this.setData({ loading: false });
    }
  },

  onQuickQuestion(e) {
    const q = e.currentTarget.dataset.question;
    this.setData({ inputText: q }, () => {
      this.sendMessage();
    });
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

  formatTime(t) {
    const d = new Date(t);
    return d.getHours().toString().padStart(2, '0') + ':' + d.getMinutes().toString().padStart(2, '0');
  },
});
