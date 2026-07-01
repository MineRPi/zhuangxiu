# Task 10: 阶段 Checklist 页 — 报告

**状态:** 已完成

**修改的文件（4个）：**

1. `miniprogram/pages/stage/index.wxml` — 完整页面布局
   - 阶段头部：名称 + 状态标签（待开始/进行中/已完成/已跳过）+ 预计时长 + 进度条 + 完成计数
   - 三个任务区块分角色排列：业主（你要做的）、装修公司、监理
   - 监理区块仅在 `stage.supervisor_tasks` 有内容时显示
   - 每个任务项含自定义圆形 checkbox + 任务内容；完成后显示绿色对勾 + 文字划线
   - 底部温馨提示区，从 JS 常量中根据 stage sort_order 索引读取

2. `miniprogram/pages/stage/index.wxss` — 完整样式表（214行）
   - 白色卡片 + 圆角 + 轻阴影，与项目时间线页风格一致
   - 四种进度状态不同配色（pending=橙, in_progress=蓝, completed=绿, skipped=灰）
   - 自定义圆形 checkbox（未选中灰色边框，选中绿色填充 + 白色对勾）
   - 已完成任务文字变灰 + 删除线
   - 温馨提示区黄色背景 + 预换行排版

3. `miniprogram/pages/stage/index.js` — 核心逻辑（95行）
   - `TIPS` 常量：9个阶段的温馨提示完整内容，来源为设计文档 Appendix B
   - `onLoad`：从 options 读取 `pid`（项目ID）和 `sid`（阶段 sort_order）
   - `load()`：调用 `GET /projects/:pid/stages/:sid`，解析 stage + 计算各组未完成数 + 设置导航栏标题
   - `toggleTask()`：调用 `PUT /projects/:pid/tasks/:tid` 切换任务完成状态，更新本地 stage 数据 + 重新计算计数
   - 状态文本映射：pending→待开始, in_progress→进行中, completed→已完成, skipped→已跳过
   - 错误处理：API 调用失败时 wx.showToast 显示错误信息

4. `miniprogram/pages/stage/index.json` — 导航栏标题配置

**API 依赖：**
- `GET /api/projects/:pid/stages/:sid` — 获取阶段详情 + 三方任务清单
- `PUT /api/projects/:pid/tasks/:tid` — 切换任务完成状态

**页面路由：** 从项目时间线页通过 `navigateTo({ url: '/pages/stage/index?pid=xxx&sid=xxx' })` 进入
