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

  onShow() {
    if (this.projectId) this.load();
  },

  async load() {
    this.setData({ loading: true });
    try {
      const [project, stages] = await Promise.all([
        api.get(`/projects/${this.projectId}`),
        api.get(`/projects/${this.projectId}/stages`),
      ]);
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
