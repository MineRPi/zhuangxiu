Component({
  data: {
    selected: 0,
    showAi: false,
    list: [
      { pagePath: '/pages/index/index', text: '首页', icon: '🏠', index: 0 },
    ],
  },

  attached() {
    const app = getApp();
    const pages = getCurrentPages();
    const currentPage = pages[pages.length - 1];
    let selectedIndex = 0;

    const aiConfig = wx.getStorageSync('ai_config');
    const showAi = aiConfig?.enabled === true;

    if (showAi) {
      const list = [
        { pagePath: '/pages/index/index', text: '首页', icon: '🏠', index: 0 },
        { pagePath: '/pages/ai/index', text: 'AI助手', icon: '🤖', index: 1 },
        { pagePath: '/pages/profile/index', text: '我的', icon: '👤', index: 2 },
      ];
      if (currentPage) {
        const idx = list.findIndex(item => currentPage.route === item.pagePath.replace(/^\//, ''));
        selectedIndex = idx >= 0 ? idx : 0;
      }
      this.setData({ showAi: true, list, selected: selectedIndex });
    } else {
      const list = [
        { pagePath: '/pages/index/index', text: '首页', icon: '🏠', index: 0 },
        { pagePath: '/pages/profile/index', text: '我的', icon: '👤', index: 1 },
      ];
      if (currentPage) {
        const idx = list.findIndex(item => currentPage.route === item.pagePath.replace(/^\//, ''));
        selectedIndex = idx >= 0 ? idx : 0;
      }
      this.setData({ showAi: false, list, selected: selectedIndex });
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
