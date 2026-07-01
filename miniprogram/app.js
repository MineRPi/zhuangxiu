App({
  globalData: {
    userInfo: null,
    token: ''
  },

  onLaunch() {
    // 从本地存储恢复 token
    const token = wx.getStorageSync('token');
    if (token) {
      this.globalData.token = token;
    }
  }
});
