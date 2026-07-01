-- ============================================================================
-- Seed data: renovation stage task checklists
--
-- Each row represents a single checklist item assigned to a specific role
-- (owner / company / supervisor) within a renovation stage.
--
-- contract_type controls which project contract types the task applies to:
--   'all'        — applicable to all contract types
--   'half_only'  — only when the owner chose a half-package (半包) contract
--   'full_only'  — only when the owner chose a full-package (全包) contract
-- ============================================================================

-- ---------------------------------------------------------------------------
-- Stage 1: 前期设计与准备
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (6)
(1, 'owner', '确定装修预算总额和风格方向',                         'all',        1),
(1, 'owner', '收集装修参考资料和灵感图片',                         'all',        2),
(1, 'owner', '选择装修公司并签订合同',                             'all',        3),
(1, 'owner', '办理物业装修手续',                                   'all',        4),
(1, 'owner', '确定设计方案和效果图',                               'all',        5),
(1, 'owner', '选购主要建材（瓷砖、地板、卫浴等）',                 'half_only',  6),
-- Company tasks (5)
(1, 'company', '现场量房并绘制原始结构图',                         'all',        1),
(1, 'company', '出具平面布局方案',                                 'all',        2),
(1, 'company', '出具施工图和效果图',                               'all',        3),
(1, 'company', '编制工程预算报价单',                               'all',        4),
(1, 'company', '协助办理装修报建手续',                             'all',        5),
-- Supervisor tasks (3)
(1, 'supervisor', '审核设计图纸和预算报价',                        'all',        1),
(1, 'supervisor', '检查施工合同条款',                              'all',        2),
(1, 'supervisor', '确认施工进度计划',                              'all',        3);

-- ---------------------------------------------------------------------------
-- Stage 2: 拆改
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (3)
(2, 'owner', '确认拆改范围和方案',                                 'all',        1),
(2, 'owner', '购买拆改所需辅助材料（水泥、沙子、砖等）',           'half_only',  2),
(2, 'owner', '办理拆改施工许可',                                   'all',        3),
-- Company tasks (5)
(2, 'company', '成品保护（门窗、管道、地漏等）',                   'all',        1),
(2, 'company', '拆除非承重墙体和旧装修',                           'all',        2),
(2, 'company', '垃圾清运及场地清理',                               'all',        3),
(2, 'company', '新建墙体砌筑',                                     'all',        4),
(2, 'company', '门洞移位和新建',                                   'all',        5),
-- Supervisor tasks (2)
(2, 'supervisor', '检查拆改是否符合图纸要求',                      'all',        1),
(2, 'supervisor', '验收新建墙体质量',                              'all',        2);

-- ---------------------------------------------------------------------------
-- Stage 3: 水电改造
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (5)
(3, 'owner', '确定插座和开关位置',                                 'all',        1),
(3, 'owner', '确定灯具和电器摆放位置',                             'all',        2),
(3, 'owner', '选购水管、电管及电线材料',                           'half_only',  3),
(3, 'owner', '选购卫浴洁具（马桶、浴室柜、花洒等）',               'half_only',  4),
(3, 'owner', '确定热水器和净水器安装位置',                        'all',        5),
-- Company tasks (6)
(3, 'company', '弹线定位并开槽',                                   'all',        1),
(3, 'company', '铺设冷热水管和排水管',                             'all',        2),
(3, 'company', '铺设强弱电线管',                                   'all',        3),
(3, 'company', '安装底盒并穿线布线',                               'all',        4),
(3, 'company', '水管打压测试',                                     'all',        5),
(3, 'company', '水电完工拍照留底',                                 'all',        6),
-- Supervisor tasks (4)
(3, 'supervisor', '检查水电材料品牌和规格',                        'all',        1),
(3, 'supervisor', '监督水管试压过程',                              'all',        2),
(3, 'supervisor', '检查电路布线规范',                              'all',        3),
(3, 'supervisor', '验收水电改造质量',                              'all',        4);

-- ---------------------------------------------------------------------------
-- Stage 4: 瓦工/防水
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (4)
(4, 'owner', '选购瓷砖和石材',                                     'half_only',  1),
(4, 'owner', '选购地漏、角阀等五金件',                            'half_only',  2),
(4, 'owner', '选购门槛石和窗台石',                                 'half_only',  3),
(4, 'owner', '确定美缝颜色方案',                                   'all',        4),
-- Company tasks (6)
(4, 'company', '卫生间防水施工（地面和墙面）',                     'all',        1),
(4, 'company', '闭水试验48小时',                                   'all',        2),
(4, 'company', '厨房和阳台防水施工',                               'all',        3),
(4, 'company', '铺贴墙砖',                                         'all',        4),
(4, 'company', '铺贴地砖（预留缝隙）',                            'all',        5),
(4, 'company', '安装地漏和门槛石',                                 'all',        6),
-- Supervisor tasks (3)
(4, 'supervisor', '检查防水涂层厚度和平整度',                      'all',        1),
(4, 'supervisor', '监督闭水试验过程',                              'all',        2),
(4, 'supervisor', '验收瓷砖铺贴质量',                              'all',        3);

