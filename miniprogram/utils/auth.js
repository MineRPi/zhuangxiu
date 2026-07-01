const { post } = require('./api');

/**
 * 自动登录：检查 token → 不存在则 wx.login → POST /api/auth/login → 存 token
 * @returns {Promise<string>} token
 */
const login = () => {
  const token = wx.getStorageSync('token');
  if (token) {
    return Promise.resolve(token);
  }

  return new Promise((resolve, reject) => {
    wx.login({
      success: (res) => {
        if (res.code) {
          post('/api/auth/login', { code: res.code })
            .then((data) => {
              wx.setStorageSync('token', data.token);
              resolve(data.token);
            })
            .catch(reject);
        } else {
          reject(new Error('微信登录失败: ' + res.errMsg));
        }
      },
      fail: (err) => reject(new Error('微信登录接口调用失败: ' + err.errMsg)),
    });
  });
};

/**
 * 确保已登录 — 如果 token 不存在则自动走 login 流程
 * @returns {Promise<string>} token
 */
const checkLogin = () => login();

module.exports = { login, checkLogin };
