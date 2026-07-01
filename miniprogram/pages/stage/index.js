const api = require('../../utils/api');

// 各阶段温馨提示
const TIPS = {
  1: '🏠 全屋定制的话，提前和设计师确认对接流程——量尺、复尺、安装各阶段谁来配合，避免后期柜子装不上\n💰 装修押金一般 2000-5000 元，保存好收据，完工后记得退\n📋 半包的话，让装修公司列清楚"业主自购清单"——品牌、型号、数量、最晚进场时间，照着买不出错\n🤝 多找几家报价对比，别只看总价，要看单价和项目明细',
  2: '⛔ 承重墙、剪力墙、梁柱绝对不要动！不确定哪堵是承重墙就问物业要结构图\n🗑️ 垃圾清运费提前问清楚，有的小区指定清运队，价格可能差好几倍\n🔌 拆改前先把地漏、下水口用盖子堵死，建筑垃圾掉进去后面很麻烦\n📏 新砌墙体挂钢丝网再抹灰，不然以后会开裂',
  3: '🔌 插座宁可多不要少！厨房台面至少留 4 个带开关插座，沙发两侧、马桶旁都要留\n📸 水电封槽前一定拍照+视频存档！以后打孔安装照着看，不然打穿水管线管就糟了\n🚰 水管走顶比走墙好，多花一两千但漏水了不用砸地板，吊顶一拆就能修\n🤝 强弱电交叉处包锡纸屏蔽，不然电视网络信号会有干扰\n🚿 前置过滤器在总进水处装一个，保护全屋用水设备',
  4: '🌊 闭水试验一定要做满 48 小时！蓄水深度 20mm 以上，去楼下邻居家确认不漏再贴砖，顺便留个电话方便沟通\n📐 瓷砖留缝至少 2mm，有地暖的话留 3mm，不然热胀冷缩容易崩瓷\n🚿 卫生间地砖要选防滑的，淋浴区做拉槽处理下水更快\n📦 瓷砖收货时开箱检查色差和破损，不同批次的瓷砖有色差，一次买够别补货\n🧴 墙压地比地压墙好，水不会顺着墙缝往下渗',
  5: '🪟 全屋定制的话，测量要在瓦工贴完砖之后进行，这时候尺寸才准，先初测出方案，瓷砖贴完再复测下单\n🔩 吊顶石膏板要用防锈螺丝，螺丝头点防锈漆，不然后期会生锈泛黄\n🧱 有中央空调/新风的话，木工阶段要留好检修口位置\n📏 窗帘盒宽度要提前确认——罗马杆还是轨道？单层还是双层？',
  6: '🌬️ 每一遍腻子必须干透了再刮下一遍！一般夏天 1-2 天，冬天 3-5 天，不然后期大面积开裂\n🛡️ 刷乳胶漆前把地板、门窗、柜子用保护膜包好，不然后期清理到崩溃\n🎨 色卡和小面积试色差别很大，最好在墙上刷一块看看效果再决定\n🪟 底漆一定要刷！能防潮、防泛碱、增加面漆附着力，别省这几百块',
  7: '🪵 安装地板前确认地面找平是否达标（2米靠尺缝隙<3mm），不然地板踩上去会咯吱响\n🚽 洁具装完立刻试水！马桶冲水、下水通畅度、角阀漏水都要试，趁师傅还在好整改\n🚪 安装顺序有讲究：先装吊顶→橱柜→木门→地板→踢脚线→开关插座→灯具→洁具，搞反了可能返工\n⏰ 各个安装师傅要提前 3-5 天预约，旺季可能要等一星期',
  8: '🧹 开荒保洁建议找专业的（大概 300-600 元），窗户缝隙、吊顶上面的灰自己搞不干净\n🛋️ 家具进场先装大件（沙发、床）再装小件（茶几、边几），装的时候注意别磕到墙面和地板\n🌬️ 新家具进场后多通风，最好放 1-2 周再入住，特别是定制柜子的房间',
  9: '💵 装修合同里一般留 3%-5% 的质保金，等入住 1-3 个月确认没问题再付尾款\n📁 保留好所有票据、保修卡、合同——水电路图照片存手机里，以后维修要用\n📋 验收时拿个清单逐项打勾，别走马观花看一遍就签字了\n🔧 小问题（墙面裂缝、开关不灵）入住后 1-2 个月集中整改一次，因为有些问题是使用后才暴露的\n🎉 装修完了！记得去物业退装修押金（2000-5000 元不等）',
};

Page({
  data: {
    stage: null,
    loading: true,
    tips: '',
    statusText: '',
    ownerIncomplete: 0,
    companyIncomplete: 0,
    supervisorIncomplete: 0,
  },

  onLoad(options) {
    this.pid = options.pid;
    this.sid = parseInt(options.sid, 10);
    this.load();
  },

  /**
   * 计算各角色未完成任务数
   */
  computeIncomplete(stage) {
    return {
      ownerIncomplete: (stage.owner_tasks || []).filter(t => !t.is_done).length,
      companyIncomplete: (stage.company_tasks || []).filter(t => !t.is_done).length,
      supervisorIncomplete: (stage.supervisor_tasks || []).filter(t => !t.is_done).length,
    };
  },

  /**
   * 加载阶段详情
   */
  async load() {
    this.setData({ loading: true });
    try {
      const stage = await api.get(`/projects/${this.pid}/stages/${this.sid}`);
      const statusTextMap = { pending: '待开始', in_progress: '进行中', completed: '已完成', skipped: '已跳过' };
      const counts = this.computeIncomplete(stage);
      this.setData({
        stage,
        loading: false,
        tips: TIPS[this.sid] || '',
        statusText: statusTextMap[stage.progress] || '',
        ...counts,
      });
      // 设置导航栏标题
      wx.setNavigationBarTitle({ title: stage.name || '施工阶段' });
    } catch (e) {
      wx.showToast({ title: e.message || '加载失败', icon: 'none' });
      this.setData({ loading: false });
    }
  },

  /**
   * 勾选/取消任务
   */
  async toggleTask(e) {
    const taskId = e.currentTarget.dataset.id;
    try {
      const result = await api.put(`/projects/${this.pid}/tasks/${taskId}`);
      // 深拷贝 stage，更新对应任务的 is_done
      const stage = { ...this.data.stage };
      for (const group of ['owner_tasks', 'company_tasks', 'supervisor_tasks']) {
        const tasks = stage[group] || [];
        const idx = tasks.findIndex(t => t.id == taskId);
        if (idx !== -1) {
          tasks[idx] = { ...tasks[idx], is_done: result.is_done ? 1 : 0 };
          break;
        }
      }
      // 重新计算总完成数
      stage.completed_count = [...stage.owner_tasks, ...stage.company_tasks, ...(stage.supervisor_tasks || [])]
        .filter(t => t.is_done).length;
      // 重新计算各组未完成数
      const counts = this.computeIncomplete(stage);
      this.setData({ stage, ...counts });
    } catch (e) {
      wx.showToast({ title: e.message || '操作失败', icon: 'none' });
    }
  },
});
