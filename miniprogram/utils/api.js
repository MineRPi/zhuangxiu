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