-- ---------------------------------------------------------------------------
-- Stage 5: 木工
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (3)
(5, 'owner', '确定吊顶造型设计',                                   'all',        1),
(5, 'owner', '选购定制柜体板材和五金',                             'half_only',  2),
(5, 'owner', '确定木作颜色和款式',                                 'all',        3),
-- Company tasks (4)
(5, 'company', '安装轻钢龙骨吊顶',                                 'all',        1),
(5, 'company', '制作背景墙造型',                                   'all',        2),
(5, 'company', '安装定制柜体（橱柜、衣柜等）',                    'all',        3),
(5, 'company', '安装室内门窗套',                                   'all',        4),
-- Supervisor tasks (3)
(5, 'supervisor', '检查吊顶龙骨间距和水平度',                      'all',        1),
(5, 'supervisor', '检查柜体安装垂直度',                            'all',        2),
(5, 'supervisor', '验收木工工程质量',                              'all',        3);

-- ---------------------------------------------------------------------------
-- Stage 6: 油漆/墙面
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (2)
(6, 'owner', '选定墙面乳胶漆颜色',                                 'all',        1),
(6, 'owner', '选购壁纸或艺术漆（如需）',                          'half_only',  2),
-- Company tasks (5)
(6, 'company', '墙面基层处理（找平、刮腻子）',                    'all',        1),
(6, 'company', '打磨墙面并清理粉尘',                               'all',        2),
(6, 'company', '涂刷底漆一遍',                                     'all',        3),
(6, 'company', '涂刷面漆两遍',                                     'all',        4),
(6, 'company', '安装踢脚线',                                       'all',        5),
-- Supervisor tasks (3)
(6, 'supervisor', '检查墙面平整度和阴阳角',                        'all',        1),
(6, 'supervisor', '监督油漆施工工艺',                              'all',        2),
(6, 'supervisor', '验收墙面漆膜质量',                              'all',        3);

-- ---------------------------------------------------------------------------
-- Stage 7: 安装
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (5)
(7, 'owner', '选购灯具和开关插座面板',                             'half_only',  1),
(7, 'owner', '选购厨房电器（烟机、灶具、消毒柜等）',             'half_only',  2),
(7, 'owner', '选购卫浴洁具和五金挂件',                             'half_only',  3),
(7, 'owner', '选购窗帘轨道和百叶窗',                              'half_only',  4),
(7, 'owner', '预约各项安装时间',                                   'all',        5),
-- Company tasks (7)
(7, 'company', '安装开关插座面板',                                 'all',        1),
(7, 'company', '安装灯具和吸顶灯',                                 'all',        2),
(7, 'company', '安装厨房橱柜和台面',                               'all',        3),
(7, 'company', '安装油烟机和灶具',                                 'all',        4),
(7, 'company', '安装马桶、浴室柜和镜柜',                          'all',        5),
(7, 'company', '安装花洒和水龙头',                                 'all',        6),
(7, 'company', '安装木地板',                                       'all',        7),
-- Supervisor tasks (3)
(7, 'supervisor', '检查安装工艺标准',                              'all',        1),
(7, 'supervisor', '检查成品保护情况',                              'all',        2),
(7, 'supervisor', '验收各项安装质量',                              'all',        3);

-- ---------------------------------------------------------------------------
-- Stage 8: 软装
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (5)
(8, 'owner', '选购家具（床、沙发、餐桌椅等）',                    'all',        1),
(8, 'owner', '选购窗帘和布艺软装',                                 'all',        2),
(8, 'owner', '选购装饰画和摆件',                                   'all',        3),
(8, 'owner', '选购绿植和花卉',                                     'all',        4),
(8, 'owner', '安排家具进场摆放',                                   'all',        5),
-- Company tasks (2)
(8, 'company', '安装定制窗帘和轨道',                               'all',        1),
(8, 'company', '安装装饰画和置物架',                               'all',        2),
-- Supervisor tasks (1)
(8, 'supervisor', '检查软装搭配效果',                              'all',        1);

-- ---------------------------------------------------------------------------
-- Stage 9: 竣工验收
-- ---------------------------------------------------------------------------
INSERT INTO stage_tasks (stage_id, role, content, contract_type, sort_order) VALUES
-- Owner tasks (5)
(9, 'owner', '全面检查各空间施工质量',                             'all',        1),
(9, 'owner', '测试所有电器和开关功能',                             'all',        2),
(9, 'owner', '检查水路和排水是否通畅',                            'all',        3),
(9, 'owner', '核对合同项目是否全部完成',                          'all',        4),
(9, 'owner', '签署竣工验收单',                                     'all',        5),
-- Company tasks (3)
(9, 'company', '配合业主进行全屋验收',                             'all',        1),
(9, 'company', '整改验收中发现的问题',                             'all',        2),
(9, 'company', '移交保修卡和使用说明书',                          'all',        3),
-- Supervisor tasks (3)
(9, 'supervisor', '出具竣工验收报告',                              'all',        1),
(9, 'supervisor', '监督整改过程',                                  'all',        2),
(9, 'supervisor', '确认尾款结算条件',                              'all',        3);
