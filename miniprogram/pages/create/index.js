const api = require('../../utils/api');

Page({
  data: {
    name: '',
    address: '',
    area: '',
    contractType: 'half',
    contractTypeIndex: 0,
    contractTypes: ['半包', '全包'],
    hasSupervisor: false,
    startDate: '',
    submitting: false,
  },

  onLoad() {
    // 新建项目页加载
  },

  onNameInput(e) {
    this.setData({ name: e.detail.value });
  },

  onAddressInput(e) {
    this.setData({ address: e.detail.value });
  },

  onAreaInput(e) {
    this.setData({ area: e.detail.value });
  },

  onContractTypeChange(e) {
    const idx = parseInt(e.detail.value, 10);
    this.setData({
      contractTypeIndex: idx,
      contractType: idx === 0 ? 'half' : 'full',
    });
  },

  onSupervisorChange(e) {
    this.setData({ hasSupervisor: !!e.detail.value });
  },

  onStartDateChange(e) {
    this.setData({ startDate: e.detail.value });
  },

  async submit() {
    if (!this.data.name.trim()) {
      wx.showToast({ title: '请输入项目名称', icon: 'none' });
      return;
    }

    this.setData({ submitting: true });
    try {
      const project = await api.post('/projects', {
        name: this.data.name.trim(),
        address: this.data.address,
        area: parseFloat(this.data.area) || 0,
        contract_type: this.data.contractType,
        has_supervisor: this.data.hasSupervisor,
        start_date: this.data.startDate || undefined,
      });
      wx.showToast({ title: '创建成功' });
      wx.redirectTo({ url: `/pages/project/index?id=${project.id}` });
    } catch (e) {
      wx.showToast({ title: e.message || '创建失败', icon: 'none' });
    } finally {
      this.setData({ submitting: false });
    }
  },
});
