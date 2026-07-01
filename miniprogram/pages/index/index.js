const api = require('../../utils/api');
const auth = require('../../utils/auth');

Page({
  data: {
    projects: [],
    loading: true,
    user: null,
  },

  onLoad() {
    // 首次加载
  },

  onShow() {
    this.loadProjects();
    this.setData({ user: wx.getStorageSync('user') });
  },

  async loadProjects() {
    this.setData({ loading: true });
    try {
      await auth.checkLogin(); // 确保已登录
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
