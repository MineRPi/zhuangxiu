/**
 * 本地存储工具 — 封装 wx.setStorageSync / getStorageSync / removeStorageSync / clearStorageSync
 */

const get = (key) => {
  try {
    return wx.getStorageSync(key);
  } catch (e) {
    console.error('[storage] get 失败', key, e);
    return null;
  }
};

const set = (key, value) => {
  try {
    wx.setStorageSync(key, value);
    return true;
  } catch (e) {
    console.error('[storage] set 失败', key, e);
    return false;
  }
};

const remove = (key) => {
  try {
    wx.removeStorageSync(key);
    return true;
  } catch (e) {
    console.error('[storage] remove 失败', key, e);
    return false;
  }
};

const clear = () => {
  try {
    wx.clearStorageSync();
    return true;
  } catch (e) {
    console.error('[storage] clear 失败', e);
    return false;
  }
};

module.exports = { get, set, remove, clear };
